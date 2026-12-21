//! Opt-in OTLP exporter mapped to `semconv-genai-dev` (`v1.42.0`, zero phone-home default).

use crate::error::TelemetryError;
use crate::scrub::scrub_span_event;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use srx_proto::{AdeSpanEvent, SpanBucket};

/// Explicit opt-in configuration for OTLP export.
/// Ignores ambient `OTEL_EXPORTER_OTLP_*` environment variables unless `enabled == true`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OtlpExportConfig {
    pub enabled: bool,
    pub endpoint: Option<String>,
    pub include_prompt_text: bool,
}

fn bucket_name(bucket: SpanBucket) -> &'static str {
    match bucket {
        SpanBucket::Llm => "llm",
        SpanBucket::RemoteCompute => "remote_compute",
        SpanBucket::Queue => "queue",
        SpanBucket::HumanWait => "human_wait",
        SpanBucket::LocalTool => "local_tool",
    }
}

fn map_semconv_key(key: &str) -> &str {
    match key {
        "operation" => "gen_ai.operation.name",
        "provider_name" => "gen_ai.provider.name",
        "request_model" => "gen_ai.request.model",
        "response_model" => "gen_ai.response.model",
        "input_tokens" => "gen_ai.usage.input_tokens",
        "output_tokens" => "gen_ai.usage.output_tokens",
        "target_id" => "srx.compute.target_id",
        "platform" => "srx.compute.platform",
        "error_type" => "error.type",
        other => other,
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Maps one scrubbed [`AdeSpanEvent`] into a `semconv-genai-dev` OTLP JSON span object.
pub fn map_span_to_otlp_json(
    event: &AdeSpanEvent,
    include_prompt_text: bool,
    stamp_policy_applied: bool,
) -> Value {
    let (clean, _hits) = scrub_span_event(event, include_prompt_text, stamp_policy_applied);
    let mut attributes = vec![
        json!({ "key": "gen_ai.operation.name", "value": { "stringValue": clean.operation } }),
        json!({ "key": "srx.span.bucket", "value": { "stringValue": bucket_name(clean.bucket) } }),
    ];
    for (k, v) in clean.attrs {
        let mapped = map_semconv_key(&k);
        attributes.push(json!({ "key": mapped, "value": { "stringValue": v } }));
    }
    json!({
        "traceId": hex_encode(&clean.trace_id),
        "spanId": hex_encode(&clean.span_id),
        "parentSpanId": clean.parent_span_id.map(|p| hex_encode(&p)),
        "name": clean.operation,
        "startTimeUnixNano": clean.start_unix_ns.to_string(),
        "endTimeUnixNano": clean.end_unix_ns.to_string(),
        "status": { "code": if clean.status_ok { 1 } else { 2 } },
        "attributes": attributes,
    })
}

/// Builds a scrubbed OTLP JSON batch only when `config.enabled == true`.
/// Always ignores ambient `OTEL_EXPORTER_OTLP_*` variables when disabled.
pub fn export_otlp_batch(
    config: &OtlpExportConfig,
    events: &[AdeSpanEvent],
) -> Result<Value, TelemetryError> {
    if !config.enabled {
        return Err(TelemetryError::OptInRequired);
    }
    let spans: Vec<Value> = events
        .iter()
        .map(|ev| map_span_to_otlp_json(ev, config.include_prompt_text, true))
        .collect();
    Ok(json!({
        "resourceSpans": [{
            "resource": {
                "attributes": [{
                    "key": "service.name",
                    "value": { "stringValue": "srx" }
                }]
            },
            "scopeSpans": [{
                "scope": { "name": "srx-telemetry", "version": env!("CARGO_PKG_VERSION") },
                "spans": spans
            }]
        }]
    }))
}
