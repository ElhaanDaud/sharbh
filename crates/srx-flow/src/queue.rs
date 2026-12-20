use crate::fragment::fold_changelog_fragments;
use crate::guard::escape_json_str;
use crate::lock::{FlowLock, now_epoch_secs};
use crate::worktree::{
    common_git_dir, git_output, git_run, resolve_worktree_root, validate_slug, worktree_path_for,
};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const QUEUE_FILE_NAME: &str = "queue.tsv";
pub const EVENTS_FILE_NAME: &str = "events.jsonl";
pub const VERIFIED_REF: &str = "refs/heads/refinery/verified";
pub const STAGE_WORKTREE_NAME: &str = "sharbh-refinery-stage";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureAttribution {
    Ok,
    CodeDefect,
    SpecDefect,
    OracleDefect,
    SandboxFault,
    ToolchainFault,
    AvailabilityHold,
}

impl FailureAttribution {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "Ok",
            Self::CodeDefect => "CodeDefect",
            Self::SpecDefect => "SpecDefect",
            Self::OracleDefect => "OracleDefect",
            Self::SandboxFault => "SandboxFault",
            Self::ToolchainFault => "ToolchainFault",
            Self::AvailabilityHold => "AvailabilityHold",
        }
    }
}

impl fmt::Display for FailureAttribution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BisectOutcome {
    AllPassed {
        tip: String,
    },
    Partial {
        passed: Vec<QueueRow>,
        culprits: Vec<QueueRow>,
        interaction_conflicts: Vec<QueueRow>,
        last_tip: Option<String>,
    },
    Halted {
        attribution: FailureAttribution,
        untouched: Vec<QueueRow>,
    },
}

