use srx_proto::{ChangeId, ConfigLayer, IdempotencyKey, Oid, RepoHashAlgo};
use srx_vcs::{
    AuthorKind, BootstrapEntry, BootstrapLinkKind, ConfigAudit, ConfigAuditSeverity, DiffDecision,
    GixVcsReader, HardenedGitRunner, HardenedGitWriter, InMemoryTasteDiffFeed, LocalRefineryQueue,
    PlainFolderGuard, RefBackend, RefineryItem, RefineryQueue, RefineryState,
    SafeWorktreeBootstrapRunner, TasteDiffEvent, TasteDiffFeed, VcsError, VcsReader, VcsWriter,
    WorkspaceKind, WorktreeBootstrapRunner, WorktreeBootstrapSpec, validate_remote_url,
};
use std::process::Command;

fn temp_dir(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("srx-vcs-{label}-{}", std::process::id()))
}

#[test]
fn gix_reader_and_hardened_writer_and_ghost_commit_and_cas()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("repo");
    let wt_dir = temp_dir("wt");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&wt_dir);

    let writer = HardenedGitWriter::new(dir.clone());
    writer.init_repo(&dir, RepoHashAlgo::Sha1, false)?;
    std::fs::write(dir.join("hello.txt"), b"sharbh\n")?;

    let status = Command::new("git")
        .current_dir(&dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .args(["-c", "core.hooksPath=", "add", "hello.txt"])
        .status()?;
    assert!(status.success());
    let commit_status = Command::new("git")
        .current_dir(&dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .args([
            "-c",
            "core.hooksPath=",
            "-c",
            "user.name=Sharbh Test",
            "-c",
            "user.email=test@sharbh.local",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            "init",
        ])
        .status()?;
    assert!(commit_status.success());

    let reader = GixVcsReader::open(&dir)?;
    assert_eq!(reader.repo_algo()?, RepoHashAlgo::Sha1);
    assert_eq!(reader.ref_backend()?, RefBackend::Files);
    let Some(head) = reader.resolve_ref("HEAD")? else {
        panic!("expected HEAD commit oid");
    };

    let change_id = ChangeId([0xAB; 16]);
    let ghost = writer.write_ghost_commit(&dir, &change_id, "cp1")?;
    assert!(ghost.shadow_ref.contains("refs/sharbh/ghost/"));

    let _strategy = writer.create_worktree(&change_id, &head, &wt_dir)?;
    assert!(wt_dir.join("hello.txt").is_file());
    writer.drop_worktree(&wt_dir)?;

    let bad_old = Oid::from_slice(RepoHashAlgo::Sha1, &[0x11; 20]);
    let cas_err = writer.update_ref_cas("refs/heads/nonexistent", bad_old.as_ref(), &head);
    assert!(matches!(cas_err, Err(VcsError::RefCasConflict { .. })));

    let removed = writer.garbage_collect_ghosts(&[])?;
    assert_eq!(removed, 1);

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&wt_dir);
    Ok(())
}

#[test]
fn plain_folder_and_worktreeinclude_security_guards() -> Result<(), Box<dyn std::error::Error>> {
    let plain = temp_dir("plain");
    let _ = std::fs::remove_dir_all(&plain);
    std::fs::create_dir_all(&plain)?;
    assert_eq!(
        PlainFolderGuard::classify(&plain),
        WorkspaceKind::PlainFolder
    );
    assert!(!PlainFolderGuard::allows_config_layer(
        WorkspaceKind::PlainFolder,
        ConfigLayer::TrustedRepoHead
    ));
    assert!(PlainFolderGuard::allows_config_layer(
        WorkspaceKind::PlainFolder,
        ConfigLayer::UserGlobal
    ));

    let runner = SafeWorktreeBootstrapRunner::new();
    let Some(oid) = Oid::from_slice(RepoHashAlgo::Sha1, &[0; 20]) else {
        panic!("valid sha1 oid");
    };

    let traversal = WorktreeBootstrapSpec {
        head_oid: oid,
        manifest_path: ".worktreeinclude".to_owned(),
        entries: vec![BootstrapEntry {
            relative_path: "../escape".to_owned(),
            link_kind: BootstrapLinkKind::Copy,
            sandbox_template: false,
        }],
    };
    assert!(matches!(
        runner.validate_spec(&traversal),
        Err(VcsError::BootstrapPathRejected { .. })
    ));

    let secret = WorktreeBootstrapSpec {
        head_oid: oid,
        manifest_path: ".worktreeinclude".to_owned(),
        entries: vec![BootstrapEntry {
            relative_path: ".env".to_owned(),
            link_kind: BootstrapLinkKind::Copy,
            sandbox_template: false,
        }],
    };
    assert!(matches!(
        runner.validate_spec(&secret),
        Err(VcsError::BootstrapSecretRejected { .. })
    ));

    let _ = std::fs::remove_dir_all(&plain);
    Ok(())
}

