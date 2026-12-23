#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx plugin` CLI subcommands and `--safe-mode`.

use std::path::PathBuf;
use std::process::Command;
use uuid::Uuid;

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-plugin-cli-{tag}-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn plugin_cli_end_to_end_and_safe_mode() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("e2e");
    let plugin_dir = base.join("lint");
    let state_dir = base.join("state");
    let foreign_dir = base.join("foreign");
    std::fs::create_dir_all(foreign_dir.join("hooks"))?;
    std::fs::write(foreign_dir.join("SKILL.md"), b"# Skill")?;
    std::fs::write(foreign_dir.join("hooks/pre.sh"), b"#!/bin/sh\necho hi")?;

    // init
    let out = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/lint",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // validate
    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        val_out.status.success(),
        "validate failed: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&val_out.stdout)?;
    let digest = val_json["bundle_cas_digest"]
        .as_str()
        .ok_or("missing bundle_cas_digest")?
        .to_owned();
    assert!(digest.starts_with("blake3:"));

    // preview
    let prev = Command::new(srx_bin())
        .args([
            "plugin",
            "preview",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(prev.status.success());

    // --safe-mode refuses install --activate
    let safe_fail = Command::new(srx_bin())
        .args([
            "--safe-mode",
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
        ])
        .output()?;
    assert!(!safe_fail.status.success());

    // install + activate
    let inst = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
            "--json",
        ])
        .output()?;
    assert!(
        inst.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&inst.stderr)
    );

    // list
    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(list.status.success());
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    assert_eq!(list_json["plugins"].as_array().map(Vec::len), Some(1));

    // approve
    let app = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "acme/lint",
            "--digest",
            &digest,
            "--repo",
            base.to_str().unwrap_or(""),
            "--surface",
            "cli",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        app.status.success(),
        "approve failed: {}",
        String::from_utf8_lossy(&app.stderr)
    );

    // explain
    let exp = Command::new(srx_bin())
        .args([
            "plugin",
            "explain",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(exp.status.success());

    // revoke
    let rev = Command::new(srx_bin())
        .args([
            "plugin",
            "revoke",
            "--kind",
            "plugin-id",
            "--value",
            "acme/lint",
            "--reason",
            "test-revoke",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rev.status.success(),
        "revoke failed: {}",
        String::from_utf8_lossy(&rev.stderr)
    );

    // remove
    let rm = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rm.status.success(),
        "remove failed: {}",
        String::from_utf8_lossy(&rm.stderr)
    );

    // hooks --list
    let hooks = Command::new(srx_bin())
        .args(["plugin", "hooks", "--list", "--json"])
        .output()?;
    assert!(hooks.status.success());

    // import --from claude --dry-run
    let imp = Command::new(srx_bin())
        .args([
            "plugin",
            "import",
            "--from",
            "claude",
            foreign_dir.to_str().unwrap_or(""),
            "--dry-run",
            "--json",
        ])
        .output()?;
    assert!(
        imp.status.success(),
        "import failed: {}",
        String::from_utf8_lossy(&imp.stderr)
    );
    let imp_json: serde_json::Value = serde_json::from_slice(&imp.stdout)?;
    assert_eq!(imp_json["imported_clean_count"].as_u64(), Some(1));
    assert_eq!(imp_json["quarantined_shell_hook_count"].as_u64(), Some(1));

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
