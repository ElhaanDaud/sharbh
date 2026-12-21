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

fn redact_auth_scheme(input: &str, scheme: &str, redactions: &mut usize) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut pos = 0usize;
    while let Some(rel) = lower[pos..].find(scheme) {
        let match_idx = pos + rel;
        let after_scheme = match_idx + scheme.len();
        let left_ok = match_idx == 0
            || !input[..match_idx]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        out.push_str(&input[pos..after_scheme]);
        if !left_ok {
            pos = after_scheme;
            continue;
        }
        let ws_len = input[after_scheme..]
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        let tok_start = after_scheme + ws_len;
        out.push_str(&input[after_scheme..tok_start]);
        let tail = &input[tok_start..];
        if tail.starts_with(REDACTED_MARKER) {
            out.push_str(REDACTED_MARKER);
            pos = tok_start + REDACTED_MARKER.len();
            continue;
        }
        let tok_len = tail
            .bytes()
            .take_while(|b| {
                !b.is_ascii_whitespace() && !matches!(*b, b';' | b'"' | b'\'' | b',' | b')' | b'>')
            })
            .count();
        if tok_len > 0 {
            out.push_str(REDACTED_MARKER);
            *redactions += 1;
            pos = tok_start + tok_len;
        } else {
            pos = tok_start;
        }
    }
    out.push_str(&input[pos..]);
    out
}

fn redact_jwts(input: &str, redactions: &mut usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("eyJ") {
        out.push_str(&rest[..pos]);
        let candidate = &rest[pos..];
        let tok_len = candidate
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'_' | b'.'))
            .count();
        let token = &candidate[..tok_len];
        let is_jwt = tok_len >= 20
            && token.split('.').count() == 3
            && token.split('.').all(|p| !p.is_empty());
        if is_jwt {
            out.push_str(REDACTED_MARKER);
            *redactions += 1;
        } else {
            out.push_str(token);
        }
        rest = &candidate[tok_len..];
    }
    out.push_str(rest);
    out
}

fn is_email_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-' | b'@')
}

fn redact_emails_delimited(input: &str, redactions: &mut usize) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if !is_email_byte(bytes[i]) {
            let Some(ch) = input[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let start = i;
        while i < bytes.len() && is_email_byte(bytes[i]) {
            i += 1;
        }
        let run = &input[start..i];
        let leading_dots = run.bytes().take_while(|b| *b == b'.').count();
        let trailing_dots = run.bytes().rev().take_while(|b| *b == b'.').count();
        if leading_dots + trailing_dots >= run.len() {
            out.push_str(run);
            continue;
        }
        let core_start = start + leading_dots;
        let core_end = i - trailing_dots;
        let core = &input[core_start..core_end];
        let in_spiffe = input[..core_start]
            .to_ascii_lowercase()
            .ends_with("spiffe://");
        if !in_spiffe && looks_like_email(core) {
            out.push_str(&input[start..core_start]);
            out.push_str(REDACTED_MARKER);
            out.push_str(&input[core_end..i]);
            *redactions += 1;
        } else {
            out.push_str(run);
        }
    }
    out
}

fn redact_bearer_and_emails(input: &str, redactions: &mut usize) -> String {
    let s1 = redact_auth_scheme(input, "bearer ", redactions);
    let s2 = redact_auth_scheme(&s1, "basic ", redactions);
    let s3 = redact_jwts(&s2, redactions);
    redact_emails_delimited(&s3, redactions)
}

fn looks_like_email(token: &str) -> bool {
    let Some((local, domain)) = token.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !local.contains(':')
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
        let trimmed_k = k.trim();
        let lower = trimmed_k.to_ascii_lowercase();
        if SPOOFED_ATTR_KEYS.contains(&lower.as_str()) {
            redactions += 1;
            continue;
        }
        if !include_prompt_text && PROMPT_ATTR_KEYS.contains(&lower.as_str()) {
            redactions += 1;
            continue;
        }
        let (clean_k, key_hits) = scrub_text_value(trimmed_k);
        let (clean_v, hits) = scrub_text_value(v);
        redactions += key_hits + hits;
        attrs.push((clean_k, clean_v));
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
