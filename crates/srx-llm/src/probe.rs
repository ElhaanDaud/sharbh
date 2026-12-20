//! Parallel `<150 ms` loopback engine probe and `.no_auth()` loopback proxy transport (`V-LLM-13`).

use crate::{
    AccountHandle, CancelToken, LlmError, LlmRequest, LlmTransport, LlmUsage, StreamChunk,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Default local engine ports probed in parallel by [`LocalEndpointProbe`].
pub const DEFAULT_PROBE_PORTS: &[(&str, u16)] = &[
    ("ollama", 11434),
    ("llama-server", 8080),
    ("lm-studio", 1234),
    ("vllm", 8000),
];

/// Maximum parallel probe budget in milliseconds (`V-LLM-13`).
pub const MAX_PROBE_BUDGET_MS: u64 = 150;
/// Default loopback proxy HTTP timeout in milliseconds.
pub const DEFAULT_HTTP_TIMEOUT_MS: u64 = 30_000;
/// Maximum HTTP response payload accepted from loopback `srx-proxy` (`16 MiB`).
pub const MAX_HTTP_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;

/// One local engine discovered on loopback.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredLocalEngine {
    pub engine: String,
    pub host: String,
    pub port: u16,
    pub latency_ms: u32,
    pub airgap_local_safe: bool,
}

/// Parallel loopback probe across Ollama, llama-server, LM Studio, and vLLM ports.
#[derive(Clone, Debug)]
pub struct LocalEndpointProbe {
    timeout_ms: u64,
    targets: Vec<(String, u16)>,
}

impl Default for LocalEndpointProbe {
    fn default() -> Self {
        Self::new(MAX_PROBE_BUDGET_MS)
    }
}

impl LocalEndpointProbe {
    /// Creates a probe for the four standard loopback engine ports.
    pub fn new(timeout_ms: u64) -> Self {
        Self {
            timeout_ms: timeout_ms.min(MAX_PROBE_BUDGET_MS),
            targets: DEFAULT_PROBE_PORTS
                .iter()
                .map(|(name, port)| ((*name).to_owned(), *port))
                .collect(),
        }
    }

    /// Creates a probe targeting custom loopback `(engine, port)` entries for tests.
    pub fn with_targets(timeout_ms: u64, targets: Vec<(String, u16)>) -> Self {
        Self {
            timeout_ms,
            targets,
        }
    }

    /// Probes all configured loopback ports concurrently within `timeout_ms`.
    pub async fn probe_all(&self) -> Vec<DiscoveredLocalEngine> {
        let timeout = Duration::from_millis(self.timeout_ms);
        let mut handles = Vec::with_capacity(self.targets.len());
        for (name, port) in &self.targets {
            let name = name.clone();
            let port = *port;
            handles.push(tokio::spawn(async move {
                let addr = SocketAddr::from(([127, 0, 0, 1], port));
                let start = Instant::now();
                let res = tokio::time::timeout(timeout, TcpStream::connect(addr)).await;
                if matches!(res, Ok(Ok(_))) {
                    Some(DiscoveredLocalEngine {
                        engine: name,
                        host: "127.0.0.1".to_owned(),
                        port,
                        latency_ms: start.elapsed().as_millis().min(u32::MAX as u128) as u32,
                        airgap_local_safe: true,
                    })
                } else {
                    None
                }
            }));
        }

        let mut found = Vec::new();
        for handle in handles {
            if let Ok(Some(engine)) = handle.await {
                found.push(engine);
            }
        }
        found
    }
}

/// Loopback-only `.no_auth()` HTTP/1.1 transport targeting host `srx-proxy` (zero TLS, zero env reads).
#[derive(Clone, Debug)]
pub struct LoopbackProxyTransport {
    addr: SocketAddr,
}

impl LoopbackProxyTransport {
    /// Creates a loopback transport after rejecting every non-loopback address or port zero.
    pub fn new(host: &str, port: u16) -> Result<Self, LlmError> {
        let ip: IpAddr = host.parse().map_err(|_| LlmError::NonLoopbackRejected {
            endpoint: format!("{host}:{port}"),
        })?;
        if !ip.is_loopback() || port == 0 {
            return Err(LlmError::NonLoopbackRejected {
                endpoint: format!("{host}:{port}"),
            });
        }
        Ok(Self {
            addr: SocketAddr::new(ip, port),
        })
    }

