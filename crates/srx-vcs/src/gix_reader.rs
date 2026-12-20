//! Read-only VCS backend that uses `gix` for SHA-1 `files` and hardened `git` for SHA-256 or `reftable`.

use crate::audit::{ConfigAudit, ConfigAuditReport};
use crate::blame::{AiBlameStore, compute_patch_hash, extract_change_id_from_message};
use crate::runner::{
    DEFAULT_MAX_STDOUT_BYTES, HardenedGitRunner, RetryPolicy, oid_to_hex, parse_oid_hex,
    retry_on_sharing_violation, stderr_tail, validate_ref_name,
};
use crate::schema::validate_canonical_oid;
use crate::{AiBlameSpan, RefBackend, VcsError, VcsReader};
use srx_proto::{Oid, RepoHashAlgo};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Lock-free repository reader that uses isolated `gix` reads and hardened `git` fallbacks.
pub struct GixVcsReader {
    repo_root: PathBuf,
    algo: RepoHashAlgo,
    ref_backend: RefBackend,
    use_gix: bool,
    runner: HardenedGitRunner,
    blame_store: Option<Arc<dyn AiBlameStore>>,
}

impl GixVcsReader {
    /// Opens a repository reader after it audits repository-local `.git/config`.
    pub fn open(repo_root: &Path) -> Result<Self, VcsError> {
        let audit = ConfigAudit::audit_repo(repo_root)?;
        ConfigAudit::enforce_clean(&audit)?;

        let runner = HardenedGitRunner::new();
        let algo = probe_repo_algo(&runner, repo_root)?;
        let ref_backend = probe_ref_backend(&runner, repo_root)?;
        let use_gix = algo == RepoHashAlgo::Sha1 && ref_backend == RefBackend::Files;

        if use_gix {
            let _repo = gix::open_opts(repo_root, gix::open::Options::isolated())
                .map_err(|e| VcsError::Io(e.to_string()))?;
        }

        Ok(Self {
            repo_root: repo_root.to_path_buf(),
            algo,
            ref_backend,
            use_gix,
            runner,
            blame_store: None,
        })
    }

    /// Attaches an [`AiBlameStore`] for rebase-stable `blame_ai` lookups (`VCS-05`).
    pub fn with_blame_store(mut self, store: Arc<dyn AiBlameStore>) -> Self {
        self.blame_store = Some(store);
        self
    }

    /// Overrides the retry policy for transient sharing violations (`VCS-10`).
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.runner = self.runner.with_retry_policy(policy);
        self
    }

    /// Runs the static `.git/config` audit against this repository (`VCS-02`).
    pub fn audit_repo_config(&self) -> Result<ConfigAuditReport, VcsError> {
        ConfigAudit::audit_repo(&self.repo_root)
    }

    fn open_gix(&self) -> Result<gix::Repository, VcsError> {
        gix::open_opts(&self.repo_root, gix::open::Options::isolated())
            .map_err(|e| VcsError::Io(e.to_string()))
    }

    fn check_oid_algo(&self, oid: &Oid) -> Result<(), VcsError> {
        validate_canonical_oid(oid)?;
        if oid.algo != self.algo {
            return Err(VcsError::HashAlgoMismatch {
                expected: self.algo,
                found: oid.algo,
            });
        }
        Ok(())
    }
}

impl VcsReader for GixVcsReader {
    fn repo_algo(&self) -> Result<RepoHashAlgo, VcsError> {
        Ok(self.algo)
    }

    fn ref_backend(&self) -> Result<RefBackend, VcsError> {
        Ok(self.ref_backend)
    }

