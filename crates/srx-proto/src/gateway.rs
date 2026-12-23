//! `#![no_std]` Sharbh Gateway wire contracts, RFC 8785 JCS attestation payload, and canary DTOs.

use crate::{QuotaWindowKind, ZdrAssurance};
use alloc::string::{String, ToString};
use core::fmt::Write as _;
use serde::{Deserialize, Serialize};

/// Domain separation prefix shared byte-for-byte with `SharbhDev/gateway`.
pub const GATEWAY_ATTESTATION_DOMAIN: &[u8] = b"srx.gateway.route.v1\0";
/// Maximum concurrent streams allowed on one `pack` subscription (`ADR-0014`).
pub const GATEWAY_PACK_MAX_CONCURRENT_STREAMS: u32 = 2;
/// Cache-hit billing weight in basis points (`0.1x`).
pub const GATEWAY_PACK_CACHE_HIT_WEIGHT_BPS: u16 = 1_000;
/// Interactive billing weight in basis points (`1.0x`).
pub const GATEWAY_PACK_INTERACTIVE_WEIGHT_BPS: u16 = 10_000;
/// Off-peak preemptible batch billing weight in basis points (`0.35x`).
pub const GATEWAY_PACK_BATCH_WEIGHT_BPS: u16 = 3_500;
/// Amber backpressure start threshold in basis points (`75%`).
pub const GATEWAY_AMBER_THRESHOLD_LOW_BPS: u16 = 7_500;
/// Amber backpressure ceiling threshold in basis points (`95%`).
pub const GATEWAY_AMBER_THRESHOLD_HIGH_BPS: u16 = 9_500;

/// Canonical lowercase Gateway response header names.
pub const HDR_SRX_UPSTREAM_PROVIDER: &str = "x-srx-upstream-provider";
pub const HDR_SRX_STICKY_HIT: &str = "x-srx-sticky-hit";
pub const HDR_SRX_ZDR_ASSURANCE: &str = "x-srx-zdr-assurance";
pub const HDR_SRX_COST_MICROS: &str = "x-srx-cost-micros";
pub const HDR_SRX_QUOTA_REMAINING_MICROS: &str = "x-srx-quota-remaining-micros";
pub const HDR_SRX_QUOTA_RESET_AT: &str = "x-srx-quota-reset-at";
pub const HDR_SRX_QUOTA_STATE: &str = "x-srx-quota-state";
pub const HDR_SRX_LIMIT_KIND: &str = "x-srx-limit-kind";
pub const HDR_SRX_ROUTE_ATTESTATION: &str = "x-srx-route-attestation";

/// Non-colliding Sharbh Gateway billing modes (`ADR-0014`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GatewayMode {
    Metered,
    Pack,
}

/// Backpressure state emitted inside `x-srx-quota-state`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaBackpressureState {
    #[default]
    Green,
    Amber,
    Red,
}

/// Canonical route attestation payload serialized with RFC 8785 JCS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteAttestationPayload {
    pub request_id: String,
    pub upstream_provider: String,
    pub model_id: String,
    pub zdr_contract_id: String,
    pub cache_hit_tokens: u64,
    pub cost_micros: u64,
}

impl RouteAttestationPayload {
    /// Serializes fields in strict ASCII lexicographical RFC 8785 JCS order.
    pub fn canonical_jcs_json(&self) -> String {
        let mut out = String::with_capacity(192);
        out.push('{');
        out.push_str("\"cache_hit_tokens\":");
        out.push_str(&self.cache_hit_tokens.to_string());
        out.push_str(",\"cost_micros\":");
        out.push_str(&self.cost_micros.to_string());
        out.push_str(",\"model_id\":");
        push_jcs_string(&mut out, &self.model_id);
        out.push_str(",\"request_id\":");
        push_jcs_string(&mut out, &self.request_id);
        out.push_str(",\"upstream_provider\":");
        push_jcs_string(&mut out, &self.upstream_provider);
        out.push_str(",\"zdr_contract_id\":");
        push_jcs_string(&mut out, &self.zdr_contract_id);
        out.push('}');
        out
    }
}

fn push_jcs_string(out: &mut String, input: &str) {
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                let _ = write!(out, "\\u{code:04x}");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Signed route attestation transmitted inside `x-srx-route-attestation`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedRouteAttestation {
    pub key_id: String,
    pub payload: RouteAttestationPayload,
    pub signature_b64: String,
}

/// Parsed canonical `X-Srx-*` metadata returned by Sharbh Gateway.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayResponseMeta {
    pub upstream_provider: Option<String>,
    pub sticky_hit: Option<bool>,
    pub zdr_assurance: Option<ZdrAssurance>,
    pub cost_micros: Option<u64>,
    pub quota_remaining_micros: Option<u64>,
    pub quota_reset_at_secs: Option<i64>,
    pub quota_state: Option<QuotaBackpressureState>,
    pub limit_kind: Option<QuotaWindowKind>,
    pub route_attestation_raw: Option<String>,
}

/// Health verdict from a deterministic temperature-0 canary probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanaryProbeVerdict {
    Healthy,
    QuantizationDegraded,
    FormatCorrupted,
    Unreachable,
}

/// Recorded outcome of one temperature-0 canary probe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanaryProbeRecord {
    pub upstream_provider: String,
    pub model_id: String,
    pub probe_id: String,
    pub verdict: CanaryProbeVerdict,
    pub expected_sha256: String,
    pub actual_sha256: String,
    pub checked_utc_secs: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_attestation_jcs_matches_shared_golden_vector() {
        let payload = RouteAttestationPayload {
            request_id: "req_0194".into(),
            upstream_provider: "together".into(),
            model_id: "deepseek-ai/DeepSeek-V3".into(),
            zdr_contract_id: "dpa-2026-01".into(),
            cache_hit_tokens: 4096,
            cost_micros: 1850,
        };
        let expected = r#"{"cache_hit_tokens":4096,"cost_micros":1850,"model_id":"deepseek-ai/DeepSeek-V3","request_id":"req_0194","upstream_provider":"together","zdr_contract_id":"dpa-2026-01"}"#;
        assert_eq!(payload.canonical_jcs_json(), expected);
    }
}
