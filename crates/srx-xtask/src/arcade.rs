use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Hard non-test SLOC ceiling for M1 and M2 combined (`srx-arcade` + `srx-arcade-sys`).
pub const ARCADE_MAX_SLOC: usize = 2_500;
/// Hard non-test SLOC ceiling for the unsafe FFI leaf (`srx-arcade-sys`).
pub const ARCADE_SYS_MAX_SLOC: usize = 200;
/// Hard GLSL ES 3.00 source byte ceiling.
pub const ARCADE_GLSL_MAX_BYTES: usize = 5_120;
/// Target gzip ceiling for M1 and M2 `.wasm` (`160 KiB`).
pub const ARCADE_WASM_GZIP_TARGET: usize = 163_840;
/// Hard gzip ceiling for `.wasm` (`500 KiB`).
pub const ARCADE_WASM_GZIP_HARD_CAP: usize = 512_000;
/// Hard gzip ceiling for emitted `boot.js` (`4 KiB`).
pub const ARCADE_BOOT_JS_GZIP_HARD_CAP: usize = 4_096;

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let rest = if args.is_empty() { &[] } else { &args[1..] };
    match sub {
        "build" => cmd_build(repo_root, parse_out_dir(repo_root, rest)?),
        "check" => cmd_check(repo_root, parse_out_dir(repo_root, rest)?),
        "-h" | "--help" | "help" => {
            println!("Usage: cargo xtask arcade <build|check> [--out-dir <dir>]");
            Ok(())
        }
        other => Err(format!(
            "Unknown arcade subcommand '{other}'. Use build or check."
        )),
    }
}

fn parse_out_dir(repo_root: &Path, args: &[String]) -> Result<PathBuf, String> {
    let mut out = repo_root.join("target/arcade");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out-dir" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing value for '--out-dir'.".to_owned())?;
                let p = PathBuf::from(val);
                out = if p.is_absolute() {
                    p
                } else {
                    repo_root.join(p)
                };
            }
            other => return Err(format!("Unknown flag '{other}' for arcade.")),
        }
        i += 1;
    }
    Ok(out)
}

