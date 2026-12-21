//! Contract envelope and blanket `SrxContract` tests (`T-INF-16`).

use schemars::JsonSchema;
use serde::Deserialize;
use srx_agent::{ContractError, SrxContract, TOOL_ENVELOPE_DELIM, split_tool_envelope};

#[derive(Debug, Deserialize, JsonSchema, PartialEq, Eq)]
struct SampleToolCall {
    tool: String,
    count: u32,
}

// T-INF-16: Blanket SrxContract schema generation and delimiter split/rejection.
#[test]
fn blanket_contract_split_envelope() {
    let schema = SampleToolCall::json_schema_str();
    let parsed_schema: serde_json::Value =
        serde_json::from_str(&schema).unwrap_or_else(|e| panic!("invalid schema json: {e}"));
    assert_eq!(parsed_schema["type"], "object");
    assert!(parsed_schema["properties"]["tool"].is_object());
    assert!(parsed_schema["properties"]["count"].is_object());

    let valid = format!(
        "reasoning prefix\n{TOOL_ENVELOPE_DELIM}\n{{\"tool\":\"read\",\"count\":2}}"
    );
    let (head, tail) = split_tool_envelope(&valid).unwrap_or_else(|e| panic!("split: {e}"));
    assert!(head.contains("reasoning prefix"));
    let call: SampleToolCall =
        serde_json::from_str(tail.trim()).unwrap_or_else(|e| panic!("decode tail: {e}"));
    assert_eq!(
        call,
        SampleToolCall {
            tool: "read".to_owned(),
            count: 2,
        }
    );

    assert_eq!(
        split_tool_envelope("no delimiter here"),
        Err(ContractError::MissingDelimiter)
    );
    let dup = format!("{TOOL_ENVELOPE_DELIM}a{TOOL_ENVELOPE_DELIM}b");
    assert_eq!(
        split_tool_envelope(&dup),
        Err(ContractError::DuplicateDelimiter)
    );
}
