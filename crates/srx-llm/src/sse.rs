//! Bounded HTTP/1.1 chunked decoder and incremental OpenAI/Anthropic SSE parser.

use crate::{LlmError, LlmRequest, LlmUsage};
use serde::{Deserialize, Serialize};

/// Maximum buffered bytes allowed for one Server-Sent Event (`1 MiB`).
pub const MAX_SSE_EVENT_BYTES: usize = 1024 * 1024;
/// Maximum hex digits accepted in one chunk-size header line.
const MAX_CHUNK_SIZE_LINE_BYTES: usize = 64;

/// Wire protocol spoken by [`crate::LoopbackProxyTransport`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WireProtocol {
    /// Legacy Sharbh loopback JSON protocol (`/v1/complete`).
    #[default]
    SrxLoopback,
    /// OpenAI Chat Completions JSON and SSE protocol (`/v1/chat/completions`).
    OpenAiChat,
    /// Anthropic Messages JSON and SSE protocol (`/v1/messages`).
    AnthropicMessages,
}

impl WireProtocol {
    /// Returns the default HTTP request path for this protocol.
    pub const fn default_path(self) -> &'static str {
        match self {
            Self::SrxLoopback => "/v1/complete",
            Self::OpenAiChat => "/v1/chat/completions",
            Self::AnthropicMessages => "/v1/messages",
        }
    }

    /// Parses a CLI protocol name.
    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "srx" | "loopback" | "srx-loopback" => Some(Self::SrxLoopback),
            "openai" | "openai-chat" | "chat" => Some(Self::OpenAiChat),
            "anthropic" | "anthropic-messages" | "messages" => Some(Self::AnthropicMessages),
            _ => None,
        }
    }
}

/// One decoded Server-Sent Event frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

/// Incremental delta extracted from one SSE event payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedSseDelta {
    pub text_delta: String,
    pub usage: Option<LlmUsage>,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChunkState {
    SizeLine,
    Data(usize),
    DataCr,
    DataLf,
    Done,
}

/// Bounded incremental HTTP/1.1 `Transfer-Encoding: chunked` decoder.
#[derive(Debug)]
pub struct ChunkedDecoder {
    state: ChunkState,
    line_buf: Vec<u8>,
    max_total_bytes: u64,
    total_decoded: u64,
}

impl ChunkedDecoder {
    /// Creates a decoder capped at `max_total_bytes`.
    pub fn new(max_total_bytes: u64) -> Self {
        Self {
            state: ChunkState::SizeLine,
            line_buf: Vec::new(),
            max_total_bytes,
            total_decoded: 0,
        }
    }

    /// Returns `true` when the terminating zero-length chunk arrived.
    pub fn is_done(&self) -> bool {
        self.state == ChunkState::Done
    }

