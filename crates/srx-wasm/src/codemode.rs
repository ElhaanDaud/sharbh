//! Sandboxed Codemode multi-step tool chaining (`PtcRuntime`, `FF-039`).

use crate::error::WasmError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use srx_policy::{LinearSecretMatcher, PolicyVerdict, SecretMatcher};
use srx_proto::SessionId;
use srx_wit::{CodemodePlan, CodemodeStep, CodemodeToolCall, PtcLimits, PtcOutcome};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

/// Optional ephemeral PTC runtime trait (`specs/sandbox.md` §2.5).
pub trait PtcRuntime: Send + Sync {
    fn run_script(
        &self,
        session_id: SessionId,
        script: &str,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
    fn resume_checkpoint(
        &self,
        session_id: SessionId,
        checkpoint_bytes: &[u8],
        host_reply_json: &[u8],
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
}

/// Host tool execution callback invoked by [`CodemodeRunner`] after policy checks pass.
pub trait CodemodeToolHandler: Send + Sync {
    fn invoke_tool(&self, call: &CodemodeToolCall) -> Result<Value, WasmError>;
}

/// Policy gate evaluated before every Codemode step executes.
pub trait CodemodePolicyChecker: Send + Sync {
    fn check_step(&self, session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict;
}

/// Fail-closed default gate combining `LinearSecretMatcher` with explicit approval signals.
#[derive(Debug, Default)]
pub struct DefaultCodemodePolicyGate;

impl CodemodePolicyChecker for DefaultCodemodePolicyGate {
    fn check_step(&self, _session_id: SessionId, call: &CodemodeToolCall) -> PolicyVerdict {
        let encoded = serde_json::to_string(&call.args_json).unwrap_or_default();
        let (_, hits) = LinearSecretMatcher::new().redact(&encoded);
        if hits > 0 {
            return PolicyVerdict::Forbid {
                rule_id: "codemode-secret-in-args".to_owned(),
            };
        }
        PolicyVerdict::Permit
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodemodeCheckpoint {
    session_id: SessionId,
    plan: CodemodePlan,
    next_step_index: usize,
    pending_call_id: String,
    steps_used: u64,
    host_calls_used: u32,
    bindings: BTreeMap<String, Value>,
    last_output: Option<Value>,
}

/// Deterministic Codemode tool-chaining runner enforcing step, heap, host-call, and policy gates.
pub struct CodemodeRunner {
    handler: Arc<dyn CodemodeToolHandler>,
    policy: Arc<dyn CodemodePolicyChecker>,
    enabled: bool,
}

impl CodemodeRunner {
    /// Creates an enabled Codemode runner backed by `handler` and `policy`.
    pub fn new(
        handler: Arc<dyn CodemodeToolHandler>,
        policy: Arc<dyn CodemodePolicyChecker>,
    ) -> Self {
        Self {
            handler,
            policy,
            enabled: true,
        }
    }

    /// Creates a disabled runner that fails closed with [`WasmError::PtcDisabled`].
    pub fn disabled(handler: Arc<dyn CodemodeToolHandler>) -> Self {
        Self {
            handler,
            policy: Arc::new(DefaultCodemodePolicyGate),
            enabled: false,
        }
    }

    fn substitute_value(
        val: &Value,
        bindings: &BTreeMap<String, Value>,
        prev: Option<&Value>,
    ) -> Value {
        match val {
            Value::String(s) => {
                if s == "$prev" {
                    return prev.cloned().unwrap_or(Value::Null);
                }
                if let Some(key) = s.strip_prefix("$steps.") {
                    return bindings.get(key).cloned().unwrap_or(Value::Null);
                }
                val.clone()
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|i| Self::substitute_value(i, bindings, prev))
                    .collect(),
            ),
            Value::Object(map) => {
                let mut out = serde_json::Map::with_capacity(map.len());
                for (k, v) in map {
                    out.insert(k.clone(), Self::substitute_value(v, bindings, prev));
                }
                Value::Object(out)
            }
            other => other.clone(),
        }
    }

    fn run_from(
        &self,
        mut ckpt: CodemodeCheckpoint,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError> {
        let deadline = Instant::now() + limits.wall_timeout();
        let matcher = LinearSecretMatcher::new();

        while ckpt.next_step_index < ckpt.plan.steps.len() {
            if Instant::now() > deadline {
                return Err(WasmError::Timeout);
            }
            if ckpt.steps_used >= limits.max_instruction_steps {
                return Ok(PtcOutcome::BudgetExceeded {
                    kind: "instruction_steps".to_owned(),
                });
            }
            if ckpt.host_calls_used >= limits.max_host_calls {
                return Ok(PtcOutcome::BudgetExceeded {
                    kind: "host_calls".to_owned(),
                });
            }
            let est_heap = serde_json::to_vec(&ckpt.bindings)
                .map(|b| b.len() as u64)
                .unwrap_or(0);
            if est_heap > limits.max_heap_bytes {
                return Ok(PtcOutcome::BudgetExceeded {
                    kind: "heap_bytes".to_owned(),
                });
            }

            let step: &CodemodeStep = &ckpt.plan.steps[ckpt.next_step_index];
            let resolved_args =
                Self::substitute_value(&step.args_json, &ckpt.bindings, ckpt.last_output.as_ref());
            let args_bytes = serde_json::to_vec(&resolved_args)
                .map_err(|e| WasmError::GuestTrap(format!("serialize args failed: {e}")))?;
            if args_bytes.len() as u64 > limits.max_heap_bytes {
                return Ok(PtcOutcome::BudgetExceeded {
                    kind: "heap_bytes".to_owned(),
                });
            }

            let call_id = format!("{}:{}", ckpt.plan.plan_id, step.step_id);
            let call = CodemodeToolCall {
                call_id: call_id.clone(),
                step_id: step.step_id.clone(),
                capability: step.capability.clone(),
                tool_name: step.tool_name.clone(),
                args_json: resolved_args,
            };

            let verdict = self.policy.check_step(ckpt.session_id, &call);
            match verdict {
                PolicyVerdict::Forbid { rule_id } => {
                    return Ok(PtcOutcome::PolicyBlocked { reason: rule_id });
                }
                PolicyVerdict::RequireDeclassification { rule_id, .. } => {
                    return Ok(PtcOutcome::PolicyBlocked { reason: rule_id });
                }
                PolicyVerdict::RequireApproval { .. } => {
                    ckpt.pending_call_id = call_id.clone();
                    let checkpoint_bytes = serde_json::to_vec(&ckpt).map_err(|e| {
                        WasmError::GuestTrap(format!("encode checkpoint failed: {e}"))
                    })?;
                    return Ok(PtcOutcome::Suspended {
                        checkpoint_bytes,
                        pending_call_id: call_id,
                    });
                }
                PolicyVerdict::Permit => {}
            }

            if step.requires_approval {
                ckpt.pending_call_id = call_id.clone();
                let checkpoint_bytes = serde_json::to_vec(&ckpt)
                    .map_err(|e| WasmError::GuestTrap(format!("encode checkpoint failed: {e}")))?;
                return Ok(PtcOutcome::Suspended {
                    checkpoint_bytes,
                    pending_call_id: call_id,
                });
            }

            ckpt.steps_used = ckpt.steps_used.saturating_add(1);
            ckpt.host_calls_used = ckpt.host_calls_used.saturating_add(1);

            let out_val = self.handler.invoke_tool(&call)?;
            let out_str = serde_json::to_string(&out_val)
                .map_err(|e| WasmError::GuestTrap(format!("serialize output failed: {e}")))?;
            if out_str.len() as u64 > limits.max_heap_bytes {
                return Ok(PtcOutcome::BudgetExceeded {
                    kind: "heap_bytes".to_owned(),
                });
            }
            let (scrubbed_str, hits) = matcher.redact(&out_str);
            let final_val = if hits > 0 {
                serde_json::from_str::<Value>(&scrubbed_str).unwrap_or(Value::String(scrubbed_str))
            } else {
                out_val
            };

            ckpt.bindings
                .insert(step.step_id.clone(), final_val.clone());
            if let Some(ref alias) = step.bind_output_as {
                ckpt.bindings.insert(alias.clone(), final_val.clone());
            }
            ckpt.last_output = Some(final_val);
            ckpt.next_step_index += 1;
        }

        let output_json = serde_json::to_vec(&ckpt.last_output.unwrap_or(Value::Null))
            .map_err(|e| WasmError::GuestTrap(format!("serialize final output failed: {e}")))?;
        Ok(PtcOutcome::Completed {
            output_json,
            steps_used: ckpt.steps_used,
        })
    }
}

impl PtcRuntime for CodemodeRunner {
    fn run_script(
        &self,
        session_id: SessionId,
        script: &str,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError> {
        if !self.enabled {
            return Err(WasmError::PtcDisabled);
        }
        let plan: CodemodePlan = serde_json::from_str(script)
            .map_err(|e| WasmError::InvalidModule(format!("invalid CodemodePlan JSON: {e}")))?;
        plan.validate()
            .map_err(|e| WasmError::UndeclaredCapability(e.to_string()))?;

        let ckpt = CodemodeCheckpoint {
            session_id,
            plan,
            next_step_index: 0,
            pending_call_id: String::new(),
            steps_used: 0,
            host_calls_used: 0,
            bindings: BTreeMap::new(),
            last_output: None,
        };
        self.run_from(ckpt, limits)
    }

    fn resume_checkpoint(
        &self,
        session_id: SessionId,
        checkpoint_bytes: &[u8],
        host_reply_json: &[u8],
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError> {
        if !self.enabled {
            return Err(WasmError::PtcDisabled);
        }
        let mut ckpt: CodemodeCheckpoint = serde_json::from_slice(checkpoint_bytes)
            .map_err(|e| WasmError::InvalidModule(format!("invalid checkpoint JSON: {e}")))?;
        if ckpt.session_id != session_id {
            return Err(WasmError::PolicyDenied(
                "checkpoint session_id does not match active session".to_owned(),
            ));
        }
        let step =
            ckpt.plan.steps.get(ckpt.next_step_index).ok_or_else(|| {
                WasmError::GuestTrap("checkpoint step index out of range".to_owned())
            })?;
        let raw_reply: Value = serde_json::from_slice(host_reply_json)
            .map_err(|e| WasmError::InvalidModule(format!("invalid host reply JSON: {e}")))?;
        let reply_str = serde_json::to_string(&raw_reply)
            .map_err(|e| WasmError::GuestTrap(format!("serialize reply failed: {e}")))?;
        let (scrubbed, hits) = LinearSecretMatcher::new().redact(&reply_str);
        let reply_val = if hits > 0 {
            serde_json::from_str::<Value>(&scrubbed).unwrap_or(Value::String(scrubbed))
        } else {
            raw_reply
        };

        let step_id = step.step_id.clone();
        let alias = step.bind_output_as.clone();
        ckpt.bindings.insert(step_id, reply_val.clone());
        if let Some(a) = alias {
            ckpt.bindings.insert(a, reply_val.clone());
        }
        ckpt.last_output = Some(reply_val);
        ckpt.steps_used = ckpt.steps_used.saturating_add(1);
        ckpt.host_calls_used = ckpt.host_calls_used.saturating_add(1);
        ckpt.next_step_index += 1;

        self.run_from(ckpt, limits)
    }
}
