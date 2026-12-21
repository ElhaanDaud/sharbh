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

    fn find_srxd() -> Option<PathBuf> {
        let dir = srx_bin().parent()?;
        let candidate = dir.join("srxd");
        if candidate.is_file() {
            return Some(candidate);
        }
        let parent_candidate = dir.parent()?.join("srxd");
        if parent_candidate.is_file() {
            return Some(parent_candidate);
        }
        None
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
            "cargo test",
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

        let loop_out = run_srx(&[
            "loop",
            "--state-dir",
            &state_str,
            "--task-key",
            "t-loop",
            "--verify",
            "cargo test",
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

        let stop_out = run_srx(&["daemon", "stop", "--state-dir", &state_str, "--json"]);
        assert!(stop_out.status.success());

        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
