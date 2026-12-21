//! End-to-end integration test driving real `srxd` from `srx-web`.

#[cfg(unix)]
mod unix_e2e_web_daemon_tests {
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use srx_proto::EgressTier;
    use srx_web::{WebSecurityConfig, WebServer};
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    struct RawResp {
        status: u16,
        head: String,
        body: String,
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-web-e2e-{tag}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn find_srxd() -> PathBuf {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        for ancestor in exe.ancestors() {
            let candidate = ancestor.join("srxd");
            if candidate.is_file() {
                return candidate;
            }
        }
        panic!(
            "missing srxd binary near {} (run `cargo build -p srxd --no-default-features` first)",
            exe.display()
        );
    }

    fn send_http(
        addr: SocketAddr,
        method: &str,
        path: &str,
        extra_headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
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
            .unwrap_or_else(|e| panic!("write: {e}"));
        let mut raw = String::new();
        stream
            .read_to_string(&mut raw)
            .unwrap_or_else(|e| panic!("read: {e}"));
        let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        RawResp {
            status,
            head: head.to_owned(),
            body: body_part.to_owned(),
        }
    }

    fn spawn_one_shot(server: Arc<WebServer>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let _ = server.serve_once();
        })
    }

    fn extract_form_token(html: &str) -> String {
        let marker = "name=\"session_token\" value=\"";
        let start = html
            .find(marker)
            .map(|i| i + marker.len())
            .unwrap_or_else(|| panic!("missing session_token in HTML"));
        let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
        html[start..end].to_owned()
    }

    #[test]
    fn live_srxd_plan_crud_mcp_stdio_and_tv_kiosk_guards() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");

        // Seed real Git repository with two linked plan tasks.
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&work_dir)
            .status()
            .unwrap_or_else(|e| panic!("git init: {e}"));
        assert!(status.success());
        for (k, v) in [
            ("user.name", "Sharbh Test"),
            ("user.email", "test@sharbh.dev"),
        ] {
            let st = Command::new("git")
                .args(["config", k, v])
                .current_dir(&work_dir)
                .status()
                .unwrap_or_else(|e| panic!("git config {k}: {e}"));
            assert!(st.success());
        }
        let tasks_dir = work_dir.join("plan").join("tasks");
        fs::create_dir_all(&tasks_dir).unwrap_or_else(|e| panic!("mkdir tasks: {e}"));
        fs::write(
            tasks_dir.join("t-alpha.md"),
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01a293eb-aab7-74c2-b52d-bb1fa1741001\"\nkey = \"t-alpha\"\nkind = \"task\"\ntitle = \"Alpha task\"\nstatus = \"done\"\npriority = \"p1\"\ndepends_on = []\nlabels = [\"e2e\"]\n```\n\n# Alpha\nBase task body.\n",
        )
        .unwrap_or_else(|e| panic!("write t-alpha: {e}"));
        fs::write(
            tasks_dir.join("t-beta.md"),
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01a293eb-aab7-74c2-b52d-bb1fa1741002\"\nkey = \"t-beta\"\nkind = \"task\"\ntitle = \"Beta task\"\nstatus = \"todo\"\npriority = \"p2\"\ndepends_on = [\"t-alpha\"]\nlabels = [\"e2e\"]\n```\n\n# Beta\nInitial beta body.\n",
        )
        .unwrap_or_else(|e| panic!("write t-beta: {e}"));
        let add_st = Command::new("git")
            .args(["add", "plan"])
            .current_dir(&work_dir)
            .status()
            .unwrap_or_else(|e| panic!("git add: {e}"));
        assert!(add_st.success());
        let commit_st = Command::new("git")
            .args(["commit", "-q", "-m", "seed plan"])
            .current_dir(&work_dir)
            .status()
            .unwrap_or_else(|e| panic!("git commit: {e}"));
        assert!(commit_st.success());

        // Seed pinned + unpinned MCP stdio servers in owner-only state_dir.
        let mock_bin = state_dir.join("mock-mcp-server");
        let script = format!(
            "#!/bin/sh\n\
printf 'stderr boot token={FAKE_SECRET}\\n' >&2\n\
while IFS= read -r line; do\n\
  case \"$line\" in\n\
    *'\"initialize\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{{}}}}}}\\n'\n\
      ;;\n\
    *'\"ping\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{{}}}}\\n'\n\
      ;;\n\
    *'\"tools/list\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{{\"tools\":[{{\"name\":\"echo_tool\",\"description\":\"Echo helper token={FAKE_SECRET}\"}}]}}}}\\n'\n\
      exit 0\n\
      ;;\n\
  esac\n\
done\n"
        );
        fs::write(&mock_bin, script.as_bytes()).unwrap_or_else(|e| panic!("write mock mcp: {e}"));
        let mut perms = fs::metadata(&mock_bin)
            .unwrap_or_else(|e| panic!("stat mock mcp: {e}"))
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&mock_bin, perms).unwrap_or_else(|e| panic!("chmod mock mcp: {e}"));

        let mut hasher = Sha256::new();
        hasher.update(script.as_bytes());
        let sha_hex: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mcp_cfg = json!([
            {
                "server_id": "demo-stdio",
                "binary_path": mock_bin.to_string_lossy(),
                "args": [],
                "env_allowlist": [],
                "expected_sha256_hex": sha_hex
            },
            {
                "server_id": "unpinned-stdio",
                "binary_path": mock_bin.to_string_lossy(),
                "args": [],
                "env_allowlist": []
            }
        ]);
        fs::write(
            state_dir.join("mcp-servers.json"),
            serde_json::to_vec(&mcp_cfg).unwrap_or_default(),
        )
        .unwrap_or_else(|e| panic!("write mcp-servers.json: {e}"));

        // Launch real srxd daemon and wait for client.sock.
        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &state_dir.to_string_lossy(),
                    "--workspace",
                    &work_dir.to_string_lossy(),
                ])
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let sock_path = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while !sock_path.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        assert!(sock_path.exists(), "srxd client.sock did not appear");

        // Start loopback WebServer bridged to real srxd.
        let server = Arc::new(
            WebServer::bind(WebSecurityConfig {
                bind: "127.0.0.1:0".to_owned(),
                root_dir: None,
                workspace_dir: Some(work_dir.clone()),
                state_dir: Some(state_dir.clone()),
                relay_urls: Vec::new(),
                egress: EgressTier::AirgapLocal,
                allow_remote: false,
            })
            .unwrap_or_else(|e| panic!("bind web server: {e}")),
        );
        let addr = server.local_addr();

        // Pair Operator and Observer (read-only) sessions.
        let h = spawn_one_shot(Arc::clone(&server));
        let op_page = send_http(addr, "POST", "/pair/local", &[], "");
        let _ = h.join();
        assert_eq!(op_page.status, 200);
        assert!(op_page.body.contains("MCP:"));
        assert!(op_page.body.contains("demo-stdio"));
        assert!(op_page.body.contains("Probe MCP"));
        assert!(!op_page.body.to_ascii_lowercase().contains("<script"));
        assert!(!op_page.body.to_ascii_lowercase().contains("style=\""));
        assert!(!op_page.body.contains(FAKE_SECRET));
        let op_bearer = format!("Bearer {}", extract_form_token(&op_page.body));

        let h = spawn_one_shot(Arc::clone(&server));
        let inv = send_http(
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
        assert_eq!(inv.status, 200);
        let iv: Value = serde_json::from_str(&inv.body).unwrap_or_else(|e| panic!("inv json: {e}"));
        let handoff = iv["handoff_path"].as_str().unwrap_or("").to_owned();
        let h = spawn_one_shot(Arc::clone(&server));
        let obs_page = send_http(addr, "POST", &handoff, &[], "");
        let _ = h.join();
        assert_eq!(obs_page.status, 200);
        let obs_bearer = format!("Bearer {}", extract_form_token(&obs_page.body));

        // 1. List plan items and preview Markdown body (Operator + Observer).
        let h = spawn_one_shot(Arc::clone(&server));
        let list = send_http(
            addr,
            "GET",
            "/api/v1/daemon/plan/items",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(list.status, 200, "{}", list.body);
        assert!(list.body.contains("t-alpha") && list.body.contains("t-beta"));

        for bearer in [&op_bearer, &obs_bearer] {
            let h = spawn_one_shot(Arc::clone(&server));
            let detail = send_http(
                addr,
                "GET",
                "/api/v1/daemon/plan/item?key=t-beta",
                &[("Authorization", bearer)],
                "",
            );
            let _ = h.join();
            assert_eq!(detail.status, 200, "{}", detail.body);
            assert!(detail.body.contains("Initial beta body."));
        }

        // 2. Observer update_task blocked (403); Operator update_task succeeds (200).
        let update_body = json!({
            "op": "update_task",
            "key": "t-beta",
            "title": "Beta updated",
            "priority": "p0",
            "body_markdown": "# Beta\nUpdated beta body."
        })
        .to_string();
        let h = spawn_one_shot(Arc::clone(&server));
        let obs_upd = send_http(
            addr,
            "POST",
            "/api/v1/daemon/plan/mutate",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &obs_bearer),
            ],
            &update_body,
        );
        let _ = h.join();
        assert_eq!(obs_upd.status, 403);

        let h = spawn_one_shot(Arc::clone(&server));
        let op_upd = send_http(
            addr,
            "POST",
            "/api/v1/daemon/plan/mutate",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            &update_body,
        );
        let _ = h.join();
        assert_eq!(op_upd.status, 200, "{}", op_upd.body);

        let h = spawn_one_shot(Arc::clone(&server));
        let updated_detail = send_http(
            addr,
            "GET",
            "/api/v1/daemon/plan/item?key=t-beta",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(updated_detail.status, 200);
        assert!(updated_detail.body.contains("Beta updated"));
        assert!(updated_detail.body.contains("p0"));
        assert!(updated_detail.body.contains("Updated beta body."));

        // 3. Delete guard blocks deleting t-alpha while t-beta depends on it; delete child then parent.
        let del_alpha = json!({ "op": "delete_task", "key": "t-alpha" }).to_string();
        let del_beta = json!({ "op": "delete_task", "key": "t-beta" }).to_string();

        let h = spawn_one_shot(Arc::clone(&server));
        let blocked_del = send_http(
            addr,
            "POST",
            "/api/v1/daemon/plan/mutate",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            &del_alpha,
        );
        let _ = h.join();
        assert_eq!(blocked_del.status, 400, "{}", blocked_del.body);

        let h = spawn_one_shot(Arc::clone(&server));
        let del_b_resp = send_http(
            addr,
            "POST",
            "/api/v1/daemon/plan/mutate",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            &del_beta,
        );
        let _ = h.join();
        assert_eq!(del_b_resp.status, 200, "{}", del_b_resp.body);
        assert!(del_b_resp.body.contains("\"deleted\":true"));

        let h = spawn_one_shot(Arc::clone(&server));
        let del_a_resp = send_http(
            addr,
            "POST",
            "/api/v1/daemon/plan/mutate",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            &del_alpha,
        );
        let _ = h.join();
        assert_eq!(del_a_resp.status, 200, "{}", del_a_resp.body);
        assert!(del_a_resp.body.contains("\"deleted\":true"));

        // 4. MCP status allowed for Operator + Observer; probe denied for Observer (403) and succeeds for pinned server only.
        for bearer in [&op_bearer, &obs_bearer] {
            let h = spawn_one_shot(Arc::clone(&server));
            let st = send_http(
                addr,
                "GET",
                "/api/v1/daemon/mcp/status",
                &[("Authorization", bearer)],
                "",
            );
            let _ = h.join();
            assert_eq!(st.status, 200, "{}", st.body);
            let j: Value = serde_json::from_str(&st.body).unwrap_or_default();
            assert_eq!(j["protocol_version"], "2025-03-26");
            assert_eq!(j["server_count"], 2);
        }

        let h = spawn_one_shot(Arc::clone(&server));
        let obs_probe = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/probe",
            &[("Authorization", &obs_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(obs_probe.status, 403);

        let h = spawn_one_shot(Arc::clone(&server));
        let op_probe = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/probe",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(op_probe.status, 200, "{}", op_probe.body);
        assert!(!op_probe.body.contains(FAKE_SECRET));
        let pj: Value = serde_json::from_str(&op_probe.body).unwrap_or_default();
        assert_eq!(pj["healthy_count"], 1);
        assert_eq!(pj["total_tools"], 1);
        let servers = pj["servers"].as_array().cloned().unwrap_or_default();
        let demo = servers
            .iter()
            .find(|s| s["server_id"] == "demo-stdio")
            .unwrap_or_else(|| panic!("missing demo-stdio"));
        assert_eq!(demo["lifecycle"], "ok");
        let unpinned = servers
            .iter()
            .find(|s| s["server_id"] == "unpinned-stdio")
            .unwrap_or_else(|| panic!("missing unpinned-stdio"));
        assert_eq!(unpinned["lifecycle"], "unpinned");

        // 5. TV kiosk wallboard enforces strict CSP, zero JS, zero inline styles, zero forms.
        let h = spawn_one_shot(Arc::clone(&server));
        let tv = send_http(addr, "GET", "/tv", &[], "");
        let _ = h.join();
        assert_eq!(tv.status, 200);
        let lower_head = tv.head.to_ascii_lowercase();
        assert!(
            lower_head.contains("content-security-policy:")
                && lower_head.contains("default-src 'none'")
                && lower_head.contains("frame-ancestors 'none'"),
            "missing strict CSP in {}",
            tv.head
        );
        assert!(!tv.body.to_ascii_lowercase().contains("<script"));
        assert!(!tv.body.to_ascii_lowercase().contains("style=\""));
        assert!(!tv.body.to_ascii_lowercase().contains("<form"));
        assert!(!tv.body.contains(FAKE_SECRET));

        drop(_srxd);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}
