use super::{
    PackageOpts, V01_DESKTOP_BINS, copy_file, create_zip, ensure_runtime_crate, pass3_flags,
    reset_dir, run_cargo_build, run_cmd,
};
use crate::dispatch::command_exists;
use crate::sha256::sha256_file;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn selected_targets(arch: &str) -> Vec<&'static str> {
    match arch {
        "x64" => vec!["x86_64-pc-windows-msvc"],
        "arm64" => vec!["aarch64-pc-windows-msvc"],
        _ => vec!["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"],
    }
}

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    let targets = selected_targets(&opts.arch);
    let bins_list = V01_DESKTOP_BINS.join(" ");

    if opts.dry_run {
        println!(
            "[windows v{version}] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
        );
        let tool = if cfg!(windows) { "cargo" } else { "cargo xwin" };
        for t in &targets {
            println!("  - Target {t}:");
            println!(
                "      Pass 1: {tool} build --release --target {t} -p srxd --no-default-features"
            );
            println!(
                "      Pass 2: {tool} build --release --target {t} -p srx-sandbox --bins --features proxy,jail"
            );
            println!(
                "      Pass 3: {tool} build --release --target {t} -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
            );
            println!(
                "      Archive portable zip ({bins_list}) -> {}/sharbh-v{version}-{t}.zip",
                opts.out_dir.display()
            );
            println!("      Optional Authenticode signing via signtool (SHARBH_PFX_PATH)");
            println!(
                "      Optional MSI (WiX v4 per-user, scripts/sharbh.wxs) -> {}/sharbh-v{version}-{t}.msi",
                opts.out_dir.display()
            );
            println!(
                "      Optional MSIX (makeappx) -> {}/sharbh-v{version}-{t}.msix",
                opts.out_dir.display()
            );
        }
        println!(
            "  - Emit winget v1.6.0 singleton manifest -> {}/dev.sharbh.srx.yaml",
            opts.out_dir.display()
        );
        return Ok(());
    }

    ensure_runtime_crate(repo_root, "srxd")?;
    let use_xwin = !cfg!(windows);
    if use_xwin && !command_exists("cargo-xwin") {
        return Err("Cross-building Windows targets from Unix requires cargo-xwin.".to_owned());
    }
    if !command_exists("zip") {
        return Err("zip not found.".to_owned());
    }
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", opts.out_dir.display()))?;

    let pass3 = pass3_flags();
    let (program, base_args): (&str, &[&str]) = if use_xwin {
        ("cargo", &["xwin", "build"])
    } else {
        ("cargo", &["build"])
    };
    let mut sha_map: HashMap<&str, String> = HashMap::new();

    for t in &targets {
        run_cargo_build(
            repo_root,
            program,
            base_args,
            Some(t),
            &["-p", "srxd", "--no-default-features"],
        )?;
        run_cargo_build(
            repo_root,
            program,
            base_args,
            Some(t),
            &["-p", "srx-sandbox", "--bins", "--features", "proxy,jail"],
        )?;
        run_cargo_build(repo_root, program, base_args, Some(t), &pass3)?;

        let stage = opts.out_dir.join(format!("stage-win-{t}"));
        reset_dir(&stage)?;
        for bin in V01_DESKTOP_BINS {
            let exe = format!("{bin}.exe");
            copy_file(
                &repo_root.join("target").join(t).join("release").join(&exe),
                &stage.join(&exe),
            )?;
        }
        for doc in ["LICENSE", "NOTICE", "README.md"] {
            copy_file(&repo_root.join(doc), &stage.join(doc))?;
        }

        if let Ok(pfx) = env::var("SHARBH_PFX_PATH")
            && !pfx.is_empty()
            && command_exists("signtool")
        {
            let pass = env::var("SHARBH_PFX_PASS").unwrap_or_default();
            for bin in V01_DESKTOP_BINS {
                let mut cs = Command::new("signtool");
                cs.args([
                    "sign",
                    "/fd",
                    "SHA256",
                    "/f",
                    &pfx,
                    "/p",
                    &pass,
                    "/tr",
                    "http://timestamp.digicert.com",
                    "/td",
                    "SHA256",
                ])
                .arg(stage.join(format!("{bin}.exe")));
                run_cmd(cs, "signtool")?;
            }
        }

        create_zip(
            &stage,
            &opts.out_dir.join(format!("sharbh-v{version}-{t}.zip")),
        )?;

        let msi_path = opts.out_dir.join(format!("sharbh-v{version}-{t}.msi"));
        if command_exists("wix") {
            let mut wix = Command::new("wix");
            wix.args([
                "build",
                "-d",
                &format!("Version={version}"),
                "-d",
                &format!("SourceDir={}", stage.display()),
                "-o",
            ])
            .arg(&msi_path)
            .arg(repo_root.join("scripts/sharbh.wxs"));
            run_cmd(wix, "wix")?;
            let hash = sha256_file(&msi_path)
                .map_err(|e| format!("Cannot hash {}: {e}", msi_path.display()))?
                .to_ascii_uppercase();
            sha_map.insert(*t, hash);
        } else {
            sha_map.insert(*t, "<SHA256_PENDING>".to_owned());
        }

        if command_exists("makeappx") {
            let mut pack = Command::new("makeappx");
            pack.arg("pack")
                .arg("/d")
                .arg(&stage)
                .arg("/p")
                .arg(opts.out_dir.join(format!("sharbh-v{version}-{t}.msix")))
                .arg("/o");
            run_cmd(pack, "makeappx")?;
        }
        let _ = fs::remove_dir_all(&stage);
    }

    let x64_sha = sha_map
        .get("x86_64-pc-windows-msvc")
        .map(String::as_str)
        .unwrap_or("<SHA256_PENDING>");
    let arm64_sha = sha_map
        .get("aarch64-pc-windows-msvc")
        .map(String::as_str)
        .unwrap_or("<SHA256_PENDING>");

    let winget = format!(
        "PackageIdentifier: dev.sharbh.srx\nPackageVersion: {version}\nPackageLocale: en-US\nPublisher: Sarvex ☠ Jatasra\nPackageName: Sharbh\nPackageUrl: https://github.com/sarvex/sharbh\nLicense: MIT\nShortDescription: Modular pure-Rust Agentic Development Environment\nInstallers:\n  - Architecture: x64\n    InstallerType: wix\n    Scope: user\n    InstallerUrl: https://github.com/sarvex/sharbh/releases/download/v{version}/sharbh-v{version}-x86_64-pc-windows-msvc.msi\n    InstallerSha256: {x64_sha}\n  - Architecture: arm64\n    InstallerType: wix\n    Scope: user\n    InstallerUrl: https://github.com/sarvex/sharbh/releases/download/v{version}/sharbh-v{version}-aarch64-pc-windows-msvc.msi\n    InstallerSha256: {arm64_sha}\nManifestType: singleton\nManifestVersion: 1.6.0\n"
    );
    fs::write(opts.out_dir.join("dev.sharbh.srx.yaml"), winget)
        .map_err(|e| format!("Cannot write dev.sharbh.srx.yaml: {e}"))?;
    Ok(())
}