fn cmd_build(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let sys_manifest = repo_root.join("crates/srx-arcade-sys/Cargo.toml");
    let engine_manifest = repo_root.join("crates/srx-arcade/Cargo.toml");
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Failed to create {}: {e}", out_dir.display()))?;

    let cargo = crate::dispatch::resolved_cargo_program();
    let mut build_cmd = Command::new(&cargo);
    build_cmd
        .args([
            "build",
            "--manifest-path",
            &sys_manifest.to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .current_dir(repo_root);
    if let Some(bin_dir) = cargo.parent() {
        let rustc = bin_dir.join(if cfg!(windows) { "rustc.exe" } else { "rustc" });
        if rustc.is_file() {
            build_cmd.env("RUSTC", rustc);
        }
    }
    let status = build_cmd
        .status()
        .map_err(|e| format!("Failed to run cargo build for srx-arcade-sys: {e}"))?;
    if !status.success() {
        return Err("cargo build for srx-arcade-sys (wasm32-unknown-unknown) failed.".to_owned());
    }

    let built_wasm = repo_root
        .join("crates/srx-arcade-sys/target/wasm32-unknown-unknown/release/srx_arcade_sys.wasm");
    if !built_wasm.is_file() {
        return Err(format!(
            "Expected WASM artifact missing: {}",
            built_wasm.display()
        ));
    }
    let staged_wasm = out_dir.join("srx_arcade.wasm");
    fs::copy(&built_wasm, &staged_wasm).map_err(|e| {
        format!(
            "Failed to copy {} to {}: {e}",
            built_wasm.display(),
            staged_wasm.display()
        )
    })?;

    let staged_boot = out_dir.join("boot.js");
    let status = Command::new(&cargo)
        .args([
            "run",
            "--quiet",
            "--manifest-path",
            &engine_manifest.to_string_lossy(),
            "--",
            "--out",
            &staged_boot.to_string_lossy(),
        ])
        .current_dir(repo_root)
        .status()
        .map_err(|e| format!("Failed to run srx-arcade boot emitter: {e}"))?;
    if !status.success() {
        return Err("srx-arcade boot.js emitter failed.".to_owned());
    }

    let wasm_len = fs::metadata(&staged_wasm).map(|m| m.len()).unwrap_or(0);
    let boot_len = fs::metadata(&staged_boot).map(|m| m.len()).unwrap_or(0);
    println!(
        "OK: arcade staged wasm={} B, boot.js={} B in {}",
        wasm_len,
        boot_len,
        out_dir.display()
    );
    Ok(())
}

fn cmd_check(repo_root: &Path, out_dir: PathBuf) -> Result<(), String> {
    let engine_sloc = count_dir_sloc(&repo_root.join("crates/srx-arcade/src"))?;
    let sys_sloc = count_dir_sloc(&repo_root.join("crates/srx-arcade-sys/src"))?;
    let total_sloc = engine_sloc + sys_sloc;

    if sys_sloc > ARCADE_SYS_MAX_SLOC {
        return Err(format!(
            "srx-arcade-sys non-test SLOC {sys_sloc} exceeds cap {ARCADE_SYS_MAX_SLOC}."
        ));
    }
    if total_sloc > ARCADE_MAX_SLOC {
        return Err(format!(
            "Combined arcade non-test SLOC {total_sloc} exceeds cap {ARCADE_MAX_SLOC}."
        ));
    }

    let staged_wasm = out_dir.join("srx_arcade.wasm");
    let staged_boot = out_dir.join("boot.js");
    if !staged_wasm.is_file() || !staged_boot.is_file() {
        return Err(format!(
            "Staged arcade artifacts missing in {}. Run `cargo xtask arcade build` first.",
            out_dir.display()
        ));
    }

    let shaders_path = repo_root.join("crates/srx-arcade/src/shaders.rs");
    let glsl_bytes = if shaders_path.is_file() {
        let src = fs::read_to_string(&shaders_path)
            .map_err(|e| format!("Failed to read {}: {e}", shaders_path.display()))?;
        estimate_glsl_bytes(&src)
    } else {
        0
    };
    if glsl_bytes > ARCADE_GLSL_MAX_BYTES {
        return Err(format!(
            "GLSL ES 3.00 source size {glsl_bytes} B exceeds cap {ARCADE_GLSL_MAX_BYTES} B."
        ));
    }

    let wasm_raw = fs::metadata(&staged_wasm).map(|m| m.len()).unwrap_or(0);
    let boot_raw = fs::metadata(&staged_boot).map(|m| m.len()).unwrap_or(0);
    println!(
        "OK: arcade sloc={total_sloc}/{ARCADE_MAX_SLOC} (engine={engine_sloc}, sys={sys_sloc}/{ARCADE_SYS_MAX_SLOC}) glsl={glsl_bytes}/{ARCADE_GLSL_MAX_BYTES} B raw_wasm={wasm_raw} B raw_boot={boot_raw} B"
    );
    Ok(())
}

fn count_dir_sloc(dir: &Path) -> Result<usize, String> {
    if !dir.is_dir() {
        return Ok(0);
    }
    let mut total = 0usize;
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("Cannot read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            total += count_dir_sloc(&path)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
            total += count_rust_non_test_sloc(&text);
        }
    }
    Ok(total)
}

fn count_rust_non_test_sloc(src: &str) -> usize {
    let mut count = 0usize;
    let mut in_block_comment = false;
    let mut in_test_mod = false;
    let mut pending_cfg_test = false;
    let mut brace_depth = 0usize;
    let mut test_start_depth = 0usize;

    for raw in src.lines() {
        let trimmed = raw.trim();
        if in_block_comment {
            if let Some(idx) = trimmed.find("*/") {
                in_block_comment = false;
                let after = trimmed[idx + 2..].trim();
                if after.is_empty() || after.starts_with("//") {
                    continue;
                }
            } else {
                continue;
            }
        }
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.starts_with("/*") && !trimmed.contains("*/") {
            in_block_comment = true;
            continue;
        }
        if !in_test_mod && trimmed == "#[cfg(test)]" {
            pending_cfg_test = true;
            continue;
        }
        let opens = trimmed.chars().filter(|&c| c == '{').count();
        let closes = trimmed.chars().filter(|&c| c == '}').count();
        if pending_cfg_test && opens > 0 {
            in_test_mod = true;
            pending_cfg_test = false;
            test_start_depth = brace_depth;
            brace_depth = brace_depth.saturating_add(opens).saturating_sub(closes);
            if brace_depth <= test_start_depth {
                in_test_mod = false;
            }
            continue;
        }
        brace_depth = brace_depth.saturating_add(opens).saturating_sub(closes);
        if in_test_mod {
            if brace_depth <= test_start_depth {
                in_test_mod = false;
            }
            continue;
        }
        count += 1;
    }
    count
}

fn estimate_glsl_bytes(src: &str) -> usize {
    let mut total = 0usize;
    let mut in_shader = false;
    for line in src.lines() {
        let t = line.trim();
        if t.contains("#version 300 es") {
            in_shader = true;
        }
        if in_shader {
            total += line.len() + 1;
            if t.contains("\"#;") || t.ends_with("\";") {
                in_shader = false;
            }
        }
    }
    total
}
