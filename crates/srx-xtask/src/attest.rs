use crate::{dispatch, package};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const ALLOWED_ABOUT_LICENSES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
    "CC0-1.0",
    "Apache-2.0 WITH LLVM-exception",
];

fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if q == b'"' && b == b'\\' {
                i += 2;
                continue;
            }
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'#' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

fn is_valid_env_var_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return false;
    }
    if !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_') {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

/// Validates `about.toml` accepted licenses strictly against Sharbh's SPDX allowlist.
pub fn audit_about_toml(repo_root: &Path) -> Result<Vec<String>, String> {
    let about_path = repo_root.join("about.toml");
    let text = fs::read_to_string(&about_path)
        .map_err(|e| format!("Cannot read {}: {e}", about_path.display()))?;
    let mut in_accepted = false;
    let mut closed = false;
    let mut found_accepted = Vec::new();

    for raw_line in text.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if !in_accepted && line.starts_with('[') && line.ends_with(']') {
            break;
        }
        if !in_accepted && line.starts_with("accepted") && line.contains('=') && line.contains('[')
        {
            in_accepted = true;
            let after_bracket = line.split_once('[').map_or("", |(_, r)| r);
            extract_quoted_items(after_bracket, &mut found_accepted);
            if after_bracket.contains(']') {
                closed = true;
                break;
            }
            continue;
        }
        if in_accepted {
            extract_quoted_items(line, &mut found_accepted);
            if line.contains(']') {
                closed = true;
                break;
            }
        }
    }

    if in_accepted && !closed {
        return Err("about.toml has an unclosed top-level `accepted = [...]` array.".to_owned());
    }
    if found_accepted.is_empty() {
        return Err("about.toml missing non-empty top-level `accepted = [...]` list.".to_owned());
    }
    for spdx in &found_accepted {
        if !ALLOWED_ABOUT_LICENSES.contains(&spdx.as_str()) {
            return Err(format!(
                "about.toml accepted license '{spdx}' violates Sharbh SPDX allowlist."
            ));
        }
    }
    Ok(found_accepted)
}

fn extract_quoted_items(slice: &str, out: &mut Vec<String>) {
    let bytes = slice.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b']' {
            break;
        }
        if b == b'"' || b == b'\'' {
            let quote = b;
            i += 1;
            let mut item = String::new();
            while i < bytes.len() {
                let c = bytes[i];
                if quote == b'"' && c == b'\\' && i + 1 < bytes.len() {
                    if let Some(ch) = slice[i + 1..].chars().next() {
                        item.push(ch);
                        i += 1 + ch.len_utf8();
                        continue;
                    }
                    break;
                }
                if c == quote {
                    let trimmed = item.trim();
                    if !trimmed.is_empty() {
                        out.push(trimmed.to_owned());
                    }
                    i += 1;
                    break;
                }
                if let Some(ch) = slice[i..].chars().next() {
                    item.push(ch);
                    i += ch.len_utf8();
                } else {
                    break;
                }
            }
            continue;
        }
        i += 1;
    }
}

fn command_on_path(bin: &str) -> bool {
    Command::new(bin).arg("--version").output().is_ok()
}

