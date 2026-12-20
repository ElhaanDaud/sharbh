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

#[test]
fn ver_surf_65_66_cli_theme_resolution_no_color_and_repo_style_rejection()
-> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srx-theme-cli-{}", std::process::id()));
    let xdg = base.join("xdg");
    let repo = base.join("repo");
    std::fs::create_dir_all(xdg.join("srx"))?;
    std::fs::create_dir_all(repo.join(".srx"))?;

    // Explicit CLI theme + cvd-safe flag.
    let out = srx_cmd()
        .env("XDG_CONFIG_HOME", &xdg)
        .current_dir(&repo)
        .args([
            "--theme",
            "parchment",
            "--cvd-safe",
            "true",
            "doctor",
            "--json",
        ])
        .output()?;
    assert!(out.status.success());
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(doc["theme"]["theme_id"], "parchment");
    assert_eq!(doc["theme"]["cvd_safe"], true);
    assert_eq!(doc["theme"]["safety_capsule_lock_enforced"], true);

    // Unknown SRX_THEME falls back cleanly.
    let fb = srx_cmd()
        .env("XDG_CONFIG_HOME", &xdg)
        .env("SRX_THEME", "ocean")
        .current_dir(&repo)
        .args(["doctor", "--json"])
        .output()?;
    assert!(fb.status.success());
    let fb_doc: serde_json::Value = serde_json::from_slice(&fb.stdout)?;
    assert_eq!(fb_doc["theme"]["fallback_reason"], "unknown_theme_slug");

    // Legacy UserGlobal [icons].theme = "high-contrast-dark" emits deprecation flags.
    std::fs::write(
        xdg.join("srx/config.toml"),
        "[icons]\ntheme = \"high-contrast-dark\"\n",
    )?;
    // Untrusted repo .srx/config.toml chrome-style keys are rejected.
    std::fs::write(
        repo.join(".srx/config.toml"),
        "[theme]\ntheme = \"light\"\n\n[fonts]\nfont_profile = \"sharbh-go\"\n\n[icons]\ntheme = \"light\"\nmode = \"nerd-font\"\nreduced_motion = \"never\"\n",
    )?;
    let rej = srx_cmd()
        .env("XDG_CONFIG_HOME", &xdg)
        .env_remove("SRX_THEME")
        .current_dir(&repo)
        .args(["doctor", "--json"])
        .output()?;
    assert!(rej.status.success());
    let rej_doc: serde_json::Value = serde_json::from_slice(&rej.stdout)?;
    assert_eq!(rej_doc["theme"]["theme_id"], "hc-dark");
    assert_eq!(rej_doc["theme"]["deprecated_alias"], true);
    assert_eq!(rej_doc["theme"]["legacy_icons_theme_warning"], true);
    let keys = rej_doc["theme"]["rejected_repo_style_keys"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for expected in [
        "theme",
        "fonts",
        "icons.theme",
        "icons.mode",
        "icons.reduced_motion",
    ] {
        assert!(
            keys.iter().any(|v| v.as_str() == Some(expected)),
            "missing rejected key `{expected}` in {keys:?}"
        );
    }

    // NO_COLOR=1 and TERM=dumb emit zero SGR escapes while keeping [BLOCKED].
    for (k, v) in [("NO_COLOR", "1"), ("TERM", "dumb")] {
        let pol = srx_cmd()
            .env(k, v)
            .env("COLORTERM", "truecolor")
            .args(["policy", "explain", "ForcePush"])
            .output()?;
        assert!(pol.status.success());
        let txt = String::from_utf8_lossy(&pol.stdout);
        assert!(txt.contains("[BLOCKED]"), "expected [BLOCKED] in {txt}");
        assert!(
            !txt.contains('\x1b'),
            "unexpected ANSI escape under {k}={v}: {txt:?}"
        );
    }

    // COLORTERM=truecolor emits TrueColor ANSI sequence + [BLOCKED].
    let tc = srx_cmd()
        .env_remove("NO_COLOR")
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .args(["policy", "explain", "ForcePush"])
        .output()?;
    assert!(tc.status.success());
    let tc_txt = String::from_utf8_lossy(&tc.stdout);
    assert!(tc_txt.contains("[BLOCKED]"));
    assert!(tc_txt.contains("\x1b[38;2;"));

    // Tainted policy test emits canonical context-tainted ASCII glyph (`TN`) with no ANSI escapes under NO_COLOR=1.
    let tainted_out = srx_cmd()
        .env("NO_COLOR", "1")
        .env("COLORTERM", "truecolor")
        .args(["policy", "test", "ReadFile", "--tainted"])
        .output()?;
    assert!(tainted_out.status.success());
    let tainted_txt = String::from_utf8_lossy(&tainted_out.stdout);
    assert!(
        tainted_txt.contains("[TAINTED] TN"),
        "expected [TAINTED] TN in {tainted_txt}"
    );
    assert!(
        !tainted_txt.contains('\x1b'),
        "unexpected ANSI escape under NO_COLOR=1: {tainted_txt:?}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn protected_path_policy_and_report_title_redaction() -> Result<(), Box<dyn std::error::Error>> {
    let pol = srx_cmd()
        .args([
            "policy",
            "test",
            "WriteFile",
            "--principal",
            "Agent",
            "--tainted",
            "--protected-path",
            "--json",
        ])
        .output()?;
    assert!(pol.status.success());
    let doc: serde_json::Value = serde_json::from_slice(&pol.stdout)?;
    assert!(doc["verdict"]["Forbid"].is_object());

    let rep = srx_cmd()
        .env("HOME", "/Users/alice")
        .args([
            "report",
            "--title",
            "Crash in /Users/alice/dev",
            "--body",
            "details",
            "--json",
        ])
        .output()?;
    assert!(rep.status.success());
    let rep_doc: serde_json::Value = serde_json::from_slice(&rep.stdout)?;
    let title = rep_doc["title"].as_str().unwrap_or_default();
    assert!(!title.contains("/Users/alice"));
    assert!(title.contains("<HOME>"));
    Ok(())
}
