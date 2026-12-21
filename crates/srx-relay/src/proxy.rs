//! Outbound HTTP `CONNECT` and `SOCKS5` (`ATYP=0x03`) proxy clients (`CLB-09`).

use crate::RelayError;
use srx_proto::EgressTier;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Default timeout for outbound HTTP `CONNECT` and `SOCKS5` proxy handshakes.
pub const DEFAULT_PROXY_TIMEOUT_MS: u64 = 10_000;

/// Rejects outbound proxy dials in [`EgressTier::AirgapLocal`].
fn check_egress(egress: EgressTier) -> Result<(), RelayError> {
    if egress == EgressTier::AirgapLocal {
        return Err(RelayError::AirgapBlocked);
    }
    Ok(())
}

fn validate_proxy_target(target_host: &str, target_port: u16) -> Result<(), RelayError> {
    if target_port == 0
        || target_host.is_empty()
        || target_host.len() > 253
        || !target_host.is_ascii()
        || target_host.chars().any(|c| {
            c == '\0'
                || c.is_whitespace()
                || c.is_control()
                || matches!(c, '/' | '\\' | '@' | '?' | '#')
        })
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid proxy target host or port".to_owned(),
        });
    }
    if target_host.starts_with('[') {
        let Some(inner) = target_host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
        else {
            return Err(RelayError::ConfigInvalid {
                detail: "unterminated bracketed IPv6 proxy target".to_owned(),
            });
        };
        if inner.parse::<std::net::Ipv6Addr>().is_err() {
            return Err(RelayError::ConfigInvalid {
                detail: "invalid IPv6 proxy target host".to_owned(),
            });
        }
        return Ok(());
    }
    if target_host.contains(':')
        || target_host.starts_with('.')
        || target_host.ends_with('.')
        || target_host.starts_with('-')
        || target_host.ends_with('-')
        || target_host.contains("..")
        || !target_host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid proxy target host syntax".to_owned(),
        });
    }
    Ok(())
}

/// Dials `target_host:target_port` through an HTTP `CONNECT` proxy without local DNS lookup.
pub async fn connect_via_http_proxy(
    egress: EgressTier,
    proxy_addr: SocketAddr,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream, RelayError> {
    check_egress(egress)?;
    validate_proxy_target(target_host, target_port)?;

    let timeout = Duration::from_millis(DEFAULT_PROXY_TIMEOUT_MS);
    tokio::time::timeout(timeout, async {
        let mut stream = TcpStream::connect(proxy_addr)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let req = format!(
            "CONNECT {target_host}:{target_port} HTTP/1.1\r\nHost: {target_host}:{target_port}\r\n\r\n"
        );
        stream
            .write_all(req.as_bytes())
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;

        let mut resp = Vec::with_capacity(256);
        let mut byte = [0u8; 1];
        while resp.len() < 4096 {
            let n = stream
                .read(&mut byte)
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            if n == 0 {
                return Err(RelayError::Io(
                    "HTTP proxy closed during CONNECT".to_owned(),
                ));
            }
            resp.push(byte[0]);
            if resp.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        if !resp.ends_with(b"\r\n\r\n") {
            return Err(RelayError::Io(
                "HTTP proxy header exceeds limit or lacks terminator".to_owned(),
            ));
        }
        let header = String::from_utf8_lossy(&resp);
        let status_line = header.lines().next().unwrap_or_default();
        let mut parts = status_line.split_whitespace();
        let version_ok = matches!(parts.next(), Some("HTTP/1.1" | "HTTP/1.0"));
        let code_ok = parts.next() == Some("200");
        if !(version_ok && code_ok) {
            return Err(RelayError::Io(format!(
                "HTTP CONNECT rejected: {status_line}"
            )));
        }
        Ok(stream)
    })
    .await
    .map_err(|_| RelayError::Io("HTTP proxy CONNECT timed out".to_owned()))?
}

/// Dials `target_host:target_port` through `SOCKS5` using `ATYP=0x03` (zero local DNS leak).
pub async fn connect_via_socks5_domain(
    egress: EgressTier,
    proxy_addr: SocketAddr,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream, RelayError> {
    check_egress(egress)?;
    validate_proxy_target(target_host, target_port)?;
    let host_bytes = target_host.as_bytes();

    let timeout = Duration::from_millis(DEFAULT_PROXY_TIMEOUT_MS);
    tokio::time::timeout(timeout, async {
        let mut stream = TcpStream::connect(proxy_addr)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;

        // Greeting: VER=5, NMETHODS=1, METHOD=0 (no auth).
        stream
            .write_all(&[0x05, 0x01, 0x00])
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let mut choice = [0u8; 2];
        stream
            .read_exact(&mut choice)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        if choice != [0x05, 0x00] {
            return Err(RelayError::Io(
                "SOCKS5 method negotiation failed".to_owned(),
            ));
        }

        // CONNECT request with ATYP=0x03 (domain name verbatim; zero local DNS).
        let mut req = Vec::with_capacity(7 + host_bytes.len());
        req.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, host_bytes.len() as u8]);
        req.extend_from_slice(host_bytes);
        req.extend_from_slice(&target_port.to_be_bytes());
        stream
            .write_all(&req)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;

        let mut reply = [0u8; 4];
        stream
            .read_exact(&mut reply)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        if reply[0] != 0x05 || reply[1] != 0x00 {
            return Err(RelayError::Io(format!(
                "SOCKS5 CONNECT rejected with code {}",
                reply[1]
            )));
        }

        match reply[3] {
            0x01 => {
                let mut rest = [0u8; 6];
                stream
                    .read_exact(&mut rest)
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
            }
            0x04 => {
                let mut rest = [0u8; 18];
                stream
                    .read_exact(&mut rest)
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
            }
            0x03 => {
                let mut len = [0u8; 1];
                stream
                    .read_exact(&mut len)
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
                let mut rest = vec![0u8; usize::from(len[0]) + 2];
                stream
                    .read_exact(&mut rest)
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
            }
            other => {
                return Err(RelayError::Io(format!(
                    "SOCKS5 reply has invalid ATYP {other}"
                )));
            }
        }

        Ok(stream)
    })
    .await
    .map_err(|_| RelayError::Io("SOCKS5 proxy CONNECT timed out".to_owned()))?
}
