#[cfg(unix)]
mod unix_cli_tests {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-live-cli-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn srx_bin() -> &'static Path {
        Path::new(env!("CARGO_BIN_EXE_srx"))
    }

    fn run_srx(args: &[&str]) -> Output {
        Command::new(srx_bin())
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("run srx {args:?}: {e}"))
    }

    fn find_sibling_bin(name: &str) -> Option<PathBuf> {
        let dir = srx_bin().parent()?;
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        let parent_candidate = dir.parent()?.join(name);
        if parent_candidate.is_file() {
            return Some(parent_candidate);
        }
        None
    }

    fn find_srxd() -> Option<PathBuf> {
        find_sibling_bin("srxd")
    }

    #[test]
    fn live_srx_cli_roundtrip_against_srxd() {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping live_cli test: sibling srxd binary not yet built");
            return;
        };
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let mut child = Command::new(&srxd_bin)
            .args(["--state-dir", &state_str, "--workspace", &work_str])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        // 1. daemon status --json
        let status_out = run_srx(&["daemon", "status", "--state-dir", &state_str, "--json"]);
        assert!(
            status_out.status.success(),
            "daemon status failed: {}",
            String::from_utf8_lossy(&status_out.stderr)
        );
        let status_json: serde_json::Value = serde_json::from_slice(&status_out.stdout)
            .unwrap_or_else(|e| panic!("status json: {e}"));
        assert_eq!(
            status_json.get("running").and_then(|v| v.as_bool()),
            Some(true)
        );

        // 2. run create --json
        let run_out = run_srx(&[
            "run",
            "create",
            "cli-wave",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            run_out.status.success(),
            "run create failed: {}",
            String::from_utf8_lossy(&run_out.stderr)
        );
        let run_json: serde_json::Value =
            serde_json::from_slice(&run_out.stdout).unwrap_or_else(|e| panic!("run json: {e}"));
        let run_id = run_json
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("missing run id in {run_json}"))
            .to_owned();

        // 3. task create --json
        let task_out = run_srx(&[
            "task",
            "create",
            "--run",
            &run_id,
            "--title",
            "Verify CLI",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            task_out.status.success(),
            "task create failed: {}",
            String::from_utf8_lossy(&task_out.stderr)
        );

        // 4. task list --json
        let list_out = run_srx(&[
            "task",
            "list",
            "--run",
            &run_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(list_out.status.success());
        let tasks: Vec<serde_json::Value> =
            serde_json::from_slice(&list_out.stdout).unwrap_or_else(|e| panic!("tasks json: {e}"));
        assert_eq!(tasks.len(), 1);
        assert_eq!(
            tasks[0].get("title").and_then(|v| v.as_str()),
            Some("Verify CLI")
        );

        // 5. pair create + pair list
        let pair_out = run_srx(&[
            "pair",
            "create",
            "--surface",
            "mobile",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            pair_out.status.success(),
            "pair create failed: {}",
            String::from_utf8_lossy(&pair_out.stderr)
        );
        let pair_list = run_srx(&["pair", "list", "--state-dir", &state_str, "--json"]);
        assert!(pair_list.status.success());
        let pairs: Vec<serde_json::Value> =
            serde_json::from_slice(&pair_list.stdout).unwrap_or_else(|e| panic!("pairs json: {e}"));
        assert_eq!(pairs.len(), 1);

        // 6. daemon stop --json
        let stop_out = run_srx(&["daemon", "stop", "--state-dir", &state_str, "--json"]);
        assert!(
            stop_out.status.success(),
            "daemon stop failed: {}",
            String::from_utf8_lossy(&stop_out.stderr)
        );

        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    #[test]
    fn live_srx_swarm_hyperplan_apply_and_map_against_srxd() {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping live_cli swarm test: sibling srxd binary not yet built");
            return;
        };
        let state_dir = temp_dir("sws");
        let work_dir = temp_dir("sww");
        let src_dir = work_dir.join("src");
        std::fs::create_dir_all(&src_dir).unwrap_or_else(|e| panic!("mkdir src: {e}"));
        std::fs::write(src_dir.join("auth.rs"), b"pub fn verify() {}\n")
            .unwrap_or_else(|e| panic!("write auth.rs: {e}"));

        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let mut child = Command::new(&srxd_bin)
            .args(["--state-dir", &state_str, "--workspace", &work_str])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        // 1. Live hyperplan propose (read-only).
        let prop_out = run_srx(&[
            "hyperplan",
            "--state-dir",
            &state_str,
            "--json",
            "--epic",
            "e-auth",
            "Implement token rotation",
        ]);
        assert!(
            prop_out.status.success(),
            "hyperplan propose failed: {}",
            String::from_utf8_lossy(&prop_out.stderr)
        );
        let prop_json: serde_json::Value =
            serde_json::from_slice(&prop_out.stdout).unwrap_or_else(|e| panic!("prop json: {e}"));
        assert_eq!(prop_json["valid"], true);
        assert_eq!(prop_json["availability_hold"], true);
        assert!(!work_dir.join("plan/tasks").exists());

        // 2. Live hyperplan apply writes plan/tasks/*.md and plan/README.md.
        let apply_out = run_srx(&[
            "hyperplan",
            "--state-dir",
            &state_str,
            "--apply",
            "--json",
            "Implement token rotation",
        ]);
        assert!(
            apply_out.status.success(),
            "hyperplan apply failed: {}",
            String::from_utf8_lossy(&apply_out.stderr)
        );
        let apply_json: serde_json::Value =
            serde_json::from_slice(&apply_out.stdout).unwrap_or_else(|e| panic!("apply json: {e}"));
        assert_eq!(apply_json["apply"]["Applied"]["applied_count"], 1);

        // 3. srx plan check validates the applied task and README cleanly.
        let check_out = run_srx(&["plan", "check", "--repo", &work_str, "--json"]);
        assert!(
            check_out.status.success(),
            "plan check failed: {}\n{}",
            String::from_utf8_lossy(&check_out.stdout),
            String::from_utf8_lossy(&check_out.stderr)
        );
        let check_json: serde_json::Value =
            serde_json::from_slice(&check_out.stdout).unwrap_or_else(|e| panic!("check json: {e}"));
        assert_eq!(check_json["ok"], true);
        assert_eq!(check_json["item_count"], 1);

        // 4. Live offline map finds src/auth.rs.
        let map_out = run_srx(&["map", "--state-dir", &state_str, "--json", "auth"]);
        assert!(
            map_out.status.success(),
            "map failed: {}",
            String::from_utf8_lossy(&map_out.stderr)
        );
        let map_json: serde_json::Value =
            serde_json::from_slice(&map_out.stdout).unwrap_or_else(|e| panic!("map json: {e}"));
        assert_eq!(map_json["completeness"], "Partial");
        assert_eq!(map_json["offline_capable"], true);
        assert!(
            map_json["nodes"]
                .as_array()
                .is_some_and(|arr| arr.iter().any(|n| n["file_path"] == "src/auth.rs"))
        );

        // 5. Live hyperplan --council, work (0x0138), and loop (0x0139).
        let council_out = run_srx(&[
            "hyperplan",
            "--state-dir",
            &state_str,
            "--council",
            "--dry-run",
            "--json",
            "Council gate review",
        ]);
        assert!(
            council_out.status.success(),
            "hyperplan council failed: {}",
            String::from_utf8_lossy(&council_out.stderr)
        );
        let council_json: serde_json::Value = serde_json::from_slice(&council_out.stdout)
            .unwrap_or_else(|e| panic!("council json: {e}"));
        assert_eq!(council_json["valid"], true);

        let work_out = run_srx(&[
            "work",
            "--state-dir",
            &state_str,
            "--epic",
            "e-auth",
            "--verify-cmd",
            "true",
            "--preset",
            "balanced",
            "--json",
        ]);
        assert!(
            work_out.status.success(),
            "work failed: {}",
            String::from_utf8_lossy(&work_out.stderr)
        );
        let work_json: serde_json::Value =
            serde_json::from_slice(&work_out.stdout).unwrap_or_else(|e| panic!("work json: {e}"));
        assert_eq!(work_json["valid"], true);
        assert_eq!(work_json["task_results"][0]["passed"], true);

        let loop_out = run_srx(&[
            "loop",
            "--state-dir",
            &state_str,
            "--task-key",
            "t-loop",
            "--verify",
            "true",
            "--preset",
            "local-airgap",
            "--json",
        ]);
        assert!(
            loop_out.status.success(),
            "loop failed: {}",
            String::from_utf8_lossy(&loop_out.stderr)
        );
        let loop_json: serde_json::Value =
            serde_json::from_slice(&loop_out.stdout).unwrap_or_else(|e| panic!("loop json: {e}"));
        assert_eq!(loop_json["accepted"], true);
        assert_eq!(loop_json["generation"], 1);
        assert_eq!(loop_json["converged"], true);
        assert_eq!(loop_json["ticks_executed"], 1);

        let stop_out = run_srx(&["daemon", "stop", "--state-dir", &state_str, "--json"]);
        assert!(stop_out.status.success());

        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    fn drain_http_request(stream: &mut std::net::TcpStream) {
        use std::io::Read;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
        let mut buf = Vec::new();
        let mut tmp = [0u8; 2048];
        let mut header_end = None;
        while header_end.is_none() {
            match stream.read(&mut tmp) {
                Ok(0) | Err(_) => return,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                    }
                    if buf.len() > 64 * 1024 {
                        return;
                    }
                }
            }
        }
        let Some(end) = header_end else {
            return;
        };
        let hdr = String::from_utf8_lossy(&buf[..end]);
        let content_len = hdr
            .lines()
            .find_map(|line| {
                let (k, v) = line.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("content-length") {
                    v.trim().parse::<usize>().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0);
        let already = buf.len().saturating_sub(end);
        let mut remaining = content_len.saturating_sub(already);
        while remaining > 0 {
            let want = remaining.min(tmp.len());
            match stream.read(&mut tmp[..want]) {
                Ok(0) | Err(_) => break,
                Ok(n) => remaining = remaining.saturating_sub(n),
            }
        }
    }

    fn openai_sse_reply(content: &str) -> String {
        let payload = serde_json::json!({
            "choices": [{ "delta": { "content": content }, "finish_reason": "stop" }],
            "usage": { "prompt_tokens": 12, "completion_tokens": 8 }
        });
        let body = format!("data: {payload}\n\ndata: [DONE]\n\n");
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    #[test]
    fn live_srxd_cli_and_srx_agent_streaming_orchestration_in_git_worktree() {
        use std::io::Write;
        use std::net::TcpListener;

        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping streaming E2E test: sibling srxd binary not yet built");
            return;
        };
        let Some(agent_bin) = find_sibling_bin("srx-agent") else {
            eprintln!("skipping streaming E2E test: sibling srx-agent binary not yet built");
            return;
        };

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let state_dir = std::env::temp_dir().join(format!("srx-e7s-{nanos}"));
        let work_dir = std::env::temp_dir().join(format!("srx-e7w-{nanos}"));
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
        std::fs::create_dir_all(&work_dir).unwrap_or_else(|e| panic!("mkdir work: {e}"));
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .arg("-C")
                .arg(&work_dir)
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .status()
                .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init"]);
        run_git(&["config", "user.name", "Sharbh Test"]);
        run_git(&["config", "user.email", "test@sharbh.dev"]);
        std::fs::write(work_dir.join("greeting.txt"), "hello before\n")
            .unwrap_or_else(|e| panic!("write greeting: {e}"));
        run_git(&["add", "greeting.txt"]);
        run_git(&["commit", "-m", "init"]);

        let mut child = Command::new(&srxd_bin)
            .args(["--state-dir", &state_str, "--workspace", &work_str])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        // Local OpenAI SSE server serving a 3-turn read_file -> write_file -> summary loop.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("addr: {e}"))
            .port()
            .to_string();
        let server_thread = std::thread::spawn(move || {
            for turn in 0..3usize {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                drain_http_request(&mut stream);
                let content = match turn {
                    0 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c1",
                            "name": "read_file",
                            "arguments": { "path": "greeting.txt" }
                        }]
                    })
                    .to_string(),
                    1 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c2",
                            "name": "write_file",
                            "arguments": {
                                "path": "greeting.txt",
                                "content": "hello from srx-agent\n"
                            }
                        }]
                    })
                    .to_string(),
                    _ => "Edited greeting.txt".to_owned(),
                };
                let resp = openai_sse_reply(&content);
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });

        let wt_out = run_srx(&[
            "worktree",
            "create",
            "stream-wt",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            wt_out.status.success(),
            "worktree create failed: {}",
            String::from_utf8_lossy(&wt_out.stderr)
        );
        let wt_json: serde_json::Value =
            serde_json::from_slice(&wt_out.stdout).unwrap_or_else(|e| panic!("wt json: {e}"));
        let wt_id = wt_json["id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing wt id in {wt_json}"))
            .to_owned();
        let wt_path = wt_json["path"]
            .as_str()
            .unwrap_or_else(|| panic!("missing wt path in {wt_json}"))
            .to_owned();

        let run_out = run_srx(&[
            "run",
            "create",
            "stream-run",
            "--worktree",
            &wt_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            run_out.status.success(),
            "run create failed: {}",
            String::from_utf8_lossy(&run_out.stderr)
        );
        let run_json: serde_json::Value =
            serde_json::from_slice(&run_out.stdout).unwrap_or_else(|e| panic!("run json: {e}"));
        let run_id = run_json["id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing run id in {run_json}"))
            .to_owned();

        let task_out = run_srx(&[
            "task",
            "create",
            "--run",
            &run_id,
            "--title",
            "Edit greeting",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            task_out.status.success(),
            "task create failed: {}",
            String::from_utf8_lossy(&task_out.stderr)
        );
        let task_json: serde_json::Value =
            serde_json::from_slice(&task_out.stdout).unwrap_or_else(|e| panic!("task json: {e}"));
        let task_id = task_json["id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing task id in {task_json}"))
            .to_owned();

        let agent_str = agent_bin.to_string_lossy().into_owned();
        let worker_out = run_srx(&[
            "worker",
            "start",
            "--run",
            &run_id,
            "--task",
            &task_id,
            "--worktree",
            &wt_id,
            "--agent",
            "srx-agent",
            "--cmd",
            &agent_str,
            "--cmd",
            "run",
            "--cmd=--workspace",
            "--cmd",
            &wt_path,
            "--cmd=--port",
            "--cmd",
            &port,
            "--cmd=--model",
            "--cmd",
            "gpt-test",
            "--cmd=--prompt",
            "--cmd",
            "Update greeting.txt",
            "--cmd=--json",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            worker_out.status.success(),
            "worker start failed: {}",
            String::from_utf8_lossy(&worker_out.stderr)
        );
        let worker_json: serde_json::Value = serde_json::from_slice(&worker_out.stdout)
            .unwrap_or_else(|e| panic!("worker json: {e}"));
        let dispatch_id = worker_json["dispatch_id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing dispatch_id in {worker_json}"))
            .to_owned();
        let session_id = worker_json["session_id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing session_id in {worker_json}"))
            .to_owned();

        // Stream PTY output until the live srx-agent worker finishes.
        let mut cursor = 0u64;
        let mut transcript = String::new();
        let poll_deadline = Instant::now() + Duration::from_secs(10);
        let mut alive = true;
        while alive && Instant::now() < poll_deadline {
            let cursor_str = cursor.to_string();
            let read_out = run_srx(&[
                "session",
                "read",
                &session_id,
                "--after",
                &cursor_str,
                "--state-dir",
                &state_str,
                "--json",
            ]);
            assert!(
                read_out.status.success(),
                "session read failed: {}",
                String::from_utf8_lossy(&read_out.stderr)
            );
            let read_json: serde_json::Value = serde_json::from_slice(&read_out.stdout)
                .unwrap_or_else(|e| panic!("session read json: {e}"));
            if let Some(chunk) = read_json["data_utf8"].as_str() {
                transcript.push_str(chunk);
            }
            if let Some(next_seq) = read_json["next_seq"].as_u64() {
                cursor = next_seq;
            }
            alive = read_json["alive"].as_bool().unwrap_or(false);
            if alive {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        assert!(!alive, "srx-agent PTY worker did not exit in time");
        assert!(
            transcript.contains("Edited greeting.txt"),
            "expected final summary from srx-agent PTY, got: {transcript:?}"
        );
        let _ = server_thread.join();

        // Verify live `srx worktree diff` captures the agent's file edit.
        let diff_out = run_srx(&[
            "worktree",
            "diff",
            &wt_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            diff_out.status.success(),
            "worktree diff failed: {}",
            String::from_utf8_lossy(&diff_out.stderr)
        );
        let diff_json: serde_json::Value =
            serde_json::from_slice(&diff_out.stdout).unwrap_or_else(|e| panic!("diff json: {e}"));
        let diff_text = diff_json["diff_utf8"].as_str().unwrap_or("");
        assert!(diff_text.contains("@@"), "missing hunk in {diff_json}");
        assert!(
            diff_text.contains("-hello before"),
            "missing deletion in {diff_json}"
        );
        assert!(
            diff_text.contains("+hello from srx-agent"),
            "missing addition in {diff_json}"
        );

        let done_out = run_srx(&[
            "worker",
            "done",
            "--task",
            &task_id,
            "--dispatch",
            &dispatch_id,
            "--outcome",
            "completed",
            "--summary",
            "Edited greeting.txt",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            done_out.status.success(),
            "worker done failed: {}",
            String::from_utf8_lossy(&done_out.stderr)
        );

        let upd_out = run_srx(&[
            "run",
            "update",
            &run_id,
            "completed",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            upd_out.status.success(),
            "run update failed: {}",
            String::from_utf8_lossy(&upd_out.stderr)
        );
        let upd_json: serde_json::Value =
            serde_json::from_slice(&upd_out.stdout).unwrap_or_else(|e| panic!("upd json: {e}"));
        assert_eq!(upd_json["status"].as_str(), Some("completed"));

        let run2_out = run_srx(&[
            "run",
            "create",
            "stop-run",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(run2_out.status.success());
        let run2_json: serde_json::Value =
            serde_json::from_slice(&run2_out.stdout).unwrap_or_else(|e| panic!("run2 json: {e}"));
        let run2_id = run2_json["id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing run2 id"))
            .to_owned();

        let stop_run_out = run_srx(&["run", "stop", &run2_id, "--state-dir", &state_str, "--json"]);
        assert!(
            stop_run_out.status.success(),
            "run stop failed: {}",
            String::from_utf8_lossy(&stop_run_out.stderr)
        );
        let stop_run_json: serde_json::Value = serde_json::from_slice(&stop_run_out.stdout)
            .unwrap_or_else(|e| panic!("stop_run json: {e}"));
        assert_eq!(stop_run_json["status"].as_str(), Some("stopped"));

        let list_runs_out = run_srx(&["run", "list", "--state-dir", &state_str, "--json"]);
        assert!(list_runs_out.status.success());
        let runs_json: Vec<serde_json::Value> = serde_json::from_slice(&list_runs_out.stdout)
            .unwrap_or_else(|e| panic!("runs list json: {e}"));
        assert!(
            runs_json
                .iter()
                .any(|r| r["id"].as_str() == Some(run_id.as_str())
                    && r["status"].as_str() == Some("completed"))
        );
        assert!(
            runs_json
                .iter()
                .any(|r| r["id"].as_str() == Some(run2_id.as_str())
                    && r["status"].as_str() == Some("stopped"))
        );

        let rm_out = run_srx(&[
            "worktree",
            "remove",
            &wt_id,
            "--force",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(rm_out.status.success());

        // Interactive plan create, status, dep add/remove, and list over live srxd.
        let p_a = run_srx(&[
            "plan",
            "create",
            "t-alpha",
            "Alpha",
            "Task",
            "--priority",
            "p0",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            p_a.status.success(),
            "plan create t-alpha failed: {}",
            String::from_utf8_lossy(&p_a.stderr)
        );
        let p_b = run_srx(&[
            "plan",
            "create",
            "t-beta",
            "Beta",
            "Task",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            p_b.status.success(),
            "plan create t-beta failed: {}",
            String::from_utf8_lossy(&p_b.stderr)
        );
        let p_st = run_srx(&[
            "plan",
            "status",
            "t-alpha",
            "done",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(p_st.status.success());
        let p_st_json: serde_json::Value =
            serde_json::from_slice(&p_st.stdout).unwrap_or_else(|e| panic!("status json: {e}"));
        assert_eq!(p_st_json["item"]["status"].as_str(), Some("done"));

        let p_dep_add = run_srx(&[
            "plan",
            "dep",
            "add",
            "t-beta",
            "t-alpha",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(p_dep_add.status.success());
        let p_dep_add_json: serde_json::Value =
            serde_json::from_slice(&p_dep_add.stdout).unwrap_or_else(|e| panic!("dep add: {e}"));
        assert_eq!(p_dep_add_json["item"]["depends_on"][0], "t-alpha");

        let p_list = run_srx(&["plan", "list", "--state-dir", &state_str, "--json"]);
        assert!(p_list.status.success());
        let p_list_json: serde_json::Value =
            serde_json::from_slice(&p_list.stdout).unwrap_or_else(|e| panic!("plan list: {e}"));
        assert_eq!(p_list_json["items"].as_array().map(Vec::len), Some(2));

        let p_dep_rm = run_srx(&[
            "plan",
            "dep",
            "remove",
            "t-beta",
            "t-alpha",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(p_dep_rm.status.success());
        let p_dep_rm_json: serde_json::Value =
            serde_json::from_slice(&p_dep_rm.stdout).unwrap_or_else(|e| panic!("dep rm: {e}"));
        assert_eq!(
            p_dep_rm_json["item"]["depends_on"].as_array().map(Vec::len),
            Some(0)
        );

        let stop_out = run_srx(&["daemon", "stop", "--state-dir", &state_str, "--json"]);
        assert!(stop_out.status.success());

        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
