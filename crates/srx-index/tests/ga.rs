#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `V-IDX-02`, `V-IDX-07`, `V-IDX-08`, `V-IDX-09`, and `V-IDX-11`.

use rusqlite::Connection;
use srx_index::{
    CanonicalFact, GitignoreMatcher, IndexError, MAX_ACTIVE_WORKTREES, SKELETON_LINE_THRESHOLD,
    SearchIndex, SqliteSearchIndex, TranscriptImportRecord, WorktreeOverlayManager,
    is_excluded_index_path, read_file_skeleton_first,
};
use srx_onnx::{EmbeddingProvider, OfflineEmbedder};
use srx_proto::{Oid, RepoHashAlgo, TrustRank};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-index-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[tokio::test]
async fn v_idx_02_corrupt_truncated_and_stamp_mismatch_rebuilds_atomically()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("rebuild")?;
    let db_path = dir.join("srx-index.db");
    let embedder: Arc<dyn EmbeddingProvider> = Arc::new(OfflineEmbedder::unavailable());

    // Initial create is clean (not rebuilt).
    let (idx, rebuilt) = SqliteSearchIndex::open_or_rebuild(&db_path, Arc::clone(&embedder))?;
    assert!(!rebuilt);
    idx.index_blob("a.rs", "initial content", TrustRank::RepoUnverified, 1)
        .await?;
    idx.set_vec_version_for_test("0.0.0-stale")?;
    drop(idx);

    // sqlite_vec_version mismatch triggers atomic rebuild.
    let (idx2, rebuilt2) = SqliteSearchIndex::open_or_rebuild(&db_path, Arc::clone(&embedder))?;
    assert!(rebuilt2);
    assert!(idx2.verify_schema_stamp().await?);
    assert_eq!(idx2.counts()?, (0, 0));
    idx2.set_embedding_model_for_test("obsolete/model-v0")?;
    drop(idx2);

    // embedding_model mismatch triggers atomic rebuild.
    let (idx3, rebuilt3) = SqliteSearchIndex::open_or_rebuild(&db_path, Arc::clone(&embedder))?;
    assert!(rebuilt3);
    assert!(idx3.verify_schema_stamp().await?);
    drop(idx3);

    // Truncated/corrupted DB file recovers cleanly with zero SIGBUS.
    std::fs::write(&db_path, b"corrupt-17-bytes!")?;
    let (idx4, rebuilt4) = SqliteSearchIndex::open_or_rebuild(&db_path, embedder)?;
    assert!(rebuilt4);
    assert!(idx4.verify_schema_stamp().await?);
    idx4.index_blob("ok.rs", "recovered cleanly", TrustRank::RepoUnverified, 2)
        .await?;
    assert_eq!(idx4.search_rrf("recovered", 5, 0.0).await?.len(), 1);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[tokio::test]
async fn v_idx_07_pre_rrf_abstention_rejects_ten_unknown_queries()
-> Result<(), Box<dyn std::error::Error>> {
    let idx =
        SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::deterministic_hash384()))?;
    idx.index_blob(
        "src/router.rs",
        "http router dispatch handler middleware latency",
        TrustRank::RepoUnverified,
        10,
    )
    .await?;
    idx.index_blob(
        "src/ledger.rs",
        "append only audit chain sha256 verification receipt",
        TrustRank::RepoUnverified,
        11,
    )
    .await?;
    idx.index_blob(
        "src/pty.rs",
        "terminal multiplexer scrollback resize sequence",
        TrustRank::RepoUnverified,
        12,
    )
    .await?;

    let unknown_queries = [
        "qzxf_nonexistent_alpha",
        "vzkw_phantom_beta",
        "jxmp_unknown_gamma",
        "btrq_missing_delta",
        "hlvn_absent_epsilon",
        "cwyp_ghost_zeta",
        "dkgf_void_eta",
        "mnrs_unseen_theta",
        "tpxj_empty_iota",
        "ygbq_unindexed_kappa",
    ];
    for q in unknown_queries {
        let hits = idx.search_rrf(q, 5, 0.0).await?;
        assert!(hits.is_empty(), "expected abstention for query {q}");
    }

    let real = idx.search_rrf("audit chain sha256", 5, 0.0).await?;
    assert!(!real.is_empty());
    assert_eq!(real[0].file_id, "src/ledger.rs");
    Ok(())
}

