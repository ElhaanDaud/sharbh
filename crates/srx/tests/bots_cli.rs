#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for `srx bots` (`templates`, `eval`, `import`, `verify-webhook`).

use serde_json::Value;
use srx_bots::{WebhookConfig, WebhookVerifier};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir =
        std::env::temp_dir().join(format!("srx-bots-cli-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn cli_bots_templates_and_eval_json() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx");
    let tpl_out = Command::new(bin)
        .args(["bots", "templates", "--json"])
        .output()?;
    assert!(tpl_out.status.success());
    let tpls: Value = serde_json::from_slice(&tpl_out.stdout)?;
    assert_eq!(tpls.as_array().map(Vec::len), Some(24));

    let eval_out = Command::new(bin)
        .args(["bots", "eval", "--json"])
        .output()?;
    assert!(eval_out.status.success());
    let report: Value = serde_json::from_slice(&eval_out.stdout)?;
    assert_eq!(report["failed"].as_u64(), Some(0));
    assert_eq!(report["total"].as_u64(), Some(14));
    Ok(())
}

#[test]
fn cli_bots_import_and_verify_webhook_json() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx");
    let dir = temp_dir("imp-wh")?;
    let src = dir.join("src");
    let dst = dir.join("dst");
    fs::create_dir_all(&src)?;
    fs::write(src.join("chat.db"), b"SQLite format 3\0data")?;
    fs::write(
        src.join("note.md"),
        "token=ghp_1234567890abcdefghijklmnop\n",
    )?;

    let imp_out = Command::new(bin)
        .args(["bots", "import", "--format", "openclaw", "--from"])
        .arg(&src)
        .arg("--to")
        .arg(&dst)
        .arg("--json")
        .output()?;
    assert!(imp_out.status.success());
    let imp_val: Value = serde_json::from_slice(&imp_out.stdout)?;
    assert_eq!(imp_val["imported_files"].as_array().map(Vec::len), Some(1));
    assert_eq!(imp_val["refused_files"].as_array().map(Vec::len), Some(1));

    let secret = b"cli-webhook-secret";
    let secret_file = dir.join("secret.txt");
    let body_file = dir.join("body.json");
    let body = br#"{"ping":true}"#;
    fs::write(&secret_file, secret)?;
    fs::write(&body_file, body)?;

    let verifier = WebhookVerifier::new(WebhookConfig::new(secret.to_vec())?);
    let sig = verifier.compute_signature_hex(1_000, "cli-n1", body)?;

    let ok_wh = Command::new(bin)
        .args(["bots", "verify-webhook", "--secret-file"])
        .arg(&secret_file)
        .args([
            "--timestamp",
            "1000",
            "--nonce",
            "cli-n1",
            "--signature",
            &format!("sha256={sig}"),
            "--body-file",
        ])
        .arg(&body_file)
        .args(["--now", "1010", "--json"])
        .output()?;
    assert!(ok_wh.status.success());
    let ok_val: Value = serde_json::from_slice(&ok_wh.stdout)?;
    assert_eq!(ok_val["ok"].as_bool(), Some(true));

    let bad_wh = Command::new(bin)
        .args(["bots", "verify-webhook", "--secret-file"])
        .arg(&secret_file)
        .args([
            "--timestamp",
            "1000",
            "--nonce",
            "cli-n2",
            "--signature",
            &"00".repeat(32),
            "--body-file",
        ])
        .arg(&body_file)
        .args(["--now", "1010", "--json"])
        .output()?;
    assert!(!bad_wh.status.success());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
