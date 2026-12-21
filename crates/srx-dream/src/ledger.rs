//! Durable crash-safe JSONL journal and idempotent receipt recovery for `srx-dream`.

use crate::budget::{DreamError, StopReason};
use crate::redact::MAX_CANDIDATE_ID_BYTES;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Disposition, Sha256Digest, Sha384Digest, Verdict};
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

/// Maximum readable size of the durable JSONL ledger (`16 MiB`).
pub const MAX_DREAM_LEDGER_BYTES: u64 = 16 * 1024 * 1024;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

/// One append-only ledger entry recording round outcome and oracle receipt metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DreamJournalRecord {
    pub round: u32,
    pub candidate_id: String,
    pub tree_sha384: Sha384Digest,
    pub prompt_sha256: Sha256Digest,
    pub disposition: Disposition,
    pub oracle_receipt_id: Option<[u8; 16]>,
    pub oracle_verdict: Option<Verdict>,
    pub stop_reason: Option<StopReason>,
    pub eval_utc: String,
}

/// Recovered journal summary after loading a possibly crash-truncated JSONL file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DreamRecoveryState {
    pub completed_rounds: u32,
    pub mirrored_receipt_ids: BTreeSet<[u8; 16]>,
    pub last_admitted_candidate: Option<String>,
    pub truncated_tail_discarded: bool,
    pub records: Vec<DreamJournalRecord>,
}

/// Append-only durable JSONL journal rejecting symlinks and secrets (`0o600` on Unix).
pub struct DreamLedger {
    path: PathBuf,
    matcher: LinearSecretMatcher,
}