#[test]
fn refinery_queue_and_taste_diff_feed_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let q = LocalRefineryQueue::new();
    let Some(oid) = Oid::from_slice(RepoHashAlgo::Sha1, &[2; 20]) else {
        panic!("valid sha1 oid");
    };
    let id1 = q.enqueue(RefineryItem {
        queue_id: 0,
        idempotency_key: IdempotencyKey([1; 16]),
        change_id: ChangeId([1; 16]),
        head_oid: oid,
        target_branch: "main".to_owned(),
        required_lanes: vec!["Lane0".to_owned()],
        state: RefineryState::Queued,
    })?;
    let id2 = q.enqueue(RefineryItem {
        queue_id: 0,
        idempotency_key: IdempotencyKey([2; 16]),
        change_id: ChangeId([2; 16]),
        head_oid: oid,
        target_branch: "main".to_owned(),
        required_lanes: vec!["Lane0".to_owned()],
        state: RefineryState::Queued,
    })?;
    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
    let Some(batch) = q.claim_batch(2)? else {
        panic!("expected batch");
    };
    assert_eq!(batch.item_ids, vec![1, 2]);
    q.record_batch_state(batch.batch_id, RefineryState::Landed)?;

    let feed = InMemoryTasteDiffFeed::new();
    feed.append(&TasteDiffEvent {
        event_id: "ev-1".to_owned(),
        change_id: ChangeId([1; 16]),
        repo_id: "sharbh".to_owned(),
        decision: DiffDecision::Accepted,
        file_path: "src/lib.rs".to_owned(),
        unified_hunk: "+ok".to_owned(),
        reason_code: None,
        reviewer_kind: AuthorKind::Human,
        decided_ns: 100,
    })?;
    assert_eq!(feed.read_since(0, 10)?.len(), 1);
    Ok(())
}

