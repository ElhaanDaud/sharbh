//! Durable crash-safe JSONL journal and idempotent receipt recovery for `srx-dream`.

use crate::budget::{DreamError, StopReason};
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Disposition, Sha256Digest, Sha384Digest, Verdict};
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// One append-only ledger entry recording round outcome and oracle receipt metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| DreamError::Ledger(format!("create ledger dir failed: {e}")))?;
        }
        if let Ok(meta) = fs::symlink_metadata(&path)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(DreamError::Ledger(format!(
                "refusing symlink or non-regular ledger path: {}",
                path.display()
            )));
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

    /// Validates secret hygiene, appends one JSON line, and fsyncs before returning.
    pub fn append(&self, record: &DreamJournalRecord) -> Result<(), DreamError> {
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
        let mut file = open_append_private(&self.path)?;
        file.write_all(line.as_bytes())
            .and_then(|()| file.write_all(b"\n"))
            .and_then(|()| file.sync_all())
            .map_err(|e| DreamError::Ledger(format!("append ledger record failed: {e}")))?;
        Ok(())
    }

    /// Parses committed JSONL entries and discards at most one truncated trailing crash line.
    pub fn recover(&self) -> Result<DreamRecoveryState, DreamError> {
        if let Ok(meta) = fs::symlink_metadata(&self.path)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(DreamError::Ledger(format!(
                "refusing symlink or non-regular ledger path: {}",
                self.path.display()
            )));
        }
        let raw = fs::read_to_string(&self.path)
            .map_err(|e| DreamError::Ledger(format!("read ledger failed: {e}")))?;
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
}

fn open_append_private(path: &Path) -> Result<std::fs::File, DreamError> {
    let mut opts = OpenOptions::new();
    opts.create(true).append(true).read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
        .map_err(|e| DreamError::Ledger(format!("open ledger {} failed: {e}", path.display())))
}
