//! Airgap routing gate, grammar validator, and VRAM residency guard (`V-LLM-05, 07, 08, 12`).

use crate::{GrammarConstraint, LlmError, LlmTransport, ModelIntent};
use serde_json::Value;
use srx_proto::EgressTier;
use std::time::Duration;

/// Default cooperative VRAM unload wait period in milliseconds (`V-LLM-05`).
pub const DEFAULT_SOFT_UNLOAD_MS: u64 = 5_000;
/// Two-tier residency hysteresis window in milliseconds (`V-LLM-12`).
pub const TWO_TIER_HYSTERESIS_MS: u64 = 30_000;
/// Default unified-memory host threshold for `16 GB` residency checks.
pub const UNIFIED_16GB_MB: u32 = 16_384;
/// Reserved headroom kept for OS and IDE surfaces on `16 GB` hosts.
pub const OS_HEADROOM_MB: u32 = 6_144;

/// Blocks remote provider routes under [`EgressTier::AirgapLocal`] (`V-LLM-08`).
#[derive(Clone, Copy, Debug)]
pub struct AirgapLlmGate {
    egress_tier: EgressTier,
}

impl AirgapLlmGate {
    /// Creates an egress gate bound to `egress_tier`.
    pub fn new(egress_tier: EgressTier) -> Self {
        Self { egress_tier }
    }

    /// Rejects remote model calls under `AirgapLocal`.
    pub fn check_remote_allowed(&self, is_loopback_local: bool) -> Result<(), LlmError> {
        if self.egress_tier == EgressTier::AirgapLocal && !is_loopback_local {
            return Err(LlmError::AirgapBlocked);
        }
        Ok(())
    }

    /// Routes `intent` to [`ModelIntent::LocalPrivate`] under `AirgapLocal`.
    pub fn route_intent(&self, intent: ModelIntent) -> ModelIntent {
        if self.egress_tier == EgressTier::AirgapLocal {
            ModelIntent::LocalPrivate
        } else {
            intent
        }
    }
}

/// Validates model outputs against a [`GrammarConstraint`] (`V-LLM-07`).
#[derive(Clone, Copy, Debug, Default)]
pub struct GrammarValidator;

impl GrammarValidator {
    /// Validates `payload` against `constraint` and returns `GrammarRejected` on mismatch.
    pub fn validate(constraint: &GrammarConstraint, payload: &str) -> Result<(), LlmError> {
        match constraint {
            GrammarConstraint::None => Ok(()),
            GrammarConstraint::JsonObject => {
                let parsed: Value =
                    serde_json::from_str(payload).map_err(|_| LlmError::GrammarRejected)?;
                if parsed.is_object() {
                    Ok(())
                } else {
                    Err(LlmError::GrammarRejected)
                }
            }
            GrammarConstraint::JsonSchema(schema_str) => {
                let schema: Value =
                    serde_json::from_str(schema_str).map_err(|_| LlmError::GrammarRejected)?;
                if !schema.is_object() {
                    return Err(LlmError::GrammarRejected);
                }
                let parsed: Value =
                    serde_json::from_str(payload).map_err(|_| LlmError::GrammarRejected)?;
                if let Some(type_val) = schema.get("type") {
                    let Some(expected_type) = type_val.as_str() else {
                        return Err(LlmError::GrammarRejected);
                    };
                    let type_ok = match expected_type {
                        "object" => parsed.is_object(),
                        "array" => parsed.is_array(),
                        "string" => parsed.is_string(),
                        "number" => parsed.is_number(),
                        "integer" => parsed.is_i64() || parsed.is_u64(),
                        "boolean" => parsed.is_boolean(),
                        "null" => parsed.is_null(),
                        _ => false,
                    };
                    if !type_ok {
                        return Err(LlmError::GrammarRejected);
                    }
                }
                if let Some(required_val) = schema.get("required") {
                    let Some(required) = required_val.as_array() else {
                        return Err(LlmError::GrammarRejected);
                    };
                    let Some(obj) = parsed.as_object() else {
                        return Err(LlmError::GrammarRejected);
                    };
                    for req_key in required {
                        let Some(key) = req_key.as_str() else {
                            return Err(LlmError::GrammarRejected);
                        };
                        if !obj.contains_key(key) {
                            return Err(LlmError::GrammarRejected);
                        }
                    }
                }
                Ok(())
            }
            GrammarConstraint::Ebnf(rule) => {
                if rule.trim().is_empty() || payload.trim().is_empty() {
                    return Err(LlmError::GrammarRejected);
                }
                Ok(())
            }
        }
    }
}

