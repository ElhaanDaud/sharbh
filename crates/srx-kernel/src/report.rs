//! Pure control-plane `/report` redaction, offline bundle builder, and metadata-only audit entries.

use crate::{AuditCategory, AuditOutboxEntry, KernelError, OutboxSeq, to_jcs};
use serde::{Deserialize, Serialize};
use serde_json::json;
use srx_policy::{
    ReportPolicyError, SecretMatcher, authorize_report_submission, validate_report_draft,
};
use srx_proto::{
    EgressTier, ReportDraft, ReportKind, ReportReceipt, ReportValidationResult, Sha256Digest,
};
use thiserror::Error;
use uuid::Uuid;

/// Local path prefixes redacted before validation, preview, or export.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathRedactionContext {
    pub repo_root: Option<String>,
    pub home_dir: Option<String>,
}

/// Deterministic offline bundle produced when `AirgapLocal` or offline export is active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfflineReportBundle {
    pub filename_stem: String,
    pub markdown: String,
    pub json_jcs: String,
    pub receipt: ReportReceipt,
}

impl OfflineReportBundle {
    /// Returns the relative `(filename, bytes)` pair (`<stem>.md`, `<stem>.json`) for confined offline export.
    pub fn files(&self) -> [(String, &[u8]); 2] {
        [
            (
                format!("{}.md", self.filename_stem),
                self.markdown.as_bytes(),
            ),
            (
                format!("{}.json", self.filename_stem),
                self.json_jcs.as_bytes(),
            ),
        ]
    }
}

