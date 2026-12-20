use srx_flow::guard::{
    GuardDecision, check_commit_env_with, escape_json_str, eval_hook_guard, format_guard_output,
};
use srx_flow::lock::FlowLock;
use srx_flow::queue::{EVENTS_FILE_NAME, VERIFIED_REF, status_summary, step_queue};
use srx_flow::worktree::{
    META_FILE_NAME, cleanup_worktree, common_git_dir, list_worktrees, start_worktree,
    sweep_worktrees, validate_slug, validate_worktree_root,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempGitFixture {
    base: PathBuf,
    repo: PathBuf,
    wt_root: PathBuf,
}

impl TempGitFixture {
    fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        // Test fixture uses CARGO_TARGET_TMPDIR or OS temp outside SRX_WORKTREE_ROOT check.
        let base =
            std::env::temp_dir().join(format!("srx-flow-unit-{name}-{}", std::process::id()));
        if base.exists() {
            fs::remove_dir_all(&base)?;
        }
        let repo = base.join("repo");
        let wt_root = base.join("persistent-wt");
        fs::create_dir_all(&repo)?;
        fs::create_dir_all(&wt_root)?;
        let f = Self {
            base,
            repo,
            wt_root,
        };
        f.git(&["init", "-b", "main"])?;
        f.git(&["config", "user.name", "Sarvex"])?;
        f.git(&["config", "user.email", "sarvex.jatasra@gmail.com"])?;
        f.git(&["config", "commit.gpgsign", "false"])?;
        fs::write(f.repo.join("README.md"), "# Test\n")?;
        f.git(&["add", "README.md"])?;
        f.git(&["commit", "-m", "chore: initial"])?;
        Ok(f)
    }

    fn git(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.repo)
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }
}

impl Drop for TempGitFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn slug_and_root_validation() {
    assert!(validate_slug("alpha-1").is_ok());
    assert!(validate_slug("a").is_ok());
    assert!(validate_slug("Upper").is_err());
    assert!(validate_slug("-lead").is_err());
    assert!(validate_slug("trail-").is_err());
    assert!(validate_slug("bad/slash").is_err());
    assert!(validate_worktree_root(Path::new("/tmp/foo")).is_err());
    assert!(validate_worktree_root(Path::new("/private/tmp/bar")).is_err());
    assert!(validate_worktree_root(Path::new("/Users/sarvex/Knowledge/worktrees")).is_ok());
}

#[test]
fn json_escaping_and_hook_guard_format() {
    let raw = "quote \"here\"\nline\\end\tctrl\u{07}";
    let escaped = escape_json_str(raw);
    assert!(escaped.contains("\\\"here\\\""));
    assert!(escaped.contains("\\n"));
    assert!(escaped.contains("\\\\"));
    assert!(escaped.contains("\\t"));
    assert!(escaped.contains("\\u0007"));

    let deny = GuardDecision::Deny {
        reason: "blocked \"path\"".to_owned(),
    };
    let (code_ag, out_ag) = format_guard_output("antigravity", &deny);
    assert_eq!(code_ag, 0);
    assert_eq!(
        out_ag,
        "{\"decision\":\"deny\",\"reason\":\"blocked \\\"path\\\"\"}"
    );
    let (code_gen, out_gen) = format_guard_output("generic", &deny);
    assert_eq!(code_gen, 2);
    assert!(out_gen.starts_with("DENY:"));
}

#[test]
fn flow_lock_keeps_file_and_writes_holder() -> TestResult {
    let fix = TempGitFixture::new("lock")?;
    let common = common_git_dir(&fix.repo)?;
    let lock_file = common.join("srx-flow").join("refinery.lock");
    {
        let _guard = FlowLock::acquire(&common)?;
        assert!(lock_file.is_file());
        let holder = FlowLock::try_read_holder(&common).ok_or("missing holder")?;
        assert!(holder.contains("pid="));
    }
    // Lock file must remain intact after drop (never unlinked).
    assert!(lock_file.is_file());
    let holder_after = FlowLock::try_read_holder(&common).ok_or("missing holder after drop")?;
    assert!(holder_after.contains("released_epoch="));
    Ok(())
}

