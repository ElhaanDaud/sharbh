//! Scrub, license, consent, and holdout promotion gate for [`DistillationRecord`]
//! (`specs/proto.md` §4.1 rules 12 & 14, `P-13`).

use crate::error::TelemetryError;
use crate::scrub::scrub_text_value;
use srx_proto::{DistillationRecord, ScrubStatus, Verdict};

/// Exact SPDX allowlist permitted for curated distillation traces and source weights.
pub const DISTILLATION_ALLOWED_LICENSES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
    "CC0-1.0",
    "Apache-2.0 WITH LLVM-exception",
    "CC-BY-4.0",
];

/// Returns `true` when `spdx` matches one entry in [`DISTILLATION_ALLOWED_LICENSES`] exactly.
pub fn is_allowed_distillation_license(spdx: &str) -> bool {
    DISTILLATION_ALLOWED_LICENSES.contains(&spdx)
}

fn check_clean_nonempty(field_name: &str, value: &str) -> Result<(), TelemetryError> {
    if value.trim().is_empty() {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} must be non-empty"
        )));
    }
    let (_scrubbed, hits) = scrub_text_value(value);
    if hits > 0 {
        return Err(TelemetryError::DistillationRejected(format!(
            "{field_name} contains secret or PII material"
        )));
    }
    Ok(())
}

/// Validates a single [`DistillationRecord`] against scrub, license, consent, and holdout rules.
pub fn validate_distillation_record(record: &DistillationRecord) -> Result<(), TelemetryError> {
    if record.scrub_status != ScrubStatus::Clean {
        return Err(TelemetryError::DistillationRejected(format!(
            "scrub_status is {:?}, expected Clean",
            record.scrub_status
        )));
    }
    if !record.source_model.distillation_permitted {
        return Err(TelemetryError::DistillationRejected(
            "source model disallows distillation".to_owned(),
        ));
    }
    if !is_allowed_distillation_license(&record.source_model.weights_license) {
        return Err(TelemetryError::DistillationRejected(format!(
            "disallowed weights_license '{}'",
            record.source_model.weights_license
        )));
    }
    if !is_allowed_distillation_license(&record.repo_license_spdx) {
        return Err(TelemetryError::DistillationRejected(format!(
            "disallowed repo_license_spdx '{}'",
            record.repo_license_spdx
        )));
    }
    if record.outcome != Verdict::Pass {
        return Err(TelemetryError::DistillationRejected(format!(
            "outcome is {:?}, expected Pass",
            record.outcome
        )));
    }
    if record.verifier_evidence.is_empty() {
        return Err(TelemetryError::DistillationRejected(
            "missing Bucket D verifier_evidence".to_owned(),
        ));
    }
    if !record.base_commit_oid.is_canonical() {
        return Err(TelemetryError::DistillationRejected(
            "base_commit_oid is not canonical".to_owned(),
        ));
    }
    let consent_actor = record.human_consent_actor.as_deref().ok_or_else(|| {
        TelemetryError::DistillationRejected("missing human_consent_actor".to_owned())
    })?;
    check_clean_nonempty("human_consent_actor", consent_actor)?;
    check_clean_nonempty("repo_id", &record.repo_id)?;
    check_clean_nonempty("task_format", &record.task_format)?;
    check_clean_nonempty("scrub_pipeline_version", &record.scrub_pipeline_version)?;
    check_clean_nonempty("source_model.provider", &record.source_model.provider)?;
    check_clean_nonempty("source_model.model_id", &record.source_model.model_id)?;

    for label in &record.taint_labels {
        check_clean_nonempty("taint_labels entry", label)?;
        let lower = label.to_ascii_lowercase();
        if lower.contains("holdout") || lower.contains("tainted") {
            return Err(TelemetryError::DistillationRejected(format!(
                "disallowed taint label '{label}'"
            )));
        }
    }
    Ok(())
}

/// Drops invalid records per `specs/proto.md` §4.1 rule 14 and returns `(accepted, dropped)`.
pub fn filter_clean_distillation_records(
    records: &[DistillationRecord],
) -> (Vec<DistillationRecord>, usize) {
    let mut accepted = Vec::with_capacity(records.len());
    let mut dropped = 0usize;
    for record in records {
        if validate_distillation_record(record).is_ok() {
            accepted.push(record.clone());
        } else {
            dropped += 1;
        }
    }
    (accepted, dropped)
}

/// Filters records through [`validate_distillation_record`] and encodes accepted entries as JSONL.
pub fn export_clean_distillation_jsonl(
    records: &[DistillationRecord],
) -> Result<(String, usize), TelemetryError> {
    let (accepted, dropped) = filter_clean_distillation_records(records);
    let mut out = String::new();
    for record in &accepted {
        let line = serde_json::to_string(record)
            .map_err(|e| TelemetryError::Serialization(e.to_string()))?;
        out.push_str(&line);
        out.push('\n');
    }
    Ok((out, dropped))
}
