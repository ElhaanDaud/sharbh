use std::process::Command;

fn srx_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_srx"))
}

#[test]
fn doctor_json_and_sarif_pass_in_clean_home() -> Result<(), Box<dyn std::error::Error>> {
    let clean_home = std::env::temp_dir().join(format!("srx-clean-home-{}", std::process::id()));
    std::fs::create_dir_all(&clean_home)?;

    let out = srx_cmd()
        .env("HOME", &clean_home)
        .args(["doctor", "--json"])
        .output()?;
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(json["cedar_schema_valid"], true);
    assert!(json["egress_enforcement"].is_string());

    let sarif_out = srx_cmd()
        .env("HOME", &clean_home)
        .args(["doctor", "--sarif"])
        .output()?;
    assert!(sarif_out.status.success());
    let sarif: serde_json::Value = serde_json::from_slice(&sarif_out.stdout)?;
    assert_eq!(sarif["version"], "2.1.0");

    let _ = std::fs::remove_dir_all(&clean_home);
    Ok(())
}

#[test]
fn config_defaults_and_policy_test_and_shell_init() -> Result<(), Box<dyn std::error::Error>> {
    let cfg_out = srx_cmd()
        .args(["config", "show", "--defaults", "--json"])
        .output()?;
    assert!(cfg_out.status.success());
    let cfg: serde_json::Value = serde_json::from_slice(&cfg_out.stdout)?;
    assert_eq!(cfg["autonomy"], 1);
    assert_eq!(cfg["sandbox"], 2);
    assert_eq!(cfg["egress"], 0);

    let pol_out = srx_cmd()
        .args([
            "policy",
            "test",
            "ForcePush",
            "--principal",
            "Agent",
            "--json",
        ])
        .output()?;
    assert!(pol_out.status.success());
    let pol: serde_json::Value = serde_json::from_slice(&pol_out.stdout)?;
    assert!(pol["verdict"]["Forbid"].is_object());

    for shell in ["zsh", "bash", "fish"] {
        let sh_out = srx_cmd().args(["shell-init", shell]).output()?;
        assert!(sh_out.status.success());
        assert!(!sh_out.stdout.is_empty());
    }
    Ok(())
}

#[test]
fn report_redacts_secrets_and_home_and_surface_resolves() -> Result<(), Box<dyn std::error::Error>>
{
    let rep_out = srx_cmd()
        .env("HOME", "/Users/alice")
        .args([
            "report",
            "--title",
            "Crash",
            "--body",
            "Found ghp_1234567890abcdefghij1234567890123456 in /Users/alice/dev",
            "--json",
        ])
        .output()?;
    assert!(rep_out.status.success());
    let rep: serde_json::Value = serde_json::from_slice(&rep_out.stdout)?;
    let body = rep["body"].as_str().unwrap_or_default();
    assert!(!body.contains("ghp_1234567890"));
    assert!(body.contains("<HOME>"));
    assert!(rep["body_sha256"].as_str().is_some_and(|h| h.len() == 64));

    let surf_out = srx_cmd().args(["surface", "--tui", "--json"]).output()?;
    assert!(surf_out.status.success());
    let surf: serde_json::Value = serde_json::from_slice(&surf_out.stdout)?;
    assert_eq!(surf["selected"], "Tui");
    Ok(())
}