#[test]
fn commit_env_guard_blocks_identity_override_and_allows_xdg() -> TestResult {
    let fix = TempGitFixture::new("env")?;
    let mut env_ok = HashMap::new();
    env_ok.insert("XDG_CONFIG_HOME", "/custom/xdg");
    env_ok.insert("GIT_CONFIG_NOSYSTEM", "1");
    env_ok.insert("GIT_CONFIG_GLOBAL", "/dev/null");
    env_ok.insert("GIT_AUTHOR_NAME", "Sarvex");
    env_ok.insert("GIT_AUTHOR_EMAIL", "sarvex.jatasra@gmail.com");
    assert!(
        check_commit_env_with(&fix.repo, false, |k| env_ok.get(k).map(|s| (*s).to_owned())).is_ok()
    );

    let mut env_bad = HashMap::new();
    env_bad.insert("GIT_AUTHOR_EMAIL", "spoof@evil.test");
    assert!(
        check_commit_env_with(&fix.repo, false, |k| env_bad
            .get(k)
            .map(|s| (*s).to_owned()))
        .is_err()
    );

    let mut env_cfg = HashMap::new();
    env_cfg.insert("GIT_CONFIG_PARAMETERS", "'user.email=spoof@evil.test'");
    assert!(
        check_commit_env_with(&fix.repo, false, |k| env_cfg
            .get(k)
            .map(|s| (*s).to_owned()))
        .is_err()
    );

    let mut env_cnt = HashMap::new();
    env_cnt.insert("GIT_CONFIG_COUNT", "1");
    env_cnt.insert("GIT_CONFIG_KEY_0", "core.hooksPath");
    assert!(
        check_commit_env_with(&fix.repo, false, |k| env_cnt
            .get(k)
            .map(|s| (*s).to_owned()))
        .is_err()
    );
    Ok(())
}

#[test]
fn hook_guard_blocks_foreign_worktree_owner() -> TestResult {
    let fix = TempGitFixture::new("guard")?;
    let wt = fix.base.join("wt-owned");
    fs::create_dir_all(&wt)?;
    fs::write(wt.join(META_FILE_NAME), "slug=owned\nowner=session-a\n")?;
    let file_in_wt = wt.join("file.rs");
    fs::write(&file_in_wt, "fn main() {}\n")?;

    let deny = eval_hook_guard(&fix.repo, Some(&file_in_wt), Some("session-b"), false);
    assert!(matches!(deny, GuardDecision::Deny { .. }));
    let allow = eval_hook_guard(&fix.repo, Some(&file_in_wt), Some("session-a"), false);
    assert_eq!(allow, GuardDecision::Allow);
    Ok(())
}

