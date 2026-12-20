//! Isolated Track B `cargo xtask sn` runner (`specs/sn.md` §6, `adr/0009-shulini.md`).
//!
//! `srx-sn` stays outside `dispatch::TOOL_CRATES` so Track A `install-tools` never couples to Track B.

use crate::sha256::sha256_file;
use std::fs;
use std::path::Path;
use std::process::Command;

const SN_MANIFEST: &str = "crates/srx-sn/Cargo.toml";
const TOOLCHAIN_MANIFEST: &str = ".srx/c11-toolchains.yaml";

#[derive(Debug, PartialEq, Eq)]
struct ToolchainPin {
    target: String,
    cc: String,
    sha256: String,
}

fn print_usage() {
    println!("Usage: cargo xtask sn <check|test|deny|probe|bench>");
    println!("  check  Run cargo check on excluded crates/srx-sn");
    println!("  test   Verify .srx/c11-toolchains.yaml digests and run srx-sn tests");
    println!("  deny   Run cargo deny --config deny.toml on crates/srx-sn (excludes srx-pqc-sys)");
    println!("  probe  Run Wave 0 hardware probes when fixtures and boards exist");
    println!("  bench  Run Wave 0 G2 benchmark when fixtures and local models exist");
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing sn subcommand.".to_owned());
    };
    match sub {
        "check" => run_cargo(repo_root, &["check", "--manifest-path", SN_MANIFEST]),
        "test" => {
            verify_toolchain_manifest(repo_root)?;
            run_cargo(repo_root, &["test", "--manifest-path", SN_MANIFEST])
        }
        "deny" => run_deny(repo_root),
        "probe" => run_optional_phase3(repo_root, "crates/srx-sn/probes", "probe"),
        "bench" => run_optional_phase3(repo_root, "crates/srx-sn/bench", "bench"),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown sn subcommand '{other}'."))
        }
    }
}

fn run_cargo(repo_root: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(repo_root)
        .args(args)
        .status()
        .map_err(|e| format!("Failed invoking cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {:?} exited with {status}.", args))
    }
}

fn run_deny(repo_root: &Path) -> Result<(), String> {
    let probe = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .map_err(|e| format!("Failed probing cargo-deny: {e}"))?;
    if !probe.status.success() {
        return Err(
            "cargo-deny is not installed. Install it (`cargo install cargo-deny --locked`) and re-run `cargo xtask sn deny`."
                .to_owned(),
        );
    }
    run_cargo(
        repo_root,
        &[
            "deny",
            "--config",
            "deny.toml",
            "--manifest-path",
            SN_MANIFEST,
            "check",
            "licenses",
            "bans",
            "sources",
        ],
    )
}

fn run_optional_phase3(repo_root: &Path, rel_dir: &str, kind: &str) -> Result<(), String> {
    let dir = repo_root.join(rel_dir);
    if !dir.is_dir() {
        println!("SKIP: {rel_dir} is absent (Phase 3 Wave 0 {kind} fixture not yet created).");
        return Ok(());
    }
    println!("SKIP: Phase 3 {kind} hardware/model runner requires target SBC/RP2350/GPU.");
    Ok(())
}

fn parse_toolchain_pins(yaml: &str) -> Result<Vec<ToolchainPin>, String> {
    let mut pins = Vec::new();
    let mut target: Option<String> = None;
    let mut cc: Option<String> = None;
    let mut sha256: Option<String> = None;

    let flush = |pins: &mut Vec<ToolchainPin>,
                 target: &mut Option<String>,
                 cc: &mut Option<String>,
                 sha256: &mut Option<String>| {
        if let (Some(t), Some(c), Some(s)) = (target.take(), cc.take(), sha256.take()) {
            pins.push(ToolchainPin {
                target: t,
                cc: c,
                sha256: s,
            });
        }
    };

    for raw_line in yaml.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("- target:") {
            flush(&mut pins, &mut target, &mut cc, &mut sha256);
            target = Some(unquote(rest));
        } else if let Some(rest) = line.strip_prefix("cc:") {
            cc = Some(unquote(rest));
        } else if let Some(rest) = line.strip_prefix("sha256:") {
            sha256 = Some(unquote(rest));
        }
    }
    flush(&mut pins, &mut target, &mut cc, &mut sha256);
    if pins.is_empty() {
        return Err(format!(
            "No target entries found in {TOOLCHAIN_MANIFEST}."
        ));
    }
    Ok(pins)
}

fn unquote(raw: &str) -> String {
    raw.trim().trim_matches('"').to_owned()
}

fn verify_toolchain_manifest(repo_root: &Path) -> Result<(), String> {
    let path = repo_root.join(TOOLCHAIN_MANIFEST);
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed reading '{}': {e}", path.display()))?;
    let pins = parse_toolchain_pins(&content)?;
    for pin in pins {
        if pin.sha256 == "unpinned-host-dev" {
            continue;
        }
        let cc_path = resolve_in_path(&pin.cc)
            .ok_or_else(|| format!("Pinned compiler '{}' for '{}' not found on PATH.", pin.cc, pin.target))?;
        let actual = sha256_file(&cc_path)
            .map_err(|e| format!("Failed hashing '{}': {e}", cc_path.display()))?;
        if actual != pin.sha256 {
            return Err(format!(
                "SHA-256 mismatch for '{}' ({}): expected {}, got {actual}.",
                pin.cc, pin.target, pin.sha256
            ));
        }
    }
    Ok(())
}

fn resolve_in_path(bin: &str) -> Option<std::path::PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_c11_toolchain_manifest_and_verifies_sha256() -> Result<(), String> {
        let sample = "\
schema_version: 1
targets:
  - target: \"aarch64-apple-darwin\"
    cc: \"clang\"
    sha256: \"unpinned-host-dev\"
  - target: \"thumbv8m.main-none-eabi\"
    cc: \"arm-none-eabi-gcc\"
    sha256: \"deadbeef\"
";
        let pins = parse_toolchain_pins(sample)?;
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].target, "aarch64-apple-darwin");
        assert_eq!(pins[0].cc, "clang");
        assert_eq!(pins[1].sha256, "deadbeef");

        let tmp = std::env::temp_dir().join("srx-xtask-sn-sha-test.bin");
        fs::write(&tmp, b"abc").map_err(|e| e.to_string())?;
        let hex = sha256_file(&tmp).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp);
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        Ok(())
    }
}
