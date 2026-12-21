//! Security hardening regression tests for `srx-vcs` static config audit and `ghost-odb` guards.

use srx_vcs::ConfigAudit;

#[test]
fn config_audit_blocks_dangerous_keys_and_include_bypasses() {
    let cases = [
        "[core]\n\thooksPath = /tmp/evil-hooks\n",
        "[core]\n\tfsmonitor = /tmp/evil.sh\n",
        "[include]\n\tpath = /tmp/evil.gitconfig\n",
        "[filter \"lfs\"]\n\tsmudge = /tmp/evil-smudge\n",
        "[credential]\n\thelper = !/tmp/evil-cred\n",
        "[protocol \"ext\"]\n\tallow = always\n",
    ];
    for raw in cases {
        let report = ConfigAudit::audit_bytes(raw.as_bytes());
        assert!(
            ConfigAudit::enforce_clean(&report).is_err(),
            "expected ConfigAudit to block config:\n{raw}"
        );
    }
}

#[cfg(unix)]
#[test]
fn config_audit_and_ghost_odb_reject_symlinks() {
    use srx_proto::RepoHashAlgo;
    use srx_vcs::{GhostOdbConfig, GhostOdbManager, HardenedGitRunner, RefBackend};
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static DIR_SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = std::env::temp_dir().join(format!(
        "srx-vcs-harden-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir base: {e}"));

    // 1. Bare repo dangling symlink `config` fails closed.
    let bare = base.join("bare-repo");
    fs::create_dir_all(&bare).unwrap_or_else(|e| panic!("mkdir bare: {e}"));
    symlink(base.join("missing-config"), bare.join("config"))
        .unwrap_or_else(|e| panic!("symlink bare config: {e}"));
    assert!(ConfigAudit::audit_repo(&bare).is_err());

    // 2. Non-bare repo symlink `.git` fails closed.
    let sym_repo = base.join("sym-repo");
    fs::create_dir_all(&sym_repo).unwrap_or_else(|e| panic!("mkdir sym_repo: {e}"));
    symlink(&bare, sym_repo.join(".git")).unwrap_or_else(|e| panic!("symlink .git: {e}"));
    assert!(ConfigAudit::audit_repo(&sym_repo).is_err());

    // 3. Symlinked ghost-odb root rejected by ensure_initialized and recover_on_startup.
    let real_odb = base.join("real-odb");
    fs::create_dir_all(&real_odb).unwrap_or_else(|e| panic!("mkdir real_odb: {e}"));
    let link_odb = base.join("link-odb");
    symlink(&real_odb, &link_odb).unwrap_or_else(|e| panic!("symlink odb_root: {e}"));
    let mgr_sym_root = GhostOdbManager::new(
        GhostOdbConfig {
            odb_root: link_odb,
            repo_id: "test-sym-root".to_owned(),
        },
        HardenedGitRunner::new(),
    );
    assert!(
        mgr_sym_root
            .ensure_initialized(RepoHashAlgo::Sha256, RefBackend::Files)
            .is_err()
    );
    assert!(mgr_sym_root.recover_on_startup().is_err());

    // 4. Symlinked HEAD inside ghost-odb rejected by ensure_initialized and recover_on_startup.
    let head_odb = base.join("head-odb");
    fs::create_dir_all(&head_odb).unwrap_or_else(|e| panic!("mkdir head_odb: {e}"));
    let fake_head = base.join("fake-head");
    fs::write(&fake_head, b"ref: refs/heads/main\n")
        .unwrap_or_else(|e| panic!("write fake head: {e}"));
    symlink(&fake_head, head_odb.join("HEAD")).unwrap_or_else(|e| panic!("symlink HEAD: {e}"));
    let mgr_sym_head = GhostOdbManager::new(
        GhostOdbConfig {
            odb_root: head_odb,
            repo_id: "test-sym-head".to_owned(),
        },
        HardenedGitRunner::new(),
    );
    assert!(
        mgr_sym_head
            .ensure_initialized(RepoHashAlgo::Sha256, RefBackend::Files)
            .is_err()
    );
    assert!(mgr_sym_head.recover_on_startup().is_err());

    let _ = fs::remove_dir_all(&base);
}
