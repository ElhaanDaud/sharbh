#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI help and live end-to-end tests for `srx index`, `srx verify`, and `srx relay`.

use std::path::Path;
use std::process::{Command, Output};

fn srx_bin() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_srx"))
}

fn run_srx(args: &[&str]) -> Result<Output, std::io::Error> {
    Command::new(srx_bin()).args(args).output()
}

#[test]
fn worker_cli_help_lists_subcommands() -> Result<(), Box<dyn std::error::Error>> {
    let idx = run_srx(&["index", "--help"])?;
    assert!(idx.status.success());
    let idx_txt = String::from_utf8_lossy(&idx.stdout);
    assert!(idx_txt.contains("status"));

    let ver = run_srx(&["verify", "--help"])?;
    assert!(ver.status.success());
    let ver_txt = String::from_utf8_lossy(&ver.stdout);
    assert!(ver_txt.contains("status"));
    assert!(ver_txt.contains("self-test"));

    let rel = run_srx(&["relay", "--help"])?;
    assert!(rel.status.success());
    let rel_txt = String::from_utf8_lossy(&rel.stdout);
    assert!(rel_txt.contains("status"));
    assert!(rel_txt.contains("probe"));
    Ok(())
}

#[cfg(unix)]
mod unix_worker_cli_tests {
    use super::run_srx;
    use srx_proto::{
        EgressTier, IndexStatusResp, RelayStatusResp, VerifySelfTestResp, VerifyStatusResp,
    };
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let dir = std::env::temp_dir().join(format!("sx-wc-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn find_sibling_bin(name: &str) -> Option<PathBuf> {
        let bin = Path::new(env!("CARGO_BIN_EXE_srx"));
        let dir = bin.parent()?;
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

    #[test]
    fn live_srx_worker_cli_index_verify_and_relay_roundtrip()
    -> Result<(), Box<dyn std::error::Error>> {
        let Some(srxd_bin) = find_sibling_bin("srxd") else {
            eprintln!("skipping worker_cli live test: sibling srxd binary not yet built");
            return Ok(());
        };
        let state_dir = temp_dir("s")?;
        let work_dir = temp_dir("w")?;
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let mut child = Command::new(&srxd_bin)
            .args(["--state-dir", &state_str, "--workspace", &work_str])
            .spawn()?;

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        let idx_out = run_srx(&["index", "status", "--state-dir", &state_str, "--json"])?;
        assert!(
            idx_out.status.success(),
            "srx index status failed: {}",
            String::from_utf8_lossy(&idx_out.stderr)
        );
        let idx_resp: IndexStatusResp = serde_json::from_slice(&idx_out.stdout)?;
        if find_sibling_bin("srx-index").is_some() {
            assert!(idx_resp.worker_found);
        }

        let vst_out = run_srx(&["verify", "status", "--state-dir", &state_str, "--json"])?;
        assert!(
            vst_out.status.success(),
            "srx verify status failed: {}",
            String::from_utf8_lossy(&vst_out.stderr)
        );
        let vst_resp: VerifyStatusResp = serde_json::from_slice(&vst_out.stdout)?;

        let vt_out = run_srx(&["verify", "self-test", "--state-dir", &state_str, "--json"])?;
        let vt_resp: VerifySelfTestResp = serde_json::from_slice(&vt_out.stdout)?;
        if vst_resp.worker_found {
            assert!(vt_out.status.success());
            assert!(vt_resp.ok, "unexpected summary: {}", vt_resp.summary);
            assert!(vt_resp.summary.contains("lanes=pass"));
        }

        let rs_out = run_srx(&["relay", "status", "--state-dir", &state_str, "--json"])?;
        assert!(
            rs_out.status.success(),
            "srx relay status failed: {}",
            String::from_utf8_lossy(&rs_out.stderr)
        );
        let rs_resp: RelayStatusResp = serde_json::from_slice(&rs_out.stdout)?;
        assert_eq!(rs_resp.egress_tier, EgressTier::AirgapLocal);
        assert!(!rs_resp.relay_allowed);
        assert_eq!(rs_resp.paired_devices, 0);

        let rp_out = run_srx(&["relay", "probe", "--state-dir", &state_str, "--json"])?;
        assert!(!rp_out.status.success());
        let rp_err = String::from_utf8_lossy(&rp_out.stderr);
        assert!(
            rp_err.contains("AirgapLocal"),
            "expected AirgapLocal denial in stderr, got: {rp_err}"
        );

        let _ = run_srx(&["daemon", "stop", "--state-dir", &state_str]);
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }
}
