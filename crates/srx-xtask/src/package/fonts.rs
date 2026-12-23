use super::{
    PackageOpts, copy_file, create_tar_gz, create_zip, reset_dir, stage_desktop_sidecar_fonts,
};
use crate::dispatch::{command_exists, run_tool};
use std::fs;
use std::path::Path;

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    package_fonts(repo_root, version, &opts.out_dir, opts.dry_run)
}

pub fn package_fonts(
    repo_root: &Path,
    version: &str,
    out_dir: &Path,
    dry_run: bool,
) -> Result<(), String> {
    if dry_run {
        println!("[fonts v{version}] Dry-run plan:");
        println!(
            "  - Build and verify 14 Apache-2.0 Sharbh Nerd Font TTFs, MANIFEST.toml, and specimen.html"
        );
        println!(
            "  - Bundle {}/sharbh-fonts-v{version}.tar.gz (and .zip when zip is available)",
            out_dir.display()
        );
        return Ok(());
    }

    if !repo_root.join("crates/srx-font/Cargo.toml").is_file() {
        return Err(
            "Font crate crates/srx-font/Cargo.toml not found; cannot package sharbh-fonts."
                .to_owned(),
        );
    }

    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let stage = out_dir.join("stage-fonts");
    reset_dir(&stage)?;

    let count = stage_desktop_sidecar_fonts(repo_root, &stage)?;
    let specimen_path = stage.join("specimen.html");
    run_tool(
        repo_root,
        "srx-font",
        "crates/srx-font",
        &[
            "specimen".to_owned(),
            "--out".to_owned(),
            specimen_path.to_string_lossy().into_owned(),
        ],
    )?;

    for doc in ["LICENSE", "NOTICE"] {
        let src = repo_root.join(doc);
        if src.is_file() {
            copy_file(&src, &stage.join(doc))?;
        }
    }
    let font_readme = repo_root.join("brand/fonts/README.md");
    if font_readme.is_file() {
        copy_file(&font_readme, &stage.join("README.md"))?;
    }

    let tar_path = out_dir.join(format!("sharbh-fonts-v{version}.tar.gz"));
    create_tar_gz(&stage, &tar_path)?;

    if command_exists("zip") || cfg!(windows) {
        let zip_path = out_dir.join(format!("sharbh-fonts-v{version}.zip"));
        create_zip(&stage, &zip_path)?;
    }

    let _ = fs::remove_dir_all(&stage);
    println!(
        "==> Packaged {count} Apache-2.0 Sharbh Nerd Fonts into {}",
        tar_path.display()
    );
    Ok(())
}