    /// Decodes `input` bytes and appends payload bytes to `out`.
    pub fn feed(&mut self, input: &[u8], out: &mut Vec<u8>) -> Result<(), LlmError> {
        let mut idx = 0usize;
        while idx < input.len() {
            match self.state {
                ChunkState::Done => return Ok(()),
                ChunkState::SizeLine => {
                    let b = input[idx];
                    idx += 1;
                    if b == b'\n' {
                        let line = if self.line_buf.last() == Some(&b'\r') {
                            &self.line_buf[..self.line_buf.len() - 1]
                        } else {
                            &self.line_buf[..]
                        };
                        let text =
                            std::str::from_utf8(line).map_err(|_| LlmError::TransportFailed {
                                detail: "invalid UTF-8 in chunk size line".to_owned(),
                            })?;
                        let size_hex = text.split(';').next().unwrap_or_default().trim();
                        if size_hex.is_empty() || !size_hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                            return Err(LlmError::TransportFailed {
                                detail: "invalid hex chunk size".to_owned(),
                            });
                        }
                        let size = usize::from_str_radix(size_hex, 16).map_err(|_| {
                            LlmError::TransportFailed {
                                detail: "chunk size overflow".to_owned(),
                            }
                        })?;
                        self.line_buf.clear();
                        if size == 0 {
                            self.state = ChunkState::Done;
                        } else {
                            self.state = ChunkState::Data(size);
                        }
                    } else {
                        if self.line_buf.len() >= MAX_CHUNK_SIZE_LINE_BYTES {
                            return Err(LlmError::TransportFailed {
                                detail: "chunk size line exceeded limit".to_owned(),
                            });
                        }
                        self.line_buf.push(b);
                    }
                }
                ChunkState::Data(remaining) => {
                    let take = remaining.min(input.len() - idx);
                    let next_total = self.total_decoded.saturating_add(take as u64);
                    if next_total > self.max_total_bytes {
                        return Err(LlmError::TransportFailed {
                            detail: "chunked response exceeded maximum size".to_owned(),
                        });
                    }
                    out.extend_from_slice(&input[idx..idx + take]);
                    self.total_decoded = next_total;
                    idx += take;
                    if take == remaining {
                        self.state = ChunkState::DataCr;
                    } else {
                        self.state = ChunkState::Data(remaining - take);
                    }
                }
                ChunkState::DataCr => {
                    let b = input[idx];
                    idx += 1;
                    if b == b'\r' {
                        self.state = ChunkState::DataLf;
                    } else if b == b'\n' {
                        self.state = ChunkState::SizeLine;
                    } else {
                        return Err(LlmError::TransportFailed {
                            detail: "expected CRLF after chunk payload".to_owned(),
                        });
                    }
                }
                ChunkState::DataLf => {
                    let b = input[idx];
                    idx += 1;
                    if b != b'\n' {
                        return Err(LlmError::TransportFailed {
                            detail: "expected LF after chunk CR".to_owned(),
                        });
                    }
                    self.state = ChunkState::SizeLine;
                }
            }
        }
        Ok(())
    }
}

/// Bounded incremental Server-Sent Events parser.
#[derive(Debug, Default)]
pub struct SseParser {
    line_buf: Vec<u8>,
    current_event: Option<String>,
    data_lines: Vec<String>,
    buffered_bytes: usize,
}

impl SseParser {
    /// Creates an empty SSE parser.
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds raw UTF-8 stream bytes and returns complete SSE events.
    pub fn feed(&mut self, input: &[u8]) -> Result<Vec<SseEvent>, LlmError> {
        let mut events = Vec::new();
        for &b in input {
            if b == b'\n' {
                let raw_buf = std::mem::take(&mut self.line_buf);
                let raw_line = if raw_buf.last() == Some(&b'\r') {
                    &raw_buf[..raw_buf.len() - 1]
                } else {
                    &raw_buf[..]
                };
                let line =
                    std::str::from_utf8(raw_line).map_err(|_| LlmError::TransportFailed {
                        detail: "SSE line is not valid UTF-8".to_owned(),
                    })?;
                if line.is_empty() {
                    if let Some(ev) = self.flush_event() {
                        events.push(ev);
                    }
                } else if !line.starts_with(':') {
                    self.process_field_line(line)?;
                }
            } else {
                if self.line_buf.len() >= MAX_SSE_EVENT_BYTES {
                    return Err(LlmError::TransportFailed {
                        detail: "SSE line exceeded maximum size".to_owned(),
                    });
                }
                self.line_buf.push(b);
            }
        }
        Ok(events)
    }

    /// Flushes any trailing buffered event at end-of-stream.
    pub fn finish(&mut self) -> Result<Option<SseEvent>, LlmError> {
        if !self.line_buf.is_empty() {
            let raw_buf = std::mem::take(&mut self.line_buf);
            let raw_line = if raw_buf.last() == Some(&b'\r') {
                &raw_buf[..raw_buf.len() - 1]
            } else {
                &raw_buf[..]
            };
            let line = std::str::from_utf8(raw_line).map_err(|_| LlmError::TransportFailed {
                detail: "trailing SSE line is not valid UTF-8".to_owned(),
            })?;
            if !line.is_empty() && !line.starts_with(':') {
                self.process_field_line(line)?;
            }
        }
        Ok(self.flush_event())
    }