impl DreamLedger {
    /// Opens or creates a symlink-free JSONL journal file with `0o600` mode on Unix.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, DreamError> {
        let path = path.into();
        validate_ledger_path(&path)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| DreamError::Ledger(format!("create ledger dir failed: {e}")))?;
            if let Ok(meta) = fs::symlink_metadata(parent)
                && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
            {
                return Err(DreamError::Ledger(format!(
                    "refusing symlink or non-directory ledger parent: {}",
                    parent.display()
                )));
            }
        }
        let file = open_append_private(&path)?;
        drop(file);
        Ok(Self {
            path,
            matcher: LinearSecretMatcher::new(),
        })
    }

    /// Returns the filesystem path of this ledger.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Validates secret hygiene, repairs a truncated trailing crash line, appends one JSON line, and fsyncs.
    pub fn append(&self, record: &DreamJournalRecord) -> Result<(), DreamError> {
        if record.candidate_id.trim().is_empty()
            || record.candidate_id.len() > MAX_CANDIDATE_ID_BYTES
            || record.candidate_id.chars().any(char::is_control)
        {
            return Err(DreamError::Ledger(
                "record candidate_id failed bounds or control-char check".to_owned(),
            ));
        }
        if record.eval_utc.trim().is_empty()
            || record.eval_utc.len() > 64
            || record.eval_utc.chars().any(char::is_control)
        {
            return Err(DreamError::Ledger(
                "record eval_utc failed bounds or control-char check".to_owned(),
            ));
        }
        let line = serde_json::to_string(record)
            .map_err(|e| DreamError::Ledger(format!("serialize ledger record: {e}")))?;
        if matches!(
            self.matcher.scan(line.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) {
            return Err(DreamError::PromptOrSecretLeakDetected(
                "secret detected in serialized dream ledger record".to_owned(),
            ));
        }
        self.repair_truncated_tail_before_append()?;
        let mut file = open_append_private(&self.path)?;
        let current_len = file
            .metadata()
            .map_err(|e| DreamError::Ledger(format!("stat ledger failed: {e}")))?
            .len();
        if current_len
            .saturating_add(line.len() as u64)
            .saturating_add(1)
            > MAX_DREAM_LEDGER_BYTES
        {
            return Err(DreamError::Ledger(format!(
                "appending record would exceed {MAX_DREAM_LEDGER_BYTES} byte ledger limit"
            )));
        }
        file.write_all(line.as_bytes())
            .and_then(|()| file.write_all(b"\n"))
            .and_then(|()| file.sync_all())
            .map_err(|e| DreamError::Ledger(format!("append ledger record failed: {e}")))?;
        Ok(())
    }

    /// Parses committed JSONL entries and discards at most one truncated trailing crash line.
    pub fn recover(&self) -> Result<DreamRecoveryState, DreamError> {
        let file = open_read_nofollow(&self.path)?;
        let meta = file
            .metadata()
            .map_err(|e| DreamError::Ledger(format!("stat ledger failed: {e}")))?;
        if !meta.file_type().is_file() {
            return Err(DreamError::Ledger(format!(
                "refusing non-regular ledger path: {}",
                self.path.display()
            )));
        }
        if meta.len() > MAX_DREAM_LEDGER_BYTES {
            return Err(DreamError::Ledger(format!(
                "ledger exceeds {MAX_DREAM_LEDGER_BYTES} byte limit: {}",
                self.path.display()
            )));
        }
        let mut buf = Vec::new();
        file.take(MAX_DREAM_LEDGER_BYTES.saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| DreamError::Ledger(format!("read ledger failed: {e}")))?;
        if (buf.len() as u64) > MAX_DREAM_LEDGER_BYTES {
            return Err(DreamError::Ledger(format!(
                "ledger grew beyond {MAX_DREAM_LEDGER_BYTES} byte limit: {}",
                self.path.display()
            )));
        }
        let raw = String::from_utf8(buf)
            .map_err(|e| DreamError::Ledger(format!("ledger is not valid UTF-8: {e}")))?;
        let lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
        let mut state = DreamRecoveryState::default();

        for (idx, line) in lines.iter().enumerate() {
            match serde_json::from_str::<DreamJournalRecord>(line) {
                Ok(record) => {
                    if record.round > state.completed_rounds {
                        state.completed_rounds = record.round;
                    }
                    if let Some(id) = record.oracle_receipt_id {
                        state.mirrored_receipt_ids.insert(id);
                    }
                    if record.stop_reason == Some(StopReason::Admitted) {
                        state.last_admitted_candidate = Some(record.candidate_id.clone());
                    }
                    state.records.push(record);
                }
                Err(err) => {
                    if idx + 1 == lines.len() {
                        state.truncated_tail_discarded = true;
                    } else {
                        return Err(DreamError::Ledger(format!(
                            "corrupt non-trailing ledger line {}: {err}",
                            idx + 1
                        )));
                    }
                }
            }
        }
        Ok(state)
    }

    fn repair_truncated_tail_before_append(&self) -> Result<(), DreamError> {
        let file = match open_read_nofollow(&self.path) {
            Ok(file) => file,
            Err(DreamError::Ledger(msg)) if msg.contains("No such file") => return Ok(()),
            Err(err) => return Err(err),
        };
        let meta = file
            .metadata()
            .map_err(|e| DreamError::Ledger(format!("stat ledger failed: {e}")))?;
        if meta.len() > MAX_DREAM_LEDGER_BYTES {
            return Err(DreamError::Ledger(format!(
                "ledger exceeds {MAX_DREAM_LEDGER_BYTES} byte limit: {}",
                self.path.display()
            )));
        }
        let mut buf = Vec::new();
        file.take(MAX_DREAM_LEDGER_BYTES.saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| DreamError::Ledger(format!("read ledger failed: {e}")))?;
        if (buf.len() as u64) > MAX_DREAM_LEDGER_BYTES {
            return Err(DreamError::Ledger(format!(
                "ledger grew beyond {MAX_DREAM_LEDGER_BYTES} byte limit: {}",
                self.path.display()
            )));
        }
        if buf.is_empty() {
            return Ok(());
        }

        let mut spans: Vec<(usize, bool, &[u8])> = Vec::new();
        let mut start = 0usize;
        while start < buf.len() {
            let (end, content_end, has_nl) = match buf[start..].iter().position(|b| *b == b'\n') {
                Some(rel) => {
                    let nl = start + rel;
                    (nl + 1, nl, true)
                }
                None => (buf.len(), buf.len(), false),
            };
            let mut slice = &buf[start..content_end];
            if slice.ends_with(b"\r") {
                slice = &slice[..slice.len() - 1];
            }
            if !slice.iter().all(|b| b.is_ascii_whitespace()) {
                spans.push((end, has_nl, slice));
            }
            start = end;
        }

        let mut valid_end = 0usize;
        let mut needs_repair = !buf.ends_with(b"\n");
        for (idx, (end, has_nl, slice)) in spans.iter().enumerate() {
            match serde_json::from_slice::<DreamJournalRecord>(slice) {
                Ok(_) => {
                    if *has_nl {
                        valid_end = *end;
                    } else {
                        needs_repair = true;
                    }
                }
                Err(err) => {
                    if idx + 1 == spans.len() {
                        needs_repair = true;
                    } else {
                        return Err(DreamError::Ledger(format!(
                            "corrupt non-trailing ledger line {}: {err}",
                            idx + 1
                        )));
                    }
                }
            }
        }

        if needs_repair {
            let mut opts = OpenOptions::new();
            opts.write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.custom_flags(UNIX_O_NOFOLLOW);
            }
            let write_file = opts.open(&self.path).map_err(|e| {
                DreamError::Ledger(format!(
                    "open ledger {} for tail repair failed: {e}",
                    self.path.display()
                ))
            })?;
            let write_meta = write_file
                .metadata()
                .map_err(|e| DreamError::Ledger(format!("stat ledger failed: {e}")))?;
            if !write_meta.file_type().is_file() {
                return Err(DreamError::Ledger(format!(
                    "refusing non-regular ledger path: {}",
                    self.path.display()
                )));
            }
            write_file
                .set_len(valid_end as u64)
                .and_then(|()| write_file.sync_all())
                .map_err(|e| DreamError::Ledger(format!("repair truncated tail failed: {e}")))?;
        }
        Ok(())
    }
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn validate_ledger_path(path: &Path) -> Result<(), DreamError> {
    if path.as_os_str().is_empty() {
        return Err(DreamError::Ledger("ledger path cannot be empty".to_owned()));
    }
    let lossy = path.to_string_lossy();
    if lossy.chars().any(char::is_control) {
        return Err(DreamError::Ledger(
            "ledger path contains control characters".to_owned(),
        ));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(DreamError::Ledger(format!(
            "refusing parent traversal in ledger path: {}",
            path.display()
        )));
    }
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(ancestor) {
            if meta.file_type().is_symlink() {
                return Err(DreamError::Ledger(format!(
                    "refusing symlink in ledger path: {}",
                    ancestor.display()
                )));
            }
            if ancestor == path && !meta.file_type().is_file() {
                return Err(DreamError::Ledger(format!(
                    "refusing non-regular ledger path: {}",
                    path.display()
                )));
            }
        }
    }
    Ok(())
}

