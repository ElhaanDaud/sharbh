//! Anti-spoof attribute stripping, secret/PII scrubbing, and active-span budget checks.

use crate::error::TelemetryError;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{ActiveSpanBuckets, AdeSpanEvent};

const REDACTED_MARKER: &str = "[REDACTED:SRX]";

const SPOOFED_ATTR_KEYS: &[&str] = &["srx.policy_applied", "srx.telemetry_role"];

const PROMPT_ATTR_KEYS: &[&str] = &[
    "gen_ai.prompt",
    "gen_ai.completion",
    "prompt",
    "completion",
    "tool.args",
    "raw_prompt",
];

fn redact_bearer_and_emails(input: &str, redactions: &mut usize) -> String {
    let mut out = input.to_owned();
    loop {
        let lower = out.to_ascii_lowercase();
        let Some(pos) = lower.find("bearer ") else {
            break;
        };
        let start = pos + 7;
        let tail = &out[start..];
        let tok_len = tail
            .bytes()
            .take_while(|b| !b.is_ascii_whitespace() && *b != b';' && *b != b'"' && *b != b'\'')
            .count();
        if tok_len == 0 || tail.starts_with(REDACTED_MARKER) {
            break;
        }
        out.replace_range(start..start + tok_len, REDACTED_MARKER);
        *redactions += 1;
    }

    // Simple deterministic email scrubbing for local PII protection (`CMP-17`).
    let tokens: Vec<&str> = out.split_whitespace().collect();
    if tokens.iter().any(|t| looks_like_email(t)) {
        let replaced: Vec<String> = tokens
            .into_iter()
            .map(|t| {
                if looks_like_email(t) {
                    *redactions += 1;
                    REDACTED_MARKER.to_owned()
                } else {
                    t.to_owned()
                }
            })
            .collect();
        out = replaced.join(" ");
    }
    out
}

fn looks_like_email(token: &str) -> bool {
    let trimmed =
        token.trim_matches(|c: char| matches!(c, ',' | ';' | '"' | '\'' | '(' | ')' | '<' | '>'));
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !local.contains(':')
        && !trimmed.starts_with("spiffe://")
}

/// Scrubs a single text value with `LinearSecretMatcher`, Bearer, and email redaction.
pub fn scrub_text_value(raw: &str) -> (String, usize) {
    let (stage1, hits) = LinearSecretMatcher::new().redact(raw);
    let mut redactions = hits as usize;
    let stage2 = redact_bearer_and_emails(&stage1, &mut redactions);
    (stage2, redactions)
}

/// Strips spoofed boundary headers (`CMP-18`), drops prompt text unless opted in,
/// and redacts secrets/PII (`CMP-17`) before local JSONL storage or OTLP export.
pub fn scrub_span_event(
    event: &AdeSpanEvent,
    include_prompt_text: bool,
    stamp_policy_applied: bool,
) -> (AdeSpanEvent, usize) {
    let mut redactions = 0usize;
    let (operation, op_hits) = scrub_text_value(&event.operation);
    redactions += op_hits;

    let mut attrs = Vec::with_capacity(event.attrs.len() + usize::from(stamp_policy_applied));
    for (k, v) in &event.attrs {
        let lower = k.to_ascii_lowercase();
        if SPOOFED_ATTR_KEYS.contains(&lower.as_str()) {
            redactions += 1;
            continue;
        }
        if !include_prompt_text && PROMPT_ATTR_KEYS.contains(&lower.as_str()) {
            redactions += 1;
            continue;
        }
        let (clean_v, hits) = scrub_text_value(v);
        redactions += hits;
        attrs.push((k.clone(), clean_v));
    }

    if stamp_policy_applied {
        attrs.push(("srx.policy_applied".to_owned(), "true".to_owned()));
    }

    (
        AdeSpanEvent {
            trace_id: event.trace_id,
            span_id: event.span_id,
            parent_span_id: event.parent_span_id,
            change_id: event.change_id,
            session_id: event.session_id,
            bucket: event.bucket,
            operation,
            start_unix_ns: event.start_unix_ns,
            end_unix_ns: event.end_unix_ns,
            status_ok: event.status_ok,
            dropped_spans_total: event.dropped_spans_total,
            attrs,
        },
        redactions,
    )
}

/// Enforces `llm_ms + remote_compute_ms + queue_ms + human_wait_ms + local_tool_ms <= duration_ms + 1`.
pub fn validate_active_span_buckets(
    buckets: &ActiveSpanBuckets,
    duration_ms: u64,
) -> Result<(), TelemetryError> {
    let sum_ms = buckets
        .llm_ms
        .saturating_add(buckets.remote_compute_ms)
        .saturating_add(buckets.queue_ms)
        .saturating_add(buckets.human_wait_ms)
        .saturating_add(buckets.local_tool_ms);
    if sum_ms > duration_ms.saturating_add(1) {
        return Err(TelemetryError::ActiveSpanBudgetExceeded {
            sum_ms,
            duration_ms,
        });
    }
    Ok(())
}
