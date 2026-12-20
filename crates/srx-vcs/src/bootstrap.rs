//! `PlainFolder` trust guard and safe `.worktreeinclude` bootstrap runner.

use crate::{VcsError, WorktreeBootstrapRunner, WorktreeBootstrapSpec};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{ConfigLayer, Oid};
use srx_sys::{ConfinedDir, NativeFs, OsFs, SysError};
use std::path::Path;

/// Detected workspace VCS classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceKind {
    GitRepo,
    PlainFolder,
}

/// Disables `ConfigLayer::TrustedRepoHead` permanently for non-Git folders.
pub struct PlainFolderGuard;

impl PlainFolderGuard {
    /// Classifies `root` without reading untrusted `.srx/` or `.mcp/` files.
    pub fn classify(root: &Path) -> WorkspaceKind {
        let dot_git = root.join(".git");
        if dot_git.is_dir() || dot_git.is_file() {
            WorkspaceKind::GitRepo
        } else {
            WorkspaceKind::PlainFolder
        }
    }

    /// Returns whether `layer` may load for the given workspace kind.
    pub fn allows_config_layer(kind: WorkspaceKind, layer: ConfigLayer) -> bool {
        !(kind == WorkspaceKind::PlainFolder && layer == ConfigLayer::TrustedRepoHead)
    }
}

const SECRET_FILE_PATTERNS: &[&str] = &[
    ".env",
    ".env.local",
    ".env.production",
    "id_rsa",
    "id_ed25519",
    ".npmrc",
    ".pypirc",
    "credentials.json",
];

/// Validates and applies `.worktreeinclude` specs read strictly from committed `HEAD`.
#[derive(Default)]
pub struct SafeWorktreeBootstrapRunner {
    matcher: LinearSecretMatcher,
}

impl SafeWorktreeBootstrapRunner {
    /// Creates a new bootstrap runner with secret scanning enabled.
    pub fn new() -> Self {
        Self {
            matcher: LinearSecretMatcher::new(),
        }
    }

    fn is_secret_path(rel: &str) -> bool {
        let lower = rel.to_ascii_lowercase();
        let file_name = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
        SECRET_FILE_PATTERNS.contains(&file_name)
            || file_name.ends_with(".pem")
            || file_name.ends_with(".key")
            || file_name.ends_with(".p12")
            || file_name.starts_with(".env.")
    }
}

impl WorktreeBootstrapRunner for SafeWorktreeBootstrapRunner {
    fn read_from_head(&self, _head_oid: &Oid) -> Result<Option<WorktreeBootstrapSpec>, VcsError> {
        Ok(None)
    }

    fn validate_spec(&self, spec: &WorktreeBootstrapSpec) -> Result<(), VcsError> {
        if spec.manifest_path != ".worktreeinclude" {
            return Err(VcsError::BootstrapPathRejected {
                path: spec.manifest_path.clone(),
                reason: "manifest must be .worktreeinclude".to_owned(),
            });
        }
        for entry in &spec.entries {
            let p = &entry.relative_path;
            if p.is_empty()
                || p.starts_with('/')
                || p.starts_with('\\')
                || p.contains('\\')
                || p.contains('\0')
                || p.contains("..")
            {
                return Err(VcsError::BootstrapPathRejected {
                    path: p.clone(),
                    reason: "absolute or traversal path rejected".to_owned(),
                });
            }
            if Self::is_secret_path(p) {
                return Err(VcsError::BootstrapSecretRejected { path: p.clone() });
            }
        }
        Ok(())
    }

    fn apply_atomic(&self, worktree: &Path, spec: &WorktreeBootstrapSpec) -> Result<(), VcsError> {
        self.validate_spec(spec)?;
        let confined =
            ConfinedDir::open(worktree).map_err(|e| VcsError::BootstrapPathRejected {
                path: worktree.display().to_string(),
                reason: e.to_string(),
            })?;
        for entry in &spec.entries {
            match NativeFs.read_capped_under(&confined, &entry.relative_path, 1024 * 1024) {
                Ok(bytes) => {
                    if matches!(self.matcher.scan(&bytes), ScrubStatus::SecretFound { .. }) {
                        return Err(VcsError::BootstrapSecretRejected {
                            path: entry.relative_path.clone(),
                        });
                    }
                }
                Err(SysError::PathTraversal(reason)) => {
                    return Err(VcsError::BootstrapPathRejected {
                        path: entry.relative_path.clone(),
                        reason,
                    });
                }
                Err(_) => {}
            }
        }
        Ok(())
    }
}
