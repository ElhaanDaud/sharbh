use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

fn unique_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-lint-cli-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("mkdir failed: {e}");
    }
    dir
}

#[test]
fn cli_help_version_and_self_test() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-lint");

    let help = Command::new(bin).arg("--help").output()?;
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("--sarif"));

    let ver = Command::new(bin).arg("--version").output()?;
    assert_eq!(ver.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&ver.stdout).starts_with("srx-lint "));

    let st = Command::new(bin).args(["--self-test", "--json"]).output()?;
    assert_eq!(st.status.code(), Some(0));
    let val: serde_json::Value = serde_json::from_slice(&st.stdout)?;
    assert_eq!(val["passed"], true);
    assert_eq!(val["rules"].as_array().map(Vec::len), Some(8));
    Ok(())
}

#[test]
fn cli_lint_modes_exit_codes_and_dash_files() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-lint");
    let dir = unique_dir("modes");
    let clean = dir.join("clean.md");
    let warn_only = dir.join("warn.md");
    let dirty = dir.join("dirty.md");
    let dash = dir.join("-sample.md");

    std::fs::write(&clean, "Run the daemon.\n")?;
    std::fs::write(&warn_only, "This tool is blazingly fast.\n")?;
    std::fs::write(&dirty, "We don't utilize it.\n")?;
    std::fs::write(&dash, "We utilize it.\n")?;

    let out_clean = Command::new(bin).arg(&clean).output()?;
    assert_eq!(out_clean.status.code(), Some(0));

    let out_warn = Command::new(bin).arg(&warn_only).output()?;
    assert_eq!(out_warn.status.code(), Some(1));
    let out_warn_err = Command::new(bin)
        .args(["--errors-only"])
        .arg(&warn_only)
        .output()?;
    assert_eq!(out_warn_err.status.code(), Some(0));

    let out_json = Command::new(bin).arg("--json").arg(&dirty).output()?;
    assert_eq!(out_json.status.code(), Some(1));
    let diags: serde_json::Value = serde_json::from_slice(&out_json.stdout)?;
    assert!(diags.as_array().is_some_and(|a| a.len() >= 2));

    let out_sarif = Command::new(bin).arg("--sarif").arg(&dirty).output()?;
    assert_eq!(out_sarif.status.code(), Some(1));
    let sarif: serde_json::Value = serde_json::from_slice(&out_sarif.stdout)?;
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(
        sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["region"]["startLine"],
        1
    );

    let out_dash = Command::new(bin)
        .current_dir(&dir)
        .args(["--", "-sample.md"])
        .output()?;
    assert_eq!(out_dash.status.code(), Some(1));

    let out_glossary = Command::new(bin)
        .args(["--glossary", "../../.srx/ste-glossary.toml"])
        .arg(&clean)
        .output()?;
    assert_eq!(out_glossary.status.code(), Some(0));

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn cli_rejects_invalid_flags_and_unsafe_paths() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-lint");

    for bad_args in [
        vec!["--bogus"],
        vec!["--glossary"],
        vec!["--json", "--sarif", "a.md"],
        vec!["--self-test", "a.md"],
        vec!["--self-test", "--errors-only"],
        vec![
            "--asd-dict-sha256",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "a.md",
        ],
        vec![],
    ] {
        let out = Command::new(bin).args(&bad_args).output()?;
        assert_eq!(
            out.status.code(),
            Some(2),
            "expected exit 2 for {bad_args:?}"
        );
        assert!(!out.stderr.is_empty());
    }

    #[cfg(unix)]
    {
        let dir = unique_dir("unsafe");
        let real = dir.join("real.md");
        let link = dir.join("link.md");
        let fifo = dir.join("pipe.md");
        std::fs::write(&real, "Run tests.\n")?;
        std::os::unix::fs::symlink(&real, &link)?;
        let st = Command::new("mkfifo").arg(&fifo).status()?;
        assert!(st.success());

        let sym_out = Command::new(bin).arg(&link).output()?;
        assert_eq!(sym_out.status.code(), Some(2));

        let sym_dict_out = Command::new(bin)
            .args([
                "--asd-dict-path",
                link.to_string_lossy().as_ref(),
                "--asd-dict-sha256",
                "0000000000000000000000000000000000000000000000000000000000000000",
            ])
            .arg(&real)
            .output()?;
        assert_eq!(sym_dict_out.status.code(), Some(2));

        let started = std::time::Instant::now();
        let fifo_out = Command::new(bin).arg(&fifo).output()?;
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        assert_eq!(fifo_out.status.code(), Some(2));

        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(())
}
