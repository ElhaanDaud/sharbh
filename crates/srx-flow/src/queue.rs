use crate::guard::escape_json_str;
use crate::lock::{FlowLock, now_epoch_secs};
use crate::worktree::{
    common_git_dir, git_output, git_run, resolve_worktree_root, validate_slug, worktree_path_for,
};
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

pub const QUEUE_FILE_NAME: &str = "queue.tsv";
pub const EVENTS_FILE_NAME: &str = "events.jsonl";
pub const VERIFIED_REF: &str = "refs/heads/refinery/verified";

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
    emit_event(&common, 0, slug, "enqueue", "ok")?;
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

pub fn step_queue(repo: &Path, max_batch: usize, dry_run: bool) -> Result<StepReport, String> {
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
        });
    }

    let claimed: Vec<QueueRow> = claimed_indices.iter().map(|&i| rows[i].clone()).collect();
    if dry_run {
        for r in &claimed {
            emit_event(&common, ts, &r.slug, "step_dry_run", "ok")?;
        }
        return Ok(StepReport {
            batch_id: ts,
            claimed,
            advanced_to: None,
            attribution: "DryRun".to_owned(),
            dry_run: true,
        });
    }

    // Resolve current base tip (refinery/verified if present, else target branch of first item).
    let base_ref = if git_output(repo, &["rev-parse", "--verify", VERIFIED_REF]).is_ok() {
        VERIFIED_REF.to_owned()
    } else {
        claimed[0].target_branch.clone()
    };
    let base_oid = git_output(repo, &["rev-parse", &base_ref])?
        .trim()
        .to_owned();

    // Verify fast-forward ancestry for single-item landing into refinery/verified.
    let mut tip = base_oid;
    let mut all_ok = true;
    for &idx in &claimed_indices {
        let head = rows[idx].head_oid.clone();
        let slug = rows[idx].slug.clone();
        let ff_ok = Command::new("git")
            .args([
                "-C",
                &repo.to_string_lossy(),
                "merge-base",
                "--is-ancestor",
                &tip,
                &head,
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ff_ok {
            rows[idx].state = "ReadyToLand".to_owned();
            rows[idx].updated_epoch = ts;
            rows[idx].note = format!("batch={ts}");
            tip = head;
            emit_event(&common, ts, &slug, "batch_ready", "ok")?;
        } else {
            rows[idx].state = "ConflictWaiting".to_owned();
            rows[idx].updated_epoch = ts;
            rows[idx].note = "rebase onto refinery/verified required".to_owned();
            emit_event(&common, ts, &slug, "conflict_waiting", "CodeDefect")?;
            all_ok = false;
        }
    }

    let advanced_to = if all_ok {
        git_run(repo, &["update-ref", VERIFIED_REF, &tip])?;
        for &idx in &claimed_indices {
            rows[idx].state = "Landed".to_owned();
            rows[idx].note = format!("verified={}", &tip[..tip.len().min(10)]);
        }
        Some(tip)
    } else {
        None
    };

    save_rows(&common, &rows)?;
    Ok(StepReport {
        batch_id: ts,
        claimed,
        advanced_to,
        attribution: if all_ok { "Ok" } else { "CodeDefect" }.to_owned(),
        dry_run: false,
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
