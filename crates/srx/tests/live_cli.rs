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
}