    fn process_field_line(&mut self, line: &str) -> Result<(), LlmError> {
        let (field, raw_val) = match line.split_once(':') {
            Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        let next_bytes = self.buffered_bytes.saturating_add(raw_val.len());
        if next_bytes > MAX_SSE_EVENT_BYTES {
            return Err(LlmError::TransportFailed {
                detail: "SSE event exceeded maximum size".to_owned(),
            });
        }
        match field {
            "event" => {
                self.buffered_bytes = next_bytes;
                self.current_event = Some(raw_val.to_owned());
            }
            "data" => {
                self.buffered_bytes = next_bytes;
                self.data_lines.push(raw_val.to_owned());
            }
            _ => {}
        }
        Ok(())
    }

    fn flush_event(&mut self) -> Option<SseEvent> {
        if self.data_lines.is_empty() && self.current_event.is_none() {
            return None;
        }
        let data = self.data_lines.join("\n");
        let event = self.current_event.take();
        self.data_lines.clear();
        self.buffered_bytes = 0;
        Some(SseEvent { event, data })
    }
}

/// Builds the JSON HTTP request body for the selected [`WireProtocol`].
pub fn build_provider_request_body(
    protocol: WireProtocol,
    req: &LlmRequest,
    stream: bool,
) -> Result<String, LlmError> {
    match protocol {
        WireProtocol::SrxLoopback => {
            serde_json::to_string(req).map_err(|e| LlmError::TransportFailed {
                detail: e.to_string(),
            })
        }
        WireProtocol::OpenAiChat => {
            let messages = parse_messages_value(&req.messages_json);
            let mut body = serde_json::json!({
                "model": req.model_id,
                "messages": messages,
                "max_tokens": req.max_output_tokens,
                "stream": stream,
            });
            if stream && let Some(obj) = body.as_object_mut() {
                obj.insert(
                    "stream_options".to_owned(),
                    serde_json::json!({ "include_usage": true }),
                );
            }
            serde_json::to_string(&body).map_err(|e| LlmError::TransportFailed {
                detail: e.to_string(),
            })
        }
        WireProtocol::AnthropicMessages => {
            let messages = parse_messages_value(&req.messages_json);
            let body = serde_json::json!({
                "model": req.model_id,
                "messages": messages,
                "max_tokens": req.max_output_tokens,
                "stream": stream,
            });
            serde_json::to_string(&body).map_err(|e| LlmError::TransportFailed {
                detail: e.to_string(),
            })
        }
    }
}

fn parse_messages_value(messages_json: &str) -> serde_json::Value {
    match serde_json::from_str::<serde_json::Value>(messages_json) {
        Ok(serde_json::Value::Array(arr)) => serde_json::Value::Array(arr),
        _ => serde_json::json!([{ "role": "user", "content": messages_json }]),
    }
}

/// Parses one decoded SSE event into text delta, usage, and completion state.
pub fn parse_sse_event(
    protocol: WireProtocol,
    event_name: Option<&str>,
    data: &str,
) -> Result<ParsedSseDelta, LlmError> {
    let trimmed = data.trim();
    if trimmed.is_empty() {
        return Ok(ParsedSseDelta::default());
    }
    if trimmed == "[DONE]" {
        return Ok(ParsedSseDelta {
            done: true,
            ..ParsedSseDelta::default()
        });
    }
    let val: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| LlmError::TransportFailed {
            detail: format!("invalid SSE JSON payload: {e}"),
        })?;