    fn resolve_ref(&self, ref_name: &str) -> Result<Option<Oid>, VcsError> {
        if ref_name != "HEAD" {
            validate_ref_name(ref_name, "ref_name")?;
        }
        if self.use_gix {
            let policy = self.runner.retry_policy();
            return retry_on_sharing_violation(policy, |_| {
                let repo = self.open_gix()?;
                let id = if ref_name == "HEAD" {
                    let head = repo.head().map_err(|e| VcsError::Io(e.to_string()))?;
                    if head.is_unborn() {
                        return Ok(None);
                    }
                    Some(
                        head.id()
                            .ok_or_else(|| VcsError::Io("HEAD resolved to empty id".to_owned()))?
                            .detach(),
                    )
                } else {
                    match repo
                        .try_find_reference(ref_name)
                        .map_err(|e| VcsError::Io(e.to_string()))?
                    {
                        Some(reference) => Some(
                            reference
                                .into_fully_peeled_id()
                                .map_err(|e| VcsError::Io(e.to_string()))?
                                .detach(),
                        ),
                        None => None,
                    }
                };
                let Some(oid) = id else {
                    return Ok(None);
                };
                Oid::from_slice(self.algo, oid.as_bytes())
                    .map(Some)
                    .ok_or_else(|| VcsError::Io("invalid OID length from gix".to_owned()))
            });
        }

        if ref_name == "HEAD" {
            let (code, stdout, stderr) = self.runner.run_status(
                &self.repo_root,
                &["rev-parse", "--verify", "--quiet", "HEAD"],
                &[],
            )?;
            if code != 0 {
                let err = stderr_tail(&stderr).to_ascii_lowercase();
                if err.is_empty() || err.contains("needed a single revision") {
                    return Ok(None);
                }
                return Err(VcsError::SubprocessFailed {
                    exit_code: code,
                    stderr_tail: stderr_tail(&stderr),
                });
            }
            let hex = String::from_utf8_lossy(&stdout).trim().to_owned();
            if hex.is_empty() {
                return Ok(None);
            }
            let oid = parse_oid_hex(&hex)?;
            self.check_oid_algo(&oid)?;
            return Ok(Some(oid));
        }

        // Match exact refname and peel annotated tags to align with gix behavior.
        let out = self.runner.run_utf8(
            &self.repo_root,
            &[
                "for-each-ref",
                "--format=%(refname) %(if)%(*objectname)%(then)%(*objectname)%(else)%(objectname)%(end)",
                "--",
                ref_name,
            ],
            &[],
        )?;
        for line in out.lines() {
            if let Some((found_name, oid_hex)) = line.trim().split_once(' ')
                && found_name == ref_name
            {
                let oid = parse_oid_hex(oid_hex.trim())?;
                self.check_oid_algo(&oid)?;
                return Ok(Some(oid));
            }
        }
        Ok(None)
    }

    fn read_blob(&self, oid: &Oid, max_bytes: usize) -> Result<Vec<u8>, VcsError> {
        self.check_oid_algo(oid)?;
        if self.use_gix {
            let policy = self.runner.retry_policy();
            return retry_on_sharing_violation(policy, |_| {
                let repo = self.open_gix()?;
                let gix_id = gix::ObjectId::try_from(oid.as_bytes())
                    .map_err(|e| VcsError::Io(format!("invalid OID: {e}")))?;
                let header = repo
                    .find_header(gix_id)
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                if header.size() > max_bytes as u64 {
                    return Err(VcsError::Io(format!(
                        "blob length {} exceeds limit {max_bytes}",
                        header.size()
                    )));
                }
                let obj = repo
                    .find_object(gix_id)
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                let blob = obj
                    .try_into_blob()
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                if blob.data.len() > max_bytes {
                    return Err(VcsError::Io(format!(
                        "blob length {} exceeds limit {max_bytes}",
                        blob.data.len()
                    )));
                }
                Ok(blob.data.to_vec())
            });
        }

        let hex = oid_to_hex(oid);
        let size_str = self
            .runner
            .run_utf8(&self.repo_root, &["cat-file", "-s", &hex], &[])?;
        let size: u64 = size_str
            .parse()
            .map_err(|_| VcsError::Io(format!("invalid blob size '{size_str}'")))?;
        if size > max_bytes as u64 {
            return Err(VcsError::Io(format!(
                "blob length {size} exceeds limit {max_bytes}"
            )));
        }
        let runner = if max_bytes > DEFAULT_MAX_STDOUT_BYTES {
            self.runner.clone().with_max_stdout_bytes(max_bytes)
        } else {
            self.runner.clone()
        };
        runner.run(&self.repo_root, &["cat-file", "blob", &hex], &[])
    }

