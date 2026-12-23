//! Integration tests for the pure-Rust JSON-RPC 2.0 LSP client (`FF-147`).

use serde_json::json;
use srx_index::{
    DefaultLspPool, InMemoryLspTransport, IndexError, LspClient, LspDiagnosticSeverity,
    LspPoolSessionTracker, LspPosition, LspRange, LspServerSpec, MAX_LSP_DIAGNOSTIC_DOCS,
    MAX_LSP_FRAME_BYTES, decode_lsp_frame, encode_lsp_frame,
};
use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::PathBuf;

#[test]
fn framing_roundtrip_and_bounds_enforced() {
    let payload = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"});
    let encoded = encode_lsp_frame(&payload).unwrap_or_else(|e| panic!("encode failed: {e}"));
    let mut reader = Cursor::new(encoded);
    let decoded = decode_lsp_frame(&mut reader)
        .unwrap_or_else(|e| panic!("decode failed: {e}"))
        .unwrap_or_else(|| panic!("expected frame"));
    assert_eq!(decoded, payload);
    assert!(matches!(decode_lsp_frame(&mut reader), Ok(None)));

    let missing = Cursor::new(b"X-Other: 1\r\n\r\n{}".to_vec());
    let mut m = missing;
    assert!(matches!(
        decode_lsp_frame(&mut m),
        Err(IndexError::InvalidInput(_))
    ));

    let oversized = format!("content-length: {}\r\n\r\n", MAX_LSP_FRAME_BYTES + 1);
    let mut o = Cursor::new(oversized.into_bytes());
    assert!(matches!(
        decode_lsp_frame(&mut o),
        Err(IndexError::InvalidInput(_))
    ));
}

#[test]
fn server_spec_blocks_bidi_control_and_secret_env() {
    let clean = LspServerSpec {
        language_id: "rust".to_owned(),
        command: "rust-analyzer".to_owned(),
        args: vec!["--log-file".to_owned(), "/tmp/ra.log".to_owned()],
        workspace_root: PathBuf::from("/workspace"),
        env_allowlist: BTreeMap::from([("PATH".to_owned(), "/usr/bin".to_owned())]),
    };
    assert!(clean.validate().is_ok());

    let mut bad_bidi = clean.clone();
    bad_bidi.args.push("\u{202E}evil".to_owned());
    assert!(matches!(
        bad_bidi.validate(),
        Err(IndexError::InvalidInput(_))
    ));

    let mut bad_key = clean.clone();
    bad_key
        .env_allowlist
        .insert("OPENAI_API_KEY".to_owned(), "placeholder".to_owned());
    assert!(matches!(
        bad_key.validate(),
        Err(IndexError::InvalidInput(_))
    ));

    let mut bad_secret_val = clean;
    bad_secret_val
        .env_allowlist
        .insert("CUSTOM_CFG".to_owned(), "ghp_1234567890abcdef".to_owned());
    assert!(matches!(
        bad_secret_val.validate(),
        Err(IndexError::SecretBlocked)
    ));
}

