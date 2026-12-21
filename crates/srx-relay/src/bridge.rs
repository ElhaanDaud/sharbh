//! Live host-side `srx-relay bridge` loop for lazy pairing and upstream relay probing.

use crate::RelayError;
use crate::proxy::{connect_via_http_proxy, connect_via_socks5_domain};
use crate::push::BridgeSession;
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use srx_proto::{CMD_PING, LocalRpcClient, SocketPlane};
use srx_proto::{EgressTier, PairingTicket};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Notify, Semaphore};

/// Maximum line-delimited JSON request frame accepted by the bridge (`16 KiB`).
pub const MAX_BRIDGE_FRAME_BYTES: usize = 16 * 1024;
/// Maximum concurrent client connections handled by [`serve_bridge`].
pub const MAX_BRIDGE_CONNS: usize = 64;
/// Per-connection read timeout for bridge requests.
pub const BRIDGE_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// Upstream proxy mode used by the bridge when probing `--relay-upstream`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpstreamProxy {
    Direct,
    HttpConnect(SocketAddr),
    Socks5(SocketAddr),
}

/// Configuration for the live `srx-relay bridge` server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeConfig {
    pub egress: EgressTier,
    pub listen_addr: String,
    pub allow_lan: bool,
    pub state_dir: Option<PathBuf>,
    pub relay_upstream: Option<(String, u16)>,
    pub upstream_proxy: UpstreamProxy,
    pub host_node_id: Option<[u8; 32]>,
}

impl BridgeConfig {
    /// Creates a loopback-only bridge configuration bound to `127.0.0.1:7841`.
    pub fn loopback(egress: EgressTier) -> Self {
        Self {
            egress,
            listen_addr: "127.0.0.1:7841".to_owned(),
            allow_lan: false,
            state_dir: None,
            relay_upstream: None,
            upstream_proxy: UpstreamProxy::Direct,
            host_node_id: None,
        }
    }

    /// Validates egress tier, listen address safety, and optional upstream target syntax.
    pub fn validate(&self) -> Result<(), RelayError> {
        let addr: SocketAddr = self
            .listen_addr
            .parse()
            .map_err(|_| RelayError::ConfigInvalid {
                detail: format!("invalid bridge listen_addr '{}'", self.listen_addr),
            })?;
        if !addr.ip().is_loopback() && !self.allow_lan {
            return Err(RelayError::ConfigInvalid {
                detail: "non-loopback bridge bind requires --allow-lan".to_owned(),
            });
        }
        if let Some((ref host, port)) = self.relay_upstream
            && (port == 0
                || host.trim().is_empty()
                || host.len() > 253
                || host
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\' | '@')))
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!("invalid relay_upstream '{host}:{port}'"),
            });
        }
        Ok(())
    }
}

/// Parses `host:port` for `--relay-upstream` without performing local DNS lookups.
pub fn parse_host_port(raw: &str) -> Result<(String, u16), RelayError> {
    let trimmed = raw.trim();
    let Some((host, port_str)) = trimmed.rsplit_once(':') else {
        return Err(RelayError::ConfigInvalid {
            detail: format!("expected host:port, got '{trimmed}'"),
        });
    };
    let clean_host = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    if clean_host.is_empty() {
        return Err(RelayError::ConfigInvalid {
            detail: format!("empty host in '{trimmed}'"),
        });
    }
    let port = port_str
        .parse::<u16>()
        .map_err(|_| RelayError::ConfigInvalid {
            detail: format!("invalid port in '{trimmed}'"),
        })?;
    if port == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: format!("port must be >= 1 in '{trimmed}'"),
        });
    }
    Ok((clean_host.to_owned(), port))
}

/// Request sent to the live `srx-relay bridge` listener (newline-delimited JSON).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum BridgeRequest {
    Ping,
    Pair { ticket: Box<PairingTicket> },
    ProbeUpstream,
}

/// Response returned by the live `srx-relay bridge` listener (newline-delimited JSON).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeResponse {
    pub ok: bool,
    pub egress: String,
    pub daemon_connected: bool,
    pub accepted_tickets: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

struct BridgeState {
    session: BridgeSession,
    accepted_tickets: u64,
}

fn egress_label(egress: EgressTier) -> &'static str {
    match egress {
        EgressTier::AirgapLocal => "airgap",
        EgressTier::LanVpnMesh => "lan",
        EgressTier::InternetRelay => "relay",
    }
}

fn now_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(unix)]
fn probe_daemon_connected(state_dir: Option<&PathBuf>) -> bool {
    let Some(dir) = state_dir else {
        return false;
    };
    let sock = dir.join("client.sock");
    let Ok(mut client) = LocalRpcClient::connect(&sock, SocketPlane::Client) else {
        return false;
    };
    client.call_raw(CMD_PING, Vec::new()).is_ok()
}

#[cfg(not(unix))]
fn probe_daemon_connected(_state_dir: Option<&PathBuf>) -> bool {
    false
}