/// Runs `cargo xtask release attest` (`t-v10-sbom-release-attest`).
pub fn run_attest(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let version = dispatch::read_version(repo_root)?;
    let mut out_dir = repo_root.join("dist").join(format!("v{version}"));
    let mut verify_only = false;
    let mut use_sigstore = false;
    let mut dry_run = false;
    let mut ephemeral_test_key = false;
    let mut signing_key_env: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "Missing value for --out.".to_owned())?;
                out_dir = package::resolve_abs_path(Path::new(raw))?;
            }
            "--verify-only" => verify_only = true,
            "--sigstore" => use_sigstore = true,
            "--dry-run" => dry_run = true,
            "--ephemeral-test-key" => ephemeral_test_key = true,
            "--signing-key-hex-env" => {
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "Missing value for --signing-key-hex-env.".to_owned())?;
                if !is_valid_env_var_name(raw) {
                    return Err(format!(
                        "Invalid --signing-key-hex-env variable name '{raw}'."
                    ));
                }
                signing_key_env = Some(raw.clone());
            }
            other => return Err(format!("Unknown release attest argument '{other}'.")),
        }
        i += 1;
    }

    let accepted = audit_about_toml(repo_root)?;
    if dry_run {
        println!(
            "DRY RUN: release attest v{version} (about.toml accepted={} out={}{})",
            accepted.len(),
            out_dir.display(),
            if use_sigstore { " +sigstore" } else { "" }
        );
        return Ok(());
    }

    if verify_only {
        verify_release_attestation_in_dir(repo_root, &out_dir, &version)?;
        println!(
            "OK: verified CycloneDX 1.6 SBOM and DSSE attestation in {}",
            out_dir.display()
        );
        return Ok(());
    }

    if command_on_path("cargo-about") {
        let mut about_cmd = Command::new("cargo");
        about_cmd.current_dir(repo_root).args(["about", "check"]);
        let status = about_cmd
            .status()
            .map_err(|e| format!("Failed to invoke cargo about check: {e}"))?;
        if !status.success() {
            return Err("cargo about check failed.".to_owned());
        }
    }

    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let sbom_path = out_dir.join(format!("sharbh-v{version}.cdx.json"));
    let bundle_path = out_dir.join(format!("sharbh-v{version}.attestation.dsse.json"));
    let sums_path = out_dir.join("SHA256SUMS");
    if !sums_path.is_file() {
        return Err(format!(
            "Missing {}. Run `cargo xtask release assemble` first.",
            sums_path.display()
        ));
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let meta_tmp: PathBuf =
        std::env::temp_dir().join(format!("srx-metadata-{}-{nanos}.json", std::process::id()));
    let meta_out = Command::new("cargo")
        .current_dir(repo_root)
        .args(["metadata", "--format-version", "1", "--locked"])
        .output()
        .map_err(|e| format!("Failed to run cargo metadata: {e}"))?;
    if !meta_out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&meta_out.stderr)
        ));
    }
    let mut tmp_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&meta_tmp)
        .map_err(|e| format!("Cannot create temp metadata {}: {e}", meta_tmp.display()))?;
    tmp_file
        .write_all(&meta_out.stdout)
        .map_err(|e| format!("Cannot write temp metadata: {e}"))?;
    drop(tmp_file);

    let sbom_status = Command::new("cargo")
        .current_dir(repo_root)
        .args(["run", "-p", "srx-verify", "--", "sbom", "--metadata"])
        .arg(&meta_tmp)
        .args(["--version", &version, "--out"])
        .arg(&sbom_path)
        .status()
        .map_err(|e| format!("Failed to run srx-verify sbom: {e}"))?;
    let _ = fs::remove_file(&meta_tmp);
    if !sbom_status.success() {
        return Err("srx-verify sbom failed.".to_owned());
    }

    let mut sigstore_bundle_path: Option<PathBuf> = None;
    if use_sigstore {
        if !command_on_path("cosign") {
            return Err("Opt-in --sigstore requested but `cosign` is not on PATH.".to_owned());
        }
        let bundle_out = out_dir.join(format!("sharbh-v{version}.sigstore.json"));
        let status = Command::new("cosign")
            .args(["sign-blob", "--yes", "--bundle"])
            .arg(&bundle_out)
            .arg(&sbom_path)
            .status()
            .map_err(|e| format!("Failed to invoke cosign sign-blob: {e}"))?;
        if !status.success() {
            return Err("cosign sign-blob failed.".to_owned());
        }
        sigstore_bundle_path = Some(bundle_out);
    }

    let mut attest_cmd = Command::new("cargo");
    attest_cmd
        .current_dir(repo_root)
        .args([
            "run",
            "-p",
            "srx-verify",
            "--",
            "attest",
            "--emit-release",
            "--version",
            &version,
            "--sbom",
        ])
        .arg(&sbom_path)
        .arg("--sha256sums")
        .arg(&sums_path)
        .arg("--out")
        .arg(&bundle_path);
    if let Some(var_name) = signing_key_env {
        attest_cmd.args(["--signing-key-hex-env", &var_name]);
    } else if ephemeral_test_key {
        attest_cmd.arg("--ephemeral-test-key");
    } else {
        return Err(
            "Pass --signing-key-hex-env <VAR> or --ephemeral-test-key to emit DSSE attestation."
                .to_owned(),
        );
    }
    if let Some(ref p) = sigstore_bundle_path {
        attest_cmd.arg("--sigstore-bundle").arg(p);
    }
    let attest_status = attest_cmd
        .status()
        .map_err(|e| format!("Failed to invoke srx-verify attest: {e}"))?;
    if !attest_status.success() {
        return Err("srx-verify attest --emit-release failed.".to_owned());
    }

    println!(
        "OK: emitted SBOM {} and DSSE attestation {}",
        sbom_path.display(),
        bundle_path.display()
    );
    Ok(())
}

/// Verifies `sharbh-v<version>.cdx.json` and `sharbh-v<version>.attestation.dsse.json` in `out_dir`.
pub fn verify_release_attestation_in_dir(
    repo_root: &Path,
    out_dir: &Path,
    version: &str,
) -> Result<(), String> {
    let sbom_path = out_dir.join(format!("sharbh-v{version}.cdx.json"));
    let bundle_path = out_dir.join(format!("sharbh-v{version}.attestation.dsse.json"));
    let sums_path = out_dir.join("SHA256SUMS");
    if !sbom_path.is_file() {
        return Err(format!("Missing release SBOM: {}", sbom_path.display()));
    }
    if !bundle_path.is_file() {
        return Err(format!(
            "Missing release DSSE attestation: {}",
            bundle_path.display()
        ));
    }
    if !sums_path.is_file() {
        return Err(format!(
            "Missing release SHA256SUMS: {}",
            sums_path.display()
        ));
    }
    let status = Command::new("cargo")
        .current_dir(repo_root)
        .args([
            "run",
            "-p",
            "srx-verify",
            "--",
            "attest",
            "--verify-release",
        ])
        .arg(&bundle_path)
        .arg("--sbom")
        .arg(&sbom_path)
        .arg("--sha256sums")
        .arg(&sums_path)
        .status()
        .map_err(|e| format!("Failed to run srx-verify attest --verify-release: {e}"))?;
    if !status.success() {
        return Err(format!(
            "Release DSSE attestation verification failed in {}.",
            out_dir.display()
        ));
    }
    Ok(())
}
