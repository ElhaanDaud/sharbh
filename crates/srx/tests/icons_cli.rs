use std::process::Command;

fn srx_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_srx"))
}

#[test]
fn icons_status_reports_catalog_totals_and_ascii_mode() -> Result<(), Box<dyn std::error::Error>> {
    let out = srx_cmd().args(["icons", "status", "--json"]).output()?;
    assert!(out.status.success(), "status failed: {:?}", out.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(doc["license"], "Apache-2.0");
    assert_eq!(doc["pua_range"], "U+E900..=U+E936");
    assert_eq!(doc["counts"]["trinity"], 55);
    assert_eq!(doc["counts"]["ui"], 158);
    assert_eq!(doc["counts"]["file"], 100);
    assert_eq!(doc["counts"]["semantic_total"], 313);
    assert_eq!(doc["counts"]["nerd_v3"], 421);
    assert_eq!(doc["counts"]["total"], 734);
    assert_eq!(doc["bytes"]["unique_total_bytes"], 15_155);
    assert_eq!(doc["bytes"]["embedded_svg_bytes"], 0);
    assert_eq!(doc["bytes"]["embedded_font_bytes"], 0);

    let ascii_out = srx_cmd()
        .args(["--ascii-icons", "icons", "status", "--json"])
        .output()?;
    assert!(ascii_out.status.success());
    let ascii_doc: serde_json::Value = serde_json::from_slice(&ascii_out.stdout)?;
    assert_eq!(ascii_doc["icon_mode"], "ascii");

    let nc_out = srx_cmd()
        .env("NO_COLOR", "1")
        .args(["icons", "status", "--json"])
        .output()?;
    assert!(nc_out.status.success());
    let nc_doc: serde_json::Value = serde_json::from_slice(&nc_out.stdout)?;
    assert_eq!(nc_doc["icon_mode"], "ascii");
    Ok(())
}

#[test]
fn icons_check_passes_all_734_entries() -> Result<(), Box<dyn std::error::Error>> {
    let out = srx_cmd().args(["icons", "check", "--json"]).output()?;
    assert!(out.status.success(), "check failed: {:?}", out.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(doc["ok"], true);
    assert_eq!(doc["total_icons"], 734);
    assert_eq!(doc["semantic_icons"], 313);
    assert_eq!(doc["ir_commands"], 5_180);
    assert_eq!(doc["unique_bytes"], 15_155);
    assert_eq!(doc["issues"], serde_json::json!([]));
    Ok(())
}

#[test]
fn icons_list_filters_sets_and_rejects_unknown_set() -> Result<(), Box<dyn std::error::Error>> {
    let trinity_out = srx_cmd()
        .args(["icons", "list", "--set", "trinity", "--json"])
        .output()?;
    assert!(trinity_out.status.success());
    let trinity: Vec<serde_json::Value> = serde_json::from_slice(&trinity_out.stdout)?;
    assert_eq!(trinity.len(), 55);

    let ui_out = srx_cmd()
        .args(["icons", "list", "--set", "ui", "--filter", "git", "--json"])
        .output()?;
    assert!(ui_out.status.success());
    let ui: Vec<serde_json::Value> = serde_json::from_slice(&ui_out.stdout)?;
    assert!(!ui.is_empty());

    let file_out = srx_cmd()
        .args([
            "icons", "list", "--set", "file", "--filter", "rust", "--json",
        ])
        .output()?;
    assert!(file_out.status.success());
    let files: Vec<serde_json::Value> = serde_json::from_slice(&file_out.stdout)?;
    assert!(files.iter().any(|r| r["id"] == "file-rust"));

    let bad_out = srx_cmd()
        .args(["icons", "list", "--set", "nope"])
        .output()?;
    assert!(!bad_out.status.success());
    Ok(())
}

#[test]
fn icons_resolve_handles_files_dirs_and_bidi_spoofing() -> Result<(), Box<dyn std::error::Error>> {
    let cargo_out = srx_cmd()
        .args(["icons", "resolve", "Cargo.toml", "--json"])
        .output()?;
    assert!(cargo_out.status.success());
    let cargo: serde_json::Value = serde_json::from_slice(&cargo_out.stdout)?;
    assert_eq!(cargo["icon_id"], "file-cargo-toml");
    assert_eq!(cargo["suspicious_name"], false);

    let dir_out = srx_cmd()
        .args(["icons", "resolve", "src", "--dir", "--json"])
        .output()?;
    assert!(dir_out.status.success());
    let dir: serde_json::Value = serde_json::from_slice(&dir_out.stdout)?;
    assert_eq!(dir["icon_id"], "folder-src");
    assert_eq!(dir["suspicious_name"], false);

    let bidi_out = srx_cmd()
        .args(["icons", "resolve", "evil\u{202E}gpj.exe", "--json"])
        .output()?;
    assert!(bidi_out.status.success());
    let bidi: serde_json::Value = serde_json::from_slice(&bidi_out.stdout)?;
    assert_eq!(bidi["icon_id"], "file-generic");
    assert_eq!(bidi["suspicious_name"], true);

    let plain_out = srx_cmd()
        .args(["icons", "resolve", "evil\u{202E}gpj.exe"])
        .output()?;
    assert!(plain_out.status.success());
    let plain = String::from_utf8_lossy(&plain_out.stdout);
    assert!(!plain.contains('\u{202E}'));
    assert!(plain.contains("suspicious_name=true"));
    Ok(())
}

#[test]
fn icons_export_supports_svg_android_out_and_blocks_symlinks()
-> Result<(), Box<dyn std::error::Error>> {
    let svg_out = srx_cmd()
        .args([
            "icons",
            "export",
            "sharbh-mark",
            "--size",
            "20",
            "--style",
            "filled",
        ])
        .output()?;
    assert!(svg_out.status.success());
    let svg = String::from_utf8_lossy(&svg_out.stdout);
    assert!(svg.contains("<svg"));
    assert!(svg.contains("width=\"20\""));

    let vd_out = srx_cmd()
        .args(["icons", "export", "file-rust", "--format", "android"])
        .output()?;
    assert!(vd_out.status.success());
    let vd = String::from_utf8_lossy(&vd_out.stdout);
    assert!(vd.contains("<vector"));
    assert!(vd.contains("android:pathData="));

    let tmp_dir = std::env::temp_dir().join(format!("srx-icons-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir)?;
    let out_file = tmp_dir.join("mark.svg");
    let file_out = srx_cmd()
        .args([
            "icons",
            "export",
            "sharbh-mark",
            "--out",
            &out_file.to_string_lossy(),
        ])
        .output()?;
    assert!(file_out.status.success());
    let written = std::fs::read_to_string(&out_file)?;
    assert!(written.starts_with("<svg") && written.trim_end().ends_with("</svg>"));

    let bad_id = srx_cmd()
        .args(["icons", "export", "does-not-exist"])
        .output()?;
    assert!(!bad_id.status.success());

    let bad_size = srx_cmd()
        .args(["icons", "export", "sharbh-mark", "--size", "32"])
        .output()?;
    assert!(!bad_size.status.success());

    #[cfg(unix)]
    {
        let real_file = tmp_dir.join("real.svg");
        let sym_file = tmp_dir.join("sym.svg");
        std::fs::write(&real_file, "")?;
        std::os::unix::fs::symlink(&real_file, &sym_file)?;
        let sym_out = srx_cmd()
            .args([
                "icons",
                "export",
                "sharbh-mark",
                "--out",
                &sym_file.to_string_lossy(),
            ])
            .output()?;
        assert!(!sym_out.status.success());
        assert!(std::fs::read_to_string(&real_file)?.is_empty());
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
    Ok(())
}