    fn diff_trees(&self, base: &Oid, head: &Oid) -> Result<Vec<u8>, VcsError> {
        self.check_oid_algo(base)?;
        self.check_oid_algo(head)?;
        let base_hex = oid_to_hex(base);
        let head_hex = oid_to_hex(head);
        self.runner.run(
            &self.repo_root,
            &[
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                &base_hex,
                &head_hex,
                "--",
            ],
            &[],
        )
    }

    fn blame_ai(&self, path: &str, commit: &Oid) -> Result<Vec<AiBlameSpan>, VcsError> {
        self.check_oid_algo(commit)?;
        let Some(store) = &self.blame_store else {
            return Ok(Vec::new());
        };
        let direct = store.lookup_by_commit(path, commit)?;
        if !direct.is_empty() {
            return Ok(direct);
        }

        let hex = oid_to_hex(commit);
        let (code, msg_bytes, _) = self.runner.run_status(
            &self.repo_root,
            &["log", "-1", "--format=%B", &hex, "--"],
            &[],
        )?;
        if code == 0 {
            let msg = String::from_utf8_lossy(&msg_bytes);
            if let Some(change_id) = extract_change_id_from_message(&msg) {
                let by_change = store.lookup_by_change_id(path, &change_id)?;
                if !by_change.is_empty() {
                    return Ok(by_change);
                }
            }
        }

        let (show_code, diff_bytes, _) = self.runner.run_status(
            &self.repo_root,
            &[
                "--literal-pathspecs",
                "show",
                "--no-ext-diff",
                "--no-textconv",
                "--format=",
                &hex,
                "--",
                path,
            ],
            &[],
        )?;
        if show_code == 0 && !diff_bytes.is_empty() {
            let patch_hash = compute_patch_hash(&diff_bytes);
            let by_patch = store.lookup_by_patch_hash(path, &patch_hash)?;
            if !by_patch.is_empty() {
                return Ok(by_patch);
            }
        }
        Ok(Vec::new())
    }
}

pub(crate) fn probe_repo_algo(
    runner: &HardenedGitRunner,
    repo_root: &Path,
) -> Result<RepoHashAlgo, VcsError> {
    let (code, stdout, stderr) =
        runner.run_status(repo_root, &["rev-parse", "--show-object-format"], &[])?;
    if code != 0 {
        let err = stderr_tail(&stderr);
        let lower = err.to_ascii_lowercase();
        if lower.contains("unrecognized") || lower.contains("unknown option") {
            return Ok(RepoHashAlgo::Sha1);
        }
        return Err(VcsError::SubprocessFailed {
            exit_code: code,
            stderr_tail: err,
        });
    }
    let fmt = String::from_utf8_lossy(&stdout);
    if fmt.trim().eq_ignore_ascii_case("sha256") {
        Ok(RepoHashAlgo::Sha256)
    } else {
        Ok(RepoHashAlgo::Sha1)
    }
}

pub(crate) fn probe_ref_backend(
    runner: &HardenedGitRunner,
    repo_root: &Path,
) -> Result<RefBackend, VcsError> {
    let (code, stdout, stderr) =
        runner.run_status(repo_root, &["rev-parse", "--show-ref-format"], &[])?;
    if code != 0 {
        let err = stderr_tail(&stderr);
        let lower = err.to_ascii_lowercase();
        if lower.contains("unrecognized") || lower.contains("unknown option") {
            return Ok(RefBackend::Files);
        }
        return Err(VcsError::SubprocessFailed {
            exit_code: code,
            stderr_tail: err,
        });
    }
    let fmt = String::from_utf8_lossy(&stdout);
    if fmt.trim().eq_ignore_ascii_case("reftable") {
        Ok(RefBackend::Reftable)
    } else {
        Ok(RefBackend::Files)
    }
}
