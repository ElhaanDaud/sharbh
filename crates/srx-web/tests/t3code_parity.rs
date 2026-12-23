//! RBAC and fail-closed HTTP tests for Checkpoint `0J` T3 Code parity HTML form routes.

use serde_json::Value;
use srx_proto::EgressTier;
use srx_web::{WebSecurityConfig, WebServer};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::thread;

fn send_http(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in extra_headers {
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    req.push_str(body);
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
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

fn spawn_one_shot(server: Arc<WebServer>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let _ = server.serve_once();
    })
}

fn extract_hidden_token(html: &str) -> String {
    let marker = "name=\"session_token\" value=\"";
    let start = html
        .find(marker)
        .map(|i| i + marker.len())
        .unwrap_or_else(|| panic!("missing session_token input"));
    let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
    html[start..end].to_owned()
}

fn url_encode_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[test]
fn t3code_html_form_routes_enforce_auth_and_operator_rbac() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        root_dir: None,
        workspace_dir: None,
        state_dir: None,
        relay_urls: Vec::new(),
        egress: EgressTier::AirgapLocal,
        allow_remote: false,
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind failed: {e}")));
    let addr = server.local_addr();

    let routes = [
        "/workspace/daemon/thread/queue",
        "/workspace/daemon/thread/handoff",
        "/workspace/daemon/thread/checkpoint",
        "/workspace/daemon/thread/revert",
        "/workspace/daemon/thread/archive",
        "/workspace/daemon/worktree/commit",
        "/workspace/daemon/worktree/pr-draft",
    ];

    // Missing session_token -> 401 SRX-WEB-E03.
    for route in routes {
        let h = spawn_one_shot(Arc::clone(&server));
        let (status, body) = send_http(
            addr,
            "POST",
            route,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "thread_id=thr-1",
        );
        let _ = h.join();
        assert_eq!(status, 401, "expected 401 for missing token on {route}");
        assert!(
            body.contains("SRX-WEB-E03"),
            "expected SRX-WEB-E03 on {route}"
        );
    }

    // Mint an Operator session, invite an Observer session, and claim it.
    let h = spawn_one_shot(Arc::clone(&server));
    let (_, op_html) = send_http(addr, "POST", "/pair/local", &[], "");
    let _ = h.join();
    let op_tok = extract_hidden_token(&op_html);
    let op_bearer = format!("Bearer {op_tok}");

    let h = spawn_one_shot(Arc::clone(&server));
    let (inv_status, inv_body) = send_http(
        addr,
        "POST",
        "/api/v1/workspace/invite",
        &[
            ("Content-Type", "application/json"),
            ("Authorization", &op_bearer),
        ],
        r#"{"role":"Observer","ttl_secs":60}"#,
    );
    let _ = h.join();
    assert_eq!(inv_status, 200);
    let iv: Value = serde_json::from_str(&inv_body).unwrap_or_else(|e| panic!("{e}"));
    let handoff = iv["handoff_path"].as_str().unwrap_or("").to_owned();

    let h = spawn_one_shot(Arc::clone(&server));
    let (_, obs_html) = send_http(addr, "POST", &handoff, &[], "");
    let _ = h.join();
    let obs_tok = extract_hidden_token(&obs_html);
    let obs_form = format!(
        "session_token={}&thread_id=thr-1&worktree_id=wt-1&checkpoint_id=cp-1&prompt=hi&message=msg",
        url_encode_simple(&obs_tok)
    );

    // Observer session -> 403 SRX-WEB-E05 on every mutating T3 HTML POST route.
    for route in routes {
        let h = spawn_one_shot(Arc::clone(&server));
        let (status, body) = send_http(
            addr,
            "POST",
            route,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &obs_form,
        );
        let _ = h.join();
        assert_eq!(status, 403, "expected 403 for Observer on {route}");
        assert!(
            body.contains("SRX-WEB-E05"),
            "expected SRX-WEB-E05 on {route}"
        );
    }
}