#[test]
fn worktree_lifecycle_and_refinery_queue_roundtrip() -> TestResult {
    let fix = TempGitFixture::new("queue")?;
    // Use a non-/tmp path test? Skip start_worktree's /tmp guard only by checking via helper:
    // Here temp_dir() on macOS is /var/folders/... which is allowed (not /tmp or /private/tmp).
    let wt_root_str = fix.wt_root.to_string_lossy().into_owned();
    if wt_root_str.starts_with("/tmp") || wt_root_str.starts_with("/private/tmp") {
        return Ok(());
    }
    // Note: unsafe not allowed; test APIs using SRX_WORKTREE_ROOT via direct env only in child or set_var is unsafe in Rust 2024.
    // Instead run srx-flow binary against the temp fixture with env("SRX_WORKTREE_ROOT", ...).
    let bin = env!("CARGO_BIN_EXE_srx-flow");
    let run_bin = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new(bin)
            .env("SRX_WORKTREE_ROOT", &fix.wt_root)
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "srx-flow {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };

    let repo_s = fix.repo.to_string_lossy().into_owned();
    let wt_out = run_bin(&[
        "start", "demo-wt", "--base", "main", "--owner", "agent-1", "--repo", &repo_s,
    ])?;
    let wt_path = PathBuf::from(&wt_out);
    assert!(wt_path.is_dir());

    // Verify list sees it clean.
    let list_out = run_bin(&["list", "--repo", &repo_s])?;
    assert!(list_out.contains("demo-wt"));
    assert!(list_out.contains("clean"));

    // Make a commit inside the worktree.
    fs::write(wt_path.join("notes.txt"), "hello\n")?;
    let wt_str = wt_path.to_string_lossy().into_owned();
    let _ = Command::new("git")
        .args(["-C", &wt_str, "add", "notes.txt"])
        .output()?;
    let commit_out = Command::new("git")
        .args([
            "-C",
            &wt_str,
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            "feat: add notes",
        ])
        .output()?;
    assert!(commit_out.status.success());

    // Enqueue twice -> idempotent.
    let r1 = enqueue_with_wt_root(&fix.repo, &wt_path, "main")?;
    let r2 = enqueue_with_wt_root(&fix.repo, &wt_path, "main")?;
    assert_eq!(r1, r2);

    // Step dry-run and real step -> advances refinery/verified.
    let status = status_summary(&fix.repo, 4)?;
    assert!(status.contains("ready_queue_len=1"));
    let dry = step_queue(&fix.repo, 4, true)?;
    assert!(dry.dry_run);
    let real = step_queue(&fix.repo, 4, false)?;
    assert!(real.advanced_to.is_some());
    let verified = fix.git(&["rev-parse", VERIFIED_REF])?;
    assert_eq!(real.advanced_to.as_deref(), Some(verified.as_str()));

    let events_path = common_git_dir(&fix.repo)?
        .join("srx-flow")
        .join(EVENTS_FILE_NAME);
    assert!(events_path.is_file());

    // Dirty worktree refuses plain cleanup, succeeds with --archive-ghost.
    fs::write(wt_path.join("untracked.txt"), "wip\n")?;
    let fail_clean = Command::new(bin)
        .env("SRX_WORKTREE_ROOT", &fix.wt_root)
        .args(["cleanup", "demo-wt", "--repo", &repo_s])
        .output()?;
    assert!(!fail_clean.status.success());

    let archived = run_bin(&["cleanup", "demo-wt", "--archive-ghost", "--repo", &repo_s])?;
    assert!(archived.contains("refs/sharbh/ghost/flow-demo-wt-"));
    assert!(!wt_path.exists());

    // Ensure library helper symbols stay exercised.
    let _ = list_worktrees(&fix.repo)?;
    let _ = sweep_worktrees(&fix.repo, 72, "main")?;
    let _ = start_worktree as fn(&Path, &str, &str, bool, Option<&str>) -> Result<PathBuf, String>;
    let _ = cleanup_worktree as fn(&Path, &str, bool, bool) -> Result<Option<String>, String>;
    Ok(())
}

fn enqueue_with_wt_root(
    repo: &Path,
    wt_path: &Path,
    target: &str,
) -> Result<u64, Box<dyn std::error::Error>> {
    // Run the CLI binary with SRX_WORKTREE_ROOT so we never call unsafe set_var.
    let bin = env!("CARGO_BIN_EXE_srx-flow");
    let wt_root = wt_path.parent().ok_or("no wt parent")?;
    let out = Command::new(bin)
        .env("SRX_WORKTREE_ROOT", wt_root)
        .args([
            "enqueue",
            "demo-wt",
            "--target",
            target,
            "--repo",
            &repo.to_string_lossy(),
        ])
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let num = stdout
        .split('#')
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .ok_or("could not parse queue id")?;
    Ok(num.parse::<u64>()?)
}
