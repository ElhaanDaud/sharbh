#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI help, pinning security, and live end-to-end tests for `srx mcp`.

use std::path::Path;
use std::process::{Command, Output};

fn srx_bin() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_srx"))
}

fn run_srx(args: &[&str]) -> Result<Output, std::io::Error> {
    Command::new(srx_bin()).args(args).output()
}

#[test]
fn mcp_cli_help_lists_subcommands() -> Result<(), Box<dyn std::error::Error>> {
    let out = run_srx(&["mcp", "--help"])?;
    assert!(out.status.success());
    let txt = String::from_utf8_lossy(&out.stdout);
    assert!(txt.contains("status"));
    assert!(txt.contains("probe"));
    assert!(txt.contains("add"));
    assert!(txt.contains("remove"));
    assert!(txt.contains("grant"));
    assert!(txt.contains("revoke"));
    assert!(txt.contains("grants"));
    assert!(txt.contains("call"));
    Ok(())
}

#[cfg(unix)]
mod unix_mcp_cli_tests {
    use super::run_srx;
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use srx_proto::{McpCallResp, McpGrantDto, McpGrantsListResp, McpProbeResp, McpStatusResp};
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let dir = std::env::temp_dir().join(format!("srx-mcp-cli-{tag}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn find_srxd() -> Option<PathBuf> {
        let bin = Path::new(env!("CARGO_BIN_EXE_srx"));
        for ancestor in bin.ancestors() {
            let candidate = ancestor.join("srxd");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    fn write_mock_mcp(
        dir: &Path,
        name: &str,
        mode: u32,
    ) -> Result<(PathBuf, String), Box<dyn std::error::Error>> {
        let bin = dir.join(name);
        let script = format!(
            "#!/bin/sh\n\
printf 'boot token={FAKE_SECRET}\\n' >&2\n\
while IFS= read -r line; do\n\
  req_id=$(printf '%s' \"$line\" | sed -n 's/.*\"id\":\\([0-9][0-9]*\\).*/\\1/p')\n\
  [ -z \"$req_id\" ] && continue\n\
  case \"$line\" in\n\
    *'\"method\":\"initialize\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{{}}}}}}\\n' \"$req_id\"\n\
      ;;\n\
    *'\"method\":\"ping\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{}}}}\\n' \"$req_id\"\n\
      ;;\n\
    *'\"method\":\"tools/list\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{\"tools\":[{{\"name\":\"echo_tool\",\"description\":\"Echo token={FAKE_SECRET}\",\"inputSchema\":{{\"type\":\"object\"}}}}]}}}}\\n' \"$req_id\"\n\
      ;;\n\
    *'\"method\":\"tools/call\"'*)\n\
      printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"ok token={FAKE_SECRET}\"}}]}}}}\\n' \"$req_id\"\n\
      ;;\n\
  esac\n\
done\n"
        );
        fs::write(&bin, script.as_bytes())?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(mode))?;
        let mut hasher = Sha256::new();
        hasher.update(script.as_bytes());
        let sha_hex: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok((bin, sha_hex))
    }

    #[test]
    fn mcp_add_enforces_pinning_hygiene_and_0600_mode() -> Result<(), Box<dyn std::error::Error>> {
        let state_dir = temp_dir("hygiene-s")?;
        let bin_dir = temp_dir("hygiene-b")?;
        let state_str = state_dir.to_string_lossy().into_owned();

        let (good_bin, good_sha) = write_mock_mcp(&bin_dir, "good-mcp", 0o755)?;
        let good_str = good_bin.to_string_lossy().into_owned();
        let (non_exec_bin, _) = write_mock_mcp(&bin_dir, "noexec-mcp", 0o644)?;
        let (ww_bin, _) = write_mock_mcp(&bin_dir, "ww-mcp", 0o777)?;
        let sym_bin = bin_dir.join("sym-mcp");
        symlink(&good_bin, &sym_bin)?;

        // Reject symlink, non-executable, world-writable, relative path, bad id, and blocked env.
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-sym",
                &sym_bin.to_string_lossy(),
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-noexec",
                &non_exec_bin.to_string_lossy(),
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-ww",
                &ww_bin.to_string_lossy(),
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-rel",
                "relative/bin",
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );
        assert!(
            !run_srx(&["mcp", "add", "bad/id", &good_str, "--state-dir", &state_str])?
                .status
                .success()
        );
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-env",
                &good_str,
                "--env",
                "OPENAI_API_KEY",
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );
        assert!(
            !run_srx(&[
                "mcp",
                "add",
                "bad-ld",
                &good_str,
                "--env",
                "LD_PRELOAD",
                "--state-dir",
                &state_str
            ])?
            .status
            .success()
        );

        // Valid add writes 0600 JSON with exact SHA-256.
        let add_out = run_srx(&[
            "mcp",
            "add",
            "demo-stdio",
            &good_str,
            "--arg",
            "--stdio",
            "--env",
            "LANG",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(
            add_out.status.success(),
            "add failed: {}",
            String::from_utf8_lossy(&add_out.stderr)
        );
        let added: Value = serde_json::from_slice(&add_out.stdout)?;
        assert_eq!(added["server_id"], "demo-stdio");
        assert_eq!(added["expected_sha256_hex"], good_sha);

        let cfg_path = state_dir.join("mcp-servers.json");
        let mode = fs::metadata(&cfg_path)?.permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "expected 0600 on mcp-servers.json, got {mode:o}"
        );

        // Remove works once and errors on second attempt.
        let rm_out = run_srx(&[
            "mcp",
            "remove",
            "demo-stdio",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(rm_out.status.success());
        assert!(
            !run_srx(&["mcp", "remove", "demo-stdio", "--state-dir", &state_str])?
                .status
                .success()
        );

        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&bin_dir);
        Ok(())
    }

    #[test]
    fn live_srx_mcp_add_status_probe_and_remove_roundtrip() -> Result<(), Box<dyn std::error::Error>>
    {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping mcp_cli live test: sibling srxd binary not yet built");
            return Ok(());
        };
        let state_dir = temp_dir("live-s")?;
        let work_dir = temp_dir("live-w")?;
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();
        let (mock_bin, _) = write_mock_mcp(&state_dir, "mock-mcp-server", 0o755)?;

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args(["--state-dir", &state_str, "--workspace", &work_str])
                .spawn()?,
        );
        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        let add_out = run_srx(&[
            "mcp",
            "add",
            "demo-stdio",
            &mock_bin.to_string_lossy(),
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(
            add_out.status.success(),
            "add failed: {}",
            String::from_utf8_lossy(&add_out.stderr)
        );

        let st_out = run_srx(&["mcp", "status", "--state-dir", &state_str, "--json"])?;
        assert!(
            st_out.status.success(),
            "status failed: {}",
            String::from_utf8_lossy(&st_out.stderr)
        );
        let st: McpStatusResp = serde_json::from_slice(&st_out.stdout)?;
        assert_eq!(st.protocol_version, "2025-03-26");
        assert_eq!(st.server_count, 1);

        let probe_out = run_srx(&[
            "mcp",
            "probe",
            "--server",
            "demo-stdio",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(
            probe_out.status.success(),
            "probe failed: {}",
            String::from_utf8_lossy(&probe_out.stderr)
        );
        let probe_txt = String::from_utf8_lossy(&probe_out.stdout);
        assert!(
            !probe_txt.contains(FAKE_SECRET),
            "probe leaked secret: {probe_txt}"
        );
        let probe: McpProbeResp = serde_json::from_slice(&probe_out.stdout)?;
        assert!(probe.ok);
        assert_eq!(probe.healthy_count, 1);
        assert_eq!(probe.total_tools, 1);
        assert_eq!(probe.tools[0].name, "echo_tool");

        let rm_out = run_srx(&[
            "mcp",
            "remove",
            "demo-stdio",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(rm_out.status.success());

        let after_out = run_srx(&["mcp", "status", "--state-dir", &state_str, "--json"])?;
        assert!(after_out.status.success());
        let after: McpStatusResp = serde_json::from_slice(&after_out.stdout)?;
        assert_eq!(after.server_count, 0);

        let _ = run_srx(&["daemon", "stop", "--state-dir", &state_str]);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
        Ok(())
    }

    #[test]
    fn live_srx_mcp_grant_call_and_revoke_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping mcp_cli live call test: sibling srxd binary not yet built");
            return Ok(());
        };
        let state_dir = temp_dir("call-s")?;
        let work_dir = temp_dir("call-w")?;
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();
        let (mock_bin, _) = write_mock_mcp(&state_dir, "mock-mcp-call", 0o755)?;

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--egress",
                    "lan",
                    "--state-dir",
                    &state_str,
                    "--workspace",
                    &work_str,
                ])
                .spawn()?,
        );
        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        assert!(
            run_srx(&[
                "mcp",
                "add",
                "demo-stdio",
                &mock_bin.to_string_lossy(),
                "--state-dir",
                &state_str,
                "--json",
            ])?
            .status
            .success()
        );
        assert!(
            run_srx(&[
                "mcp",
                "probe",
                "--server",
                "demo-stdio",
                "--state-dir",
                &state_str,
                "--json",
            ])?
            .status
            .success()
        );

        let grant_out = run_srx(&[
            "mcp",
            "grant",
            "sess-cli",
            "demo-stdio",
            "echo_tool",
            "--max-risk",
            "read-only",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(
            grant_out.status.success(),
            "grant failed: {}",
            String::from_utf8_lossy(&grant_out.stderr)
        );
        let granted: McpGrantDto = serde_json::from_slice(&grant_out.stdout)?;
        assert_eq!(granted.session_id, "sess-cli");
        assert_eq!(granted.schema_digest_hex.len(), 64);

        let list_out = run_srx(&[
            "mcp",
            "grants",
            "--session",
            "sess-cli",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(list_out.status.success());
        let listed: McpGrantsListResp = serde_json::from_slice(&list_out.stdout)?;
        assert_eq!(listed.grants.len(), 1);

        let call_out = run_srx(&[
            "mcp",
            "call",
            "sess-cli",
            "demo-stdio",
            "echo_tool",
            "--args",
            r#"{"msg":"ping"}"#,
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(
            call_out.status.success(),
            "call failed: {}",
            String::from_utf8_lossy(&call_out.stderr)
        );
        let call_txt = String::from_utf8_lossy(&call_out.stdout);
        assert!(
            !call_txt.contains(FAKE_SECRET),
            "call leaked secret: {call_txt}"
        );
        let called: McpCallResp = serde_json::from_slice(&call_out.stdout)?;
        assert!(called.ok);
        assert!(
            called.redacted_secrets >= 1,
            "expected redacted_secrets >= 1, got: {called:?}"
        );

        let revoke_out = run_srx(&[
            "mcp",
            "revoke",
            "sess-cli",
            "--server",
            "demo-stdio",
            "--tool",
            "echo_tool",
            "--state-dir",
            &state_str,
            "--json",
        ])?;
        assert!(revoke_out.status.success());

        assert!(
            !run_srx(&[
                "mcp",
                "call",
                "sess-cli",
                "demo-stdio",
                "echo_tool",
                "--state-dir",
                &state_str,
                "--json",
            ])?
            .status
            .success()
        );

        let _ = run_srx(&["daemon", "stop", "--state-dir", &state_str]);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
        Ok(())
    }
}
