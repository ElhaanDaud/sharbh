#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_index::{
    AiVaultSearchHit, CodeGraphRequest, DefaultLspPool, LspPool, ScipDocument, SearchHit,
    SearchIndex, SqliteSearchIndex, VaultImportResult, WorktreeOverlayManager,
    is_excluded_index_path, parse_external_conversation_bytes, scan_workspace_scip_documents,
    validate_external_import_path,
};
use srx_onnx::OfflineEmbedder;
use srx_proto::{Oid, RepoHashAlgo, TrustRank};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-index-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn open_enforces_0600_and_rejects_symlinks_and_sidecars() {
    let dir = temp_dir("db-open");
    let db_path = dir.join("srx-index.db");
    let idx = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    drop(idx);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta =
            std::fs::symlink_metadata(&db_path).unwrap_or_else(|e| panic!("stat db failed: {e}"));
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);

        let victim = dir.join("victim.txt");
        std::fs::write(&victim, "keep").unwrap_or_else(|e| panic!("write victim: {e}"));

        let sym_db = dir.join("sym.db");
        std::os::unix::fs::symlink(&victim, &sym_db).unwrap_or_else(|e| panic!("symlink db: {e}"));
        assert!(
            SqliteSearchIndex::open(&sym_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );

        let wal_db = dir.join("wal-attack.db");
        let wal_link = dir.join("wal-attack.db-wal");
        std::os::unix::fs::symlink(&victim, &wal_link)
            .unwrap_or_else(|e| panic!("symlink wal: {e}"));
        assert!(
            SqliteSearchIndex::open(&wal_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );

        let jrn_db = dir.join("jrn-attack.db");
        let jrn_link = dir.join("jrn-attack.db-journal");
        std::os::unix::fs::symlink(&victim, &jrn_link)
            .unwrap_or_else(|e| panic!("symlink journal: {e}"));
        assert!(
            SqliteSearchIndex::open(&jrn_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );
    }

    let bidi_path = dir.join("bad\u{202E}db");
    assert!(SqliteSearchIndex::open(&bidi_path, Arc::new(OfflineEmbedder::unavailable())).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gitignore_loader_ignores_symlinked_gitignore() {
    let dir = temp_dir("gitignore-sym");
    let secret_target = dir.join("outside.txt");
    std::fs::write(&secret_target, "*.rs\n").unwrap_or_else(|e| panic!("write target: {e}"));

    #[cfg(unix)]
    {
        use srx_index::GitignoreMatcher;
        let gi = dir.join(".gitignore");
        std::os::unix::fs::symlink(&secret_target, &gi)
            .unwrap_or_else(|e| panic!("symlink .gitignore: {e}"));
        let matcher = GitignoreMatcher::load_root_gitignore(&dir);
        assert!(!matcher.is_ignored("src/main.rs", false));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn excluded_index_paths_block_expanded_sensitive_files() {
    for path in [
        ".srx/config.toml",
        ".SRX/state.db",
        ".ssh/id_dsa",
        ".aws/credentials",
        ".gnupg/secring.gpg",
        ".pgpass",
        ".git-credentials",
        ".my.cnf",
        ".vault-token",
        ".htpasswd",
        ".pip.conf",
        ".mcp.json",
        "_netrc",
        "authorized_keys",
        "master.key",
        "terraform.tfstate",
        "shadow",
        "cert.p8",
        "key.jwk",
        "app.keystore",
        "secrets.yaml",
        "secrets",
    ] {
        assert!(
            is_excluded_index_path(path),
            "expected path to be excluded: {path}"
        );
    }
    assert!(!is_excluded_index_path("src/main.rs"));
    assert!(!is_excluded_index_path("docs/guide.md"));
}

#[test]
fn vault_guards_reject_bidi_and_expanded_sensitive_paths() {
    let dir = temp_dir("vault-harden");
    let ssh_dir = dir.join(".ssh");
    std::fs::create_dir_all(&ssh_dir).unwrap_or_else(|e| panic!("mkdir .ssh: {e}"));
    let ssh_note = ssh_dir.join("note.md");
    std::fs::write(&ssh_note, "hello").unwrap_or_else(|e| panic!("write note: {e}"));
    assert!(validate_external_import_path(&ssh_note).is_err());

    let master_key = dir.join("master.key");
    std::fs::write(&master_key, "secret").unwrap_or_else(|e| panic!("write master.key: {e}"));
    assert!(validate_external_import_path(&master_key).is_err());

    let p8_file = dir.join("apple.p8");
    std::fs::write(&p8_file, "secret").unwrap_or_else(|e| panic!("write apple.p8: {e}"));
    assert!(validate_external_import_path(&p8_file).is_err());

    let bidi_file = dir.join("chat\u{202E}txt.md");
    std::fs::write(&bidi_file, "hello").unwrap_or_else(|e| panic!("write bidi: {e}"));
    assert!(validate_external_import_path(&bidi_file).is_err());

    let payload = b"# Turn\nhello world\n";
    assert!(parse_external_conversation_bytes("claude\u{202E}", "sess-1", payload, 1).is_err());
    assert!(parse_external_conversation_bytes("claude", "sess\u{2066}-1", payload, 1).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invisible_and_bidi_controls_rejected_and_stripped() {
    let dir = temp_dir("invisible-ctrl");
    let invisible_samples = ['\u{200B}', '\u{200D}', '\u{2028}', '\u{2060}', '\u{FEFF}'];
    let pool = DefaultLspPool::default();
    let base = Arc::new(
        SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("open_in_memory failed: {e}")),
    );
    let overlay = WorktreeOverlayManager::new(
        Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0u8; 32],
        },
        base,
    );
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("tokio rt: {e}"));

    for ch in invisible_samples {
        let bad_db = dir.join(format!("idx{ch}db"));
        assert!(
            SqliteSearchIndex::open(&bad_db, Arc::new(OfflineEmbedder::unavailable())).is_err(),
            "expected db open to reject U+{:04X}",
            ch as u32
        );
        let bad_file = dir.join(format!("note{ch}.md"));
        let _ = std::fs::write(&bad_file, "hello");
        assert!(
            validate_external_import_path(&bad_file).is_err(),
            "expected vault path check to reject U+{:04X}",
            ch as u32
        );
        let payload = format!("# Turn\nalpha{ch}beta\n");
        assert!(
            parse_external_conversation_bytes(
                &format!("claude{ch}"),
                "sess-1",
                payload.as_bytes(),
                1
            )
            .is_err()
        );
        let (records, _) =
            parse_external_conversation_bytes("claude", "sess-1", payload.as_bytes(), 1)
                .unwrap_or_else(|e| panic!("parse failed: {e}"));
        assert!(
            records.iter().all(|r| !r.body.contains(ch)),
            "expected stripped body to exclude U+{:04X}",
            ch as u32
        );
        assert!(
            rt.block_on(pool.touch(&format!("rust{ch}"), "wt-1"))
                .is_err(),
            "expected LSP pool to reject U+{:04X}",
            ch as u32
        );
        assert!(
            overlay
                .set_worktree_file("wt-1", &format!("src/lib{ch}.rs"), "fn a() {}".to_owned())
                .is_err(),
            "expected overlay to reject U+{:04X}",
            ch as u32
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn db_path_rejects_parent_traversal_and_non_regular_files() {
    let dir = temp_dir("db-nonfile");
    let traversal = dir.join("..").join("escape.db");
    assert!(SqliteSearchIndex::open(&traversal, Arc::new(OfflineEmbedder::unavailable())).is_err());

    let subdir = dir.join("dir-as-db");
    std::fs::create_dir_all(&subdir).unwrap_or_else(|e| panic!("mkdir subdir: {e}"));
    assert!(SqliteSearchIndex::open(&subdir, Arc::new(OfflineEmbedder::unavailable())).is_err());

    #[cfg(unix)]
    {
        let fifo = dir.join("fifo.db");
        let status = Command::new("mkfifo").arg(&fifo).status();
        if matches!(status, Ok(s) if s.success()) {
            assert!(
                SqliteSearchIndex::open(&fifo, Arc::new(OfflineEmbedder::unavailable())).is_err()
            );
        }
        let real_db = dir.join("sidecar.db");
        let wal_fifo = dir.join("sidecar.db-wal");
        let status_wal = Command::new("mkfifo").arg(&wal_fifo).status();
        if matches!(status_wal, Ok(s) if s.success()) {
            assert!(
                SqliteSearchIndex::open(&real_db, Arc::new(OfflineEmbedder::unavailable()))
                    .is_err()
            );
        }
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn oversized_fts_query_and_bad_vault_tool_filter_handled_safely() {
    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open_in_memory failed: {e}"));
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("tokio rt: {e}"));
    rt.block_on(idx.index_blob(
        "src/lib.rs",
        "alpha needle token",
        TrustRank::RepoUnverified,
        1,
    ))
    .unwrap_or_else(|e| panic!("index_blob failed: {e}"));

    let huge_query = (0..400)
        .map(|i| format!("tok{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let hits = rt
        .block_on(idx.search_rrf(&huge_query, 10, 0.0))
        .unwrap_or_else(|e| panic!("search_rrf huge query failed: {e}"));
    assert!(hits.len() <= 10);

    let vault_hits = idx
        .search_ai_vault(&huge_query, None, 10)
        .unwrap_or_else(|e| panic!("search_ai_vault huge query failed: {e}"));
    assert!(vault_hits.len() <= 10);

    assert!(
        idx.search_ai_vault("needle", Some("claude\u{202E}"), 5)
            .is_err()
    );
    assert!(idx.search_ai_vault("needle", Some("   "), 5).is_err());
    assert!(
        idx.search_ai_vault("needle", Some(&"a".repeat(65)), 5)
            .is_err()
    );
}

#[test]
fn lsp_pool_rejects_oversized_ids() {
    let pool = DefaultLspPool::default();
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("tokio rt: {e}"));
    let over = "x".repeat(257);
    assert!(rt.block_on(pool.touch(&over, "wt-1")).is_err());
    assert!(rt.block_on(pool.touch("rust", &over)).is_err());
}

#[test]
fn overlay_and_excluded_paths_reject_traversal_and_cloud_dirs() {
    for path in [
        ".gemini/oauth_creds.json",
        ".kube/config",
        ".docker/config.json",
        ".azure/accessTokens.json",
    ] {
        assert!(
            is_excluded_index_path(path),
            "expected path excluded: {path}"
        );
    }

    let base = Arc::new(
        SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("open_in_memory failed: {e}")),
    );
    let overlay = WorktreeOverlayManager::new(
        Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0u8; 32],
        },
        base,
    );
    for bad in [
        "../secret.rs",
        "src/../../secret.rs",
        "/etc/passwd",
        "src\\lib.rs",
        ".gemini/settings.json",
        ".kube/config",
        ".docker/config.json",
        ".azure/credentials",
    ] {
        assert!(
            overlay
                .set_worktree_file("wt-1", bad, "fn main() {}".to_owned())
                .is_err(),
            "expected set_worktree_file to reject {bad}"
        );
    }
    assert!(
        overlay
            .delete_worktree_file("wt-1", "../escape.rs")
            .is_err()
    );
    assert!(overlay.delete_worktree_file("wt-1", "/abs/path").is_err());
    assert!(overlay.delete_worktree_file("wt-1", "a\\b.rs").is_err());
}

#[test]
fn scip_scanner_rejects_bad_roots_and_skips_symlinks() {
    let dir = temp_dir("scip-harden");
    assert!(scan_workspace_scip_documents(&PathBuf::from("")).is_err());
    assert!(scan_workspace_scip_documents(&dir.join("bad\u{202E}dir")).is_err());

    let real_rs = dir.join("ok.rs");
    std::fs::write(&real_rs, "pub fn alpha() {}\n").unwrap_or_else(|e| panic!("write ok.rs: {e}"));

    #[cfg(unix)]
    {
        let outside = dir
            .parent()
            .unwrap_or(&dir)
            .join(format!("srx-index-outside-{}.rs", std::process::id()));
        std::fs::write(&outside, "pub fn leaked() {}\n")
            .unwrap_or_else(|e| panic!("write outside: {e}"));
        let link = dir.join("link.rs");
        std::os::unix::fs::symlink(&outside, &link)
            .unwrap_or_else(|e| panic!("symlink link.rs: {e}"));
        let (docs, _truncated) =
            scan_workspace_scip_documents(&dir).unwrap_or_else(|e| panic!("scan failed: {e}"));
        let _ = std::fs::remove_file(&outside);
        assert!(docs.iter().any(|d| d.file_id == "ok.rs"));
        assert!(!docs.iter().any(|d| d.file_id == "link.rs"));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn serde_structs_deny_unknown_fields() {
    let search_hit = r#"{"file_id":"a","symbol_id":null,"line_start":1,"line_end":1,"snippet":"s","rrf_score":0.1,"trust_rank":"RepoUnverified","extra":1}"#;
    assert!(serde_json::from_str::<SearchHit>(search_hit).is_err());

    let graph_req = r#"{"kind":"GraphStatus","symbol":null,"target":null,"max_depth":2,"expected_tree_oid":null,"extra":true}"#;
    assert!(serde_json::from_str::<CodeGraphRequest>(graph_req).is_err());

    let vault_hit = r#"{"source_tool":"claude","session_key":"s","turn_index":0,"snippet":"x","trust_rank":"UntrustedExternal","imported_ns":1,"extra":1}"#;
    assert!(serde_json::from_str::<AiVaultSearchHit>(vault_hit).is_err());

    let vault_res = r#"{"manifest_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"source_tool":"claude","session_key":"s","cas_digest":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"turns_imported":1,"secret_redactions":0,"trust_rank":"UntrustedExternal","extra":1}"#;
    assert!(serde_json::from_str::<VaultImportResult>(vault_res).is_err());

    let scip_doc = r#"{"file_id":"a.rs","language":"rust","symbols":[],"edges":[],"extra":1}"#;
    assert!(serde_json::from_str::<ScipDocument>(scip_doc).is_err());
}

#[test]
fn cli_rejects_bad_db_unknown_flags_and_skips_symlinks() {
    let bin = env!("CARGO_BIN_EXE_srx-index");
    let dir = temp_dir("cli-harden");
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    std::fs::write(ws.join("good.rs"), "pub fn good_symbol() {}\n")
        .unwrap_or_else(|e| panic!("write good.rs: {e}"));

    let bad_db_trav = dir.join("..").join("bad.db");
    let out_trav = Command::new(bin)
        .args(["status", "--db", &bad_db_trav.to_string_lossy()])
        .output()
        .unwrap_or_else(|e| panic!("run cli status trav: {e}"));
    assert!(!out_trav.status.success());

    let bad_db_bidi = dir.join("bad\u{202E}.db");
    let out_bidi = Command::new(bin)
        .args(["status", "--db", &bad_db_bidi.to_string_lossy()])
        .output()
        .unwrap_or_else(|e| panic!("run cli status bidi: {e}"));
    assert!(!out_bidi.status.success());

    let out_vi = Command::new(bin)
        .args(["vault-import", "--bogus"])
        .output()
        .unwrap_or_else(|e| panic!("run cli vault-import: {e}"));
    assert!(!out_vi.status.success());

    let out_vs = Command::new(bin)
        .args(["vault-search", "--bogus"])
        .output()
        .unwrap_or_else(|e| panic!("run cli vault-search: {e}"));
    assert!(!out_vs.status.success());

    #[cfg(unix)]
    {
        let secret = dir.join("secret.rs");
        std::fs::write(&secret, "pub fn symlink_secret_symbol() {}\n")
            .unwrap_or_else(|e| panic!("write secret.rs: {e}"));
        std::os::unix::fs::symlink(&secret, ws.join("linked.rs"))
            .unwrap_or_else(|e| panic!("symlink linked.rs: {e}"));
    }

    let out_map = Command::new(bin)
        .args([
            "map",
            "--workspace",
            &ws.to_string_lossy(),
            "--query",
            "good_symbol",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("run cli map: {e}"));
    assert!(out_map.status.success());
    let stdout = String::from_utf8_lossy(&out_map.stdout);
    assert!(stdout.contains("good.rs"));
    assert!(!stdout.contains("linked.rs"));

    let out_map_sym = Command::new(bin)
        .args([
            "map",
            "--workspace",
            &ws.to_string_lossy(),
            "--query",
            "symlink_secret_symbol",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("run cli map sym: {e}"));
    assert!(out_map_sym.status.success());
    let stdout_sym = String::from_utf8_lossy(&out_map_sym.stdout);
    assert!(!stdout_sym.contains("linked.rs"));

    let _ = std::fs::remove_dir_all(&dir);
}
