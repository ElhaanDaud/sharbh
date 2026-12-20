//! Parallel `<150 ms` loopback engine probe and `.no_auth()` loopback proxy transport (`V-LLM-13`).

use crate::{
    AccountHandle, CancelToken, ChunkedDecoder, LlmError, LlmRequest, LlmTransport, LlmUsage,
    QuotaTracker, RateLimitHeaders, SseParser, StaticModelCatalog, StreamChunk, WireProtocol,
    build_provider_request_body, parse_non_stream_response, parse_sse_event, quota_key,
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
    protocol: WireProtocol,
    custom_path: Option<String>,
}

impl fmt::Debug for LoopbackProxyTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoopbackProxyTransport")
            .field("addr", &self.addr)
            .field("has_quota_tracker", &self.quota.is_some())
            .field("provider", &self.provider)
            .field("protocol", &self.protocol)
            .field("custom_path", &self.custom_path)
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
            protocol: WireProtocol::SrxLoopback,
            custom_path: None,
        })
    }

    /// Selects the JSON/SSE wire protocol (`SrxLoopback`, `OpenAiChat`, or `AnthropicMessages`).
    pub fn with_protocol(mut self, protocol: WireProtocol) -> Self {
        self.protocol = protocol;
        self
    }

    /// Overrides the default HTTP path for the configured protocol.
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.custom_path = Some(path.into());
        self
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

    fn active_path(&self) -> &str {
        self.custom_path
            .as_deref()
            .unwrap_or_else(|| self.protocol.default_path())
    }

    fn record_quota(&self, model_id: &str, account: &AccountHandle, header_lines: &[&str]) {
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
    }

    /// Streams incremental provider chunks and invokes `on_chunk` as each delta arrives.
    pub async fn stream_with_callback<F>(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
        mut on_chunk: F,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError>
    where
        F: FnMut(&StreamChunk) + Send,
    {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        let path = self.active_path();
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
        let prefix_hash_hex: String = req
            .prefix_hash
            .0
            .0
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let body = build_provider_request_body(self.protocol, &req, true)?;
        let deadline = Instant::now() + Duration::from_millis(DEFAULT_HTTP_TIMEOUT_MS);

        let mut stream = tokio::select! {
            _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
            res = tokio::time::timeout_at(deadline, TcpStream::connect(self.addr)) => {
                res.map_err(|_| LlmError::TransportFailed {
                    detail: "connect timed out".to_owned(),
                })?
                .map_err(|e| LlmError::TransportFailed {
                    detail: format!("connect failed: {e}"),
                })?
            }
        };

        let wire_req = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nAccept: text/event-stream, application/json\r\nContent-Type: application/json\r\nX-Srx-Account-Handle: {}\r\nX-Srx-Prefix-Hash: {prefix_hash_hex}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.addr,
            account.0,
            body.len()
        );
        tokio::select! {
            _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
            res = tokio::time::timeout_at(deadline, stream.write_all(wire_req.as_bytes())) => {
                res.map_err(|_| LlmError::TransportFailed {
                    detail: "write timed out".to_owned(),
                })?
                .map_err(|e| LlmError::TransportFailed {
                    detail: format!("write failed: {e}"),
                })?;
            }
        }

        // Read incrementally until `\r\n\r\n` terminates the HTTP headers.
        let mut raw_buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            if let Some(pos) = raw_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
            if raw_buf.len() > MAX_HTTP_HEADER_BYTES {
                return Err(LlmError::TransportFailed {
                    detail: "HTTP response headers exceed maximum size".to_owned(),
                });
            }
            let n = tokio::select! {
                _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
                res = tokio::time::timeout_at(deadline, stream.read(&mut tmp)) => {
                    res.map_err(|_| LlmError::TransportFailed {
                        detail: "header read timed out".to_owned(),
                    })?
                    .map_err(|e| LlmError::TransportFailed {
                        detail: format!("header read failed: {e}"),
                    })?
                }
            };
            if n == 0 {
                return Err(LlmError::TransportFailed {
                    detail: "malformed HTTP response: missing header terminator".to_owned(),
                });
            }
            raw_buf.extend_from_slice(&tmp[..n]);
        };

        let headers_str =
            std::str::from_utf8(&raw_buf[..header_end]).map_err(|_| LlmError::TransportFailed {
                detail: "HTTP response headers are not valid UTF-8".to_owned(),
            })?;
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
        let mut is_chunked = false;
        let mut is_sse = false;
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
            if name.eq_ignore_ascii_case("transfer-encoding")
                && value.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
            if name.eq_ignore_ascii_case("content-type")
                && value.to_ascii_lowercase().contains("text/event-stream")
            {
                is_sse = true;
            }
        }
        self.record_quota(&req.model_id, account, &header_lines);
        if !(200..=299).contains(&status) {
            let now_ns = self
                .quota
                .as_ref()
                .map(|q| q.now_ns())
                .unwrap_or_else(crate::quota::system_now_ns);
            let parsed_quota =
                RateLimitHeaders::from_http_lines(header_lines.iter().copied(), now_ns);
            return Err(match status {
                402 => LlmError::BillingExhausted,
                401 | 403 => LlmError::PermissionDenied { status },
                429 | 529 => LlmError::RateLimited {
                    retry_after_ms: parsed_quota.retry_after_ms.unwrap_or(1_000),
                },
                _ => LlmError::TransportFailed {
                    detail: format!("unexpected HTTP status {status}"),
                },
            });
        }

        let initial_body = &raw_buf[header_end + 4..];
        let mut chunk_decoder = is_chunked.then(|| ChunkedDecoder::new(MAX_HTTP_RESPONSE_BYTES));
        let mut usage = LlmUsage {
            input_tokens: 0,
            cached_input_tokens: 0,
            output_tokens: 0,
            cache_miss_reason: None,
            estimated_usd_micros: 0,
        };

        if !is_sse {
            let mut body_bytes = Vec::new();
            if let Some(dec) = chunk_decoder.as_mut() {
                dec.feed(initial_body, &mut body_bytes)?;
            } else {
                body_bytes.extend_from_slice(initial_body);
            }
            while chunk_decoder.as_ref().is_none_or(|d| !d.is_done()) {
                let n = tokio::select! {
                    _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
                    res = tokio::time::timeout_at(deadline, stream.read(&mut tmp)) => {
                        res.map_err(|_| LlmError::TransportFailed {
                            detail: "read timed out".to_owned(),
                        })?
                        .map_err(|e| LlmError::TransportFailed {
                            detail: format!("read failed: {e}"),
                        })?
                    }
                };
                if n == 0 {
                    break;
                }
                if let Some(dec) = chunk_decoder.as_mut() {
                    dec.feed(&tmp[..n], &mut body_bytes)?;
                } else {
                    if (body_bytes.len().saturating_add(n) as u64) > MAX_HTTP_RESPONSE_BYTES {
                        return Err(LlmError::TransportFailed {
                            detail: "response exceeds maximum size".to_owned(),
                        });
                    }
                    body_bytes.extend_from_slice(&tmp[..n]);
                }
            }
            let raw_text =
                String::from_utf8(body_bytes).map_err(|_| LlmError::TransportFailed {
                    detail: "HTTP response body is not valid UTF-8".to_owned(),
                })?;
            let (text, parsed_usage) = parse_non_stream_response(self.protocol, &raw_text)?;
            let final_usage = parsed_usage.unwrap_or(LlmUsage {
                input_tokens: u32::try_from(req.messages_json.len() / 4).unwrap_or(u32::MAX),
                cached_input_tokens: 0,
                output_tokens: u32::try_from(text.len() / 4).unwrap_or(u32::MAX),
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            });
            let chunk = StreamChunk {
                seq: 1,
                text_delta: text,
                done: true,
            };
            on_chunk(&chunk);
            return Ok((vec![chunk], final_usage));
        }

        let mut sse = SseParser::new();
        let mut chunks = Vec::new();
        let mut seq = 1u64;
        let mut decoded_scratch = Vec::new();
        let mut saw_done = false;

        let process_bytes = |bytes: &[u8],
                             sse: &mut SseParser,
                             chunks: &mut Vec<StreamChunk>,
                             seq: &mut u64,
                             usage: &mut LlmUsage,
                             saw_done: &mut bool,
                             on_chunk: &mut F|
         -> Result<(), LlmError> {
            for ev in sse.feed(bytes)? {
                let delta = parse_sse_event(self.protocol, ev.event.as_deref(), &ev.data)?;
                if let Some(u) = delta.usage {
                    if u.input_tokens > 0 {
                        usage.input_tokens = u.input_tokens;
                    }
                    if u.cached_input_tokens > 0 {
                        usage.cached_input_tokens = u.cached_input_tokens;
                    }
                    if u.output_tokens > 0 {
                        usage.output_tokens = u.output_tokens;
                    }
                }
                if !delta.text_delta.is_empty() || delta.done {
                    let chunk = StreamChunk {
                        seq: *seq,
                        text_delta: delta.text_delta,
                        done: delta.done,
                    };
                    *seq = seq.saturating_add(1);
                    on_chunk(&chunk);
                    chunks.push(chunk);
                }
                if delta.done {
                    *saw_done = true;
                }
            }
            Ok(())
        };

        if !initial_body.is_empty() {
            if let Some(dec) = chunk_decoder.as_mut() {
                decoded_scratch.clear();
                dec.feed(initial_body, &mut decoded_scratch)?;
                process_bytes(
                    &decoded_scratch,
                    &mut sse,
                    &mut chunks,
                    &mut seq,
                    &mut usage,
                    &mut saw_done,
                    &mut on_chunk,
                )?;
            } else {
                process_bytes(
                    initial_body,
                    &mut sse,
                    &mut chunks,
                    &mut seq,
                    &mut usage,
                    &mut saw_done,
                    &mut on_chunk,
                )?;
            }
        }

        while !saw_done && chunk_decoder.as_ref().is_none_or(|d| !d.is_done()) {
            let n = tokio::select! {
                _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
                res = tokio::time::timeout_at(deadline, stream.read(&mut tmp)) => {
                    res.map_err(|_| LlmError::TransportFailed {
                        detail: "stream read timed out".to_owned(),
                    })?
                    .map_err(|e| LlmError::TransportFailed {
                        detail: format!("stream read failed: {e}"),
                    })?
                }
            };
            if n == 0 {
                break;
            }
            if let Some(dec) = chunk_decoder.as_mut() {
                decoded_scratch.clear();
                dec.feed(&tmp[..n], &mut decoded_scratch)?;
                if !decoded_scratch.is_empty() {
                    process_bytes(
                        &decoded_scratch,
                        &mut sse,
                        &mut chunks,
                        &mut seq,
                        &mut usage,
                        &mut saw_done,
                        &mut on_chunk,
                    )?;
                }
            } else {
                process_bytes(
                    &tmp[..n],
                    &mut sse,
                    &mut chunks,
                    &mut seq,
                    &mut usage,
                    &mut saw_done,
                    &mut on_chunk,
                )?;
            }
        }

        if let Some(ev) = sse.finish()? {
            let delta = parse_sse_event(self.protocol, ev.event.as_deref(), &ev.data)?;
            if let Some(u) = delta.usage {
                if u.input_tokens > 0 {
                    usage.input_tokens = u.input_tokens;
                }
                if u.cached_input_tokens > 0 {
                    usage.cached_input_tokens = u.cached_input_tokens;
                }
                if u.output_tokens > 0 {
                    usage.output_tokens = u.output_tokens;
                }
            }
            if !delta.text_delta.is_empty() || delta.done {
                let chunk = StreamChunk {
                    seq,
                    text_delta: delta.text_delta,
                    done: delta.done,
                };
                on_chunk(&chunk);
                chunks.push(chunk);
            }
        }
        Ok((chunks, usage))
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
        let body = build_provider_request_body(self.protocol, &req, false)?;
        let raw = self
            .post_json(
                self.active_path(),
                account,
                &model_id,
                &prefix_hash_hex,
                &body,
            )
            .await?;
        let (text, parsed_usage) = parse_non_stream_response(self.protocol, &raw)?;
        let usage = parsed_usage.unwrap_or(LlmUsage {
            input_tokens: u32::try_from(req.messages_json.len() / 4).unwrap_or(u32::MAX),
            cached_input_tokens: 0,
            output_tokens: u32::try_from(text.len() / 4).unwrap_or(u32::MAX),
            cache_miss_reason: None,
            estimated_usd_micros: 0,
        });
        Ok((text, usage))
    }

    async fn stream(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if self.protocol == WireProtocol::SrxLoopback {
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
            return Ok((
                vec![StreamChunk {
                    seq: 1,
                    text_delta: text,
                    done: true,
                }],
                usage,
            ));
        }
        self.stream_with_callback(account, req, cancel, |_| {})
            .await
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}