#[tokio::test]
async fn v_idx_08_cqrs_rebuild_from_canonical_and_retire_prevents_stale_leaks()
-> Result<(), Box<dyn std::error::Error>> {
    let idx =
        SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::deterministic_hash384()))?;
    idx.index_blob(
        "fact/port",
        "legacy_port_4444 obsolete setting",
        TrustRank::VerifiedArtifact,
        10,
    )
    .await?;
    let retired = idx.retire_key("fact/port")?;
    assert_eq!(retired, 1);
    idx.index_blob(
        "fact/port",
        "active_port_8443 canonical setting",
        TrustRank::VerifiedArtifact,
        20,
    )
    .await?;

    assert!(idx.search_rrf("legacy_port_4444", 5, 0.0).await?.is_empty());
    let active = idx.search_rrf("active_port_8443", 5, 0.0).await?;
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].file_id, "fact/port");

    let facts = vec![CanonicalFact {
        key: "fact/policy".to_owned(),
        text: "zero config fail closed baseline".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        event_ns: 30,
    }];
    let transcripts = vec![TranscriptImportRecord {
        source_tool: "codex".to_owned(),
        session_key: "sess-cqrs".to_owned(),
        turn_index: 0,
        body: "discussed fail closed architecture".to_owned(),
        imported_ns: 31,
    }];
    idx.rebuild_from_canonical(&facts, &transcripts).await?;
    assert!(idx.search_rrf("active_port_8443", 5, 0.0).await?.is_empty());
    assert_eq!(idx.search_rrf("fail closed", 5, 0.0).await?.len(), 1);
    assert_eq!(idx.search_transcripts("architecture", 5)?.len(), 1);

    // Secret transcript still blocked during CQRS replay.
    let bad_tx = vec![TranscriptImportRecord {
        source_tool: "codex".to_owned(),
        session_key: "sess-bad".to_owned(),
        turn_index: 0,
        body: "token=ghp_secretvalue12345".to_owned(),
        imported_ns: 32,
    }];
    assert!(matches!(
        idx.rebuild_from_canonical(&facts, &bad_tx).await,
        Err(IndexError::SecretBlocked)
    ));
    Ok(())
}

#[tokio::test]
async fn v_idx_09_zero_sql_triggers_with_explicit_fts5_writes()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("triggers")?;
    let db_path = dir.join("srx-index.db");
    let idx = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))?;

    let conn = Connection::open(&db_path)?;
    let trigger_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(trigger_count, 0);

    idx.index_blob(
        "doc.rs",
        "triggerless_alpha_token",
        TrustRank::RepoUnverified,
        1,
    )
    .await?;
    assert_eq!(
        idx.search_rrf("triggerless_alpha_token", 5, 0.0)
            .await?
            .len(),
        1
    );
    idx.retire_key("doc.rs")?;
    assert!(
        idx.search_rrf("triggerless_alpha_token", 5, 0.0)
            .await?
            .is_empty()
    );

    let t1 = TranscriptImportRecord {
        source_tool: "claude".to_owned(),
        session_key: "s-trig".to_owned(),
        turn_index: 0,
        body: "old_transcript_marker".to_owned(),
        imported_ns: 1,
    };
    idx.import_transcript(&t1)?;
    assert_eq!(idx.search_transcripts("old_transcript_marker", 5)?.len(), 1);

    let t2 = TranscriptImportRecord {
        source_tool: "claude".to_owned(),
        session_key: "s-trig".to_owned(),
        turn_index: 0,
        body: "new_transcript_marker".to_owned(),
        imported_ns: 2,
    };
    idx.import_transcript(&t2)?;
    assert!(
        idx.search_transcripts("old_transcript_marker", 5)?
            .is_empty()
    );
    assert_eq!(idx.search_transcripts("new_transcript_marker", 5)?.len(), 1);

    idx.rebuild_all().await?;
    assert!(
        idx.search_transcripts("new_transcript_marker", 5)?
            .is_empty()
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[tokio::test]
async fn v_idx_11_four_concurrent_worktrees_zero_cross_branch_taint_and_skeleton_first()
-> Result<(), Box<dyn std::error::Error>> {
    let base = Arc::new(SqliteSearchIndex::open_in_memory(Arc::new(
        OfflineEmbedder::unavailable(),
    ))?);
    base.index_blob(
        "shared.rs",
        "shared_base_symbol common_kernel_marker",
        TrustRank::RepoUnverified,
        1,
    )
    .await?;

    let mgr = WorktreeOverlayManager::new(
        Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0x55; 32],
        },
        base,
    );
    mgr.set_worktree_file(
        "wt-1",
        "branch.rs",
        "unique_branch_alpha common_kernel_marker".to_owned(),
    )?;
    mgr.set_worktree_file(
        "wt-2",
        "branch.rs",
        "unique_branch_beta common_kernel_marker".to_owned(),
    )?;
    mgr.delete_worktree_file("wt-3", "shared.rs")?;
    mgr.set_worktree_file(
        "wt-3",
        "branch.rs",
        "unique_branch_gamma common_kernel_marker".to_owned(),
    )?;
    mgr.set_worktree_file(
        "wt-4",
        "branch.rs",
        "unique_branch_delta common_kernel_marker".to_owned(),
    )?;
    assert_eq!(mgr.active_worktrees(), 4);

    let (r1, r2, r3, r4) = tokio::join!(
        mgr.search_worktree("wt-1", "unique_branch_alpha", 5),
        mgr.search_worktree("wt-2", "unique_branch_alpha", 5),
        mgr.search_worktree("wt-3", "shared_base_symbol", 5),
        mgr.search_worktree("wt-4", "unique_branch_delta", 5),
    );
    assert_eq!(r1?.len(), 1);
    assert!(r2?.is_empty(), "wt-1 overlay leaked into wt-2");
    assert!(r3?.is_empty(), "wt-3 deletion did not hide shared.rs");
    assert_eq!(r4?.len(), 1);

    // Skeleton-first reads (> 200 lines).
    let mut big = String::new();
    for i in 0..(SKELETON_LINE_THRESHOLD + 50) {
        if i == 0 {
            big.push_str("pub fn alpha_entry() {}\n");
        } else if i == 120 {
            big.push_str("pub struct LedgerState;\n");
        } else {
            big.push_str("    let x = 1;\n");
        }
    }
    let skel = read_file_skeleton_first("src/big.rs", &big, None);
    assert!(skel.is_skeleton);
    assert!(skel.content.contains("pub fn alpha_entry()"));
    assert!(skel.content.contains("pub struct LedgerState;"));

    let range = read_file_skeleton_first("src/big.rs", &big, Some((1, 3)));
    assert!(!range.is_skeleton);
    assert_eq!(range.content.lines().count(), 3);

    let small = "pub fn tiny() {}\nlet y = 2;\n";
    let full = read_file_skeleton_first("src/small.rs", small, None);
    assert!(!full.is_skeleton);
    assert_eq!(full.content, small);
    Ok(())
}

