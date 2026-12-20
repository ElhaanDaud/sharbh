//! Parallel `<150 ms` loopback engine probe and `.no_auth()` loopback proxy transport (`V-LLM-13`).

use crate::{
    AccountHandle, CancelToken, LlmError, LlmRequest, LlmTransport, LlmUsage, QuotaTracker,
    RateLimitHeaders, StaticModelCatalog, StreamChunk, quota_key,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::Instant;

/// Default loopback ports that [`LocalEndpointProbe`] probes in parallel.
pub const DEFAULT_PROBE_PORTS: &[(&str, u16)] = &[
    ("ollama", 11434),
    ("llama-server", 8080),
    ("lm-studio", 1234),
    ("vllm", 8000),
];

/// Maximum probe timeout in milliseconds (`V-LLM-13`).
pub const MAX_PROBE_BUDGET_MS: u64 = 150;
/// Default HTTP timeout in milliseconds for the loopback proxy.
pub const DEFAULT_HTTP_TIMEOUT_MS: u64 = 30_000;
/// Maximum response size in bytes from loopback `srx-proxy` (`16 MiB`).
pub const MAX_HTTP_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum size in bytes for HTTP response headers (`64 KiB`).
pub const MAX_HTTP_HEADER_BYTES: usize = 64 * 1024;
/// Maximum number of HTTP response header lines.
pub const MAX_HTTP_HEADER_COUNT: usize = 128;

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
            timeout_ms: timeout_ms.min(MAX_PROBE_BUDGET_MS),
            targets: targets.into_iter().filter(|(_, port)| *port > 0).collect(),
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

/// Loopback HTTP/1.1 transport for `srx-proxy` with no TLS and no env reads.
#[derive(Clone)]
pub struct LoopbackProxyTransport {
    addr: SocketAddr,
    quota: Option<Arc<QuotaTracker>>,
    provider: Option<String>,
}

impl fmt::Debug for LoopbackProxyTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoopbackProxyTransport")
            .field("addr", &self.addr)
            .field("has_quota_tracker", &self.quota.is_some())
            .field("provider", &self.provider)
            .finish()
    }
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
            quota: None,
            provider: None,
        })
    }

    /// Attaches a [`QuotaTracker`] that records response rate-limit headers.
    pub fn with_quota_tracker(mut self, quota: Arc<QuotaTracker>) -> Self {
        self.quota = Some(quota);
        self
    }

    /// Sets the fallback provider identifier used when `x-srx-provider` is absent.
    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    async fn post_json(
        &self,
        path: &str,
        account: &AccountHandle,
        model_id: &str,
        prefix_hash_hex: &str,
        body: &str,
    ) -> Result<String, LlmError> {
        if path.is_empty()
            || path.len() > 512
            || !path.starts_with('/')
            || !path.bytes().all(|b| (0x21..=0x7e).contains(&b))
            || account.0.is_empty()
            || account.0.len() > 128
            || !account.0.bytes().all(|b| (0x21..=0x7e).contains(&b))
        {
            return Err(LlmError::TransportFailed {
                detail: "invalid header or path characters".to_owned(),
            });
        }

        let deadline = Instant::now() + Duration::from_millis(DEFAULT_HTTP_TIMEOUT_MS);
        let mut stream = tokio::time::timeout_at(deadline, TcpStream::connect(self.addr))
            .await
            .map_err(|_| LlmError::TransportFailed {
                detail: "connect timed out".to_owned(),
            })?
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("connect failed: {e}"),
            })?;
        let req = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nX-Srx-Account-Handle: {}\r\nX-Srx-Prefix-Hash: {prefix_hash_hex}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.addr,
            account.0,
            body.len()
        );
        tokio::time::timeout_at(deadline, stream.write_all(req.as_bytes()))
            .await
            .map_err(|_| LlmError::TransportFailed {
                detail: "write timed out".to_owned(),
            })?
            .map_err(|e| LlmError::TransportFailed {
                detail: format!("write failed: {e}"),
            })?;
        let mut buf = Vec::new();
        tokio::time::timeout_at(
            deadline,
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
                detail: "response exceeds maximum size".to_owned(),
            });
        }
        let header_end = buf
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| LlmError::TransportFailed {
                detail: "malformed HTTP response: missing header terminator".to_owned(),
            })?;
        if header_end > MAX_HTTP_HEADER_BYTES {
            return Err(LlmError::TransportFailed {
                detail: "HTTP response headers exceed maximum size".to_owned(),
            });
        }
        let headers_str =
            std::str::from_utf8(&buf[..header_end]).map_err(|_| LlmError::TransportFailed {
                detail: "HTTP response headers are not valid UTF-8".to_owned(),
            })?;
        let body_bytes = &buf[header_end + 4..];

        let mut lines = headers_str.split("\r\n");
        let status_line = lines.next().unwrap_or_default();
        let status = parse_http_status(status_line).ok_or_else(|| LlmError::TransportFailed {
            detail: "malformed HTTP status line".to_owned(),
        })?;
        let header_lines: Vec<&str> = lines.filter(|l| !l.is_empty()).collect();
        if header_lines.len() > MAX_HTTP_HEADER_COUNT {
            return Err(LlmError::TransportFailed {
                detail: "HTTP response header count exceeds limit".to_owned(),
            });
        }
        let mut content_length: Option<u64> = None;
        for &line in &header_lines {
            let Some((name, value)) = line.split_once(':') else {
                return Err(LlmError::TransportFailed {
                    detail: "malformed HTTP header line".to_owned(),
                });
            };
            if !is_valid_header_name(name)
                || value.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f)
            {
                return Err(LlmError::TransportFailed {
                    detail: "invalid HTTP header syntax".to_owned(),
                });
            }
            if name.eq_ignore_ascii_case("transfer-encoding") {
                return Err(LlmError::TransportFailed {
                    detail: "unsupported transfer-encoding in loopback response".to_owned(),
                });
            }
            if name.eq_ignore_ascii_case("content-length") {
                let len_str = value.trim();
                if len_str.is_empty() || !len_str.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(LlmError::TransportFailed {
                        detail: "invalid Content-Length header".to_owned(),
                    });
                }
                let parsed: u64 = len_str.parse().map_err(|_| LlmError::TransportFailed {
                    detail: "Content-Length overflow".to_owned(),
                })?;
                if let Some(prev) = content_length
                    && prev != parsed
                {
                    return Err(LlmError::TransportFailed {
                        detail: "conflicting Content-Length headers".to_owned(),
                    });
                }
                content_length = Some(parsed);
            }
        }
        if let Some(expected_len) = content_length
            && (body_bytes.len() as u64) != expected_len
        {
            return Err(LlmError::TransportFailed {
                detail: "response body length does not match Content-Length".to_owned(),
            });
        }

        let now_ns = self
            .quota
            .as_ref()
            .map(|q| q.now_ns())
            .unwrap_or_else(crate::quota::system_now_ns);
        let parsed_quota = RateLimitHeaders::from_http_lines(header_lines.iter().copied(), now_ns);
        if let Some(tracker) = &self.quota {
            let catalog_provider = StaticModelCatalog::new().provider_for_model(model_id);
            let provider = self
                .provider
                .as_deref()
                .or(catalog_provider)
                .unwrap_or("loopback");
            tracker.record(&quota_key(provider, account), &parsed_quota);
        }

        match status {
            200..=299 => {
                String::from_utf8(body_bytes.to_vec()).map_err(|_| LlmError::TransportFailed {
                    detail: "HTTP response body is not valid UTF-8".to_owned(),
                })
            }
            402 => Err(LlmError::BillingExhausted),
            401 | 403 => Err(LlmError::PermissionDenied { status }),
            429 | 529 => {
                let retry_after_ms = parsed_quota.retry_after_ms.unwrap_or(1_000);
                Err(LlmError::RateLimited { retry_after_ms })
            }
            _ => Err(LlmError::TransportFailed {
                detail: format!("unexpected HTTP status {status}"),
            }),
        }
    }
}