#[test]
fn client_lifecycle_diagnostics_drain_and_all_queries() {
    let mut tx = InMemoryLspTransport::new();
    let range = LspRange {
        start: LspPosition {
            line: 0,
            character: 0,
        },
        end: LspPosition {
            line: 0,
            character: 4,
        },
    };
    let loc_json = json!({ "uri": "file:///a.rs", "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 4 } } });
    let r_json =
        json!({ "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 4 } });

    // id 1: initialize
    tx.push_incoming(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "capabilities": {
                "hoverProvider": true,
                "completionProvider": { "triggerCharacters": ["."] },
                "definitionProvider": true,
                "referencesProvider": true,
                "documentSymbolProvider": true,
                "renameProvider": true,
                "documentFormattingProvider": true
            }
        }
    }));
    // Intervening diagnostics notification before hover (id 2)
    tx.push_incoming(json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {
            "uri": "file:///a.rs",
            "diagnostics": [{
                "range": r_json,
                "severity": 1,
                "code": "E0425",
                "source": "rustc",
                "message": "cannot find value"
            }]
        }
    }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 2, "result": { "contents": { "kind": "markdown", "value": "`fn main()`" }, "range": r_json } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 3, "result": { "isIncomplete": false, "items": [{ "label": "println!", "kind": 15, "detail": "macro" }] } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 4, "result": { "signatures": [{ "label": "f(x: i32)", "parameters": [{ "label": "x: i32" }] }], "activeSignature": 0, "activeParameter": 0 } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 5, "result": loc_json }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 6, "result": [loc_json] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 7, "result": [loc_json] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 8, "result": [loc_json] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 9, "result": [loc_json] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 10, "result": [{ "name": "main", "kind": 12, "range": r_json, "selectionRange": r_json, "children": [] }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 11, "result": [{ "name": "main", "kind": 12, "location": loc_json }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 12, "result": [{ "title": "Fix it", "kind": "quickfix", "isPreferred": true, "edit": { "changes": { "file:///a.rs": [{ "range": r_json, "newText": "ok" }] } } }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 13, "result": { "changes": { "file:///a.rs": [{ "range": r_json, "newText": "entry" }] } } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 14, "result": [{ "position": { "line": 0, "character": 4 }, "label": ": i32", "kind": 1 }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 15, "result": [{ "range": r_json, "command": { "title": "Run", "command": "rust.run" } }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 16, "result": { "resultId": "1", "data": [0, 0, 2, 1, 0] } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 17, "result": [{ "startLine": 0, "endLine": 5, "kind": "region" }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 18, "result": { "ranges": [r_json] } }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 19, "result": [{ "range": r_json, "color": { "red": 1.0, "green": 0.5, "blue": 0.0, "alpha": 1.0 } }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 20, "result": [{ "range": r_json, "newText": "fn main() {}\n" }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 21, "result": [{ "name": "main", "kind": 12, "uri": "file:///a.rs", "range": r_json, "selectionRange": r_json }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 22, "result": [{ "name": "App", "kind": 23, "uri": "file:///a.rs", "range": r_json, "selectionRange": r_json }] }));
    tx.push_incoming(json!({ "jsonrpc": "2.0", "id": 23, "result": null }));

    let mut client = LspClient::new(tx);
    let caps = client
        .initialize("file:///workspace")
        .unwrap_or_else(|e| panic!("init failed: {e}"));
    assert!(client.is_initialized());
    assert!(caps.hover && caps.completion && caps.rename && caps.formatting);

    client
        .did_open("file:///a.rs", "rust", 1, "fn main() {}")
        .unwrap_or_else(|e| panic!("did_open failed: {e}"));
    client
        .did_change_full("file:///a.rs", 2, "fn main() { let x = 1; }")
        .unwrap_or_else(|e| panic!("did_change_full failed: {e}"));
    client
        .did_change_incremental("file:///a.rs", 3, range, "fn ")
        .unwrap_or_else(|e| panic!("did_change_incremental failed: {e}"));
    client
        .did_save("file:///a.rs", None)
        .unwrap_or_else(|e| panic!("did_save failed: {e}"));

    let pos = LspPosition {
        line: 0,
        character: 3,
    };
    let hover = client.hover("file:///a.rs", pos).unwrap_or(None);
    assert_eq!(
        hover.map(|h| h.contents_markdown),
        Some("`fn main()`".to_owned())
    );
    assert_eq!(client.diagnostics_for("file:///a.rs").len(), 1);
    assert_eq!(
        client.diagnostics_for("file:///a.rs")[0].severity,
        LspDiagnosticSeverity::Error
    );

    assert_eq!(
        client
            .completion("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert!(
        client
            .signature_help("file:///a.rs", pos)
            .unwrap_or(None)
            .is_some()
    );
    assert_eq!(
        client
            .goto_definition("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .goto_declaration("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .goto_type_definition("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .goto_implementation("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .references("file:///a.rs", pos, true)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .document_symbols("file:///a.rs")
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client.workspace_symbols("main").unwrap_or_default().len(),
        1
    );
    let diags = client.diagnostics_for("file:///a.rs").to_vec();
    let actions = client
        .code_actions("file:///a.rs", range, &diags)
        .unwrap_or_default();
    assert_eq!(actions.len(), 1);
    assert!(actions[0].is_preferred);
    assert!(
        client
            .rename("file:///a.rs", pos, "entry")
            .unwrap_or(None)
            .is_some()
    );
    assert_eq!(
        client
            .inlay_hints("file:///a.rs", range)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client.code_lens("file:///a.rs").unwrap_or_default().len(),
        1
    );
    assert!(
        client
            .semantic_tokens_full("file:///a.rs")
            .unwrap_or(None)
            .is_some()
    );
    assert_eq!(
        client
            .folding_ranges("file:///a.rs")
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .linked_editing_ranges("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .document_colors("file:///a.rs")
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .formatting("file:///a.rs", 4, true)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .prepare_call_hierarchy("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );
    assert_eq!(
        client
            .prepare_type_hierarchy("file:///a.rs", pos)
            .unwrap_or_default()
            .len(),
        1
    );

    client
        .did_close("file:///a.rs")
        .unwrap_or_else(|e| panic!("did_close failed: {e}"));
    client
        .shutdown()
        .unwrap_or_else(|e| panic!("shutdown failed: {e}"));
    assert!(!client.is_initialized());
}

#[tokio::test]
async fn pool_session_tracker_evicts_lru() {
    let pool = DefaultLspPool::default();
    let tracker = LspPoolSessionTracker::new(pool);
    let _ = tracker.touch_session("rust", "wt1").await;
    let _ = tracker.record_session_rss("rust", "wt1", 300 * 1024 * 1024);
    let _ = tracker.touch_session("typescript", "wt2").await;
    let _ = tracker.record_session_rss("typescript", "wt2", 250 * 1024 * 1024);
    assert_eq!(tracker.total_rss_bytes(), 550 * 1024 * 1024);
    let evicted = tracker
        .evict_to_budget(300 * 1024 * 1024)
        .await
        .unwrap_or(0);
    assert_eq!(evicted, 1);
    assert_eq!(tracker.total_rss_bytes(), 250 * 1024 * 1024);
}

#[test]
fn lsp_hardening_framing_drain_env_depth_color_and_diagnostics() {
    // 1. Frame smuggling / DoS cases.
    for raw in [
        b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}".as_slice(),
        b"Content-Length: +2\r\n\r\n{}".as_slice(),
        b"Content-Length: 0\r\n\r\n".as_slice(),
        b"Content-Length: 2\rX-Bad: 1\r\n\r\n{}".as_slice(),
        b"\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\nContent-Length: 2\r\n\r\n{}".as_slice(),
    ] {
        let mut cursor = Cursor::new(raw.to_vec());
        assert!(
            matches!(
                decode_lsp_frame(&mut cursor),
                Err(IndexError::InvalidInput(_))
            ),
            "expected InvalidInput for frame: {:?}",
            String::from_utf8_lossy(raw)
        );
    }

    // 2. Drain limit enforced on mismatched responses and server-to-client requests.
    let mut tx_mismatch = InMemoryLspTransport::new();
    tx_mismatch.push_incoming(json!({"jsonrpc": "2.0", "id": 1, "result": {}}));
    for _ in 0..1_030 {
        tx_mismatch.push_incoming(json!({"jsonrpc": "2.0", "id": 9999, "result": {}}));
    }
    let mut client_m = LspClient::new(tx_mismatch);
    let _ = client_m.initialize("file:///w");
    let res_m = client_m.hover(
        "file:///a.rs",
        LspPosition {
            line: 0,
            character: 0,
        },
    );
    assert!(matches!(res_m, Err(IndexError::InvalidInput(_))));

    let mut tx_srv_req = InMemoryLspTransport::new();
    tx_srv_req.push_incoming(json!({"jsonrpc": "2.0", "id": 1, "result": {}}));
    for i in 0..1_030 {
        tx_srv_req.push_incoming(json!({
            "jsonrpc": "2.0",
            "id": i + 5000,
            "method": "workspace/applyEdit",
            "params": {}
        }));
    }
    let mut client_r = LspClient::new(tx_srv_req);
    let _ = client_r.initialize("file:///w");
    let res_r = client_r.hover(
        "file:///a.rs",
        LspPosition {
            line: 0,
            character: 0,
        },
    );
    assert!(matches!(res_r, Err(IndexError::InvalidInput(_))));

    // 3. Expanded env blocklist, command/arg bounds, invisible chars, and symlink workspace_root.
    let base_spec = LspServerSpec {
        language_id: "rust".to_owned(),
        command: "rust-analyzer".to_owned(),
        args: Vec::new(),
        workspace_root: PathBuf::from("/workspace"),
        env_allowlist: BTreeMap::new(),
    };
    for forbidden in [
        "LD_AUDIT",
        "NODE_OPTIONS",
        "SRX_SECRET_SOCKET",
        "BASH_ENV",
        "GOOGLE_APP",
    ] {
        let mut s = base_spec.clone();
        s.env_allowlist.insert(forbidden.to_owned(), "1".to_owned());
        assert!(matches!(s.validate(), Err(IndexError::InvalidInput(_))));
    }
    let mut dash_cmd = base_spec.clone();
    dash_cmd.command = "-evil".to_owned();
    assert!(matches!(
        dash_cmd.validate(),
        Err(IndexError::InvalidInput(_))
    ));

    let mut too_many_args = base_spec.clone();
    too_many_args.args = vec!["x".to_owned(); 129];
    assert!(matches!(
        too_many_args.validate(),
        Err(IndexError::InvalidInput(_))
    ));

    let mut zwsp = base_spec.clone();
    zwsp.command = "rust\u{200B}-analyzer".to_owned();
    assert!(matches!(zwsp.validate(), Err(IndexError::InvalidInput(_))));

    #[cfg(unix)]
    {
        let tmp = std::env::temp_dir().join(format!("srx-lsp-sym-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let real_dir = tmp.join("real");
        let link_dir = tmp.join("link");
        std::fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        std::os::unix::fs::symlink(&real_dir, &link_dir).unwrap_or_else(|e| panic!("symlink: {e}"));
        let mut sym_spec = base_spec;
        sym_spec.workspace_root = link_dir;
        assert!(matches!(
            sym_spec.validate(),
            Err(IndexError::InvalidInput(_))
        ));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    // 4. Deeply nested documentSymbol (> 32 levels) terminates and caps total nodes.
    let r = json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}});
    let mut deep = json!({"name": "leaf", "kind": 12, "range": r, "selectionRange": r});
    for i in 0..45 {
        deep = json!({
            "name": format!("n{i}"),
            "kind": 5,
            "range": r,
            "selectionRange": r,
            "children": [deep]
        });
    }
    let mut tx_sym = InMemoryLspTransport::new();
    tx_sym.push_incoming(json!({"jsonrpc": "2.0", "id": 1, "result": {}}));
    tx_sym.push_incoming(json!({"jsonrpc": "2.0", "id": 2, "result": [deep]}));
    tx_sym.push_incoming(json!({
        "jsonrpc": "2.0",
        "id": 3,
        "result": [
            {"range": r, "color": {"red": 0.5, "green": 0.25, "blue": 1.0, "alpha": 0.0}},
            {"range": r, "color": {"red": 1.5, "green": 0.0, "blue": 0.0, "alpha": 1.0}},
            {"range": r, "color": {"red": -0.1, "green": 0.0, "blue": 0.0, "alpha": 1.0}}
        ]
    }));
    let mut client_s = LspClient::new(tx_sym);
    let _ = client_s.initialize("file:///w");
    let syms = client_s
        .document_symbols("file:///a.rs")
        .unwrap_or_else(|e| panic!("symbols: {e}"));
    fn count_nodes(list: &[srx_index::LspDocumentSymbol]) -> usize {
        list.iter().map(|s| 1 + count_nodes(&s.children)).sum()
    }
    let total = count_nodes(&syms);
    assert!(total <= 33);

    let colors = client_s
        .document_colors("file:///a.rs")
        .unwrap_or_else(|e| panic!("colors: {e}"));
    assert_eq!(colors.len(), 1);

    // 5. publishDiagnostics caps distinct document URIs at MAX_LSP_DIAGNOSTIC_DOCS and ignores BiDi URIs.
    let mut tx_diag = InMemoryLspTransport::new();
    tx_diag.push_incoming(json!({"jsonrpc": "2.0", "id": 1, "result": {}}));
    tx_diag.push_incoming(json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {
            "uri": "file:///bidi\u{202E}.rs",
            "diagnostics": [{"range": r, "message": "bad"}]
        }
    }));
    for (batch, next_id) in (0..3).zip(2u64..) {
        for j in 0..700 {
            let i = batch * 700 + j;
            tx_diag.push_incoming(json!({
                "jsonrpc": "2.0",
                "method": "textDocument/publishDiagnostics",
                "params": {
                    "uri": format!("file:///d{i}.rs"),
                    "diagnostics": [{"range": r, "message": "err"}]
                }
            }));
        }
        tx_diag.push_incoming(json!({"jsonrpc": "2.0", "id": next_id, "result": null}));
    }
    let mut client_d = LspClient::new(tx_diag);
    let _ = client_d.initialize("file:///w");
    for _ in 0..3 {
        let _ = client_d.hover(
            "file:///a.rs",
            LspPosition {
                line: 0,
                character: 0,
            },
        );
    }
    assert!(
        client_d
            .diagnostics_for("file:///bidi\u{202E}.rs")
            .is_empty()
    );
    assert_eq!(MAX_LSP_DIAGNOSTIC_DOCS, 2_048);
    assert_eq!(client_d.diagnostics_for("file:///d0.rs").len(), 1);
    assert_eq!(client_d.diagnostics_for("file:///d2047.rs").len(), 1);
    assert!(client_d.diagnostics_for("file:///d2099.rs").is_empty());
}