/// Serves the live `srx-relay bridge` control loop until `shutdown` fires.
///
/// Fails closed immediately with [`RelayError::AirgapBlocked`] in `AirgapLocal` mode.
pub async fn serve_bridge(
    config: BridgeConfig,
    listener: TcpListener,
    shutdown: Arc<Notify>,
) -> Result<(), RelayError> {
    if config.egress == EgressTier::AirgapLocal {
        return Err(RelayError::AirgapBlocked);
    }
    config.validate()?;

    let session = match config.host_node_id {
        Some(node_id) => BridgeSession::with_host_node_id(config.egress, node_id),
        None => BridgeSession::new(config.egress),
    };
    let state = Arc::new(Mutex::new(BridgeState {
        session,
        accepted_tickets: 0,
    }));
    let cfg = Arc::new(config);
    let permits = Arc::new(Semaphore::new(MAX_BRIDGE_CONNS));

    loop {
        tokio::select! {
            () = shutdown.notified() => break,
            accept_res = listener.accept() => {
                let (stream, _peer) = match accept_res {
                    Ok(pair) => pair,
                    Err(e) => return Err(RelayError::Io(format!("bridge accept failed: {e}"))),
                };
                let Ok(permit) = Arc::clone(&permits).try_acquire_owned() else {
                    drop(stream);
                    continue;
                };
                let cfg_c = Arc::clone(&cfg);
                let state_c = Arc::clone(&state);
                tokio::spawn(async move {
                    let _permit = permit;
                    let _ = handle_bridge_conn(stream, cfg_c, state_c).await;
                });
            }
        }
    }
    Ok(())
}

async fn handle_bridge_conn(
    stream: TcpStream,
    cfg: Arc<BridgeConfig>,
    state: Arc<Mutex<BridgeState>>,
) -> Result<(), RelayError> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half.take((MAX_BRIDGE_FRAME_BYTES as u64) + 1));
    let mut line = Vec::with_capacity(256);
    let read_res = tokio::time::timeout(BRIDGE_READ_TIMEOUT, reader.read_until(b'\n', &mut line))
        .await
        .map_err(|_| RelayError::Io("bridge read timeout".to_owned()))?;
    let n = read_res.map_err(|e| RelayError::Io(format!("bridge read failed: {e}")))?;
    if n == 0 {
        return Ok(());
    }

    let egress_str = egress_label(cfg.egress).to_owned();
    let daemon_connected = probe_daemon_connected(cfg.state_dir.as_ref());

    let resp = if line.len() > MAX_BRIDGE_FRAME_BYTES {
        let accepted = state.lock().await.accepted_tickets;
        BridgeResponse {
            ok: false,
            egress: egress_str,
            daemon_connected,
            accepted_tickets: accepted,
            upstream: None,
            error: Some("bridge request exceeds 16 KiB limit".to_owned()),
        }
    } else {
        match serde_json::from_slice::<BridgeRequest>(&line) {
            Err(e) => {
                let accepted = state.lock().await.accepted_tickets;
                BridgeResponse {
                    ok: false,
                    egress: egress_str,
                    daemon_connected,
                    accepted_tickets: accepted,
                    upstream: None,
                    error: Some(format!("invalid bridge request: {e}")),
                }
            }
            Ok(BridgeRequest::Ping) => {
                let accepted = state.lock().await.accepted_tickets;
                BridgeResponse {
                    ok: true,
                    egress: egress_str,
                    daemon_connected,
                    accepted_tickets: accepted,
                    upstream: cfg.relay_upstream.as_ref().map(|(h, p)| format!("{h}:{p}")),
                    error: None,
                }
            }
            Ok(BridgeRequest::Pair { ticket }) => {
                let now_ns = now_unix_ns();
                let mut guard = state.lock().await;
                match guard.session.accept_pairing_ticket(&ticket, now_ns) {
                    Ok(()) => {
                        guard.accepted_tickets = guard.accepted_tickets.saturating_add(1);
                        BridgeResponse {
                            ok: true,
                            egress: egress_str,
                            daemon_connected,
                            accepted_tickets: guard.accepted_tickets,
                            upstream: None,
                            error: None,
                        }
                    }
                    Err(e) => BridgeResponse {
                        ok: false,
                        egress: egress_str,
                        daemon_connected,
                        accepted_tickets: guard.accepted_tickets,
                        upstream: None,
                        error: Some(e.to_string()),
                    },
                }
            }
            Ok(BridgeRequest::ProbeUpstream) => {
                let accepted = state.lock().await.accepted_tickets;
                match &cfg.relay_upstream {
                    None => BridgeResponse {
                        ok: false,
                        egress: egress_str,
                        daemon_connected,
                        accepted_tickets: accepted,
                        upstream: None,
                        error: Some("no --relay-upstream configured".to_owned()),
                    },
                    Some((host, port)) => {
                        let target = format!("{host}:{port}");
                        let dial_res = match cfg.upstream_proxy {
                            UpstreamProxy::Direct => tokio::time::timeout(
                                BRIDGE_READ_TIMEOUT,
                                TcpStream::connect((host.as_str(), *port)),
                            )
                            .await
                            .map_err(|_| RelayError::Io("upstream connect timed out".to_owned()))
                            .and_then(|r| r.map_err(|e| RelayError::Io(e.to_string()))),
                            UpstreamProxy::HttpConnect(proxy_addr) => {
                                connect_via_http_proxy(cfg.egress, proxy_addr, host, *port).await
                            }
                            UpstreamProxy::Socks5(proxy_addr) => {
                                connect_via_socks5_domain(cfg.egress, proxy_addr, host, *port).await
                            }
                        };
                        match dial_res {
                            Ok(_stream) => BridgeResponse {
                                ok: true,
                                egress: egress_str,
                                daemon_connected,
                                accepted_tickets: accepted,
                                upstream: Some(target),
                                error: None,
                            },
                            Err(e) => BridgeResponse {
                                ok: false,
                                egress: egress_str,
                                daemon_connected,
                                accepted_tickets: accepted,
                                upstream: Some(target),
                                error: Some(e.to_string()),
                            },
                        }
                    }
                }
            }
        }
    };

    let mut encoded = serde_json::to_vec(&resp).map_err(|e| RelayError::Io(e.to_string()))?;
    encoded.push(b'\n');
    write_half
        .write_all(&encoded)
        .await
        .map_err(|e| RelayError::Io(format!("bridge write failed: {e}")))?;
    Ok(())
}