fn is_valid_header_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

fn parse_http_status(status_line: &str) -> Option<u16> {
    let rest = status_line
        .strip_prefix("HTTP/1.1 ")
        .or_else(|| status_line.strip_prefix("HTTP/1.0 "))?;
    if rest.len() < 3 {
        return None;
    }
    let code_str = &rest[..3];
    if !code_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if rest.len() > 3 && !rest.as_bytes()[3].is_ascii_whitespace() {
        return None;
    }
    let code = code_str.parse::<u16>().ok()?;
    (100..=599).contains(&code).then_some(code)
}

#[async_trait]
impl LlmTransport for LoopbackProxyTransport {
    async fn complete(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        let model_id = req.model_id.clone();
        let prefix_hash_hex: String = req
            .prefix_hash
            .0
            .0
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let body = serde_json::to_string(&req).map_err(|e| LlmError::TransportFailed {
            detail: e.to_string(),
        })?;
        let raw = self
            .post_json("/v1/complete", account, &model_id, &prefix_hash_hex, &body)
            .await?;
        let usage = LlmUsage {
            input_tokens: u32::try_from(req.messages_json.len() / 4).unwrap_or(u32::MAX),
            cached_input_tokens: 0,
            output_tokens: u32::try_from(raw.len() / 4).unwrap_or(u32::MAX),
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
        let (text, usage) = tokio::select! {
            _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
            res = self.complete(account, req) => res?,
        };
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
