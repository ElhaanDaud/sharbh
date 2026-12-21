//! Zero-dependency pure-Rust GUI verification runner (`K-INV-15`, swatches, workloads).

use std::path::Path;
use std::process::Command;

/// Surface crates governed by the `K-INV-15` GUI dependency wall.
pub const SURFACE_CRATES: &[&str] = &["srx-kit", "srx-ui", "srx-drive"];

/// Crates forbidden anywhere in the transitive dependency tree of [`SURFACE_CRATES`].
pub const FORBIDDEN_SURFACE_CRATES: &[&str] = &[
    "rusqlite",
    "tokio",
    "rustls",
    "native-tls",
    "uniffi",
    "cbindgen",
    "libduckdb-sys",
    "gtk4-sys",
    "webkit2gtk-sys",
    "fltk-sys",
    "mupdf",
    "wry",
    "tao",
    "srxd",
    "gpui",
    "iced",
    "floem",
    "wgpu",
    "ratatui",
    "wasmtime",
    "openssl-sys",
    "aws-lc-rs",
    "onig",
    "onig_sys",
];

fn print_usage() {
    println!("Usage: cargo xtask gui <wall|check|swatches|workloads|all>");
}

/// Dispatches `cargo xtask gui` subcommands.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("all");
    match sub {
        "help" | "-h" | "--help" => {
            print_usage();
            Ok(())
        }
        "wall" => run_wall(repo_root),
        "check" => run_check(repo_root),
        "swatches" => run_swatches(repo_root),
        "workloads" => run_workloads(repo_root),
        "all" => {
            run_wall(repo_root)?;
            run_check(repo_root)?;
            run_swatches(repo_root)?;
            run_workloads(repo_root)
        }
        other => {
            print_usage();
            Err(format!("Unknown gui subcommand '{other}'."))
        }
    }
}

/// Checks exact crate names emitted by `cargo tree --prefix none` against [`FORBIDDEN_SURFACE_CRATES`].
pub fn check_dependency_tree_text(pkg: &str, tree_stdout: &str) -> Result<(), String> {
    let mut found: Vec<&str> = Vec::new();
    for raw_line in tree_stdout.lines() {
        let Some(name) = raw_line.split_whitespace().next() else {
            continue;
        };
        if FORBIDDEN_SURFACE_CRATES.contains(&name) && !found.contains(&name) {
            found.push(name);
        }
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Forbidden surface crate(s) in {pkg}: {}",
            found.join(", ")
        ))
    }
}

fn run_cargo_status(repo_root: &Path, args: &[&str], label: &str) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(repo_root)
        .status()
        .map_err(|e| format!("Failed spawning cargo for {label}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{label} failed with exit status {status}."))
    }
}

/// Verifies the `K-INV-15` surface dependency wall across [`SURFACE_CRATES`].
pub fn run_wall(repo_root: &Path) -> Result<(), String> {
    for pkg in SURFACE_CRATES {
        let output = Command::new("cargo")
            .args(["tree", "--prefix", "none", "-p", pkg])
            .current_dir(repo_root)
            .output()
            .map_err(|e| format!("Failed running cargo tree for {pkg}: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "cargo tree failed for {pkg}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        check_dependency_tree_text(pkg, &stdout)?;
    }
    println!("OK: K-INV-15 surface dependency wall clean (srx-kit, srx-ui, srx-drive).");
    Ok(())
}

/// Runs `srx-kit --no-default-features`, strict `clippy`, and surface tests.
pub fn run_check(repo_root: &Path) -> Result<(), String> {
    run_cargo_status(
        repo_root,
        &["check", "--no-default-features", "-p", "srx-kit"],
        "srx-kit no-default-features check",
    )?;
    run_cargo_status(
        repo_root,
        &[
            "clippy",
            "-p",
            "srx-kit",
            "-p",
            "srx-ui",
            "-p",
            "srx-drive",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        "surface clippy",
    )?;
    run_cargo_status(
        repo_root,
        &["test", "-p", "srx-kit", "-p", "srx-ui", "-p", "srx-drive"],
        "surface tests",
    )
}

/// Runs base and CVD-safe 22-theme swatch audits via `srx-drive`.
pub fn run_swatches(repo_root: &Path) -> Result<(), String> {
    run_cargo_status(
        repo_root,
        &["run", "-p", "srx-drive", "--", "swatches"],
        "srx-drive swatches",
    )?;
    run_cargo_status(
        repo_root,
        &["run", "-p", "srx-drive", "--", "swatches", "--cvd-safe"],
        "srx-drive swatches --cvd-safe",
    )
}

/// Runs `srx-drive workloads --json` and asserts `"all_passed":true`.
pub fn run_workloads(repo_root: &Path) -> Result<(), String> {
    let output = Command::new("cargo")
        .args(["run", "-p", "srx-drive", "--", "workloads", "--json"])
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("Failed spawning srx-drive workloads: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "srx-drive workloads failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();
    println!("{trimmed}");
    if trimmed.contains("\"all_passed\":true") {
        Ok(())
    } else {
        Err("srx-drive workloads JSON did not report \"all_passed\":true.".to_owned())
    }
}