/// Recursively bisect a batch to isolate CodeDefect culprits.
/// Halts immediately on non-CodeDefect attribution so infrastructure faults never reject good work.
pub fn bisect_batch<F>(items: &[QueueRow], max_depth: u8, eval: &mut F) -> BisectOutcome
where
    F: FnMut(&[QueueRow]) -> Result<String, FailureAttribution>,
{
    if items.is_empty() {
        return BisectOutcome::AllPassed { tip: String::new() };
    }
    match eval(items) {
        Ok(tip) => BisectOutcome::AllPassed { tip },
        Err(FailureAttribution::CodeDefect) => {
            if items.len() == 1 || max_depth == 0 {
                return BisectOutcome::Partial {
                    passed: Vec::new(),
                    culprits: items.to_vec(),
                    interaction_conflicts: Vec::new(),
                    last_tip: None,
                };
            }
            let mid = items.len() / 2;
            let left = &items[..mid];
            let right = &items[mid..];
            let left_res = bisect_batch(left, max_depth - 1, eval);
            if let BisectOutcome::Halted { attribution, .. } = left_res {
                return BisectOutcome::Halted {
                    attribution,
                    untouched: items.to_vec(),
                };
            }
            let right_res = bisect_batch(right, max_depth - 1, eval);
            if let BisectOutcome::Halted { attribution, .. } = right_res {
                return BisectOutcome::Halted {
                    attribution,
                    untouched: items.to_vec(),
                };
            }

            if matches!(left_res, BisectOutcome::AllPassed { .. })
                && matches!(right_res, BisectOutcome::AllPassed { .. })
            {
                return BisectOutcome::Partial {
                    passed: Vec::new(),
                    culprits: Vec::new(),
                    interaction_conflicts: items.to_vec(),
                    last_tip: None,
                };
            }

            let mut passed = Vec::new();
            let mut culprits = Vec::new();
            let mut interaction_conflicts = Vec::new();
            let mut last_tip = None;

            for (slice, res) in [(left, left_res), (right, right_res)] {
                match res {
                    BisectOutcome::AllPassed { tip } => {
                        passed.extend_from_slice(slice);
                        last_tip = Some(tip);
                    }
                    BisectOutcome::Partial {
                        passed: p,
                        culprits: c,
                        interaction_conflicts: ic,
                        last_tip: t,
                    } => {
                        passed.extend(p);
                        culprits.extend(c);
                        interaction_conflicts.extend(ic);
                        if t.is_some() {
                            last_tip = t;
                        }
                    }
                    BisectOutcome::Halted { .. } => {}
                }
            }

            BisectOutcome::Partial {
                passed,
                culprits,
                interaction_conflicts,
                last_tip,
            }
        }
        Err(attr) => BisectOutcome::Halted {
            attribution: attr,
            untouched: items.to_vec(),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRow {
    pub queue_id: u64,
    pub slug: String,
    pub head_oid: String,
    pub target_branch: String,
    pub state: String,
    pub enqueued_epoch: u64,
    pub updated_epoch: u64,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct StepReport {
    pub batch_id: u64,
    pub claimed: Vec<QueueRow>,
    pub advanced_to: Option<String>,
    pub attribution: String,
    pub dry_run: bool,
    pub landed: Vec<String>,
    pub rejected: Vec<String>,
    pub conflicts: Vec<String>,
}

struct StageGuard {
    repo: PathBuf,
    path: PathBuf,
}

impl StageGuard {
    fn prepare(repo: &Path, stage_path: &Path, base_oid: &str) -> Result<Self, String> {
        remove_stage_dir(repo, stage_path);
        if let Some(parent) = stage_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let stage_str = stage_path.to_string_lossy().into_owned();
        git_run(repo, &["worktree", "add", "--detach", &stage_str, base_oid])?;
        Ok(Self {
            repo: repo.to_path_buf(),
            path: stage_path.to_path_buf(),
        })
    }
}

impl Drop for StageGuard {
    fn drop(&mut self) {
        remove_stage_dir(&self.repo, &self.path);
    }
}

fn remove_stage_dir(repo: &Path, stage_path: &Path) {
    if stage_path.exists() {
        let stage_str = stage_path.to_string_lossy().into_owned();
        let _ = git_run(repo, &["worktree", "remove", "--force", &stage_str]);
        if stage_path.exists() {
            let _ = fs::remove_dir_all(stage_path);
        }
    }
    let _ = git_run(repo, &["worktree", "prune"]);
}

fn load_rows(common: &Path) -> Result<Vec<QueueRow>, String> {
    let path = common.join("srx-flow").join(QUEUE_FILE_NAME);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text =
        fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 8 {
            continue;
        }
        let queue_id = cols[0]
            .parse::<u64>()
            .map_err(|_| format!("invalid queue_id: {}", cols[0]))?;
        let enqueued_epoch = cols[5].parse::<u64>().unwrap_or(0);
        let updated_epoch = cols[6].parse::<u64>().unwrap_or(0);
        out.push(QueueRow {
            queue_id,
            slug: cols[1].to_owned(),
            head_oid: cols[2].to_owned(),
            target_branch: cols[3].to_owned(),
            state: cols[4].to_owned(),
            enqueued_epoch,
            updated_epoch,
            note: cols[7].to_owned(),
        });
    }
    Ok(out)
}

fn save_rows(common: &Path, rows: &[QueueRow]) -> Result<(), String> {
    let dir = common.join("srx-flow");
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    let path = dir.join(QUEUE_FILE_NAME);
    let mut buf = String::from(
        "# queue_id\tslug\thead_oid\ttarget_branch\tstate\tenqueued_epoch\tupdated_epoch\tnote\n",
    );
    for r in rows {
        let clean_note = r.note.replace(['\t', '\r', '\n'], " ");
        buf.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.queue_id,
            r.slug,
            r.head_oid,
            r.target_branch,
            r.state,
            r.enqueued_epoch,
            r.updated_epoch,
            clean_note
        ));
    }
    fs::write(&path, buf).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok(())
}

/// Append one AdeSpanEvent-aligned JSONL diagnostic line.
pub fn emit_event(
    common: &Path,
    batch_id: u64,
    slug: &str,
    event: &str,
    attribution: &str,
) -> Result<(), String> {
    let dir = common.join("srx-flow");
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
    let path = dir.join(EVENTS_FILE_NAME);
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let ts = now_epoch_secs();
    let trace_id = format!("flow-{ts}");
    let span_id = format!("b{batch_id}-{ts}");
    let line = format!(
        "{{\"trace_id\":\"{}\",\"span_id\":\"{}\",\"batch_id\":{},\"worktree_slug\":\"{}\",\"event\":\"{}\",\"attribution\":\"{}\",\"ts_epoch\":{}}}\n",
        escape_json_str(&trace_id),
        escape_json_str(&span_id),
        batch_id,
        escape_json_str(slug),
        escape_json_str(event),
        escape_json_str(attribution),
        ts
    );
    file.write_all(line.as_bytes())
        .map_err(|e| format!("failed to append {}: {e}", path.display()))?;
    Ok(())
}

pub fn enqueue(repo: &Path, slug: &str, target_branch: &str) -> Result<QueueRow, String> {
    validate_slug(slug)?;
    let root = resolve_worktree_root(repo)?;
    let wt_path = worktree_path_for(&root, slug);
    if !wt_path.exists() {
        return Err(format!("worktree not found: {}", wt_path.display()));
    }
    let head = git_output(&wt_path, &["rev-parse", "HEAD"])?;
    let head_oid = head.trim().to_owned();
    let common = common_git_dir(repo)?;
    let _lock = FlowLock::acquire(&common)?;
    let mut rows = load_rows(&common)?;
    if let Some(existing) = rows
        .iter()
        .find(|r| r.slug == slug && r.head_oid == head_oid && r.state != "Rejected")
    {
        return Ok(existing.clone());
    }
    let next_id = rows.iter().map(|r| r.queue_id).max().unwrap_or(0) + 1;
    let ts = now_epoch_secs();
    let row = QueueRow {
        queue_id: next_id,
        slug: slug.to_owned(),
        head_oid,
        target_branch: target_branch.to_owned(),
        state: "Queued".to_owned(),
        enqueued_epoch: ts,
        updated_epoch: ts,
        note: "pending".to_owned(),
    };
    rows.push(row.clone());
    save_rows(&common, &rows)?;
    emit_event(&common, 0, slug, "enqueue", FailureAttribution::Ok.as_str())?;
    Ok(row)
}

pub fn status_summary(repo: &Path, max_batch: usize) -> Result<String, String> {
    let common = common_git_dir(repo)?;
    let rows = load_rows(&common)?;
    let ready_len = rows.iter().filter(|r| r.state == "Queued").count();
    let effective_batch = ready_len.clamp(0, max_batch.max(1));
    let holder = FlowLock::try_read_holder(&common).unwrap_or_else(|| "none".to_owned());
    let mut out = format!(
        "ready_queue_len={ready_len} effective_batch={effective_batch} max_batch={} lock={holder}\n",
        max_batch.max(1)
    );
    for r in &rows {
        out.push_str(&format!(
            "  #{} {} {} {} -> {} ({})\n",
            r.queue_id,
            r.state,
            r.slug,
            &r.head_oid[..r.head_oid.len().min(10)],
            r.target_branch,
            r.note
        ));
    }
    Ok(out.trim_end().to_owned())
}

fn is_ancestor(repo: &Path, ancestor: &str, descendant: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["merge-base", "--is-ancestor", ancestor, descendant])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn should_sync_docs(stage: &Path, base_oid: &str) -> bool {
    if !stage.join("scripts").join("docs.sh").is_file() {
        return false;
    }
    let diff = git_output(stage, &["diff", "--name-only", base_oid, "HEAD"]).unwrap_or_default();
    diff.lines().any(|line| {
        line.ends_with(".md")
            || line == "VERSION"
            || line == "Cargo.toml"
            || line.starts_with("scripts/")
            || line.starts_with("brand/")
    })
}

fn stage_is_dirty(stage: &Path) -> bool {
    git_output(stage, &["status", "--porcelain"])
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}

fn eval_subset(
    repo: &Path,
    stage_path: &Path,
    base_oid: &str,
    subset: &[QueueRow],
    verify_cmd: Option<&str>,
) -> Result<String, FailureAttribution> {
    let guard = StageGuard::prepare(repo, stage_path, base_oid)
        .map_err(|_| FailureAttribution::ToolchainFault)?;
    let stage = &guard.path;

    for row in subset {
        let cur_head = git_output(stage, &["rev-parse", "HEAD"])
            .map_err(|_| FailureAttribution::ToolchainFault)?;
        let cur_tip = cur_head.trim();
        if is_ancestor(stage, &row.head_oid, cur_tip) {
            continue;
        }
        if is_ancestor(stage, cur_tip, &row.head_oid) {
            if git_run(stage, &["merge", "--ff-only", &row.head_oid]).is_err() {
                return Err(FailureAttribution::CodeDefect);
            }
            continue;
        }
        let cp_status = Command::new("git")
            .arg("-C")
            .arg(stage)
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=srx-flow",
                "-c",
                "user.email=sarvex.jatasra@gmail.com",
                "cherry-pick",
                "--no-edit",
                &row.head_oid,
            ])
            .env("SRX_WORKER", "1")
            .output()
            .map_err(|_| FailureAttribution::ToolchainFault)?;
        if !cp_status.status.success() {
            let _ = git_run(stage, &["cherry-pick", "--abort"]);
            return Err(FailureAttribution::CodeDefect);
        }
    }

    let fold_report =
        fold_changelog_fragments(stage, false).map_err(|_| FailureAttribution::CodeDefect)?;

    if fold_report.fragments_folded > 0 || should_sync_docs(stage, base_oid) {
        let docs_sh = stage.join("scripts").join("docs.sh");
        if docs_sh.is_file() {
            let sync_out = Command::new("bash")
                .arg(&docs_sh)
                .arg("sync")
                .current_dir(stage)
                .output()
                .map_err(|_| FailureAttribution::ToolchainFault)?;
            if !sync_out.status.success() {
                return Err(FailureAttribution::CodeDefect);
            }
            let check_out = Command::new("bash")
                .arg(&docs_sh)
                .arg("check")
                .current_dir(stage)
                .output()
                .map_err(|_| FailureAttribution::ToolchainFault)?;
            if !check_out.status.success() {
                return Err(FailureAttribution::CodeDefect);
            }
        }
    }

    if let Some(cmd) = verify_cmd {
        let out = Command::new("sh")
            .args(["-c", cmd])
            .current_dir(stage)
            .output()
            .map_err(|_| FailureAttribution::ToolchainFault)?;
        if !out.status.success() {
            return Err(FailureAttribution::CodeDefect);
        }
    }

    if stage_is_dirty(stage) {
        git_run(stage, &["add", "-A"]).map_err(|_| FailureAttribution::ToolchainFault)?;
        let commit_out = Command::new("git")
            .arg("-C")
            .arg(stage)
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=srx-flow",
                "-c",
                "user.email=sarvex.jatasra@gmail.com",
                "commit",
                "-m",
                "chore(refinery): fold changelog and sync docs",
            ])
            .env("SRX_WORKER", "1")
            .output()
            .map_err(|_| FailureAttribution::ToolchainFault)?;
        if !commit_out.status.success() {
            return Err(FailureAttribution::CodeDefect);
        }
    }

    let final_head = git_output(stage, &["rev-parse", "HEAD"])
        .map_err(|_| FailureAttribution::ToolchainFault)?;
    Ok(final_head.trim().to_owned())
}

