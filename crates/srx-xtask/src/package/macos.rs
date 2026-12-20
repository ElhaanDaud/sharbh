use super::{
    PackageOpts, V01_DESKTOP_BINS, ensure_runtime_crate, pass3_flags, reset_dir, run_cargo_build,
    run_cmd,
};
use crate::dispatch::command_exists;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    let app_dir = opts.out_dir.join("Sharbh.app");
    let dmg_path = opts
        .out_dir
        .join(format!("sharbh-v{version}-macos-universal.dmg"));
    let pkg_path = opts
        .out_dir
        .join(format!("sharbh-v{version}-macos-universal.pkg"));
    let bins_list = V01_DESKTOP_BINS.join(" ");

    if opts.dry_run {
        println!(
            "[macos v{version}] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
        );
        println!(
            "  - Pass 1 (arm64 + x86_64): cargo build --release -p srxd --no-default-features"
        );
        println!(
            "  - Pass 2 (arm64 + x86_64): cargo build --release -p srx-sandbox --bins --features proxy,jail"
        );
        println!(
            "  - Pass 3 (arm64 + x86_64): cargo build --release -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
        );
        println!("  - Combine with lipo -> universal binaries ({bins_list})");
        println!(
            "  - Generate Sharbh.icns from brand/assets/icon.jpg via sips -s format png + iconutil"
        );
        println!(
            "  - Assemble {} with Info.plist CFBundleShortVersionString={version}",
            app_dir.display()
        );
        println!(
            "  - Optional inside-out codesign --options runtime --timestamp (no --deep; APPLE_SIGN_IDENTITY) and notarytool (APPLE_NOTARY_PROFILE)"
        );
        println!("  - Build {} via hdiutil", dmg_path.display());
        println!("  - Build {} via pkgbuild", pkg_path.display());
        return Ok(());
    }

    if env::consts::OS != "macos" {
        return Err("macOS packaging requires a macOS host.".to_owned());
    }
    ensure_runtime_crate(repo_root, "srxd")?;
    for tool in ["cargo", "lipo", "sips", "iconutil", "hdiutil", "pkgbuild"] {
        if !command_exists(tool) {
            return Err(format!("Missing tool: {tool}"));
        }
    }

    let macos_dir = app_dir.join("Contents/MacOS");
    let res_dir = app_dir.join("Contents/Resources");
    fs::create_dir_all(&macos_dir)
        .map_err(|e| format!("Cannot create {}: {e}", macos_dir.display()))?;
    fs::create_dir_all(&res_dir)
        .map_err(|e| format!("Cannot create {}: {e}", res_dir.display()))?;

    let pass3 = pass3_flags();
    for t in ["aarch64-apple-darwin", "x86_64-apple-darwin"] {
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
    }

    for bin in V01_DESKTOP_BINS {
        let mut cmd = Command::new("lipo");
        cmd.arg("-create")
            .arg(
                repo_root
                    .join("target/aarch64-apple-darwin/release")
                    .join(bin),
            )
            .arg(
                repo_root
                    .join("target/x86_64-apple-darwin/release")
                    .join(bin),
            )
            .arg("-output")
            .arg(macos_dir.join(bin));
        run_cmd(cmd, "lipo")?;
    }

    let iconset = opts.out_dir.join("Sharbh.iconset");
    reset_dir(&iconset)?;
    let icon_src = repo_root.join("brand/assets/icon.jpg");
    for sz in [16u32, 32, 128, 256, 512] {
        let sz_s = sz.to_string();
        let mut c1 = Command::new("sips");
        c1.args(["-s", "format", "png", "-z", &sz_s, &sz_s])
            .arg(&icon_src)
            .arg("--out")
            .arg(iconset.join(format!("icon_{sz}x{sz}.png")));
        run_cmd(c1, "sips")?;

        let dbl_s = (sz * 2).to_string();
        let mut c2 = Command::new("sips");
        c2.args(["-s", "format", "png", "-z", &dbl_s, &dbl_s])
            .arg(&icon_src)
            .arg("--out")
            .arg(iconset.join(format!("icon_{sz}x{sz}@2x.png")));
        run_cmd(c2, "sips")?;
    }
    let mut iconutil = Command::new("iconutil");
    iconutil
        .args(["-c", "icns"])
        .arg(&iconset)
        .arg("-o")
        .arg(res_dir.join("Sharbh.icns"));
    run_cmd(iconutil, "iconutil")?;
    let _ = fs::remove_dir_all(&iconset);

    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>CFBundleName</key><string>Sharbh</string>\n  <key>CFBundleIdentifier</key><string>dev.sharbh.srx</string>\n  <key>CFBundleExecutable</key><string>srx-ui</string>\n  <key>CFBundleIconFile</key><string>Sharbh</string>\n  <key>CFBundleShortVersionString</key><string>{version}</string>\n  <key>CFBundleVersion</key><string>{version}</string>\n  <key>CFBundlePackageType</key><string>APPL</string>\n  <key>NSHighResolutionCapable</key><true/>\n</dict>\n</plist>\n"
    );
    fs::write(app_dir.join("Contents/Info.plist"), plist)
        .map_err(|e| format!("Cannot write Info.plist: {e}"))?;

    if let Ok(identity) = env::var("APPLE_SIGN_IDENTITY")
        && !identity.is_empty()
    {
        for entry in fs::read_dir(&macos_dir)
            .map_err(|e| format!("Cannot read {}: {e}", macos_dir.display()))?
            .flatten()
        {
            let path = entry.path();
            if path.is_file() {
                let mut cs = Command::new("codesign");
                cs.args([
                    "--force",
                    "--options",
                    "runtime",
                    "--timestamp",
                    "--sign",
                    &identity,
                ])
                .arg(&path);
                run_cmd(cs, "codesign")?;
            }
        }
        let mut cs_app = Command::new("codesign");
        cs_app
            .args([
                "--force",
                "--options",
                "runtime",
                "--timestamp",
                "--sign",
                &identity,
            ])
            .arg(&app_dir);
        run_cmd(cs_app, "codesign")?;
    }

    let mut dmg = Command::new("hdiutil");
    dmg.args(["create", "-volname", "Sharbh", "-srcfolder"])
        .arg(&app_dir)
        .args(["-ov", "-format", "UDZO"])
        .arg(&dmg_path);
    run_cmd(dmg, "hdiutil")?;

    let mut pkg = Command::new("pkgbuild");
    pkg.arg("--root")
        .arg(&app_dir)
        .args([
            "--install-location",
            "/Applications/Sharbh.app",
            "--identifier",
            "dev.sharbh.srx",
            "--version",
            version,
        ])
        .arg(&pkg_path);
    run_cmd(pkg, "pkgbuild")?;

    if let Ok(profile) = env::var("APPLE_NOTARY_PROFILE")
        && !profile.is_empty()
    {
        let mut notary = Command::new("xcrun");
        notary.args(["notarytool", "submit"]).arg(&dmg_path).args([
            "--keychain-profile",
            &profile,
            "--wait",
        ]);
        run_cmd(notary, "xcrun notarytool")?;

        let mut stapler = Command::new("xcrun");
        stapler.args(["stapler", "staple"]).arg(&dmg_path);
        run_cmd(stapler, "xcrun stapler")?;
    }
    Ok(())
}