#[test]
fn git_flag_injection_ref_traversal_gc_exact_match_and_symlink_bootstrap_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("sec-repo");
    let _ = std::fs::remove_dir_all(&dir);
    let writer = HardenedGitWriter::new(dir.clone());
    writer.init_repo(&dir, RepoHashAlgo::Sha1, false)?;
    std::fs::write(dir.join("seed.txt"), b"seed\n")?;
    assert!(
        Command::new("git")
            .current_dir(&dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                if cfg!(windows) { "NUL" } else { "/dev/null" }
            )
            .args(["-c", "core.hooksPath=", "add", "seed.txt"])
            .status()?
            .success()
    );
    assert!(
        Command::new("git")
            .current_dir(&dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                if cfg!(windows) { "NUL" } else { "/dev/null" }
            )
            .args([
                "-c",
                "core.hooksPath=",
                "-c",
                "user.name=Sharbh Test",
                "-c",
                "user.email=test@sharbh.local",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-m",
                "seed",
            ])
            .status()?
            .success()
    );

    // Leading '-' remote URL rejected before invoking git.
    assert!(writer.probe_remote_algo("--upload-pack=sh").is_err());

    let change_id = ChangeId([0x42; 16]);
    let g1 = writer.write_ghost_commit(&dir, &change_id, "cp-1")?;
    let _g11 = writer.write_ghost_commit(&dir, &change_id, "cp-11")?;

    // Ref traversal rejected on promote.
    assert!(writer.promote_ghost_commit(&g1, "../../tags/v1").is_err());

    // Exact leaf match removes cp-11 even when cp-1 is kept.
    let removed = writer.garbage_collect_ghosts(&["cp-1".to_owned()])?;
    assert_eq!(removed, 1);

    #[cfg(unix)]
    {
        let outside = temp_dir("outside");
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&outside)?;
        std::fs::write(outside.join("data.txt"), b"ok")?;
        std::os::unix::fs::symlink(&outside, dir.join("symdir"))?;

        let runner = SafeWorktreeBootstrapRunner::new();
        let Some(oid) = Oid::from_slice(RepoHashAlgo::Sha1, &[0; 20]) else {
            panic!("valid sha1 oid");
        };
        let spec = WorktreeBootstrapSpec {
            head_oid: oid,
            manifest_path: ".worktreeinclude".to_owned(),
            entries: vec![BootstrapEntry {
                relative_path: "symdir/data.txt".to_owned(),
                link_kind: BootstrapLinkKind::Copy,
                sandbox_template: false,
            }],
        };
        assert!(matches!(
            runner.apply_atomic(&dir, &spec),
            Err(VcsError::BootstrapPathRejected { .. })
        ));
        let _ = std::fs::remove_dir_all(&outside);
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn runner_audit_remote_url_and_plain_folder_hardening() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("hardening");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;

    let runner = HardenedGitRunner::new();
    // Attached -C, --template, --namespace blocked before spawning git.
    assert!(matches!(
        runner.run_status(&dir, &["-C/tmp", "status"], &[]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));
    assert!(matches!(
        runner.run_status(&dir, &["--template=/evil", "init"], &[]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));
    assert!(matches!(
        runner.run_status(&dir, &["--namespace=evil", "status"], &[]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));
    // Dangerous env vars and NUL values blocked.
    assert!(matches!(
        runner.run_status(&dir, &["version"], &[("GIT_CONFIG", "/tmp/evil")]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));
    assert!(matches!(
        runner.run_status(&dir, &["version"], &[("BASH_ENV", "/tmp/evil")]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));
    assert!(matches!(
        runner.run_status(&dir, &["version"], &[("FOO", "a\0b")]),
        Err(VcsError::UnsafeConfigBlocked { .. })
    ));

    // Remote URL option-injection, empty-host, whitespace, and BiDi guards.
    for bad in [
        "ssh://-oProxyCommand=id/repo",
        "git@-oProxyCommand=id:repo",
        "https:///empty",
        "https://:443/repo",
        "https://example.com/a b",
        "https://example.com/\u{202E}repo",
    ] {
        assert!(validate_remote_url(bad).is_err(), "expected reject: {bad}");
    }
    for good in [
        "https://github.com/SharbhDev/sharbh.git",
        "ssh://git@github.com/SharbhDev/sharbh.git",
        "git@github.com:SharbhDev/sharbh.git",
        "/tmp/local/repo",
    ] {
        assert!(validate_remote_url(good).is_ok(), "expected accept: {good}");
    }

    // ConfigAudit blocks init.templateDir, credential.askPass, and [fsmonitor].
    let report = ConfigAudit::audit_bytes(
        b"[init]\n\ttemplateDir = /evil\n[credential]\n\taskPass = /evil\n[fsmonitor]\n\tcmd = /evil\n",
    );
    assert_eq!(report.findings.len(), 3);
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.severity == ConfigAuditSeverity::Blocked)
    );

    // PlainFolderGuard classifies valid gitdir file as GitRepo and symlink .git as PlainFolder.
    let wt_dir = dir.join("wt");
    std::fs::create_dir_all(&wt_dir)?;
    std::fs::write(wt_dir.join(".git"), b"gitdir: /nonexistent/meta\n")?;
    assert_eq!(PlainFolderGuard::classify(&wt_dir), WorkspaceKind::GitRepo);

    #[cfg(unix)]
    {
        let sym_dir = dir.join("sym");
        std::fs::create_dir_all(&sym_dir)?;
        std::os::unix::fs::symlink(&wt_dir, sym_dir.join(".git"))?;
        assert_eq!(
            PlainFolderGuard::classify(&sym_dir),
            WorkspaceKind::PlainFolder
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
