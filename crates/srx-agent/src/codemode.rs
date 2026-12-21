//! Typed `srx-wit` Codemode IPC client for `srx-agent` (zero `srx-wasm` or `wasmtime` linkage).

use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::SessionId;
use srx_wit::{
    CodemodeIpcRequest, CodemodeIpcResponse, CodemodePlan, MAX_CODEMODE_PAYLOAD_BYTES, PtcLimits,
    PtcOutcome, WitError,
};

/// Encodes and validates bounded Codemode IPC frames for dispatch to the `srx-wasm` worker.
#[derive(Debug, Default, Clone, Copy)]
pub struct AgentCodemodeClient;

impl AgentCodemodeClient {
    /// Creates a new stateless Codemode IPC client.
    pub const fn new() -> Self {
        Self
    }

    /// Validates `plan` for capability coverage, secret hygiene, and frame size, then encodes
    /// a [`CodemodeIpcRequest::RunPlan`] JSON frame.
    pub fn encode_run_plan(
        &self,
        session_id: SessionId,
        plan: CodemodePlan,
        limits: PtcLimits,
    ) -> Result<Vec<u8>, WitError> {
        let _ = plan.validate()?;
        let matcher = LinearSecretMatcher::new();
        for step in &plan.steps {
            let args_text = serde_json::to_string(&step.args_json).map_err(|e| {
                WitError::InvalidCodemodePlan(format!("serialize step args failed: {e}"))
            })?;
            let (_, hits) = matcher.redact(&args_text);
            if hits > 0 {
                return Err(WitError::InvalidCodemodePlan(format!(
                    "step '{}' args rejected by secret matcher",
                    step.step_id
                )));
            }
        }
        let req = CodemodeIpcRequest::RunPlan {
            session_id,
            plan,
            limits,
        };
        let encoded = serde_json::to_vec(&req)
            .map_err(|e| WitError::InvalidCodemodePlan(format!("encode RunPlan failed: {e}")))?;
        if encoded.len() > MAX_CODEMODE_PAYLOAD_BYTES {
            return Err(WitError::BlobTooLarge {
                bytes: encoded.len(),
                limit: MAX_CODEMODE_PAYLOAD_BYTES,
            });
        }
        Ok(encoded)
    }

    /// Validates and encodes a [`CodemodeIpcRequest::ResumeCheckpoint`] JSON frame.
    pub fn encode_resume_checkpoint(
        &self,
        session_id: SessionId,
        checkpoint_bytes: Vec<u8>,
        host_reply_json: Vec<u8>,
        limits: PtcLimits,
    ) -> Result<Vec<u8>, WitError> {
        let reply_str = std::str::from_utf8(&host_reply_json).map_err(|_| {
            WitError::InvalidCodemodePlan("host_reply_json must be UTF-8".to_owned())
        })?;
        let (_, hits) = LinearSecretMatcher::new().redact(reply_str);
        if hits > 0 {
            return Err(WitError::InvalidCodemodePlan(
                "host_reply_json rejected by secret matcher".to_owned(),
            ));
        }
        let req = CodemodeIpcRequest::ResumeCheckpoint {
            session_id,
            checkpoint_bytes,
            host_reply_json,
            limits,
        };
        let encoded = serde_json::to_vec(&req).map_err(|e| {
            WitError::InvalidCodemodePlan(format!("encode ResumeCheckpoint failed: {e}"))
        })?;
        if encoded.len() > MAX_CODEMODE_PAYLOAD_BYTES {
            return Err(WitError::BlobTooLarge {
                bytes: encoded.len(),
                limit: MAX_CODEMODE_PAYLOAD_BYTES,
            });
        }
        Ok(encoded)
    }

    /// Decodes a bounded [`CodemodeIpcResponse`] frame into a [`PtcOutcome`].
    pub fn decode_response(&self, raw_json: &[u8]) -> Result<PtcOutcome, WitError> {
        if raw_json.len() > MAX_CODEMODE_PAYLOAD_BYTES {
            return Err(WitError::BlobTooLarge {
                bytes: raw_json.len(),
                limit: MAX_CODEMODE_PAYLOAD_BYTES,
            });
        }
        let resp: CodemodeIpcResponse = serde_json::from_slice(raw_json)
            .map_err(|e| WitError::InvalidCodemodePlan(format!("decode response failed: {e}")))?;
        match resp {
            CodemodeIpcResponse::Ok { outcome } => Ok(outcome),
            CodemodeIpcResponse::Err { message } => Err(WitError::InvalidCodemodePlan(message)),
        }
    }
}
