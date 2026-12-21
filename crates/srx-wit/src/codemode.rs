//! Typed Codemode multi-step tool-chaining contracts and IPC envelopes (`FF-039`).

use crate::capability::{WitCapability, WitCapabilitySet};
use crate::error::WitError;
use serde::{Deserialize, Serialize};
use srx_proto::SessionId;
use std::collections::BTreeSet;
use std::time::Duration;

/// Hard upper bound on steps inside a single [`CodemodePlan`].
pub const MAX_CODEMODE_STEPS: usize = 64;

/// Hard upper bound on serialized Codemode IPC frame payloads (`256 KiB`).
pub const MAX_CODEMODE_PAYLOAD_BYTES: usize = 256 * 1024;

/// Execution limits enforced by `PtcRuntime` (`specs/sandbox.md` §2.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PtcLimits {
    pub max_instruction_steps: u64,
    pub max_heap_bytes: u64,
    pub wall_timeout_ms: u64,
    pub max_host_calls: u32,
}

impl Default for PtcLimits {
    fn default() -> Self {
        Self {
            max_instruction_steps: 10_000,
            max_heap_bytes: 16 * 1024 * 1024,
            wall_timeout_ms: 5_000,
            max_host_calls: 32,
        }
    }
}

impl PtcLimits {
    pub const fn wall_timeout(&self) -> Duration {
        Duration::from_millis(self.wall_timeout_ms)
    }
}

/// Outcome returned by `PtcRuntime::run_script` and `resume_checkpoint`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PtcOutcome {
    Completed {
        output_json: Vec<u8>,
        steps_used: u64,
    },
    Suspended {
        checkpoint_bytes: Vec<u8>,
        pending_call_id: String,
    },
    PolicyBlocked {
        reason: String,
    },
    BudgetExceeded {
        kind: String,
    },
}

/// Single step in a declarative Codemode tool chain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodemodeStep {
    pub step_id: String,
    pub capability: WitCapability,
    pub tool_name: String,
    pub args_json: serde_json::Value,
    #[serde(default)]
    pub bind_output_as: Option<String>,
    #[serde(default)]
    pub requires_approval: bool,
}

/// Validated multi-step Codemode plan passed from `srx-agent` to `srx-wasm` over IPC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodemodePlan {
    pub plan_id: String,
    pub declared_capabilities: Vec<WitCapability>,
    pub steps: Vec<CodemodeStep>,
}

impl CodemodePlan {
    /// Validates step bounds, unique identifiers, and declared-capability coverage.
    pub fn validate(&self) -> Result<WitCapabilitySet, WitError> {
        if self.plan_id.trim().is_empty() || self.plan_id.len() > 64 {
            return Err(WitError::InvalidCodemodePlan(
                "plan_id must be 1..=64 bytes".to_owned(),
            ));
        }
        if self.steps.is_empty() || self.steps.len() > MAX_CODEMODE_STEPS {
            return Err(WitError::InvalidCodemodePlan(format!(
                "steps count must be within 1..={MAX_CODEMODE_STEPS}"
            )));
        }
        let cap_set = WitCapabilitySet::from_declared(self.declared_capabilities.clone())?;
        let mut seen_ids = BTreeSet::new();
        for step in &self.steps {
            if step.step_id.trim().is_empty() || step.step_id.len() > 64 {
                return Err(WitError::InvalidCodemodePlan(
                    "step_id must be 1..=64 bytes".to_owned(),
                ));
            }
            if !seen_ids.insert(step.step_id.as_str()) {
                return Err(WitError::InvalidCodemodePlan(format!(
                    "duplicate step_id '{}'",
                    step.step_id
                )));
            }
            if step.tool_name.trim().is_empty() || step.tool_name.len() > 64 {
                return Err(WitError::InvalidCodemodePlan(format!(
                    "step '{}' has invalid tool_name",
                    step.step_id
                )));
            }
            cap_set.validate_required_imports(std::slice::from_ref(&step.capability))?;
            if let WitCapability::ToolInvoke { ref tool_name } = step.capability
                && tool_name != &step.tool_name
            {
                return Err(WitError::InvalidCodemodePlan(format!(
                    "step '{}' tool_name '{}' does not match capability '{}'",
                    step.step_id, step.tool_name, tool_name
                )));
            }
        }
        Ok(cap_set)
    }
}

/// Host tool invocation request emitted by the Codemode runner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodemodeToolCall {
    pub call_id: String,
    pub step_id: String,
    pub capability: WitCapability,
    pub tool_name: String,
    pub args_json: serde_json::Value,
}

/// Bounded IPC request sent from `srx-agent` to `srx-wasm` (no `srx-wasm` crate linkage).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
pub enum CodemodeIpcRequest {
    RunPlan {
        session_id: SessionId,
        plan: CodemodePlan,
        limits: PtcLimits,
    },
    ResumeCheckpoint {
        session_id: SessionId,
        checkpoint_bytes: Vec<u8>,
        host_reply_json: Vec<u8>,
        limits: PtcLimits,
    },
}

/// Bounded IPC response returned from `srx-wasm` to `srx-agent`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", deny_unknown_fields)]
pub enum CodemodeIpcResponse {
    Ok { outcome: PtcOutcome },
    Err { message: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_codemode_plan_capabilities_and_uniqueness() -> Result<(), WitError> {
        let cap = WitCapability::ToolInvoke {
            tool_name: "read_file".to_owned(),
        };
        let valid = CodemodePlan {
            plan_id: "p1".to_owned(),
            declared_capabilities: vec![cap.clone()],
            steps: vec![CodemodeStep {
                step_id: "s1".to_owned(),
                capability: cap.clone(),
                tool_name: "read_file".to_owned(),
                args_json: serde_json::json!({ "path": "src/lib.rs" }),
                bind_output_as: Some("file".to_owned()),
                requires_approval: false,
            }],
        };
        assert_eq!(valid.validate()?.len(), 1);

        let mut dup = valid.clone();
        dup.steps.push(dup.steps[0].clone());
        assert!(matches!(
            dup.validate(),
            Err(WitError::InvalidCodemodePlan(_))
        ));

        let mut missing_cap = valid;
        missing_cap.declared_capabilities.clear();
        assert!(matches!(
            missing_cap.validate(),
            Err(WitError::UndeclaredCapability(_))
        ));
        Ok(())
    }
}
