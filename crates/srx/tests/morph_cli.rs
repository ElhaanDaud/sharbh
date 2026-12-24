//! CLI integration tests for adaptive fidelity flags, `TERM=dumb` routing, and doctor probes.

use std::process::Command;

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

#[test]
fn doctor_json_reports_adaptive_fidelity_flags_and_env_override() -> Result<(), String> {
    let out = Command::new(SRX_BIN)
        .args([
            "--fidelity-profile",
            "flat",
            "--backdrop-mode",
            "opaque",
            "doctor",
            "--json",
        ])
        .env_remove("SRX_RENDER_PROFILE")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let af = doc
        .get("adaptive_fidelity")
        .ok_or_else(|| "missing adaptive_fidelity object".to_owned())?;
    assert_eq!(af["requested_profile"], "flat");
    assert_eq!(af["backdrop_mode"], "opaque");
    assert!(af["cpu_cores"].as_u64().is_some_and(|c| c >= 1));
    assert!(af["power_state"].is_string());
    assert!(af["thermal_state"].is_string());
    assert!(af["probe_health"]["remote"].is_string());

    let env_out = Command::new(SRX_BIN)
        .args(["doctor", "--json"])
        .env("SRX_RENDER_PROFILE", "balanced")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        env_out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&env_out.stderr)
    );
    let env_doc: serde_json::Value =
        serde_json::from_slice(&env_out.stdout).map_err(|e| e.to_string())?;
    assert_eq!(
        env_doc["adaptive_fidelity"]["requested_profile"],
        "balanced"
    );

    let bad = Command::new(SRX_BIN)
        .args(["--fidelity-profile", "ultra", "doctor", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad.status.success());
    Ok(())
}

#[test]
fn surface_json_honors_term_dumb_and_explicit_tui() -> Result<(), String> {
    let dumb = Command::new(SRX_BIN)
        .args(["surface", "--json"])
        .env("TERM", "dumb")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        dumb.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&dumb.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&dumb.stdout).map_err(|e| e.to_string())?;
    assert_eq!(doc["term_dumb"], true);
    assert_ne!(doc["selected"], "Gui");
    assert!(doc["remote_session"].is_string());

    let tui = Command::new(SRX_BIN)
        .args(["surface", "--tui", "--json"])
        .env("TERM", "dumb")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        tui.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&tui.stderr)
    );
    let tui_doc: serde_json::Value =
        serde_json::from_slice(&tui.stdout).map_err(|e| e.to_string())?;
    assert_eq!(tui_doc["selected"], "Tui");
    assert_eq!(tui_doc["term_dumb"], true);
    Ok(())
}
