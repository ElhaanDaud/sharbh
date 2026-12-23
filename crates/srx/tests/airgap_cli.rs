//! CLI integration tests for `ADR-0017` (`srx doctor --airgap`, `srx bundle`, `srx depot sync`).

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let p = std::env::temp_dir().join(format!(
        "srx-airgap-cli-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::create_dir_all(&p);
    p
}

#[test]
fn bundle_help_omits_verify_and_depot_help_lists_sync() -> Result<(), String> {
    let bundle = Command::new(SRX_BIN)
        .args(["bundle", "--help"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(bundle.status.success());
    let text = String::from_utf8_lossy(&bundle.stdout);
    for cmd in ["export", "inspect", "import", "promote", "discard"] {
        assert!(text.contains(cmd), "bundle --help missing `{cmd}`: {text}");
    }
    assert!(
        !text
            .lines()
            .any(|l| { l.split_whitespace().next() == Some("verify") }),
        "bundle --help must not include two-pass `verify`: {text}"
    );

    let depot = Command::new(SRX_BIN)
        .args(["depot", "--help"])
        .output()
        .map_err(|e| e.to_string())?;
    assert!(depot.status.success());
    let dtext = String::from_utf8_lossy(&depot.stdout);
    assert!(
        dtext.contains("sync"),
        "depot --help missing `sync`: {dtext}"
    );
    Ok(())
}

#[test]
fn doctor_airgap_sarif_and_advisory_and_proxy_redaction() -> Result<(), String> {
    let out = Command::new(SRX_BIN)
        .args(["doctor", "--airgap", "--sarif"])
        .env("HTTP_PROXY", "http://user:secretpass@127.0.0.1:8080")
        .output()
        .map_err(|e| e.to_string())?;
    let code = out.status.code().unwrap_or(255);
    assert!(
        matches!(code, 0 | 10 | 11 | 12 | 13),
        "unexpected doctor --airgap exit code {code}"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stdout.contains("secretpass"),
        "proxy secret leaked to stdout"
    );
    assert!(
        !stderr.contains("secretpass"),
        "proxy secret leaked to stderr"
    );
    assert!(stdout.contains("SRX-AIRGAP-AMBIENT-EGRESS"));
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| format!("invalid SARIF JSON: {e}"))?;
    assert_eq!(parsed["version"], "2.1.0");

    let adv = Command::new(SRX_BIN)
        .args(["doctor", "--airgap", "--sarif", "--advisory"])
        .output()
        .map_err(|e| e.to_string())?;
    let adv_stdout = String::from_utf8_lossy(&adv.stdout);
    let adv_doc: serde_json::Value =
        serde_json::from_str(&adv_stdout).map_err(|e| format!("invalid advisory SARIF: {e}"))?;
    if let Some(results) = adv_doc["runs"][0]["results"].as_array() {
        for r in results {
            if r["ruleId"] == "SRX-AIRGAP-SANDBOX-TIER" {
                assert_eq!(r["level"], "warning");
            }
        }
    }
    Ok(())
}

#[test]
fn bundle_export_blocks_encoded_secrets_opaque_and_unlinked_pqc() -> Result<(), String> {
    let base = temp_dir("export-gates");
    let state = base.join("state");

    // 1. Percent-encoded and base64-encoded secrets rejected without leaking tokens.
    let secret_file = base.join("encoded.txt");
    fs::write(
        &secret_file,
        "token=ghp%5fabcdef1234567890\nZ2hwX2FiY2RlZjEyMzQ1Njc4OTA=\n",
    )
    .map_err(|e| e.to_string())?;
    let sec_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_sec"))
        .arg("--input")
        .arg(&secret_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!sec_out.status.success());
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&sec_out.stdout),
        String::from_utf8_lossy(&sec_out.stderr)
    );
    assert!(!combined.contains("abcdef1234567890"));
    assert!(!combined.contains("Z2hwX2FiY2RlZjEyMzQ1Njc4OTA="));

    // 2. Opaque binary file rejected without OrgMdm + receipt.
    let bin_file = base.join("weights.bin");
    fs::write(&bin_file, [0u8, 0x01, 0x02, 0x03]).map_err(|e| e.to_string())?;
    let bin_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_bin"))
        .arg("--input")
        .arg(&bin_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bin_out.status.success());

    // 3. Clean file fails closed when srx-pqc-sys G17.5 archive is absent.
    let clean_file = base.join("clean.txt");
    fs::write(&clean_file, "clean offline notes\n").map_err(|e| e.to_string())?;
    let clean_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(base.join("media_clean"))
        .arg("--input")
        .arg(&clean_file)
        .arg("--state-dir")
        .arg(&state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!clean_out.status.success());
    let clean_err = String::from_utf8_lossy(&clean_out.stderr);
    assert!(
        clean_err.contains("srx-pqc-sys") || clean_err.contains("archive absent"),
        "expected fail-closed PQC error, got: {clean_err}"
    );

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_inspect_validates_manifest_and_sig_length() -> Result<(), String> {
    let base = temp_dir("inspect");
    let depot = base.join("depot");
    fs::create_dir_all(&depot).map_err(|e| e.to_string())?;

    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1_000_000_000);
    let created = now_ns - 5_000_000_000;
    let commitment = "ab".repeat(48);
    let slice_b3 = "11".repeat(32);
    let slice_sha = "22".repeat(32);
    let manifest = format!(
        r#"format_version = 1
bundle_id = "bnd-inspect-1"
created_unix_ns = {created}
export_ttl_ns = 3600000000000
export_scan_class = "Clean"
manifest_commitment_xof48 = "{commitment}"
crl_epoch = 1
entries = []

[[slices]]
name = "part-0001.bin"
byte_len = 16
blake3_hex = "{slice_b3}"
sha256_hex = "{slice_sha}"
"#
    );
    fs::write(depot.join("manifest.toml"), manifest).map_err(|e| e.to_string())?;
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 3_405]).map_err(|e| e.to_string())?;

    let ok = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&ok.stdout).map_err(|e| format!("invalid inspect JSON: {e}"))?;
    assert_eq!(parsed["bundle_id"], "bnd-inspect-1");
    assert_eq!(parsed["sig_bytes"], 3_405);
    assert_eq!(parsed["sig_verified"], false);

    // Wrong signature length must fail.
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 64]).map_err(|e| e.to_string())?;
    let bad_sig = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_sig.status.success());

    // Oversized manifest (> 256 KiB) must fail.
    fs::write(depot.join("manifest.sig"), vec![0x42u8; 3_405]).map_err(|e| e.to_string())?;
    fs::write(depot.join("manifest.toml"), vec![b'a'; 256 * 1024 + 1])
        .map_err(|e| e.to_string())?;
    let big = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!big.status.success());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn bundle_live_g17_5_export_inspect_import_promote_and_tamper_rejection() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        eprintln!("skipping live G17.5 E2E test: srx-pqc-sys archive is not linked");
        return Ok(());
    }

    let base = temp_dir("g17-e2e");
    let src_state = base.join("src_state");
    let dst_state = base.join("dst_state");
    let depot = base.join("depot");
    let promoted = base.join("promoted");
    let vk_path = base.join("vk.bin");
    let sk_path = base.join("sk.bin");
    let input_path = base.join("notes.txt");

    let seed = [0x5Au8; srx_sandbox_sys::pqc::PQC_COMPSIG_KEYGEN_SEED_BYTES];
    let (vk, sk) = srx_sandbox_sys::pqc::compsig_keypair(&seed)
        .map_err(|e| format!("compsig_keypair failed: {e}"))?;
    fs::write(&vk_path, vk).map_err(|e| e.to_string())?;
    fs::write(&sk_path, sk).map_err(|e| e.to_string())?;
    fs::write(
        &input_path,
        "release notes\n\x1b[31mstyled\x1b[0m\u{202E}safe\n",
    )
    .map_err(|e| e.to_string())?;

    // 1. Export sealed .srx-depot/ bundle signed with real G17.5 archive.
    let exp_out = Command::new(SRX_BIN)
        .args(["bundle", "export", "--out"])
        .arg(&depot)
        .arg("--input")
        .arg(&input_path)
        .args([
            "--kind",
            "text",
            "--license",
            "Apache-2.0",
            "--crl-epoch",
            "3",
        ])
        .arg("--signing-key")
        .arg(&sk_path)
        .arg("--state-dir")
        .arg(&src_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        exp_out.status.success(),
        "export stderr: {}",
        String::from_utf8_lossy(&exp_out.stderr)
    );
    let exp_json: serde_json::Value =
        serde_json::from_slice(&exp_out.stdout).map_err(|e| format!("invalid export JSON: {e}"))?;
    let bundle_id = exp_json["bundle_id"]
        .as_str()
        .ok_or_else(|| "missing bundle_id in export JSON".to_owned())?
        .to_owned();
    assert_eq!(exp_json["scan_class"], "Clean");
    assert_eq!(exp_json["slices"], 1);
    let commitment = exp_json["manifest_commitment_xof48"]
        .as_str()
        .ok_or_else(|| "missing manifest_commitment_xof48".to_owned())?;
    assert_eq!(commitment.len(), 96);
    let sig_len = fs::metadata(depot.join("manifest.sig"))
        .map_err(|e| e.to_string())?
        .len();
    assert_eq!(sig_len, srx_sandbox_sys::pqc::PQC_COMPSIG_SIG_BYTES as u64);

    // 2. Inspect bundle with real G17.5 verifying key.
    let insp_out = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        insp_out.status.success(),
        "inspect stderr: {}",
        String::from_utf8_lossy(&insp_out.stderr)
    );
    let insp_json: serde_json::Value = serde_json::from_slice(&insp_out.stdout)
        .map_err(|e| format!("invalid inspect JSON: {e}"))?;
    assert_eq!(insp_json["bundle_id"], bundle_id);
    assert_eq!(
        insp_json["sig_bytes"],
        srx_sandbox_sys::pqc::PQC_COMPSIG_SIG_BYTES
    );
    assert_eq!(insp_json["sig_verified"], true);
    assert_eq!(insp_json["crl_epoch"], 3);
    assert_eq!(insp_json["slices"], 1);
    assert_eq!(insp_json["entries"], 1);

    // 3. Import into 0700 quarantine with Lane B classification.
    let imp_out = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .args(["--min-crl-epoch", "3"])
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        imp_out.status.success(),
        "import stderr: {}",
        String::from_utf8_lossy(&imp_out.stderr)
    );
    let imp_json: serde_json::Value =
        serde_json::from_slice(&imp_out.stdout).map_err(|e| format!("invalid import JSON: {e}"))?;
    assert_eq!(imp_json["state"], "Verified");
    assert_eq!(
        imp_json["lane"],
        srx_policy::QuarantineLane::HumanReview as u8
    );
    let import_id = imp_json["import_id"]
        .as_str()
        .ok_or_else(|| "missing import_id in import JSON".to_owned())?
        .to_owned();

    // 4. Promote without --human-approved must be denied by Cedar inv-13c.
    let denied = Command::new(SRX_BIN)
        .args(["bundle", "promote", &import_id, "--to"])
        .arg(&promoted)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!denied.status.success());

    // 5. Promote with --human-approved succeeds and strips terminal hazards.
    let prom_out = Command::new(SRX_BIN)
        .args(["bundle", "promote", &import_id, "--to"])
        .arg(&promoted)
        .arg("--human-approved")
        .arg("--state-dir")
        .arg(&dst_state)
        .arg("--json")
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        prom_out.status.success(),
        "promote stderr: {}",
        String::from_utf8_lossy(&prom_out.stderr)
    );
    let prom_json: serde_json::Value = serde_json::from_slice(&prom_out.stdout)
        .map_err(|e| format!("invalid promote JSON: {e}"))?;
    assert_eq!(prom_json["state"], "Promoted");

    let mut promoted_files = Vec::new();
    for entry in fs::read_dir(&promoted).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            promoted_files.push(entry.path());
        }
    }
    assert_eq!(promoted_files.len(), 1);
    let promoted_text = fs::read_to_string(&promoted_files[0]).map_err(|e| e.to_string())?;
    assert_eq!(promoted_text, "release notes\nstyledsafe\n");

    // 6a. Tampered signature must fail both inspect and import.
    let sig_path = depot.join("manifest.sig");
    let orig_sig = fs::read(&sig_path).map_err(|e| e.to_string())?;
    let mut bad_sig = orig_sig.clone();
    bad_sig[17] ^= 0x01;
    fs::write(&sig_path, &bad_sig).map_err(|e| e.to_string())?;

    let bad_insp = Command::new(SRX_BIN)
        .args(["bundle", "inspect", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_insp.status.success());

    let bad_imp_sig = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_imp_sig.status.success());

    // 6b. Restored signature with tampered slice must fail import dual-digest check.
    fs::write(&sig_path, &orig_sig).map_err(|e| e.to_string())?;
    let slices_dir = depot.join("slices");
    let mut slice_path = None;
    for entry in fs::read_dir(&slices_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_file() {
            slice_path = Some(entry.path());
            break;
        }
    }
    let slice_path = slice_path.ok_or_else(|| "missing slice file in depot/slices".to_owned())?;
    let mut slice_bytes = fs::read(&slice_path).map_err(|e| e.to_string())?;
    slice_bytes[0] ^= 0x01;
    fs::write(&slice_path, &slice_bytes).map_err(|e| e.to_string())?;

    let bad_imp_slice = Command::new(SRX_BIN)
        .args(["bundle", "import", "--in"])
        .arg(&depot)
        .arg("--verifying-key")
        .arg(&vk_path)
        .arg("--state-dir")
        .arg(&dst_state)
        .output()
        .map_err(|e| e.to_string())?;
    assert!(!bad_imp_slice.status.success());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