/// Model residency request checked against unified-memory limits (`V-LLM-12`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelResidencyRequest {
    pub model_label: String,
    pub weights_mb: u32,
    pub kv_cache_q8_mb: u32,
    pub kv_quant: String,
}

/// Enforces cooperative `soft_unload` timeouts and `16 GB` residency caps (`V-LLM-05`, `V-LLM-12`).
#[derive(Clone, Debug)]
pub struct VramLeaseGuard {
    pub host_memory_mb: u32,
    pub soft_unload_timeout_ms: u64,
    pub hysteresis_ms: u64,
    last_transition_ms: Option<u64>,
    force_killed: bool,
}

impl Default for VramLeaseGuard {
    fn default() -> Self {
        Self::new(UNIFIED_16GB_MB)
    }
}

impl VramLeaseGuard {
    /// Creates a guard with the default `5 s` soft unload window and `30 s` hysteresis.
    pub fn new(host_memory_mb: u32) -> Self {
        Self {
            host_memory_mb,
            soft_unload_timeout_ms: DEFAULT_SOFT_UNLOAD_MS,
            hysteresis_ms: TWO_TIER_HYSTERESIS_MS,
            last_transition_ms: None,
            force_killed: false,
        }
    }

    /// Checks whether `req` fits under host unified-memory headroom using `Q8_0` KV quantization.
    pub fn admit_model(
        &mut self,
        req: &ModelResidencyRequest,
        now_ms: u64,
    ) -> Result<(), LlmError> {
        let usable_mb = self.host_memory_mb.saturating_sub(OS_HEADROOM_MB);
        let required_mb = req.weights_mb.saturating_add(req.kv_cache_q8_mb);
        if required_mb > usable_mb {
            return Err(LlmError::InsufficientMemory {
                required_mb,
                budget_mb: usable_mb,
            });
        }
        if !req.kv_quant.eq_ignore_ascii_case("Q8_0") {
            return Err(LlmError::InsufficientMemory {
                required_mb,
                budget_mb: usable_mb,
            });
        }
        if let Some(prev) = self.last_transition_ms
            && now_ms.saturating_sub(prev) < self.hysteresis_ms
        {
            return Err(LlmError::InsufficientMemory {
                required_mb,
                budget_mb: usable_mb,
            });
        }
        self.last_transition_ms = Some(now_ms);
        Ok(())
    }

    /// Waits for cooperative `soft_unload` acknowledgment before flagging forced termination.
    pub async fn revoke_lease<T: LlmTransport>(&mut self, transport: &T) -> Result<(), LlmError> {
        let timeout_ms = self.soft_unload_timeout_ms;
        let result = tokio::time::timeout(
            Duration::from_millis(timeout_ms),
            transport.soft_unload(timeout_ms),
        )
        .await;
        match result {
            Ok(Ok(())) => {
                self.force_killed = false;
                Ok(())
            }
            Ok(Err(e)) => {
                self.force_killed = true;
                Err(e)
            }
            Err(_) => {
                self.force_killed = true;
                Err(LlmError::UnloadTimeout { timeout_ms })
            }
        }
    }

    /// Returns `true` when the last lease revocation escalated to forced termination.
    pub fn was_force_killed(&self) -> bool {
        self.force_killed
    }
}
