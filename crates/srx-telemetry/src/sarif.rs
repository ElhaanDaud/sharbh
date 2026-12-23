//! Pure-Rust scrubbed SARIF `2.1.0` diagnostic log builder (`FF-115`).

use crate::error::TelemetryError;
use crate::scrub::scrub_text_value;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// SARIF severity levels mapped to standard result `level` strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SarifSeverity {
    Error,
    Warning,
    Note,
}

impl SarifSeverity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Note => "note",
        }
    }
}

/// Maximum number of findings accepted in one SARIF `2.1.0` document.
pub const MAX_SARIF_FINDINGS: usize = 4_096;

/// Single diagnostic finding formatted into SARIF `2.1.0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SarifFinding {
    pub rule_id: String,
    pub message: String,
    pub relative_path: String,
    pub start_line: u32,
    pub start_column: u32,
    pub severity: SarifSeverity,
}

fn validate_sarif_rel_path(path: &str) -> Result<String, TelemetryError> {
    if path.trim().is_empty()
        || path.len() > 1_024
        || path
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        || path.contains(':')
        || path.starts_with('/')
        || path.starts_with('\\')
    {
        return Err(TelemetryError::InvalidPath(format!(
            "SARIF path must be workspace-relative and free of control or invisible chars: {path}"
        )));
    }
    let normalized = path.replace('\\', "/");
    if normalized
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == ".." || seg.ends_with('.'))
    {
        return Err(TelemetryError::InvalidPath(format!(
            "SARIF path must not contain empty, '.', '..', or trailing-dot segments: {path}"
        )));
    }
    Ok(normalized)
}

/// Builds a secret-scrubbed SARIF `2.1.0` JSON log from `findings`.
pub fn build_sarif_log(
    tool_name: &str,
    findings: &[SarifFinding],
) -> Result<Value, TelemetryError> {
    if tool_name.trim().is_empty()
        || tool_name.len() > 128
        || tool_name
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(TelemetryError::InvalidConfig(
            "SARIF tool_name must be 1..=128 non-control, non-invisible bytes".to_owned(),
        ));
    }
    if findings.len() > MAX_SARIF_FINDINGS {
        return Err(TelemetryError::InvalidConfig(format!(
            "SARIF finding count {} exceeds {MAX_SARIF_FINDINGS}",
            findings.len()
        )));
    }
    let mut results = Vec::with_capacity(findings.len());
    for f in findings {
        let uri = validate_sarif_rel_path(&f.relative_path)?;
        let (rule_id, _) = scrub_text_value(&f.rule_id);
        let (message, _) = scrub_text_value(&f.message);
        let start_line = f.start_line.max(1);
        let start_column = f.start_column.max(1);
        results.push(json!({
            "ruleId": rule_id,
            "level": f.severity.as_str(),
            "message": { "text": message },
            "locations": [{
                "physicalLocation": {
                    "artifactLocation": { "uri": uri },
                    "region": {
                        "startLine": start_line,
                        "startColumn": start_column
                    }
                }
            }]
        }));
    }
    let (clean_tool, _) = scrub_text_value(tool_name);
    Ok(json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": clean_tool,
                    "version": env!("CARGO_PKG_VERSION")
                }
            },
            "results": results
        }]
    }))
}
