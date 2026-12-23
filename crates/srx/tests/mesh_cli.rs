#![forbid(unsafe_code)]

//! Integration tests for `srx mesh` CLI, `srx pair --trust/--capabilities`, and `CUJ 1..=4`
//! against `srxd::DaemonRuntime` (`design/mesh.md`).

use srx_proto::{HOLD_EXIT_CODE, rpc_kind};
use std::process::Command;

#[test]
fn mesh_setup_json_and_help_surfaces_match_contract() -> Result<(), String> {
    let bin = env!("CARGO_BIN_EXE_srx");

    let setup = Command::new(bin)
        .args(["mesh", "setup", "--json"])
        .output()
        .map_err(|e| format!("run srx mesh setup: {e}"))?;
    assert!(setup.status.success(), "srx mesh setup failed");
    let stdout = String::from_utf8_lossy(&setup.stdout);
    let val: serde_json::Value = serde_json::from_str(&stdout).map_err(|e| e.to_string())?;
    assert_eq!(
        val.get("enabled_by_default").and_then(|v| v.as_bool()),
        Some(false)
    );
    assert_eq!(
        val.get("idle_rss_disabled_mib").and_then(|v| v.as_u64()),
        Some(0)
    );
    assert_eq!(
        val.get("private_scope_default").and_then(|v| v.as_str()),
        Some("local-only")
    );
    assert_eq!(
        val.get("relay_transfer_cap_mib").and_then(|v| v.as_u64()),
        Some(16)
    );
    assert_eq!(
        val.get("relay_daily_cap_mib").and_then(|v| v.as_u64()),
        Some(256)
    );

    let mesh_help = Command::new(bin)
        .args(["mesh", "--help"])
        .output()
        .map_err(|e| format!("run srx mesh --help: {e}"))?;
    assert!(mesh_help.status.success());
    let help_text = String::from_utf8_lossy(&mesh_help.stdout);
    for sub in [
        "setup", "enable", "disable", "status", "pause", "evict", "explain", "diag",
    ] {
        assert!(
            help_text.contains(sub),
            "missing subcommand '{sub}' in {help_text}"
        );
    }

    let pair_help = Command::new(bin)
        .args(["pair", "create", "--help"])
        .output()
        .map_err(|e| format!("run srx pair create --help: {e}"))?;
    assert!(pair_help.status.success());
    let pair_text = String::from_utf8_lossy(&pair_help.stdout);
    assert!(pair_text.contains("--trust"));
    assert!(pair_text.contains("--capabilities"));

    let diag_help = Command::new(bin)
        .args(["mesh", "diag", "--help"])
        .output()
        .map_err(|e| format!("run srx mesh diag --help: {e}"))?;
    assert!(diag_help.status.success());
    assert!(String::from_utf8_lossy(&diag_help.stdout).contains("--allow-relay-bulk"));
    Ok(())
}

#[test]
fn invalid_mesh_pause_and_pair_flags_fail_closed() -> Result<(), String> {
    let bin = env!("CARGO_BIN_EXE_srx");

    for bad_dur in ["0s", "999h", "abc"] {
        let out = Command::new(bin)
            .args(["mesh", "pause", "--for", bad_dur])
            .output()
            .map_err(|e| format!("run srx mesh pause {bad_dur}: {e}"))?;
        assert!(!out.status.success(), "pause --for {bad_dur} must fail");
    }

    let bad_trust = Command::new(bin)
        .args(["pair", "create", "--trust", "unknown"])
        .output()
        .map_err(|e| format!("run bad trust: {e}"))?;
    assert!(!bad_trust.status.success(), "invalid --trust must fail");

    let bad_caps = Command::new(bin)
        .args(["pair", "create", "--capabilities", "bogus"])
        .output()
        .map_err(|e| format!("run bad caps: {e}"))?;
    assert!(
        !bad_caps.status.success(),
        "invalid --capabilities must fail"
    );
    Ok(())
}

#[test]
fn mesh_exit_75_and_rpc_opcode_constants_match_contract() {
    assert_eq!(HOLD_EXIT_CODE, 75);
    assert_eq!(rpc_kind::CMD_MESH_ENABLE, 0x0B00);
    assert_eq!(rpc_kind::CMD_MESH_DISABLE, 0x0B01);
    assert_eq!(rpc_kind::CMD_MESH_STATUS, 0x0B02);
    assert_eq!(rpc_kind::CMD_MESH_PAUSE, 0x0B03);
    assert_eq!(rpc_kind::CMD_MESH_EVICT, 0x0B04);
    assert_eq!(rpc_kind::CMD_MESH_EXPLAIN, 0x0B05);
    assert_eq!(rpc_kind::CMD_MESH_DIAG, 0x0B06);
    assert_eq!(rpc_kind::CMD_MESH_VERIFY_STAGED_BLOB, 0x0B0C);
    assert_eq!(rpc_kind::CMD_MESH_UPDATE_PEER_TRUST, 0x0B0E);
    assert_eq!(rpc_kind::CMD_MESH_HEARTBEAT, 0x0B0F);
}
