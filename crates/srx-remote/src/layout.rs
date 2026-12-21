//! Declarative remote pane layout sanitization (`FF-113`, `TC-34`, `specs/compute.md` §6.3).

use crate::{RemoteError, validate_short_id};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};

/// Maximum nesting depth permitted in a remote layout tree.
pub const MAX_LAYOUT_DEPTH: usize = 8;
/// Maximum total panes permitted in a restored remote layout snapshot.
pub const MAX_LAYOUT_PANES: usize = 64;

const FORBIDDEN_LAYOUT_KEYS: &[&str] = &[
    "command",
    "cmd",
    "argv",
    "shell",
    "script",
    "env",
    "environment",
    "secret",
    "token",
    "password",
    "api_key",
    "credentials",
];

/// Split axis for one pane layout node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaneSplitDirection {
    Horizontal,
    Vertical,
}

/// Strictly declarative pane geometry node (zero commands, env values, or secrets).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaneLayoutNode {
    pub pane_id: String,
    pub title: String,
    pub weight_pct: u8,
    #[serde(default)]
    pub split: Option<PaneSplitDirection>,
    #[serde(default)]
    pub children: Vec<PaneLayoutNode>,
}

/// Declarative remote pane layout snapshot (`FF-113`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteLayoutSnapshot {
    pub schema_version: u8,
    pub host_id: String,
    pub workspace_name: String,
    #[serde(default)]
    pub active_pane_id: Option<String>,
    pub panes: Vec<PaneLayoutNode>,
    pub captured_ns: i64,
}

fn check_forbidden_keys(value: &Value, path: &str) -> Result<(), RemoteError> {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let lower = key.to_ascii_lowercase();
                if FORBIDDEN_LAYOUT_KEYS.contains(&lower.as_str()) {
                    return Err(RemoteError::SecretRejected(format!(
                        "forbidden field '{key}' at '{path}'"
                    )));
                }
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                check_forbidden_keys(child, &next)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for (idx, child) in items.iter().enumerate() {
                check_forbidden_keys(child, &format!("{path}[{idx}]"))?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn validate_pane_node(
    node: &PaneLayoutNode,
    depth: usize,
    total_panes: &mut usize,
) -> Result<(), RemoteError> {
    if depth > MAX_LAYOUT_DEPTH {
        return Err(RemoteError::InvalidInput(format!(
            "layout depth exceeded {MAX_LAYOUT_DEPTH}"
        )));
    }
    *total_panes = total_panes.saturating_add(1);
    if *total_panes > MAX_LAYOUT_PANES {
        return Err(RemoteError::InvalidInput(format!(
            "layout pane count exceeded {MAX_LAYOUT_PANES}"
        )));
    }
    validate_short_id("pane_id", &node.pane_id, 64)?;
    validate_short_id("pane title", &node.title, 128)?;
    if node.weight_pct == 0 || node.weight_pct > 100 {
        return Err(RemoteError::InvalidInput(format!(
            "pane '{}' weight_pct {} out of range 1..=100",
            node.pane_id, node.weight_pct
        )));
    }
    for child in &node.children {
        validate_pane_node(child, depth + 1, total_panes)?;
    }
    Ok(())
}

/// Validates and parses a remote layout snapshot JSON payload, rejecting commands,
/// env maps, forbidden keys, and detected secrets before restore (`TC-34`).
pub fn sanitize_and_validate_layout(
    raw_json: &str,
    matcher: &LinearSecretMatcher,
) -> Result<RemoteLayoutSnapshot, RemoteError> {
    if matches!(
        matcher.scan(raw_json.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(RemoteError::SecretRejected(
            "secret pattern detected in layout snapshot".to_owned(),
        ));
    }
    let val: Value = serde_json::from_str(raw_json)
        .map_err(|e| RemoteError::InvalidInput(format!("invalid layout JSON: {e}")))?;
    check_forbidden_keys(&val, "")?;

    let snapshot: RemoteLayoutSnapshot = serde_json::from_value(val)
        .map_err(|e| RemoteError::InvalidInput(format!("layout schema rejected: {e}")))?;
    if snapshot.schema_version != 1 {
        return Err(RemoteError::InvalidInput(format!(
            "unsupported layout schema_version {}",
            snapshot.schema_version
        )));
    }
    validate_short_id("host_id", &snapshot.host_id, 128)?;
    validate_short_id("workspace_name", &snapshot.workspace_name, 128)?;
    if let Some(ref active) = snapshot.active_pane_id {
        validate_short_id("active_pane_id", active, 64)?;
    }
    let mut total_panes = 0usize;
    for pane in &snapshot.panes {
        validate_pane_node(pane, 1, &mut total_panes)?;
    }
    Ok(snapshot)
}
