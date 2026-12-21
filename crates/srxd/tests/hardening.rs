//! Security hardening regression tests for `srxd` `OrchestrationStore`.

#[cfg(unix)]
use srx_proto::{WorktreeCreateReq, WorktreeDiffReq, WorktreeRemoveReq, WorktreeStatusReq};
#[cfg(unix)]
use srxd::orchestration::OrchestrationStore;
#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use uuid::Uuid;

#[cfg(unix)]
fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srxd-harden-{label}-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[cfg(unix)]
#[test]
fn orchestration_db_rejects_symlinks_and_sets_0600() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let base = temp_dir("db-nofollow");
    let workspace = base.join("ws");
    let state = base.join("state");
    fs::create_dir_all(&workspace).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    fs::create_dir_all(&state).unwrap_or_else(|e| panic!("mkdir state: {e}"));

    let store = OrchestrationStore::open(&state, workspace.clone())
        .unwrap_or_else(|e| panic!("open orchestration db: {e}"));
    let db_path = state.join("srx-orchestration.db");
    let mode = fs::metadata(&db_path)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    assert_eq!(mode, 0o600);
    drop(store);

    let state_sym_db = base.join("state-sym-db");
    fs::create_dir_all(&state_sym_db).unwrap_or_else(|e| panic!("mkdir state-sym-db: {e}"));
    symlink(&db_path, state_sym_db.join("srx-orchestration.db"))
        .unwrap_or_else(|e| panic!("symlink db: {e}"));
    assert!(OrchestrationStore::open(&state_sym_db, workspace.clone()).is_err());

    let state_sym_wal = base.join("state-sym-wal");
    fs::create_dir_all(&state_sym_wal).unwrap_or_else(|e| panic!("mkdir state-sym-wal: {e}"));
    let wal_target = base.join("wal-target");
    fs::write(&wal_target, b"x").unwrap_or_else(|e| panic!("write wal target: {e}"));
    fs::write(state_sym_wal.join("srx-orchestration.db"), b"")
        .unwrap_or_else(|e| panic!("write stub db: {e}"));
    symlink(&wal_target, state_sym_wal.join("srx-orchestration.db-wal"))
        .unwrap_or_else(|e| panic!("symlink wal: {e}"));
    assert!(OrchestrationStore::open(&state_sym_wal, workspace).is_err());

    let _ = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn worktree_create_rejects_dangling_symlink_target() {
    use std::os::unix::fs::symlink;

    let base = temp_dir("dangling-wt");
    let workspace = base.join("ws");
    let state = base.join("state");
    fs::create_dir_all(&workspace).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    fs::create_dir_all(&state).unwrap_or_else(|e| panic!("mkdir state: {e}"));

    let store =
        OrchestrationStore::open(&state, workspace).unwrap_or_else(|e| panic!("open store: {e}"));
    let wt_path = state.join("worktrees").join("dangling-wt");
    symlink(base.join("does-not-exist"), &wt_path)
        .unwrap_or_else(|e| panic!("create dangling symlink: {e}"));

    let req = WorktreeCreateReq {
        slug: "dangling-wt".to_owned(),
        branch: Some("task/dangling-wt".to_owned()),
        base_ref: None,
        cow_seed: false,
    };
    assert!(store.worktree_create(&req).is_err());

    let _ = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn worktree_git_ops_block_malicious_repo_hooks() {
    use std::os::unix::fs::PermissionsExt;

    let base = temp_dir("git-hooks");
    let workspace = base.join("repo");
    let state = base.join("state");
    let hooks_dir = base.join("evil-hooks");
    let sentinel = base.join("hook-ran");
    fs::create_dir_all(&workspace).unwrap_or_else(|e| panic!("mkdir repo: {e}"));
    fs::create_dir_all(&state).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    fs::create_dir_all(&hooks_dir).unwrap_or_else(|e| panic!("mkdir hooks: {e}"));

    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&workspace)
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run_git(&["init", "-b", "main"]);
    fs::write(workspace.join("README.md"), b"hello\n")
        .unwrap_or_else(|e| panic!("write readme: {e}"));
    run_git(&["add", "README.md"]);
    run_git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.com",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-m",
        "init",
    ]);

    let hook_script = hooks_dir.join("post-checkout");
    fs::write(
        &hook_script,
        format!("#!/bin/sh\ntouch '{}'\n", sentinel.display()),
    )
    .unwrap_or_else(|e| panic!("write hook: {e}"));
    fs::set_permissions(&hook_script, fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|e| panic!("chmod hook: {e}"));
    run_git(&[
        "config",
        "core.hooksPath",
        hooks_dir.to_string_lossy().as_ref(),
    ]);

    let store = OrchestrationStore::open(&state, workspace.clone())
        .unwrap_or_else(|e| panic!("open store: {e}"));
    let wt = store
        .worktree_create(&WorktreeCreateReq {
            slug: "safe-wt".to_owned(),
            branch: Some("task/safe-wt".to_owned()),
            base_ref: Some("HEAD".to_owned()),
            cow_seed: false,
        })
        .unwrap_or_else(|e| panic!("worktree_create: {e}"));

    let status = store
        .worktree_status(&WorktreeStatusReq { id: wt.id.clone() })
        .unwrap_or_else(|e| panic!("worktree_status: {e}"));
    assert!(status.exists);

    let diff = store
        .worktree_diff(&WorktreeDiffReq {
            id: wt.id.clone(),
            cached: false,
        })
        .unwrap_or_else(|e| panic!("worktree_diff: {e}"));
    assert!(!diff.truncated);

    store
        .worktree_remove(&WorktreeRemoveReq {
            id: wt.id,
            force: true,
        })
        .unwrap_or_else(|e| panic!("worktree_remove: {e}"));

    assert!(
        !sentinel.exists(),
        "malicious core.hooksPath hook executed during orchestration git op"
    );

    let _ = fs::remove_dir_all(&base);
}
