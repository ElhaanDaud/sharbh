#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx_agent::AgentCodemodeClient` (`srx-wit` IPC, zero `srx-wasm` link).

use serde_json::json;
use srx_agent::AgentCodemodeClient;
use srx_proto::SessionId;
use srx_wit::{
    CodemodeIpcResponse, CodemodePlan, CodemodeStep, PtcLimits, PtcOutcome, WitCapability, WitError,
};

#[test]
fn encodes_valid_plan_rejects_secrets_and_decodes_response()
-> Result<(), Box<dyn std::error::Error>> {
    let client = AgentCodemodeClient::new();
    let sid = SessionId([0x07u8; 16]);
    let cap = WitCapability::ToolInvoke {
        tool_name: "read_file".to_owned(),
    };

    let plan = CodemodePlan {
        plan_id: "agent-chain".to_owned(),
        declared_capabilities: vec![cap.clone()],
        steps: vec![CodemodeStep {
            step_id: "s1".to_owned(),
            capability: cap.clone(),
            tool_name: "read_file".to_owned(),
            args_json: json!({ "path": "Cargo.toml" }),
            bind_output_as: Some("toml".to_owned()),
            requires_approval: false,
        }],
    };
    let frame = client.encode_run_plan(sid, plan.clone(), PtcLimits::default())?;
    assert!(!frame.is_empty());

    // Undeclared capability fails closed.
    let mut bad_cap = plan.clone();
    bad_cap.declared_capabilities.clear();
    assert!(matches!(
        client.encode_run_plan(sid, bad_cap, PtcLimits::default()),
        Err(WitError::UndeclaredCapability(_))
    ));

    // Plaintext secret fails closed.
    let fake_gh = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut secret_plan = plan;
    secret_plan.steps[0].args_json = json!({ "tok": fake_gh });
    assert!(matches!(
        client.encode_run_plan(sid, secret_plan, PtcLimits::default()),
        Err(WitError::InvalidCodemodePlan(_))
    ));

    let resp_bytes = serde_json::to_vec(&CodemodeIpcResponse::Ok {
        outcome: PtcOutcome::Completed {
            output_json: br#"{"ok":true}"#.to_vec(),
            steps_used: 1,
        },
    })?;
    assert!(matches!(
        client.decode_response(&resp_bytes)?,
        PtcOutcome::Completed { steps_used: 1, .. }
    ));
    Ok(())
}
