//! Integration tests for RSCode / native IDE parity endpoints and HTML panel inside `srx-web`.

use srx_proto::EgressTier;
use srx_web::ui::{PolicyProbeInput, WorkspaceView, render_workspace_page};
use srx_web::{
    DaemonSnapshot, WebSecurityConfig, WebServer, WebSessionSummary, WorkspacePlanBoard,
};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::thread;

fn send_http(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: &str,
    bearer: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
    let auth = bearer
        .map(|t| format!("Authorization: Bearer {t}\r\n"))
        .unwrap_or_default();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read: {e}"));
    let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head
        .lines()
        .next()
        .unwrap_or("HTTP/1.1 0")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    (status, body_part.to_owned())
}

fn call_once(
    server: &Arc<WebServer>,
    method: &str,
    path: &str,
    body: &str,
    bearer: Option<&str>,
) -> (u16, String) {
    let srv = Arc::clone(server);
    let h = thread::spawn(move || {
        let _ = srv.serve_once();
    });
    let resp = send_http(server.local_addr(), method, path, body, bearer);
    let _ = h.join();
    resp
}

#[test]
fn web_ide_state_import_vscode_and_workspace_html() {
    let dir = std::env::temp_dir().join(format!("srx-web-ide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".vscode")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(
        dir.join(".vscode/settings.json"),
        "// comment\n{ \"editor.minimap.enabled\": false, \"telemetry.enableTelemetry\": true }\n",
    )
    .unwrap_or_else(|e| panic!("write settings: {e}"));
    fs::write(
        dir.join(".vscode/keybindings.json"),
        "[{ \"key\": \"ctrl+p\", \"command\": \"workbench.action.quickOpen\" }]\n",
    )
    .unwrap_or_else(|e| panic!("write keybindings: {e}"));

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        workspace_dir: Some(dir.clone()),
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));

    // Mint + claim a loopback session token.
    let (mint_status, mint_body) = call_once(
        &server,
        "POST",
        "/api/v1/pair/mint",
        "{\"role\":\"Operator\"}",
        None,
    );
    assert_eq!(mint_status, 200, "mint body: {mint_body}");
    let mint_json: serde_json::Value =
        serde_json::from_str(&mint_body).unwrap_or_else(|e| panic!("mint json: {e}"));
    let claim_body = serde_json::json!({ "ticket": mint_json["ticket"] }).to_string();
    let (claim_status, claim_body) =
        call_once(&server, "POST", "/api/v1/pair/claim", &claim_body, None);
    assert_eq!(claim_status, 200, "claim body: {claim_body}");
    let claim_json: serde_json::Value =
        serde_json::from_str(&claim_body).unwrap_or_else(|e| panic!("claim json: {e}"));
    let bearer = claim_json
        .get("session_token")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| panic!("missing session_token: {claim_body}"));

    // GET /api/v1/ide/state
    let (state_status, state_body) =
        call_once(&server, "GET", "/api/v1/ide/state", "", Some(bearer));
    assert_eq!(state_status, 200, "state body: {state_body}");
    let state_json: serde_json::Value =
        serde_json::from_str(&state_body).unwrap_or_else(|e| panic!("state json: {e}"));
    assert_eq!(state_json["trust_default"], "Restricted");
    assert_eq!(state_json["vscode_settings"], true);
    assert_eq!(state_json["vscode_keybindings"], true);
    assert!(
        state_json["locales"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == "en"))
    );

    // POST /api/v1/ide/import-vscode (fail-closed dry-run)
    let (imp_status, imp_body) = call_once(
        &server,
        "POST",
        "/api/v1/ide/import-vscode",
        "{}",
        Some(bearer),
    );
    assert_eq!(imp_status, 200, "import body: {imp_body}");
    let imp_json: serde_json::Value =
        serde_json::from_str(&imp_body).unwrap_or_else(|e| panic!("import json: {e}"));
    assert_eq!(imp_json["applied"], false);
    assert_eq!(imp_json["auto_run_denied"], true);
    assert_eq!(
        imp_json["blocked_security_keys"],
        serde_json::json!(["telemetry.enableTelemetry"])
    );
    assert_eq!(imp_json["keybindings_imported"], 1);

    let _ = fs::remove_dir_all(&dir);

    // Workspace HTML contains IDE Workbench panel with zero <script tags.
    let session = WebSessionSummary {
        session_token: "tok".to_owned(),
        sas_code: "123-456".to_owned(),
        role: "Operator".to_owned(),
        expires_ns: 1_000_000_000,
        gpu_backend: "webgpu-glyph-grid".to_owned(),
        theme_family: "sharbh".to_owned(),
    };
    let board = WorkspacePlanBoard::default();
    let daemon = DaemonSnapshot::default();
    let probe = PolicyProbeInput::default();
    let html = render_workspace_page(&WorkspaceView {
        egress: EgressTier::AirgapLocal,
        session: &session,
        active_sessions: 1,
        workspace_label: "sharbh",
        current_dir: "",
        entries: &[],
        open_file: None,
        highlight_line: None,
        diff_view: None,
        search_query: "",
        search_scope_dir: false,
        search_hits: &[],
        plan_board: &board,
        daemon: &daemon,
        active_session_output: None,
        worktree_diff: None,
        audit_events: &[],
        probe_form: &probe,
        decision: None,
        minted_invite: None,
        notice: None,
    });
    assert!(html.contains("IDE Workbench &amp; Trust Posture"));
    assert!(html.contains("Restricted Mode (fail-closed)"));
    assert!(html.contains("srx ide import-vscode"));
    assert!(!html.to_ascii_lowercase().contains("<script"));
}