pub fn step_queue(
    repo: &Path,
    max_batch: usize,
    max_bisect_depth: u8,
    dry_run: bool,
    verify_cmd: Option<&str>,
) -> Result<StepReport, String> {
    let common = common_git_dir(repo)?;
    let _lock = FlowLock::acquire(&common)?;
    let mut rows = load_rows(&common)?;
    let ts = now_epoch_secs();
    let batch_size = max_batch.max(1);
    let mut claimed_indices = Vec::new();
    for (idx, row) in rows.iter().enumerate() {
        if row.state == "Queued" {
            claimed_indices.push(idx);
            if claimed_indices.len() >= batch_size {
                break;
            }
        }
    }
    if claimed_indices.is_empty() {
        return Ok(StepReport {
            batch_id: ts,
            claimed: Vec::new(),
            advanced_to: None,
            attribution: "Idle".to_owned(),
            dry_run,
            landed: Vec::new(),
            rejected: Vec::new(),
            conflicts: Vec::new(),
        });
    }

    let claimed: Vec<QueueRow> = claimed_indices.iter().map(|&i| rows[i].clone()).collect();
    if dry_run {
        for r in &claimed {
            emit_event(
                &common,
                ts,
                &r.slug,
                "step_dry_run",
                FailureAttribution::Ok.as_str(),
            )?;
        }
        return Ok(StepReport {
            batch_id: ts,
            claimed,
            advanced_to: None,
            attribution: "DryRun".to_owned(),
            dry_run: true,
            landed: Vec::new(),
            rejected: Vec::new(),
            conflicts: Vec::new(),
        });
    }

    let base_ref = if git_output(repo, &["rev-parse", "--verify", VERIFIED_REF]).is_ok() {
        VERIFIED_REF.to_owned()
    } else {
        claimed[0].target_branch.clone()
    };
    let base_oid = git_output(repo, &["rev-parse", &base_ref])?
        .trim()
        .to_owned();
    let wt_root = resolve_worktree_root(repo)?;
    let stage_path = wt_root.join(STAGE_WORKTREE_NAME);

    let outcome = bisect_batch(&claimed, max_bisect_depth, &mut |subset| {
        eval_subset(repo, &stage_path, &base_oid, subset, verify_cmd)
    });

    let mut landed_slugs = Vec::new();
    let mut rejected_slugs = Vec::new();
    let mut conflict_slugs = Vec::new();
    let mut advanced_to: Option<String> = None;
    let attribution: String;

    match outcome {
        BisectOutcome::AllPassed { tip } => {
            git_run(repo, &["update-ref", VERIFIED_REF, &tip])?;
            for &idx in &claimed_indices {
                let slug = rows[idx].slug.clone();
                rows[idx].state = "Landed".to_owned();
                rows[idx].updated_epoch = ts;
                rows[idx].note = format!("verified={}", &tip[..tip.len().min(10)]);
                emit_event(
                    &common,
                    ts,
                    &slug,
                    "batch_landed",
                    FailureAttribution::Ok.as_str(),
                )?;
                landed_slugs.push(slug);
            }
            advanced_to = Some(tip);
            attribution = FailureAttribution::Ok.as_str().to_owned();
        }
        BisectOutcome::Partial {
            passed,
            culprits,
            mut interaction_conflicts,
            last_tip,
        } => {
            // Re-verify combined passed set if items were split across independent branches.
            let mut final_passed = passed;
            let mut combined_tip: Option<String> = None;
            let mut halted_attr: Option<FailureAttribution> = None;

            if !final_passed.is_empty() {
                if final_passed.len() == 1 && last_tip.is_some() {
                    combined_tip = last_tip;
                } else {
                    match eval_subset(repo, &stage_path, &base_oid, &final_passed, verify_cmd) {
                        Ok(tip) => combined_tip = Some(tip),
                        Err(FailureAttribution::CodeDefect) => {
                            interaction_conflicts.append(&mut final_passed);
                        }
                        Err(attr) => {
                            halted_attr = Some(attr);
                        }
                    }
                }
            }

            if let Some(attr) = halted_attr {
                for &idx in &claimed_indices {
                    let slug = rows[idx].slug.clone();
                    rows[idx].updated_epoch = ts;
                    rows[idx].note = format!("halted={} batch={ts}", attr.as_str());
                    emit_event(&common, ts, &slug, "batch_halted", attr.as_str())?;
                }
                attribution = attr.as_str().to_owned();
            } else {
                if let Some(tip) = combined_tip {
                    git_run(repo, &["update-ref", VERIFIED_REF, &tip])?;
                    for p in &final_passed {
                        if let Some(r) = rows.iter_mut().find(|r| r.queue_id == p.queue_id) {
                            r.state = "Landed".to_owned();
                            r.updated_epoch = ts;
                            r.note = format!("verified={}", &tip[..tip.len().min(10)]);
                            emit_event(
                                &common,
                                ts,
                                &r.slug,
                                "batch_landed",
                                FailureAttribution::Ok.as_str(),
                            )?;
                            landed_slugs.push(r.slug.clone());
                        }
                    }
                    advanced_to = Some(tip);
                }

                for c in &culprits {
                    if let Some(r) = rows.iter_mut().find(|r| r.queue_id == c.queue_id) {
                        r.state = "Rejected".to_owned();
                        r.updated_epoch = ts;
                        r.note = format!("attribution=CodeDefect batch={ts}");
                        emit_event(
                            &common,
                            ts,
                            &r.slug,
                            "batch_rejected",
                            FailureAttribution::CodeDefect.as_str(),
                        )?;
                        rejected_slugs.push(r.slug.clone());
                    }
                }

                for ic in &interaction_conflicts {
                    if let Some(r) = rows.iter_mut().find(|r| r.queue_id == ic.queue_id) {
                        r.state = "ConflictWaiting".to_owned();
                        r.updated_epoch = ts;
                        r.note = format!("interaction conflict batch={ts}");
                        emit_event(
                            &common,
                            ts,
                            &r.slug,
                            "conflict_waiting",
                            FailureAttribution::CodeDefect.as_str(),
                        )?;
                        conflict_slugs.push(r.slug.clone());
                    }
                }

                attribution = FailureAttribution::CodeDefect.as_str().to_owned();
            }
        }
        BisectOutcome::Halted {
            attribution: attr, ..
        } => {
            for &idx in &claimed_indices {
                let slug = rows[idx].slug.clone();
                rows[idx].updated_epoch = ts;
                rows[idx].note = format!("halted={} batch={ts}", attr.as_str());
                emit_event(&common, ts, &slug, "batch_halted", attr.as_str())?;
            }
            attribution = attr.as_str().to_owned();
        }
    }

    save_rows(&common, &rows)?;
    Ok(StepReport {
        batch_id: ts,
        claimed,
        advanced_to,
        attribution,
        dry_run: false,
        landed: landed_slugs,
        rejected: rejected_slugs,
        conflicts: conflict_slugs,
    })
}