#[tokio::test]
async fn gitignore_env_exclusion_overlay_caps_and_map_secret_filter()
-> Result<(), Box<dyn std::error::Error>> {
    for blocked in [
        ".env",
        ".env.local",
        "sub/.env",
        "config/prod.env",
        "certs/key.pem",
        "ssh/id_ed25519",
        "target/debug/out",
        "node_modules/pkg/index.js",
        ".git/config",
    ] {
        assert!(
            is_excluded_index_path(blocked),
            "expected excluded: {blocked}"
        );
    }
    assert!(!is_excluded_index_path("src/main.rs"));
    assert!(!is_excluded_index_path("src/environment.rs"));

    let matcher = GitignoreMatcher::from_gitignore_str(
        "*.log\nbuild/\n!important.log\n!.env\nsecret/*.txt\n",
    );
    assert!(matcher.is_ignored("debug.log", false));
    assert!(!matcher.is_ignored("important.log", false));
    assert!(matcher.is_ignored("build", true));
    assert!(matcher.is_ignored("build/out.o", false));
    assert!(matcher.is_ignored("secret/a.txt", false));
    assert!(!matcher.is_ignored("src/lib.rs", false));
    // Mandatory credential exclusions cannot be un-ignored by negation rules.
    assert!(matcher.is_ignored(".env", false));
    assert!(matcher.is_ignored("sub/.env", false));

    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))?;
    assert!(matches!(
        idx.index_blob(".env", "API_KEY=123", TrustRank::RepoUnverified, 1)
            .await,
        Err(IndexError::InvalidInput(_))
    ));

    let base = Arc::new(idx);
    let mgr = WorktreeOverlayManager::new(
        Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0x22; 32],
        },
        base,
    );
    assert!(matches!(
        mgr.set_worktree_file("wt-env", "sub/.env.local", "SECRET=x".to_owned()),
        Err(IndexError::InvalidInput(_))
    ));
    for i in 0..MAX_ACTIVE_WORKTREES {
        mgr.set_worktree_file(&format!("wt-{i}"), "src/a.rs", "fn a() {}".to_owned())?;
    }
    assert!(matches!(
        mgr.set_worktree_file("wt-overflow", "src/a.rs", "fn a() {}".to_owned()),
        Err(IndexError::InvalidInput(_))
    ));

    // Verify `srx-index map` skips `.env`, gitignored files, and secret-bearing files.
    let dir = temp_dir("map-filter")?;
    std::fs::create_dir_all(dir.join("src"))?;
    std::fs::create_dir_all(dir.join("ignored_dir"))?;
    std::fs::write(dir.join(".gitignore"), "ignored_dir/\n*.tmp\n!.env\n")?;
    std::fs::write(dir.join(".env"), "ENV_MARKER_DO_NOT_INDEX=1\n")?;
    std::fs::write(dir.join("ignored.tmp"), "pub fn tmp_fn() {}\n")?;
    std::fs::write(dir.join("ignored_dir/skip.rs"), "pub fn skip_fn() {}\n")?;
    std::fs::write(
        dir.join("src/leaked.rs"),
        "pub fn leaked_fn() { let _t = \"ghp_1234567890abcdefghij\"; }\n",
    )?;
    std::fs::write(
        dir.join("src/clean.rs"),
        "pub fn clean_marker_fn() -> u32 { 42 }\n",
    )?;

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-index"))
        .args(["map", "--workspace"])
        .arg(&dir)
        .arg("--json")
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("src/clean.rs"),
        "missing clean.rs in: {stdout}"
    );
    assert!(!stdout.contains(".env"), ".env leaked in: {stdout}");
    assert!(
        !stdout.contains("ignored.tmp"),
        "ignored.tmp leaked in: {stdout}"
    );
    assert!(
        !stdout.contains("skip.rs"),
        "ignored_dir/skip.rs leaked in: {stdout}"
    );
    assert!(
        !stdout.contains("leaked.rs"),
        "secret-bearing leaked.rs appeared in: {stdout}"
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