    async fn post_json(
        &self,
        path: &str,
        account: &AccountHandle,
        body: &str,
    ) -> Result<String, LlmError> {
        if path.is_empty()
            || !path.starts_with('/')
            || path.chars().any(|c| c == '\0' || c.is_control())
            || account.0.chars().any(|c| c == '\0' || c.is_control())
        {
            return Err(LlmError::TransportFailed {
                detail: "invalid header or path characters".to_owned(),
            });
        }

        let timeout = Duration::from_millis(DEFAULT_HTTP_TIMEOUT_MS);
        let mut stream = tokio::time::timeout(timeout, TcpStream::connect(self.addr))
            .await
            .map_err(|_| LlmError::TransportFailed {
                detail: "connect timed out".to_owned(),
            })?
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("connect failed: {e}"),
            })?;
        let req = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nX-Srx-Account: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.addr,
            account.0,
            body.len()
        );
        tokio::time::timeout(timeout, stream.write_all(req.as_bytes()))
            .await
            .map_err(|_| LlmError::TransportFailed {
                detail: "write timed out".to_owned(),
            })?
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("write failed: {e}"),
            })?;
        let mut buf = Vec::new();
        tokio::time::timeout(
            timeout,
            (&mut stream)
                .take(MAX_HTTP_RESPONSE_BYTES + 1)
                .read_to_end(&mut buf),
        )
        .await
        .map_err(|_| LlmError::TransportFailed {
            detail: "read timed out".to_owned(),
        })?
        .map_err(|e| LlmError::TransportFailed {
            detail: format!("read failed: {e}"),
        })?;
        if (buf.len() as u64) > MAX_HTTP_RESPONSE_BYTES {
            return Err(LlmError::TransportFailed {
                detail: "response exceeded maximum allowed size".to_owned(),
            });
        }
        let text = String::from_utf8_lossy(&buf);
        let Some((headers, payload)) = text.split_once("\r\n\r\n") else {
            return Err(LlmError::TransportFailed {
                detail: "malformed HTTP response: missing header terminator".to_owned(),
            });
        };
        let mut lines = headers.split("\r\n");
        let status_line = lines.next().unwrap_or_default();
        let status = parse_http_status(status_line).ok_or_else(|| LlmError::TransportFailed {
            detail: "malformed HTTP status line".to_owned(),
        })?;
        match status {
            200..=299 => Ok(payload.to_owned()),
            402 => Err(LlmError::BillingExhausted),
            401 | 403 => Err(LlmError::PermissionDenied { status }),
            429 | 529 => {
                let retry_after_ms = lines
                    .find_map(parse_retry_after_ms)
                    .unwrap_or(1_000);
                Err(LlmError::RateLimited { retry_after_ms })
            }
            _ => Err(LlmError::TransportFailed {
                detail: format!("unexpected HTTP status {status}"),
            }),
        }
    }
}

fn parse_http_status(status_line: &str) -> Option<u16> {
    let mut parts = status_line.split_whitespace();
    let version = parts.next()?;
    if version != "HTTP/1.0" && version != "HTTP/1.1" {
        return None;
    }
    let code = parts.next()?;
    if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    code.parse::<u16>().ok()
}

fn parse_retry_after_ms(header_line: &str) -> Option<u64> {
    let (name, value) = header_line.split_once(':')?;
    if !name.trim().eq_ignore_ascii_case("retry-after") {
        return None;
    }
    let secs = value.trim().parse::<u64>().ok()?;
    Some(secs.saturating_mul(1_000))
}

#[async_trait]
impl LlmTransport for LoopbackProxyTransport {
    async fn complete(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        let body = serde_json::to_string(&req).map_err(|e| LlmError::TransportFailed {
            detail: e.to_string(),
        })?;
        let raw = self.post_json("/v1/complete", account, &body).await?;
        let usage = LlmUsage {
            input_tokens: (req.messages_json.len() / 4) as u32,
            cached_input_tokens: 0,
            output_tokens: (raw.len() / 4) as u32,
            cache_miss_reason: None,
            estimated_usd_micros: 0,
        };
        Ok((raw, usage))
    }

    async fn stream(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        let (text, usage) = self.complete(account, req).await?;
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        Ok((
            vec![StreamChunk {
                seq: 1,
                text_delta: text,
                done: true,
            }],
            usage,
        ))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}