fn open_read_nofollow(path: &Path) -> Result<std::fs::File, DreamError> {
    validate_ledger_path(path)?;
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW);
    }
    let file = opts
        .open(path)
        .map_err(|e| DreamError::Ledger(format!("open ledger {} failed: {e}", path.display())))?;
    let meta = file
        .metadata()
        .map_err(|e| DreamError::Ledger(format!("stat ledger {} failed: {e}", path.display())))?;
    if !meta.file_type().is_file() {
        return Err(DreamError::Ledger(format!(
            "refusing non-regular ledger path: {}",
            path.display()
        )));
    }
    Ok(file)
}

fn open_append_private(path: &Path) -> Result<std::fs::File, DreamError> {
    validate_ledger_path(path)?;
    let mut opts = OpenOptions::new();
    opts.create(true).append(true).read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600).custom_flags(UNIX_O_NOFOLLOW);
    }
    let file = opts
        .open(path)
        .map_err(|e| DreamError::Ledger(format!("open ledger {} failed: {e}", path.display())))?;
    let meta = file
        .metadata()
        .map_err(|e| DreamError::Ledger(format!("stat ledger {} failed: {e}", path.display())))?;
    if !meta.file_type().is_file() {
        return Err(DreamError::Ledger(format!(
            "refusing non-regular ledger path: {}",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if (meta.permissions().mode() & 0o077) != 0 {
            file.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|e| {
                    DreamError::Ledger(format!(
                        "tighten ledger mode {} failed: {e}",
                        path.display()
                    ))
                })?;
        }
    }
    Ok(file)
}
