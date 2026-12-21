//! Confined, Cedar-gated workspace file explorer and read-only code viewer (`srx-web`).

use crate::error::WebError;
use serde::Serialize;
use srx_policy::{CedarPolicyEngine, PolicyContext, PolicyEngine, PolicyRequest};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, SurfaceKind, TrustRank,
};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Maximum directory entries returned per explorer listing.
pub const MAX_DIR_ENTRIES: usize = 200;
/// Maximum file bytes previewed in the browser code viewer (`128 KiB`).
pub const MAX_PREVIEW_BYTES: usize = 128 * 1024;

/// Single confined workspace entry shown in the explorer panel.
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceEntry {
    pub name: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
}

/// Read-only line-numbered file view shown in the workspace code viewer.
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceFileView {
    pub rel_path: String,
    pub size_bytes: u64,
    pub truncated: bool,
    pub is_binary: bool,
    pub lines: Vec<String>,
}

/// Returns `true` for protected secrets, credentials, or VCS metadata paths.
pub fn is_sensitive_path(rel: &str) -> bool {
    let norm = rel.trim().trim_start_matches("./").replace('\\', "/");
    for seg in norm.split('/') {
        let lower = seg.to_ascii_lowercase();
        if lower == ".git"
            || lower == ".env"
            || lower.starts_with(".env.")
            || lower == "id_ed25519"
            || lower == "id_rsa"
            || lower == "id_ecdsa"
            || lower == "authorized_keys"
            || lower.ends_with(".pem")
            || lower.ends_with(".key")
            || lower.ends_with(".p12")
            || lower.ends_with(".pfx")
            || lower.starts_with("secrets")
        {
            return true;
        }
    }
    false
}

/// Resolves `rel` strictly inside canonical `root`, rejecting traversal and sensitive paths.
pub fn resolve_confined_workspace_path(root: &Path, rel: &str) -> Result<PathBuf, WebError> {
    if rel.contains('\0') || rel.contains('\\') || rel.starts_with('/') {
        return Err(WebError::Forbidden("Invalid workspace path.".to_owned()));
    }
    let trimmed = rel.trim().trim_matches('/');
    if !trimmed.is_empty() {
        for seg in trimmed.split('/') {
            if seg == ".." || seg == "." || seg.is_empty() {
                return Err(WebError::Forbidden(
                    "Path traversal rejected inside workspace.".to_owned(),
                ));
            }
        }
        if is_sensitive_path(trimmed) {
            return Err(WebError::Forbidden(format!(
                "Protected path '{trimmed}' is blocked by workspace policy."
            )));
        }
    }
    let canon_root = fs::canonicalize(root)
        .map_err(|_| WebError::Forbidden("Workspace root is unavailable.".to_owned()))?;
    let target = if trimmed.is_empty() {
        canon_root.clone()
    } else {
        canon_root.join(trimmed)
    };
    let canon_target = fs::canonicalize(&target)
        .map_err(|_| WebError::Forbidden("Requested workspace path not found.".to_owned()))?;
    if !canon_target.starts_with(&canon_root) {
        return Err(WebError::Forbidden(
            "Workspace path escapes confined root directory.".to_owned(),
        ));
    }
    Ok(canon_target)
}

fn check_cedar_read(resource_id: &str, egress: EgressTier) -> Result<(), WebError> {
    let engine = CedarPolicyEngine::new([0u8; 32]).map_err(|e| WebError::Policy(e.to_string()))?;
    let req = PolicyRequest {
        principal_type: "Agent".to_owned(),
        principal_id: "web-explorer".to_owned(),
        action: "ReadFile".to_owned(),
        resource_type: "File".to_owned(),
        resource_id: resource_id.to_owned(),
        context: PolicyContext {
            session_id: SessionId([0u8; 16]),
            agent_mode: AgentMode::Build,
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: egress,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: TrustRank::ToolOutput,
            action_risk: ActionRisk::ReadOnly,
            human_approved: false,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: SurfaceKind::Web,
            peer_role: "Operator".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        },
    };
    let dec = engine
        .evaluate(&req, 0)
        .map_err(|e| WebError::Policy(e.to_string()))?;
    if !dec.cedar_allow || dec.cedar_forbid {
        return Err(WebError::Forbidden(format!(
            "Cedar policy denied ReadFile on '{resource_id}'."
        )));
    }
    Ok(())
}