/// Error returned by [`ReportEngine`] operations.
#[derive(Debug, Error)]
pub enum ReportKernelError {
    #[error(transparent)]
    Policy(#[from] ReportPolicyError),
    #[error(transparent)]
    Kernel(#[from] KernelError),
}

/// Encodes a 32-byte SHA-256 digest as 64 lowercase ASCII hex characters.
pub fn sha256_lower_hex(digest: &Sha256Digest) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in &digest.0 {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn redact_str(input: &str, pairs: &[(&str, &str)]) -> (String, u32) {
    let mut out = input.to_owned();
    let mut count: u32 = 0;
    for &(needle, replacement) in pairs {
        if out.contains(needle) {
            let hits = out.matches(needle).count() as u32;
            out = out.replace(needle, replacement);
            count = count.saturating_add(hits);
        }
    }
    (out, count)
}

/// Replaces configured local repository and home paths with `<REPO>` and `<HOME>`.
/// Longest prefixes match first so `<REPO>` wins over `<HOME>` when the repository sits inside `$HOME`.
pub fn redact_report_draft(draft: &ReportDraft, ctx: &PathRedactionContext) -> (ReportDraft, u32) {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    if let Some(repo) = ctx.repo_root.as_deref()
        && repo.len() > 1
    {
        pairs.push((repo, "<REPO>"));
    }
    if let Some(home) = ctx.home_dir.as_deref()
        && home.len() > 1
    {
        pairs.push((home, "<HOME>"));
    }
    pairs.sort_by_key(|(needle, _)| std::cmp::Reverse(needle.len()));

    let mut total: u32 = 0;
    let (title, n1) = redact_str(&draft.title, &pairs);
    total = total.saturating_add(n1);
    let (rendered_body, n2) = redact_str(&draft.rendered_body, &pairs);
    total = total.saturating_add(n2);
    let crate_scope = draft.crate_scope.as_deref().map(|scope| {
        let (clean, n) = redact_str(scope, &pairs);
        total = total.saturating_add(n);
        clean
    });
    let labels = draft
        .labels
        .iter()
        .map(|label| {
            let (clean, n) = redact_str(label, &pairs);
            total = total.saturating_add(n);
            clean
        })
        .collect();

    let sanitized = ReportDraft {
        schema_version: draft.schema_version,
        kind: draft.kind,
        surface: draft.surface,
        symptom_kind: draft.symptom_kind,
        title,
        rendered_body,
        crate_scope,
        labels,
    };
    (sanitized, total)
}

fn digests_eq_ct(a: &Sha256Digest, b: &Sha256Digest) -> bool {
    let mut diff: u8 = 0;
    for (x, y) in a.0.iter().zip(b.0.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn report_kind_label(kind: ReportKind) -> &'static str {
    match kind {
        ReportKind::Bug => "bug",
        ReportKind::Feature => "feature",
    }
}

/// Stateless pure control-plane coordinator for `/report` validation, export, and auditing.
pub struct ReportEngine;

impl ReportEngine {
    /// Redacts local paths and runs `srx-policy` validation and `K-INV-12` secret scanning.
    pub fn validate_and_redact(
        draft: &ReportDraft,
        ctx: &PathRedactionContext,
        matcher: &dyn SecretMatcher,
    ) -> Result<(ReportDraft, ReportValidationResult), ReportPolicyError> {
        let (sanitized, redactions) = redact_report_draft(draft, ctx);
        let mut result = validate_report_draft(&sanitized, matcher)?;
        result.redaction_count = redactions;
        Ok((sanitized, result))
    }

    /// Redacts local paths and authorizes online submission after digest confirmation and egress check.
    pub fn authorize_online(
        draft: &ReportDraft,
        confirmed_body_sha256: &Sha256Digest,
        egress: EgressTier,
        ctx: &PathRedactionContext,
        matcher: &dyn SecretMatcher,
    ) -> Result<(ReportDraft, ReportValidationResult), ReportPolicyError> {
        let (sanitized, redactions) = redact_report_draft(draft, ctx);
        let mut result =
            authorize_report_submission(&sanitized, confirmed_body_sha256, egress, matcher)?;
        result.redaction_count = redactions;
        Ok((sanitized, result))
    }

    /// Builds a deterministic sanitized offline bundle (allowed in `AirgapLocal`) after digest confirmation.
    pub fn build_offline_bundle(
        draft: &ReportDraft,
        confirmed_body_sha256: &Sha256Digest,
        ctx: &PathRedactionContext,
        matcher: &dyn SecretMatcher,
    ) -> Result<OfflineReportBundle, ReportKernelError> {
        let (sanitized, result) = Self::validate_and_redact(draft, ctx, matcher)?;
        if !digests_eq_ct(&result.body_sha256, confirmed_body_sha256) {
            return Err(ReportPolicyError::DigestMismatch.into());
        }
        let hex = sha256_lower_hex(&result.body_sha256);
        let filename_stem = format!("report-{}", &hex[..12]);
        let markdown = format!("# {}\n\n{}", sanitized.title, sanitized.rendered_body);
        let json_val = json!({
            "kind": report_kind_label(sanitized.kind),
            "surface": format!("{:?}", sanitized.surface),
            "title": sanitized.title,
            "labels": sanitized.labels,
            "body_sha256": hex,
            "redaction_count": result.redaction_count,
            "warnings": result.warnings,
            "rendered_body": sanitized.rendered_body,
        });
        let json_jcs = to_jcs(&json_val)?;
        let receipt = ReportReceipt {
            kind: sanitized.kind,
            confirmed_body_sha256: result.body_sha256,
            issue_url: None,
            offline_bundle_path: Some(format!("{filename_stem}.md")),
        };
        Ok(OfflineReportBundle {
            filename_stem,
            markdown,
            json_jcs,
            receipt,
        })
    }

    /// Builds a metadata-only RFC 8785 JCS audit outbox entry (`INV-GUI-09`: zero raw titles or bodies).
    pub fn build_audit_entry(
        outbox_seq: OutboxSeq,
        event_id: Uuid,
        actor: &str,
        draft: &ReportDraft,
        validation: &ReportValidationResult,
        receipt: &ReportReceipt,
        now_ns: i64,
    ) -> Result<AuditOutboxEntry, KernelError> {
        let hex = sha256_lower_hex(&validation.body_sha256);
        let payload = json!({
            "event": "report_handled",
            "kind": report_kind_label(draft.kind),
            "surface": format!("{:?}", draft.surface),
            "body_sha256": hex,
            "redaction_count": validation.redaction_count,
            "warning_count": validation.warnings.len(),
            "issue_url": receipt.issue_url,
            "offline_bundle_path": receipt.offline_bundle_path,
        });
        let payload_jcs = to_jcs(&payload)?;
        Ok(AuditOutboxEntry {
            outbox_seq,
            event_id,
            category: AuditCategory::PolicyDecision,
            actor: actor.to_owned(),
            payload_jcs,
            created_ns: now_ns,
        })
    }
}