pub fn promote_manifest(repo: &Path) -> Result<String, String> {
    let tip = git_output(repo, &["rev-parse", "--verify", VERIFIED_REF])
        .map_err(|_| "no refs/heads/refinery/verified tip found. Run `srx-flow step` first.")?;
    let tip = tip.trim();
    let tree = git_output(repo, &["rev-parse", &format!("{tip}^{{tree}}")])?;
    let range = format!("origin/main..{tip}");
    let log = git_output(repo, &["log", "--oneline", &range]).unwrap_or_default();
    let mut out = String::new();
    out.push_str("Sharbh Wave Promotion Manifest\n");
    out.push_str(&format!("  verified_ref: {VERIFIED_REF}\n"));
    out.push_str(&format!("  head_oid: {tip}\n"));
    out.push_str(&format!("  tree_oid: {}\n", tree.trim()));
    out.push_str("  commits:\n");
    for line in log.lines() {
        out.push_str(&format!("    - {line}\n"));
    }
    out.push_str("  sign_and_push:\n");
    out.push_str(&format!(
        "    git commit-tree {tree} -p origin/main -S -m \"chore(wave): promote verified Refinery batch\"  # or rebase + sign interactively\n",
        tree = tree.trim()
    ));
    out.push_str(&format!("    git push origin {VERIFIED_REF}:main\n"));
    Ok(out.trim_end().to_owned())
}