/// Lists sorted entries inside a confined workspace directory (`MAX_DIR_ENTRIES`).
pub fn list_workspace_dir(
    root: &Path,
    rel_dir: &str,
    egress: EgressTier,
) -> Result<Vec<WorkspaceEntry>, WebError> {
    let clean_rel = rel_dir.trim().trim_matches('/');
    check_cedar_read(if clean_rel.is_empty() { "." } else { clean_rel }, egress)?;
    let target = resolve_confined_workspace_path(root, clean_rel)?;
    if !target.is_dir() {
        return Err(WebError::BadRequest(format!(
            "Path '{clean_rel}' is not a directory."
        )));
    }
    let mut entries = Vec::new();
    for item in fs::read_dir(&target)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name == ".git" || name == "target" {
            continue;
        }
        let child_rel = if clean_rel.is_empty() {
            name.clone()
        } else {
            format!("{clean_rel}/{name}")
        };
        if is_sensitive_path(&child_rel) {
            continue;
        }
        let meta = match fs::symlink_metadata(item.path()) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        entries.push(WorkspaceEntry {
            name,
            rel_path: child_rel,
            is_dir: meta.is_dir(),
            size_bytes: meta.len(),
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    entries.truncate(MAX_DIR_ENTRIES);
    Ok(entries)
}

/// Reads up to `MAX_PREVIEW_BYTES` of a confined UTF-8 workspace file after Cedar verification.
pub fn read_workspace_file(
    root: &Path,
    rel_file: &str,
    egress: EgressTier,
) -> Result<WorkspaceFileView, WebError> {
    let clean_rel = rel_file.trim().trim_matches('/');
    if clean_rel.is_empty() {
        return Err(WebError::BadRequest("File path is empty.".to_owned()));
    }
    let target = resolve_confined_workspace_path(root, clean_rel)?;
    check_cedar_read(clean_rel, egress)?;
    if !target.is_file() {
        return Err(WebError::BadRequest(format!(
            "Path '{clean_rel}' is not a regular file."
        )));
    }
    let meta = fs::metadata(&target)?;
    let size_bytes = meta.len();
    let file = fs::File::open(&target)?;
    let mut buf = Vec::new();
    let mut limited = file.take((MAX_PREVIEW_BYTES + 1) as u64);
    limited.read_to_end(&mut buf)?;
    let truncated = buf.len() > MAX_PREVIEW_BYTES;
    if truncated {
        buf.truncate(MAX_PREVIEW_BYTES);
    }
    let is_binary = buf.contains(&0);
    if is_binary {
        return Ok(WorkspaceFileView {
            rel_path: clean_rel.to_owned(),
            size_bytes,
            truncated,
            is_binary: true,
            lines: Vec::new(),
        });
    }
    let text = String::from_utf8_lossy(&buf);
    let lines = text.lines().map(ToOwned::to_owned).collect();
    Ok(WorkspaceFileView {
        rel_path: clean_rel.to_owned(),
        size_bytes,
        truncated,
        is_binary: false,
        lines,
    })
}

/// Returns the parent relative directory of `rel_dir`, or `None` at workspace root.
pub fn parent_rel_dir(rel_dir: &str) -> Option<String> {
    let clean = rel_dir.trim().trim_matches('/');
    if clean.is_empty() {
        return None;
    }
    match clean.rsplit_once('/') {
        Some((parent, _)) => Some(parent.to_owned()),
        None => Some(String::new()),
    }
}
