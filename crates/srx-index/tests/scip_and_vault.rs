use srx_index::{
    CasSpanStore, CodeGraphQueryKind, CodeGraphRequest, GraphCompleteness, MAX_VAULT_SNIPPET_BYTES,
    SUPPORTED_AI_VAULT_CLIS, SearchIndex, SqliteSearchIndex, extract_scip_document,
    parse_external_conversation_bytes, resolve_cross_file_edges, scrub_vault_text,
    validate_external_import_path,
};
use srx_onnx::OfflineEmbedder;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Oid, RepoHashAlgo, TrustRank};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-idx-v02-{label}-{}-{seq}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn oid(byte: u8) -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [byte; 32],
    }
}

#[tokio::test]
async fn scip_semantic_call_graph_extracts_resolves_and_enforces_exclusions() {
    let dir = temp_dir("scip");
    fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| panic!("mkdir src: {e}"));
    fs::create_dir_all(dir.join("ignored")).unwrap_or_else(|e| panic!("mkdir ignored: {e}"));
    fs::create_dir_all(dir.join(".srx")).unwrap_or_else(|e| panic!("mkdir .srx: {e}"));

    fs::write(dir.join(".gitignore"), "ignored/\n").unwrap_or_else(|e| panic!("gitignore: {e}"));
    fs::write(
        dir.join("src/main.rs"),
        "pub trait Runner {}\npub struct App;\nimpl Runner for App {}\npub fn entry() {\n    helper_fn();\n}\n",
    )
    .unwrap_or_else(|e| panic!("main.rs: {e}"));
    fs::write(
        dir.join("src/util.rs"),
        "pub fn helper_fn() {\n    leaf_task();\n}\npub fn leaf_task() {}\n",
    )
    .unwrap_or_else(|e| panic!("util.rs: {e}"));
    fs::write(
        dir.join("src/web.ts"),
        "export function renderApp() { helper_fn(); }\n",
    )
    .unwrap_or_else(|e| panic!("web.ts: {e}"));
    fs::write(dir.join("src/job.py"), "def run_job():\n    leaf_task()\n")
        .unwrap_or_else(|e| panic!("job.py: {e}"));
    fs::write(
        dir.join("src/svc.go"),
        "func StartSvc() {\n    leaf_task()\n}\n",
    )
    .unwrap_or_else(|e| panic!("svc.go: {e}"));
    fs::write(dir.join("ignored/skip.rs"), "pub fn skipped_sym() {}\n")
        .unwrap_or_else(|e| panic!("skip.rs: {e}"));
    fs::write(dir.join(".env"), "SECRET_FN=1\n").unwrap_or_else(|e| panic!(".env: {e}"));
    fs::write(dir.join(".srx/hidden.rs"), "pub fn secret_cfg() {}\n")
        .unwrap_or_else(|e| panic!("hidden.rs: {e}"));

    #[cfg(unix)]
    {
        let outside = temp_dir("scip-out");
        fs::write(outside.join("leak.rs"), "pub fn symlink_leak() {}\n")
            .unwrap_or_else(|e| panic!("leak.rs: {e}"));
        let _ = std::os::unix::fs::symlink(outside.join("leak.rs"), dir.join("src/link.rs"));
    }

    // Unit check: cross-file resolution.
    let d1 = extract_scip_document("src/a.rs", "pub fn alpha() { beta(); }\n");
    let d2 = extract_scip_document("src/b.rs", "pub fn beta() {}\n");
    let (syms, edges) = resolve_cross_file_edges(&[d1, d2]);
    assert_eq!(syms.len(), 2);
    assert!(
        edges
            .iter()
            .any(|e| e.from_symbol == "scip:src/a.rs#alpha" && e.to_symbol == "scip:src/b.rs#beta")
    );

    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open: {e}"));
    // Starts Partial before full SCIP indexing.
    idx.set_graph_stamp(oid(1), GraphCompleteness::Partial)
        .unwrap_or_else(|e| panic!("stamp: {e}"));

    let summary = idx
        .index_workspace_scip(&dir, oid(2))
        .unwrap_or_else(|e| panic!("index_workspace_scip: {e}"));
    assert_eq!(summary.files_indexed, 5);
    assert_eq!(summary.completeness, GraphCompleteness::Complete);
    assert!(summary.symbols_indexed >= 7);
    assert!(summary.edges_indexed >= 4);

    // Enriched GraphSymbol returns real file_id, line, and kind.
    let sym_resp = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphSymbol,
            symbol: Some("scip:src/main.rs#entry".to_owned()),
            target: None,
            max_depth: 2,
            expected_tree_oid: Some(oid(2)),
        })
        .await
        .unwrap_or_else(|e| panic!("GraphSymbol: {e}"));
    assert_eq!(sym_resp.completeness, GraphCompleteness::Complete);
    assert!(!sym_resp.reachability_unknown);
    assert_eq!(sym_resp.nodes[0].file_id, "src/main.rs");
    assert_eq!(sym_resp.nodes[0].line, 4);
    assert_eq!(sym_resp.nodes[0].kind, "function");

    // GraphPath resolves entry -> helper_fn -> leaf_task across files.
    let path_resp = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphPath,
            symbol: Some("scip:src/main.rs#entry".to_owned()),
            target: Some("scip:src/util.rs#leaf_task".to_owned()),
            max_depth: 4,
            expected_tree_oid: Some(oid(2)),
        })
        .await
        .unwrap_or_else(|e| panic!("GraphPath: {e}"));
    assert!(!path_resp.reachability_unknown);
    assert_eq!(path_resp.edges.len(), 2);

    // Mismatched expected_tree_oid reports Stale.
    let stale_resp = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphStatus,
            symbol: None,
            target: None,
            max_depth: 1,
            expected_tree_oid: Some(oid(9)),
        })
        .await
        .unwrap_or_else(|e| panic!("GraphStatus stale: {e}"));
    assert_eq!(stale_resp.completeness, GraphCompleteness::Stale);

    // Excluded files never entered the graph.
    let skip_resp = idx
        .query_code_graph(&CodeGraphRequest {
            kind: CodeGraphQueryKind::GraphSymbol,
            symbol: Some("scip:ignored/skip.rs#skipped_sym".to_owned()),
            target: None,
            max_depth: 1,
            expected_tree_oid: Some(oid(2)),
        })
        .await
        .unwrap_or_else(|e| panic!("skip_resp: {e}"));
    assert!(skip_resp.reachability_unknown);

    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn ai_vault_imports_scrubs_secrets_searches_cross_cli_and_rebuilds() {
    assert!(SUPPORTED_AI_VAULT_CLIS.len() >= 20);
    let (clean, red_count) = scrub_vault_text("token sk-1234567890abcdefghijklmnop ok");
    assert!(red_count >= 1);
    assert!(!clean.contains("sk-1234567890abcdefghijklmnop"));
    assert_eq!(
        LinearSecretMatcher::new().scan(clean.as_bytes()),
        ScrubStatus::Clean
    );

    let dir = temp_dir("vault");
    let claude_path = dir.join("claude.jsonl");
    fs::write(
        &claude_path,
        concat!(
            "{\"role\":\"user\",\"content\":\"Debug routing with key sk-1234567890abcdefghijklmnop\"}\n",
            "{\"role\":\"assistant\",\"content\":\"Check cedar invariant five for airgap routing.\"}\n"
        ),
    )
    .unwrap_or_else(|e| panic!("claude.jsonl: {e}"));

    let chatgpt_path = dir.join("chatgpt.json");
    fs::write(
        &chatgpt_path,
        r#"{"mapping":{"n1":{"message":{"author":{"role":"user"},"content":{"parts":["Compare SQLite FTS5 ranking with BM25"]}}},"n2":{"message":{"author":{"role":"assistant"},"content":{"parts":["Fuse FTS5 and cosine via RRF k=60."]}}}}}"#,
    )
    .unwrap_or_else(|e| panic!("chatgpt.json: {e}"));

    let md_path = dir.join("notes.md");
    fs::write(
        &md_path,
        "# User\nExplain routing backoff timing.\n\n## Assistant\nUse exponential backoff capped at 30 seconds.\n",
    )
    .unwrap_or_else(|e| panic!("notes.md: {e}"));

    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open: {e}"));

    let r_claude = idx
        .import_external_conversation_file("claude", "sess-1", &claude_path, 100)
        .unwrap_or_else(|e| panic!("import claude: {e}"));
    assert_eq!(r_claude.trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(r_claude.turns_imported, 2);
    assert!(r_claude.secret_redactions >= 1);

    // CAS bundle contains only scrubbed text (zero leaked secret bytes).
    let cas_len = idx
        .cas_blob_len(r_claude.cas_digest)
        .await
        .unwrap_or_else(|e| panic!("cas len: {e}"));
    let cas_bytes = idx
        .read_cas_span(r_claude.cas_digest, 0, cas_len as u32)
        .await
        .unwrap_or_else(|e| panic!("cas read: {e}"));
    let cas_text = String::from_utf8(cas_bytes).unwrap_or_default();
    assert!(!cas_text.contains("sk-1234567890abcdefghijklmnop"));

    let r_gpt = idx
        .import_external_conversation_file("chatgpt", "sess-2", &chatgpt_path, 200)
        .unwrap_or_else(|e| panic!("import chatgpt: {e}"));
    assert_eq!(r_gpt.turns_imported, 2);

    let r_md = idx
        .import_external_conversation_file("codex", "sess-3", &md_path, 300)
        .unwrap_or_else(|e| panic!("import md: {e}"));
    assert!(r_md.turns_imported >= 2);

    // Cross-CLI FTS5 search finds hits stamped UntrustedExternal with bounded snippets.
    let hits = idx
        .search_ai_vault("routing", None, 10)
        .unwrap_or_else(|e| panic!("search all: {e}"));
    assert!(hits.len() >= 2);
    assert!(
        hits.iter()
            .all(|h| h.trust_rank == TrustRank::UntrustedExternal)
    );
    assert!(
        hits.iter()
            .all(|h| h.snippet.len() <= MAX_VAULT_SNIPPET_BYTES)
    );

    let claude_only = idx
        .search_ai_vault("routing", Some("claude"), 10)
        .unwrap_or_else(|e| panic!("search claude: {e}"));
    assert!(!claude_only.is_empty());
    assert!(claude_only.iter().all(|h| h.source_tool == "claude"));

    // CQRS rebuild from canonical records preserves scrubbed transcripts.
    let (records, _) = parse_external_conversation_bytes(
        "claude",
        "sess-1",
        &fs::read(&claude_path).unwrap_or_default(),
        100,
    )
    .unwrap_or_else(|e| panic!("parse: {e}"));
    idx.rebuild_from_canonical(&[], &records)
        .await
        .unwrap_or_else(|e| panic!("rebuild: {e}"));
    let after = idx
        .search_ai_vault("airgap", Some("claude"), 5)
        .unwrap_or_else(|e| panic!("search after rebuild: {e}"));
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].trust_rank, TrustRank::UntrustedExternal);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ai_vault_refuses_foreign_dbs_cookies_env_and_symlinks() {
    let dir = temp_dir("refuse");
    let sqlite_ext = dir.join("history.sqlite");
    fs::write(&sqlite_ext, b"not a chat").unwrap_or_else(|e| panic!("write: {e}"));
    assert!(validate_external_import_path(&sqlite_ext).is_err());

    let db_ext = dir.join("state.db");
    fs::write(&db_ext, b"not a chat").unwrap_or_else(|e| panic!("write: {e}"));
    assert!(validate_external_import_path(&db_ext).is_err());

    let cookies = dir.join("Cookies");
    fs::write(&cookies, b"cookie data").unwrap_or_else(|e| panic!("write: {e}"));
    assert!(validate_external_import_path(&cookies).is_err());

    let env_file = dir.join(".env.local");
    fs::write(&env_file, b"SECRET=1").unwrap_or_else(|e| panic!("write: {e}"));
    assert!(validate_external_import_path(&env_file).is_err());

    // Disguised SQLite file with .json extension must be refused via magic header.
    let disguised = dir.join("export.json");
    fs::write(&disguised, b"SQLite format 3\0some db bytes")
        .unwrap_or_else(|e| panic!("write: {e}"));
    let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open: {e}"));
    assert!(
        idx.import_external_conversation_file("claude", "s1", &disguised, 1)
            .is_err()
    );

    #[cfg(unix)]
    {
        let target = dir.join("real.md");
        fs::write(&target, b"hello").unwrap_or_else(|e| panic!("write: {e}"));
        let sym = dir.join("link.md");
        let _ = std::os::unix::fs::symlink(&target, &sym);
        assert!(validate_external_import_path(&sym).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ai_vault_hardening_rejects_traversal_chat_db_wal_ancestor_symlinks_and_scrubs_bearer() {
    let dir = temp_dir("vault-harden");
    assert!(validate_external_import_path(&dir.join("..").join("escape.json")).is_err());
    assert!(validate_external_import_path(&dir.join("bad\nname.json")).is_err());

    let wal = dir.join("chat.db-wal");
    fs::write(&wal, b"wal").unwrap_or_else(|e| panic!("write wal: {e}"));
    assert!(validate_external_import_path(&wal).is_err());

    let creds = dir.join("credentials.json");
    fs::write(&creds, b"{}").unwrap_or_else(|e| panic!("write creds: {e}"));
    assert!(validate_external_import_path(&creds).is_err());

    #[cfg(unix)]
    {
        let real_dir = dir.join("real-dir");
        fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir real: {e}"));
        let inside = real_dir.join("chat.json");
        fs::write(&inside, b"{}").unwrap_or_else(|e| panic!("write inside: {e}"));
        let link_dir = dir.join("link-dir");
        std::os::unix::fs::symlink(&real_dir, &link_dir)
            .unwrap_or_else(|e| panic!("symlink dir: {e}"));
        assert!(validate_external_import_path(&link_dir.join("chat.json")).is_err());
    }

    let (clean, count) =
        scrub_vault_text("Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload \x1b\u{202E}end");
    assert!(count >= 1);
    assert!(!clean.contains("eyJhbGciOiJIUzI1NiJ9"));
    assert!(!clean.contains('\x1b'));
    assert!(!clean.contains('\u{202E}'));

    assert!(parse_external_conversation_bytes(&"a".repeat(65), "s1", b"hi", 1).is_err());
    assert!(parse_external_conversation_bytes("claude", "bad\nsession", b"hi", 1).is_err());

    let _ = fs::remove_dir_all(&dir);
}
