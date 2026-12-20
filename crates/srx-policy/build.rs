use cedar_policy::{PolicySet, Schema, ValidationMode, Validator};
use std::str::FromStr;

fn main() {
    println!("cargo:rerun-if-changed=schema/srx.cedarschema");
    println!("cargo:rerun-if-changed=policies/baseline.cedar");

    let schema_src = include_str!("schema/srx.cedarschema");
    let (schema, _warnings) = Schema::from_cedarschema_str(schema_src)
        .unwrap_or_else(|e| panic!("failed to parse schema/srx.cedarschema: {e}"));

    let policy_src = include_str!("policies/baseline.cedar");
    let policies = PolicySet::from_str(policy_src)
        .unwrap_or_else(|e| panic!("failed to parse policies/baseline.cedar: {e}"));

    let validator = Validator::new(schema);
    let result = validator.validate(&policies, ValidationMode::Strict);
    if !result.validation_passed() {
        let mut msgs = Vec::new();
        for err in result.validation_errors() {
            msgs.push(err.to_string());
        }
        panic!(
            "baseline Cedar policies failed strict validation:\n{}",
            msgs.join("\n")
        );
    }
}
