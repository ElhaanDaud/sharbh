//! Integration tests for T3 Code control-plane parity (`FF-189`..`FF-194`) inside `srxd`.

use srx_proto::{
    PairApproveReq, PairCreateReq, ThreadCheckpointCreateReq, ThreadCheckpointListReq,
    ThreadCheckpointRevertReq, ThreadCreateReq, ThreadEnvMode, ThreadHandoffReq,
    ThreadQueueListReq, ThreadQueueMode, ThreadQueuePushReq, ThreadStatus, ThreadSwitchModelReq,
    WorktreeCommitReq, WorktreeCreateReq, WorktreePrDraftReq, WorktreePushReq,
};
use srxd::orchestration::OrchestrationStore;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir(label: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("srxd-t3-{label}-{}", uuid::Uuid::now_v7().simple()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn init_git_repo(dir: &Path) {
    let run = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(dir)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run(&["init", "-b", "main"]);
    run(&["config", "user.name", "Test"]);
    run(&["config", "user.email", "test@example.local"]);
    run(&["config", "commit.gpgsign", "false"]);
    let _ = fs::write(dir.join("hello.txt"), "v1\n");
    run(&["add", "hello.txt"]);
    run(&["commit", "-m", "init"]);
}

#[test]
fn thread_hub_queue_handoff_checkpoints_git_and_pair_approval() {
    let root = temp_dir("repo");
    let state = temp_dir("state");
    init_git_repo(&root);

    let store = match OrchestrationStore::open(&state, root.clone()) {
        Ok(s) => s,
        Err(e) => panic!("open store: {e}"),
    };

    // 1. Default-on new-device approval gate (`FF-194`).
    let pair = match store.pair_create(&PairCreateReq {
        surface: "mobile".to_owned(),
        ttl_secs: Some(60),
    }) {
        Ok(p) => p,
        Err(e) => panic!("pair_create: {e}"),
    };
    assert!(!pair.approved);
    assert!(!pair.revoked);

    let approved = match store.pair_approve(&PairApproveReq {
        device_id: pair.id.clone(),
        approve: true,
        actor: "sarvex".to_owned(),
    }) {
        Ok(p) => p,
        Err(e) => panic!("pair_approve: {e}"),
    };
    assert!(approved.approved);
    assert!(!approved.revoked);

    // 2. Create worktree, commit, PR draft, and verify AirgapLocal push denial (`FF-172`).
    let wt = match store.worktree_create(&WorktreeCreateReq {
        slug: "feat-t3".to_owned(),
        branch: Some("feat/t3".to_owned()),
        base_ref: Some("main".to_owned()),
        cow_seed: false,
    }) {
        Ok(w) => w,
        Err(e) => panic!("worktree_create: {e}"),
    };
    let wt_path = PathBuf::from(&wt.path);
    let _ = fs::write(wt_path.join("hello.txt"), "v2\n");
    let commit = match store.worktree_commit(&WorktreeCommitReq {
        worktree_id: wt.id.clone(),
        message: "update hello".to_owned(),
        stage_all: true,
    }) {
        Ok(c) => c,
        Err(e) => panic!("worktree_commit: {e}"),
    };
    assert!(!commit.commit_oid.is_empty());

    let pr = match store.worktree_pr_draft(&WorktreePrDraftReq {
        worktree_id: wt.id.clone(),
        base_branch: Some("main".to_owned()),
        title: None,
    }) {
        Ok(p) => p,
        Err(e) => panic!("worktree_pr_draft: {e}"),
    };
    assert_eq!(pr.files_changed, 1);
    assert_eq!(pr.insertions, 1);
    assert!(pr.body_markdown.contains("update hello"));

    assert!(
        store
            .worktree_push(
                &WorktreePushReq {
                    worktree_id: wt.id.clone(),
                    remote: Some("origin".to_owned()),
                    set_upstream: false,
                    approval_actor: Some("sarvex".to_owned()),
                },
                true
            )
            .is_err()
    );
    assert!(
        store
            .worktree_push(
                &WorktreePushReq {
                    worktree_id: wt.id.clone(),
                    remote: Some("origin".to_owned()),
                    set_upstream: false,
                    approval_actor: None,
                },
                false
            )
            .is_err()
    );

    // 3. Thread Hub lifecycle, mid-thread model swap, prompt queue, and secret-scrubbed handoff (`FF-169`, `FF-170`).
    let thread = match store.thread_create(&ThreadCreateReq {
        title: "Implement hub".to_owned(),
        provider: "claude".to_owned(),
        model: "sonnet-4".to_owned(),
        env_mode: ThreadEnvMode::Worktree,
        worktree_id: Some(wt.id.clone()),
        branch: None,
    }) {
        Ok(t) => t,
        Err(e) => panic!("thread_create: {e}"),
    };
    assert_eq!(thread.provider, "claude");

    let swapped = match store.thread_switch_model(&ThreadSwitchModelReq {
        thread_id: thread.id.clone(),
        provider: "codex".to_owned(),
        model: "gpt-5".to_owned(),
        reason: Some("rate limit".to_owned()),
    }) {
        Ok(t) => t,
        Err(e) => panic!("thread_switch_model: {e}"),
    };
    assert_eq!(swapped.provider, "codex");
    assert_eq!(swapped.model, "gpt-5");

    let q_item = match store.thread_queue_push(&ThreadQueuePushReq {
        thread_id: thread.id.clone(),
        mode: ThreadQueueMode::Steer,
        prompt: "keep changes minimal".to_owned(),
    }) {
        Ok(q) => q,
        Err(e) => panic!("thread_queue_push: {e}"),
    };
    assert_eq!(q_item.mode, ThreadQueueMode::Steer);
    let q_list = match store.thread_queue_list(&ThreadQueueListReq {
        thread_id: thread.id.clone(),
    }) {
        Ok(l) => l,
        Err(e) => panic!("thread_queue_list: {e}"),
    };
    assert_eq!(q_list.len(), 1);

    let handoff = match store.thread_handoff(&ThreadHandoffReq {
        source_thread_id: thread.id.clone(),
        target_provider: "opencode".to_owned(),
        target_model: "local-default".to_owned(),
        summary: Some("token=sk-proj-1234567890abcdefghijklmnop".to_owned()),
        create_worktree: false,
    }) {
        Ok(h) => h,
        Err(e) => panic!("thread_handoff: {e}"),
    };
    assert!(!handoff.scrubbed_summary.contains("sk-proj-"));
    assert_eq!(handoff.target_thread.provider, "opencode");

    // 4. Turn-by-turn checkpoint create + expected_tree_oid conflict guard + revert (`FF-171`).
    let cp = match store.thread_checkpoint_create(&ThreadCheckpointCreateReq {
        thread_id: thread.id.clone(),
        turn_index: 1,
        label: Some("after v2".to_owned()),
    }) {
        Ok(c) => c,
        Err(e) => panic!("checkpoint_create: {e}"),
    };
    let cps = match store.thread_checkpoint_list(&ThreadCheckpointListReq {
        thread_id: thread.id.clone(),
    }) {
        Ok(l) => l,
        Err(e) => panic!("checkpoint_list: {e}"),
    };
    assert_eq!(cps.len(), 1);

    // Mismatched expected_tree_oid fails closed.
    assert!(
        store
            .thread_checkpoint_revert(&ThreadCheckpointRevertReq {
                thread_id: thread.id.clone(),
                checkpoint_id: cp.id.clone(),
                revert_files: true,
                expected_tree_oid: Some("0000000000000000000000000000000000000000".to_owned()),
            })
            .is_err()
    );

    let _ = fs::write(wt_path.join("hello.txt"), "dirty\n");
    let rev = match store.thread_checkpoint_revert(&ThreadCheckpointRevertReq {
        thread_id: thread.id.clone(),
        checkpoint_id: cp.id.clone(),
        revert_files: true,
        expected_tree_oid: Some(cp.tree_oid.clone()),
    }) {
        Ok(r) => r,
        Err(e) => panic!("checkpoint_revert: {e}"),
    };
    assert!(rev.reverted_files);
    assert_eq!(
        fs::read_to_string(wt_path.join("hello.txt")).unwrap_or_default(),
        "v2\n"
    );

    let archived = match store.thread_archive(&srx_proto::ThreadArchiveReq {
        thread_id: thread.id.clone(),
    }) {
        Ok(t) => t,
        Err(e) => panic!("thread_archive: {e}"),
    };
    assert_eq!(archived.status, ThreadStatus::Archived);

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&state);
}
