pub mod cli;
pub mod linux;
pub mod macos;
pub mod mobile;
pub mod relay;
pub mod tv;
pub mod web;
pub mod windows;

use crate::dispatch::read_version;
use crate::sha256::sha256_file;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const V01_CLI_BINS: &[&str] = &[
    "srxd",
    "srx-proxy",
    "srx-jail",
    "srx-pty",
    "srx-llm",
    "srx-agent",
    "srx-lint",
    "srx",
    "srx-tui",
];

pub const V01_DESKTOP_BINS: &[&str] = &[
    "srxd",
    "srx-proxy",
    "srx-jail",
    "srx-ui",
    "srx-pty",
    "srx",
    "srx-tui",
    "srx-agent",
    "srx-llm",
    "srx-index",
    "srx-verify",
    "srx-oracle",
    "srx-lint",
    "srx-relay",
];

pub const PASS3_DESKTOP_CRATES: &[&str] = &[
    "srx-ui",
    "srx-pty",
    "srx",
    "srx-tui",
    "srx-agent",
    "srx-llm",
    "srx-index",
    "srx-verify",
    "srx-oracle",
    "srx-lint",
    "srx-relay",
];

#[derive(Debug, Clone)]
pub struct PackageOpts {
    pub target: String,
    pub out_dir: PathBuf,
    pub dry_run: bool,
    pub stage_dir: Option<PathBuf>,
    pub arch: String,
    pub require_tvos: bool,
}

pub fn parse_opts(repo_root: &Path, version: &str, args: &[String]) -> Result<PackageOpts, String> {
    let mut target = "all".to_owned();
    let mut out_dir = repo_root.join("dist").join(format!("v{version}"));
    let mut dry_run = false;
    let mut stage_dir: Option<PathBuf> = None;
    let mut arch = "all".to_owned();
    let mut require_tvos = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--target requires a value.".to_owned())?;
                target = val.clone();
                i += 2;
            }
            "--out" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--out requires a directory path.".to_owned())?;
                out_dir = PathBuf::from(val);
                i += 2;
            }
            "--stage-dir" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--stage-dir requires a directory path.".to_owned())?;
                stage_dir = Some(PathBuf::from(val));
                i += 2;
            }
            "--arch" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "--arch requires x64, arm64, or all.".to_owned())?;
                if !matches!(val.as_str(), "x64" | "arm64" | "all") {
                    return Err(format!(
                        "Invalid --arch value '{val}'. Use x64, arm64, or all."
                    ));
                }
                arch = val.clone();
                i += 2;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            "--require-tvos" => {
                require_tvos = true;
                i += 1;
            }
            other => {
                return Err(format!("Unknown package argument '{other}'."));
            }
        }
    }

    Ok(PackageOpts {
        target,
        out_dir,
        dry_run,
        stage_dir,
        arch,
        require_tvos,
    })
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let opts = parse_opts(repo_root, &version, args)?;

    println!(
        "==> Sharbh Packager v{version} (target={}, dry_run={}, out={})",
        opts.target,
        u8::from(opts.dry_run),
        opts.out_dir.display()
    );

    match opts.target.as_str() {
        "all" => {
            cli::run(repo_root, &version, &opts)?;
            macos::run(repo_root, &version, &opts)?;
            linux::run(repo_root, &version, &opts)?;
            windows::run(repo_root, &version, &opts)?;
            web::run(repo_root, &version, &opts)?;
            mobile::run(repo_root, &version, &opts)?;
            tv::run(repo_root, &version, &opts)?;
            relay::run(repo_root, &version, &opts)?;
        }
        "tablet" => {
            println!("NOTE: 'tablet' is merged into Universal 'mobile' packaging.");
            mobile::run(repo_root, &version, &opts)?;
        }
        "cli" => cli::run(repo_root, &version, &opts)?,
        "macos" => macos::run(repo_root, &version, &opts)?,
        "linux" => linux::run(repo_root, &version, &opts)?,
        "windows" => windows::run(repo_root, &version, &opts)?,
        "web" => web::run(repo_root, &version, &opts)?,
        "mobile" => mobile::run(repo_root, &version, &opts)?,
        "tv" => tv::run(repo_root, &version, &opts)?,
        "relay" => relay::run(repo_root, &version, &opts)?,
        other => {
            return Err(format!(
                "Invalid target '{other}'. Use all|cli|macos|linux|windows|web|mobile|tablet|tv|relay."
            ));
        }
    }

    if opts.target == "web" && opts.stage_dir.is_some() {
        return Ok(());
    }

    if opts.dry_run {
        println!(
            "[dry-run] Would write SHA256SUMS inside {}",
            opts.out_dir.display()
        );
        if let Ok(key) = env::var("SHARBH_SIGNING_KEY")
            && !key.is_empty()
        {
            println!("[dry-run] Would sign SHA256SUMS with ssh-keygen -Y sign -f {key} -n file");
        }
        println!("==> Dry-run complete for Sharbh v{version}");
        return Ok(());
    }

    write_sha256sums(&opts.out_dir)?;
    if let Ok(key) = env::var("SHARBH_SIGNING_KEY")
        && !key.is_empty()
    {
        let sums_path = opts.out_dir.join("SHA256SUMS");
        let status = Command::new("ssh-keygen")
            .args(["-Y", "sign", "-f", &key, "-n", "file"])
            .arg(&sums_path)
            .status()
            .map_err(|e| format!("Failed to execute ssh-keygen: {e}"))?;
        if !status.success() {
            return Err("ssh-keygen signing failed for SHA256SUMS.".to_owned());
        }
        println!("==> Signed {}.sig", sums_path.display());
    }

    println!("==> Packaging complete: {}", opts.out_dir.display());
    Ok(())
}

