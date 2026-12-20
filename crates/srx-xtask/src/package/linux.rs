use super::{
    PackageOpts, V01_DESKTOP_BINS, copy_file, ensure_runtime_crate, pass3_flags, reset_dir,
    run_cargo_build, run_cmd,
};
use crate::dispatch::command_exists;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const TARGETS: &[&str] = &["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"];

pub fn parse_glibc_violations(objdump_output: &str) -> Vec<String> {
    let mut bad = BTreeSet::new();
    for token in objdump_output.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.')
    {
        let Some(ver) = token.strip_prefix("GLIBC_") else {
            continue;
        };
        let mut parts = ver.split('.');
        let Some(major_s) = parts.next() else {
            continue;
        };
        let Some(minor_s) = parts.next() else {
            continue;
        };
        if let (Ok(major), Ok(minor)) = (major_s.parse::<u32>(), minor_s.parse::<u32>())
            && (major > 2 || (major == 2 && minor > 35))
        {
            bad.insert(token.to_owned());
        }
    }
    bad.into_iter().collect()
}

pub fn has_forbidden_ldd_libs(ldd_output: &str) -> bool {
    ldd_output.contains("libwebkit")
        || ldd_output.contains("libgtk")
        || ldd_output.contains("libssl")
}

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    let bins_list = V01_DESKTOP_BINS.join(" ");
    if opts.dry_run {
        println!(
            "[linux v{version}] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
        );
        for t in TARGETS {
            println!("  - Target {t}:");
            println!(
                "      Pass 1: cargo build --release --target {t} -p srxd --no-default-features"
            );
            println!(
                "      Pass 2: cargo build --release --target {t} -p srx-sandbox --bins --features proxy,jail"
            );
            println!(
                "      Pass 3: cargo build --release --target {t} -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
            );
            println!(
                "      Verify native ldd excludes libwebkit*, libgtk*, libssl* and GLIBC <= 2.35"
            );
            println!(
                "      cargo deb -> {}/sharbh-v{version}-{t}.deb",
                opts.out_dir.display()
            );
            println!(
                "      cargo generate-rpm -> {}/sharbh-v{version}-{t}.rpm",
                opts.out_dir.display()
            );
            println!(
                "      appimagetool (with brand/assets/mark.svg + sharbh.desktop) -> {}/Sharbh-v{version}-{t}.AppImage",
                opts.out_dir.display()
            );
            println!(
                "      tar --zstd ({bins_list}) -> {}/sharbh-v{version}-{t}.tar.zst",
                opts.out_dir.display()
            );
        }
        return Ok(());
    }

    ensure_runtime_crate(repo_root, "srxd")?;
    for tool in ["cargo", "zstd"] {
        if !command_exists(tool) {
            return Err(format!("Missing tool: {tool}"));
        }
    }
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", opts.out_dir.display()))?;

    let pass3 = pass3_flags();
    for t in TARGETS {
        run_cargo_build(
            repo_root,
            "cargo",
            &["build"],
            Some(t),
            &["-p", "srxd", "--no-default-features"],
        )?;
        run_cargo_build(
            repo_root,
            "cargo",
            &["build"],
            Some(t),
            &["-p", "srx-sandbox", "--bins", "--features", "proxy,jail"],
        )?;
        run_cargo_build(repo_root, "cargo", &["build"], Some(t), &pass3)?;

        let appdir = opts.out_dir.join(format!("Sharbh-{t}.AppDir"));
        let bin_dir = appdir.join("usr/bin");
        let icon_dir = appdir.join("usr/share/icons/hicolor/scalable/apps");
        reset_dir(&bin_dir)?;
        fs::create_dir_all(&icon_dir)
            .map_err(|e| format!("Cannot create {}: {e}", icon_dir.display()))?;

        for bin in V01_DESKTOP_BINS {
            copy_file(
                &repo_root.join("target").join(t).join("release").join(bin),
                &bin_dir.join(bin),
            )?;
        }

        let target_arch = t.split('-').next().unwrap_or("");
        if env::consts::OS == "linux" && target_arch == env::consts::ARCH {
            let ui_bin = bin_dir.join("srx-ui");
            if command_exists("ldd") {
                let out = Command::new("ldd")
                    .arg(&ui_bin)
                    .output()
                    .map_err(|e| format!("Failed to run ldd: {e}"))?;
                let text = String::from_utf8_lossy(&out.stdout);
                if has_forbidden_ldd_libs(&text) {
                    return Err(
                        "srx-ui links forbidden library (libwebkit*, libgtk*, or libssl*)."
                            .to_owned(),
                    );
                }
            }
            if command_exists("objdump") {
                let out = Command::new("objdump")
                    .arg("-T")
                    .arg(&ui_bin)
                    .output()
                    .map_err(|e| format!("Failed to run objdump: {e}"))?;
                let text = String::from_utf8_lossy(&out.stdout);
                let bad = parse_glibc_violations(&text);
                if !bad.is_empty() {
                    return Err(format!(
                        "srx-ui exceeds GLIBC 2.35 floor: {}",
                        bad.join(", ")
                    ));
                }
            }
        }

        if command_exists("cargo-deb") {
            let mut cmd = Command::new("cargo");
            cmd.args(["deb", "--target", t, "--output"])
                .arg(opts.out_dir.join(format!("sharbh-v{version}-{t}.deb")))
                .current_dir(repo_root);
            run_cmd(cmd, "cargo deb")?;
        }
        if command_exists("cargo-generate-rpm") {
            let mut cmd = Command::new("cargo");
            cmd.args(["generate-rpm", "--target", t, "--output"])
                .arg(opts.out_dir.join(format!("sharbh-v{version}-{t}.rpm")))
                .current_dir(repo_root);
            run_cmd(cmd, "cargo generate-rpm")?;
        }

        let mark = repo_root.join("brand/assets/mark.svg");
        copy_file(&mark, &icon_dir.join("sharbh.svg"))?;
        copy_file(&mark, &appdir.join("sharbh.svg"))?;
        fs::write(
            appdir.join("sharbh.desktop"),
            "[Desktop Entry]\nName=Sharbh\nComment=Modular pure-Rust Agentic Development Environment\nExec=srx-ui\nIcon=sharbh\nType=Application\nCategories=Development;IDE;\n",
        )
        .map_err(|e| format!("Cannot write sharbh.desktop: {e}"))?;

        if command_exists("appimagetool") {
            let mut cmd = Command::new("appimagetool");
            cmd.arg(&appdir)
                .arg(opts.out_dir.join(format!("Sharbh-v{version}-{t}.AppImage")));
            run_cmd(cmd, "appimagetool")?;
        }

        let zst_out = opts.out_dir.join(format!("sharbh-v{version}-{t}.tar.zst"));
        let mut tar = Command::new("tar")
            .arg("-C")
            .arg(&bin_dir)
            .args(["-cf", "-", "."])
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start tar: {e}"))?;
        let Some(tar_stdout) = tar.stdout.take() else {
            return Err("Failed to capture tar stdout.".to_owned());
        };
        let zstd_status = Command::new("zstd")
            .args(["-19", "-o"])
            .arg(&zst_out)
            .stdin(Stdio::from(tar_stdout))
            .status()
            .map_err(|e| format!("Failed to start zstd: {e}"))?;
        let tar_status = tar
            .wait()
            .map_err(|e| format!("Failed waiting for tar: {e}"))?;
        if !tar_status.success() {
            return Err("tar failed while creating Linux archive.".to_owned());
        }
        if !zstd_status.success() {
            return Err("zstd failed while creating Linux archive.".to_owned());
        }
        let _ = fs::remove_dir_all(&appdir);
    }
    Ok(())
}
