//! Structured `/report` and `srx report` wire contracts (`specs/proto.md`).

use crate::{ProtoVersion, ScrubStatus, Sha256Digest, SurfaceKind};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use thiserror::Error;

/// Maximum UTF-8 character length of a single-line report title.
pub const REPORT_TITLE_MAX_CHARS: usize = 200;

/// Maximum UTF-8 character length of a rendered report body.
pub const REPORT_BODY_MAX_CHARS: usize = 65_536;

/// Maximum number of labels attached to a report draft.
pub const REPORT_MAX_LABELS: usize = 16;

/// Maximum UTF-8 character length of a single report label.
pub const REPORT_LABEL_MAX_CHARS: usize = 64;

/// Maximum UTF-8 character length of an optional `crate_scope` value.
pub const REPORT_CRATE_SCOPE_MAX_CHARS: usize = 128;

/// Kind of structured ADE report submitted via `/report` or `srx report`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum ReportKind {
    Bug = 1,
    Feature = 2,
}

/// Closed symptom taxonomy for bug reports (`sharbh.report/v1`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum ReportSymptomKind {
    Crash = 1,
    WrongResult = 2,
    Regression = 3,
    DocOrSpecDefect = 4,
    SecurityPolicy = 5,
}

/// Validation failure returned by [`ReportDraft::validate_bounds`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ReportBoundsError {
    #[error("report title cannot be empty")]
    EmptyTitle,
    #[error("report title must be a single line")]
    MultilineTitle,
    #[error("report title length {len} exceeds cap {cap}")]
    TitleTooLong { len: usize, cap: usize },
    #[error("report body cannot be empty")]
    EmptyBody,
    #[error("report body length {len} exceeds cap {cap}")]
    BodyTooLong { len: usize, cap: usize },
    #[error("report label count {len} exceeds cap {cap}")]
    TooManyLabels { len: usize, cap: usize },
    #[error("bug report requires a symptom_kind value")]
    MissingBugSymptom,
    #[error("feature report cannot include symptom_kind")]
    UnexpectedFeatureSymptom,
    #[error("report title contains disallowed control characters")]
    InvalidTitleControlChars,
    #[error("report label is empty, oversized, or contains control characters")]
    InvalidLabel,
    #[error("report crate_scope is empty, oversized, or contains control characters")]
    InvalidCrateScope,
}

fn has_disallowed_report_control(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_ascii_control()
            || matches!(
                c,
                '\u{0080}'..='\u{009F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{200E}'
                    | '\u{200F}'
                    | '\u{061C}'
            )
    })
}

/// Validated draft submitted through `/report` (aliases `/bug`, `/feature`) or `srx report`.
/// Bounds: `title <= 200` chars (single line), `rendered_body <= 65_536` chars.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportDraft {
    pub schema_version: ProtoVersion,
    pub kind: ReportKind,
    pub surface: SurfaceKind,
    pub symptom_kind: Option<ReportSymptomKind>,
    pub title: String,
    pub rendered_body: String,
    pub crate_scope: Option<String>,
    pub labels: Vec<String>,
}

impl ReportDraft {
    /// Computes the deterministic SHA-256 digest of `rendered_body`.
    pub fn body_sha256(&self) -> Sha256Digest {
        let mut hasher = Sha256::new();
        hasher.update(self.rendered_body.as_bytes());
        let digest = hasher.finalize();
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&digest);
        Sha256Digest(bytes)
    }

    /// Validates structural bounds and kind-to-symptom invariants.
    pub fn validate_bounds(&self) -> Result<(), ReportBoundsError> {
        let trimmed_title = self.title.trim();
        if trimmed_title.is_empty() {
            return Err(ReportBoundsError::EmptyTitle);
        }
        if self.title.contains('\n') || self.title.contains('\r') {
            return Err(ReportBoundsError::MultilineTitle);
        }
        if has_disallowed_report_control(&self.title) {
            return Err(ReportBoundsError::InvalidTitleControlChars);
        }
        let title_len = self.title.chars().count();
        if title_len > REPORT_TITLE_MAX_CHARS {
            return Err(ReportBoundsError::TitleTooLong {
                len: title_len,
                cap: REPORT_TITLE_MAX_CHARS,
            });
        }
        if self.rendered_body.trim().is_empty() {
            return Err(ReportBoundsError::EmptyBody);
        }
        let body_len = self.rendered_body.chars().count();
        if body_len > REPORT_BODY_MAX_CHARS {
            return Err(ReportBoundsError::BodyTooLong {
                len: body_len,
                cap: REPORT_BODY_MAX_CHARS,
            });
        }
        if self.labels.len() > REPORT_MAX_LABELS {
            return Err(ReportBoundsError::TooManyLabels {
                len: self.labels.len(),
                cap: REPORT_MAX_LABELS,
            });
        }
        for label in &self.labels {
            if label.trim().is_empty()
                || label.chars().count() > REPORT_LABEL_MAX_CHARS
                || has_disallowed_report_control(label)
            {
                return Err(ReportBoundsError::InvalidLabel);
            }
        }
        if let Some(scope) = &self.crate_scope
            && (scope.trim().is_empty()
                || scope.chars().count() > REPORT_CRATE_SCOPE_MAX_CHARS
                || has_disallowed_report_control(scope))
        {
            return Err(ReportBoundsError::InvalidCrateScope);
        }
        match (self.kind, self.symptom_kind) {
            (ReportKind::Bug, None) => return Err(ReportBoundsError::MissingBugSymptom),
            (ReportKind::Feature, Some(_)) => {
                return Err(ReportBoundsError::UnexpectedFeatureSymptom);
            }
            (ReportKind::Bug, Some(_)) | (ReportKind::Feature, None) => {}
        }
        Ok(())
    }
}

/// Result of local `K-INV-12` secret scanning, path redaction, and digest binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportValidationResult {
    pub scrub_status: ScrubStatus,
    pub body_sha256: Sha256Digest,
    pub redaction_count: u32,
    pub warnings: Vec<String>,
}

/// Receipt returned after offline bundle export or `ForgeProvider::create_issue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportReceipt {
    pub kind: ReportKind,
    pub confirmed_body_sha256: Sha256Digest,
    pub issue_url: Option<String>,
    pub offline_bundle_path: Option<String>,
}