pub fn write_sha256sums(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let mut files = Vec::new();
    let entries =
        fs::read_dir(out_dir).map_err(|e| format!("Cannot read {}: {e}", out_dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if matches!(name, "SHA256SUMS" | "SHA256SUMS.sig") {
            continue;
        }
        files.push((name.to_owned(), path));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut content = String::new();
    for (name, path) in files {
        let hash =
            sha256_file(&path).map_err(|e| format!("Cannot hash {}: {e}", path.display()))?;
        content.push_str(&format!("{hash}  {name}\n"));
    }
    fs::write(out_dir.join("SHA256SUMS"), content)
        .map_err(|e| format!("Cannot write SHA256SUMS: {e}"))
}

pub fn run_cmd(mut cmd: Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to start {label}: {e}"))?;
    if !status.success() {
        return Err(format!(
            "{label} exited with code {}.",
            status.code().unwrap_or(1)
        ));
    }
    Ok(())
}

pub fn run_cargo_build(
    repo_root: &Path,
    program: &str,
    subargs: &[&str],
    target: Option<&str>,
    extra_args: &[&str],
) -> Result<(), String> {
    let mut cmd = Command::new(program);
    cmd.args(subargs).arg("--release");
    if let Some(t) = target {
        cmd.args(["--target", t]);
    }
    cmd.args(extra_args).current_dir(repo_root);
    run_cmd(cmd, program)
}

pub fn copy_file(src: &Path, dst: &Path) -> Result<(), String> {
    fs::copy(src, dst)
        .map(|_| ())
        .map_err(|e| format!("Cannot copy {} to {}: {e}", src.display(), dst.display()))
}

pub fn reset_dir(path: &Path) -> Result<(), String> {
    if path.exists() {
        fs::remove_dir_all(path).map_err(|e| format!("Cannot remove {}: {e}", path.display()))?;
    }
    fs::create_dir_all(path).map_err(|e| format!("Cannot create {}: {e}", path.display()))
}

pub fn create_tar_gz(stage: &Path, out_archive: &Path) -> Result<(), String> {
    let mut cmd = Command::new("tar");
    cmd.arg("-czf")
        .arg(out_archive)
        .arg("-C")
        .arg(stage)
        .arg(".");
    run_cmd(cmd, "tar")
}

pub fn create_zip(stage: &Path, out_archive: &Path) -> Result<(), String> {
    let mut cmd = Command::new("zip");
    cmd.arg("-qr").arg(out_archive).arg(".").current_dir(stage);
    run_cmd(cmd, "zip")
}

pub fn ensure_runtime_crate(repo_root: &Path, crate_name: &str) -> Result<(), String> {
    if !repo_root.join("crates").join(crate_name).is_dir() {
        return Err(format!(
            "Runtime crate crates/{crate_name} not found yet (v0.0.1 design hold). Use --dry-run."
        ));
    }
    Ok(())
}

pub fn pass3_flags() -> Vec<&'static str> {
    let mut out = Vec::with_capacity(PASS3_DESKTOP_CRATES.len() * 2);
    for pkg in PASS3_DESKTOP_CRATES {
        out.push("-p");
        out.push(pkg);
    }
    out
}