    match protocol {
        WireProtocol::SrxLoopback => {
            let text_delta = val
                .get("text_delta")
                .or_else(|| val.get("text"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let done = val
                .get("done")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            Ok(ParsedSseDelta {
                text_delta,
                usage: None,
                done,
            })
        }
        WireProtocol::OpenAiChat => {
            let mut delta = ParsedSseDelta::default();
            if let Some(choice) = val
                .get("choices")
                .and_then(serde_json::Value::as_array)
                .and_then(|arr| arr.first())
            {
                if let Some(d) = choice.get("delta") {
                    if let Some(content) = d.get("content").and_then(serde_json::Value::as_str) {
                        delta.text_delta.push_str(content);
                    }
                    if let Some(tc) = d.get("tool_calls")
                        && !tc.is_null()
                    {
                        if !delta.text_delta.is_empty() {
                            delta.text_delta.push('\n');
                        }
                        if let Ok(serialized) = serde_json::to_string(tc) {
                            delta.text_delta.push_str(&serialized);
                        }
                    }
                }
                if choice.get("finish_reason").is_some_and(|v| !v.is_null()) {
                    delta.done = true;
                }
            }
            if let Some(u) = val.get("usage").filter(|v| !v.is_null()) {
                let input_tokens = json_u32(u, "prompt_tokens");
                let output_tokens = json_u32(u, "completion_tokens");
                let cached_input_tokens = u
                    .get("prompt_tokens_details")
                    .map(|d| json_u32(d, "cached_tokens"))
                    .unwrap_or(0);
                delta.usage = Some(LlmUsage {
                    input_tokens,
                    cached_input_tokens,
                    output_tokens,
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            }
            Ok(delta)
        }
        WireProtocol::AnthropicMessages => {
            let mut delta = ParsedSseDelta::default();
            let ev_type = event_name
                .or_else(|| val.get("type").and_then(serde_json::Value::as_str))
                .unwrap_or_default();
            match ev_type {
                "content_block_delta" => {
                    if let Some(text) = val
                        .get("delta")
                        .and_then(|d| d.get("text"))
                        .and_then(serde_json::Value::as_str)
                    {
                        delta.text_delta.push_str(text);
                    }
                }
                "message_start" => {
                    if let Some(u) = val.get("message").and_then(|m| m.get("usage")) {
                        delta.usage = Some(LlmUsage {
                            input_tokens: json_u32(u, "input_tokens"),
                            cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                            output_tokens: json_u32(u, "output_tokens"),
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        });
                    }
                }
                "message_delta" => {
                    if let Some(u) = val.get("usage") {
                        delta.usage = Some(LlmUsage {
                            input_tokens: json_u32(u, "input_tokens"),
                            cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                            output_tokens: json_u32(u, "output_tokens"),
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        });
                    }
                }
                "message_stop" => {
                    delta.done = true;
                }
                _ => {}
            }
            Ok(delta)
        }
    }
}

/// Parses a non-streaming JSON HTTP response for the given [`WireProtocol`].
pub fn parse_non_stream_response(
    protocol: WireProtocol,
    raw: &str,
) -> Result<(String, Option<LlmUsage>), LlmError> {
    if protocol == WireProtocol::SrxLoopback {
        return Ok((raw.to_owned(), None));
    }
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| LlmError::TransportFailed {
            detail: format!("invalid provider JSON response: {e}"),
        })?;
    match protocol {
        WireProtocol::SrxLoopback => Ok((raw.to_owned(), None)),
        WireProtocol::OpenAiChat => {
            let msg = val
                .get("choices")
                .and_then(serde_json::Value::as_array)
                .and_then(|a| a.first())
                .and_then(|c| c.get("message"));
            let mut text = msg
                .and_then(|m| m.get("content"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if text.is_empty()
                && let Some(tc) = msg
                    .and_then(|m| m.get("tool_calls"))
                    .filter(|v| !v.is_null())
            {
                text = serde_json::to_string(&serde_json::json!({ "tool_calls": tc }))
                    .unwrap_or_default();
            }
            let usage = val.get("usage").filter(|v| !v.is_null()).map(|u| LlmUsage {
                input_tokens: json_u32(u, "prompt_tokens"),
                cached_input_tokens: u
                    .get("prompt_tokens_details")
                    .map(|d| json_u32(d, "cached_tokens"))
                    .unwrap_or(0),
                output_tokens: json_u32(u, "completion_tokens"),
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            });
            Ok((text, usage))
        }
        WireProtocol::AnthropicMessages => {
            let mut text = String::new();
            if let Some(blocks) = val.get("content").and_then(serde_json::Value::as_array) {
                for block in blocks {
                    if let Some(t) = block.get("text").and_then(serde_json::Value::as_str) {
                        text.push_str(t);
                    }
                }
            }
            let usage = val.get("usage").filter(|v| !v.is_null()).map(|u| LlmUsage {
                input_tokens: json_u32(u, "input_tokens"),
                cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                output_tokens: json_u32(u, "output_tokens"),
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            });
            Ok((text, usage))
        }
    }
}

fn json_u32(val: &serde_json::Value, key: &str) -> u32 {
    val.get(key)
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}
