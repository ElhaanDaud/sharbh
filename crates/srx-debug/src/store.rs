//! Durable `srx-kernel.db` debug controller, reversible source markers, orphan reaper,
//! and `collapsed-stacks` profiler CAS (`V-DBG-01`, `V-DBG-02`, `V-DBG-03`, `W-12`).

use crate::disasm::scrub_debug_secrets;
use crate::types::{DebugController, DebugError, DebugHypothesis, ProbeRecord, ProfilerCapture};
use async_trait::async_trait;
use srx_policy::LinearSecretMatcher;
use srx_proto::{ContentDigest, SessionId};
use srx_store::{DebugHypothesisRecord, DebugProbeRecord, KernelStore};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

/// Reversible comment marker prefix written when a target runtime lacks DAP logpoints.
pub const SOURCE_MARKER_PREFIX: &str = "// SRX-DEBUG-PROBE:";

fn session_to_uuid(session: SessionId) -> Uuid {
    Uuid::from_bytes(session.0)
}

fn hypothesis_id_to_uuid(id: &str) -> Uuid {
    if let Ok(parsed) = Uuid::parse_str(id) {
        return parsed;
    }
    let digest = blake3::hash(id.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest.as_bytes()[..16]);
    Uuid::from_bytes(bytes)
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn system_now_ns() -> i64 {
    let dur = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(dur.as_nanos()).unwrap_or(i64::MAX)
}

/// Durable [`DebugController`] backed by `srx-kernel.db` (`user_version = 4`).
pub struct StoredDebugController {
    store: Arc<KernelStore>,
    workspace_root: PathBuf,
    cas_dir: PathBuf,
    matcher: LinearSecretMatcher,
}

impl StoredDebugController {
    /// Creates a durable debug controller confined to `workspace_root` and `cas_dir`.
    pub fn new(
        store: Arc<KernelStore>,
        workspace_root: PathBuf,
        cas_dir: PathBuf,
    ) -> Result<Self, DebugError> {
        let canon_ws = fs::canonicalize(&workspace_root).map_err(|e| {
            DebugError::WorkspaceEscape(format!(
                "workspace root invalid {}: {e}",
                workspace_root.display()
            ))
        })?;
        fs::create_dir_all(&cas_dir).map_err(|e| {
            DebugError::ProfilerError(format!("create cas_dir {} failed: {e}", cas_dir.display()))
        })?;
        Ok(Self {
            store,
            workspace_root: canon_ws,
            cas_dir,
            matcher: LinearSecretMatcher::new(),
        })
    }

    /// Confines a workspace-relative path, rejecting traversal and symlink escapes.
    pub fn confine_workspace_file(&self, rel_path: &str) -> Result<PathBuf, DebugError> {
        if rel_path.is_empty()
            || rel_path.contains('\0')
            || rel_path.contains('\\')
            || rel_path.starts_with('/')
        {
            return Err(DebugError::WorkspaceEscape(format!(
                "invalid workspace-relative path: {rel_path}"
            )));
        }
        let path = Path::new(rel_path);
        let mut current = self.workspace_root.clone();
        for comp in path.components() {
            match comp {
                Component::Normal(seg) => {
                    current.push(seg);
                    let meta = fs::symlink_metadata(&current).map_err(|e| {
                        DebugError::WorkspaceEscape(format!(
                            "missing or unreadable path {}: {e}",
                            current.display()
                        ))
                    })?;
                    if meta.file_type().is_symlink() {
                        return Err(DebugError::WorkspaceEscape(format!(
                            "symlink rejected inside workspace: {}",
                            current.display()
                        )));
                    }
                }
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(DebugError::WorkspaceEscape(format!(
                        "path escapes workspace root: {rel_path}"
                    )));
                }
            }
        }
        let meta = fs::symlink_metadata(&current)
            .map_err(|e| DebugError::WorkspaceEscape(format!("stat file failed: {e}")))?;
        if !meta.file_type().is_file() {
            return Err(DebugError::WorkspaceEscape(format!(
                "target is not a regular file: {rel_path}"
            )));
        }
        let canon = fs::canonicalize(&current)
            .map_err(|e| DebugError::WorkspaceEscape(format!("canonicalize failed: {e}")))?;
        if !canon.starts_with(&self.workspace_root) {
            return Err(DebugError::WorkspaceEscape(format!(
                "canonical path escapes workspace root: {rel_path}"
            )));
        }
        Ok(canon)
    }

    pub fn list_hypotheses(
        &self,
        session: SessionId,
    ) -> Result<Vec<DebugHypothesisRecord>, DebugError> {
        self.store
            .list_debug_hypotheses(session_to_uuid(session))
            .map_err(|e| DebugError::Storage(e.to_string()))
    }

    pub fn list_probes(&self, session: SessionId) -> Result<Vec<DebugProbeRecord>, DebugError> {
        self.store
            .list_debug_probes(session_to_uuid(session))
            .map_err(|e| DebugError::Storage(e.to_string()))
    }

    /// Persists a scrubbed `collapsed-stacks` profiler capture in CAS (`V-DBG-03`, `W-12`).
    pub fn capture_collapsed_stacks_profile(
        &self,
        collapsed_stacks: &str,
        duration_ms: u64,
        alloc_delta_bytes: i64,
        captured_ns: i64,
    ) -> Result<ProfilerCapture, DebugError> {
        if collapsed_stacks.trim().is_empty() {
            return Err(DebugError::ProfilerError(
                "collapsed-stacks payload must be non-empty".to_owned(),
            ));
        }
        let (scrubbed, _) = scrub_debug_secrets(&self.matcher, collapsed_stacks);
        let digest = blake3::hash(scrubbed.as_bytes());
        let mut capture_bytes = [0u8; 32];
        capture_bytes.copy_from_slice(digest.as_bytes());
        let cas_path = self
            .cas_dir
            .join(format!("{}.collapsed", hex_encode(&capture_bytes)));
        fs::write(&cas_path, scrubbed.as_bytes())
            .map_err(|e| DebugError::ProfilerError(format!("write CAS profile failed: {e}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&cas_path, fs::Permissions::from_mode(0o600))
                .map_err(|e| DebugError::ProfilerError(format!("chmod 0600 CAS failed: {e}")))?;
        }

        let mut frame_counts: BTreeMap<String, u64> = BTreeMap::new();
        for line in scrubbed.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((stack, count_str)) = trimmed.rsplit_once(' ')
                && let Ok(count) = count_str.parse::<u64>()
                && let Some(leaf) = stack.rsplit(';').next()
                && !leaf.is_empty()
            {
                let entry = frame_counts.entry(leaf.to_owned()).or_insert(0);
                *entry = entry.saturating_add(count);
            }
        }
        let mut ranked: Vec<(u64, String)> = frame_counts
            .into_iter()
            .map(|(frame, count)| (count, frame))
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let top_frames: Vec<String> = ranked
            .into_iter()
            .take(10)
            .map(|(count, frame)| format!("{frame} ({count})"))
            .collect();
        if top_frames.is_empty() {
            return Err(DebugError::ProfilerError(
                "collapsed-stacks payload contained no valid stack samples".to_owned(),
            ));
        }

        Ok(ProfilerCapture {
            capture_id: ContentDigest(capture_bytes),
            format: ProfilerCapture::COLLAPSED_STACKS.to_owned(),
            duration_ms,
            top_frames,
            alloc_delta_bytes,
            captured_ns,
        })
    }

    fn insert_source_marker(
        &self,
        abs_path: &Path,
        probe_id_hex: &str,
        line_1based: u32,
        scrubbed_expr: &str,
    ) -> Result<[u8; 32], DebugError> {
        let content = fs::read_to_string(abs_path)
            .map_err(|e| DebugError::Storage(format!("read source file failed: {e}")))?;
        let had_trailing_nl = content.ends_with('\n');
        let mut lines: Vec<&str> = content.lines().collect();
        let insert_idx = usize::try_from(line_1based.saturating_sub(1))
            .unwrap_or(0)
            .min(lines.len());
        let marker_line = format!("{SOURCE_MARKER_PREFIX}{probe_id_hex} {scrubbed_expr}");
        lines.insert(insert_idx, &marker_line);
        let mut updated = lines.join("\n");
        if had_trailing_nl {
            updated.push('\n');
        }
        fs::write(abs_path, updated.as_bytes())
            .map_err(|e| DebugError::Storage(format!("write source marker failed: {e}")))?;
        let hash = blake3::hash(marker_line.as_bytes());
        let mut out = [0u8; 32];
        out.copy_from_slice(hash.as_bytes());
        Ok(out)
    }

    fn remove_source_marker(&self, abs_path: &Path, probe_id_hex: &str) -> Result<(), DebugError> {
        let content = fs::read_to_string(abs_path).map_err(|e| {
            DebugError::Storage(format!("read source file for cleanup failed: {e}"))
        })?;
        let needle = format!("{SOURCE_MARKER_PREFIX}{probe_id_hex}");
        let had_trailing_nl = content.ends_with('\n');
        let kept: Vec<&str> = content
            .lines()
            .filter(|line| !line.starts_with(&needle))
            .collect();
        let mut updated = kept.join("\n");
        if had_trailing_nl && !updated.is_empty() {
            updated.push('\n');
        }
        fs::write(abs_path, updated.as_bytes())
            .map_err(|e| DebugError::Storage(format!("cleanup source marker failed: {e}")))?;
        Ok(())
    }
}

#[async_trait]
impl DebugController for StoredDebugController {
    async fn register_hypotheses(
        &self,
        session: SessionId,
        items: Vec<DebugHypothesis>,
    ) -> Result<(), DebugError> {
        let sid = session_to_uuid(session);
        let now_ns = system_now_ns();
        for item in items {
            let (scrubbed_summary, _) = scrub_debug_secrets(&self.matcher, &item.summary);
            let rec = DebugHypothesisRecord {
                hypothesis_id: hypothesis_id_to_uuid(&item.id),
                session_id: sid,
                statement: scrubbed_summary,
                status: item.state.as_db_status().to_owned(),
                updated_ns: now_ns,
            };
            self.store
                .upsert_debug_hypothesis(&rec)
                .map_err(|e| DebugError::Storage(e.to_string()))?;
        }
        Ok(())
    }

    async fn attach_probe(&self, probe: ProbeRecord) -> Result<(), DebugError> {
        if probe.line == 0 {
            return Err(DebugError::Storage("probe line must be >= 1".to_owned()));
        }
        let abs_path = self.confine_workspace_file(&probe.file_id)?;
        let (scrubbed_expr, _) = scrub_debug_secrets(&self.matcher, &probe.expression);
        let probe_hex = hex_encode(&probe.probe_id);
        let marker_digest = if probe.is_source_marker {
            Some(self.insert_source_marker(&abs_path, &probe_hex, probe.line, &scrubbed_expr)?)
        } else {
            None
        };
        let rec = DebugProbeRecord {
            probe_id: Uuid::from_bytes(probe.probe_id),
            session_id: session_to_uuid(probe.session),
            file_id: probe.file_id,
            line_no: probe.line,
            is_source_marker: probe.is_source_marker,
            marker_digest,
            removed: false,
            created_ns: system_now_ns(),
        };
        self.store
            .insert_debug_probe(&rec)
            .map_err(|e| DebugError::Storage(e.to_string()))
    }

    async fn cleanup_session_probes(&self, session: SessionId) -> Result<u32, DebugError> {
        let probes = self.list_probes(session)?;
        let mut removed_count: u32 = 0;
        for probe in probes {
            if probe.removed {
                continue;
            }
            if probe.is_source_marker {
                let abs_path = self.confine_workspace_file(&probe.file_id)?;
                let probe_hex = hex_encode(probe.probe_id.as_bytes());
                self.remove_source_marker(&abs_path, &probe_hex)?;
            }
            if self
                .store
                .mark_debug_probe_removed(probe.probe_id)
                .map_err(|e| DebugError::Storage(e.to_string()))?
            {
                removed_count = removed_count.saturating_add(1);
            }
        }
        Ok(removed_count)
    }

    async fn verify_zero_active_probes(&self, session: SessionId) -> Result<(), DebugError> {
        let probes = self.list_probes(session)?;
        let active = probes.iter().filter(|p| !p.removed).count();
        if active > 0 {
            return Err(DebugError::ActiveProbesRemain {
                count: u32::try_from(active).unwrap_or(u32::MAX),
            });
        }
        Ok(())
    }
}
