use super::{
    CargoBuilder, PackageOpts, V01_CLI_BINS, V01_DESKTOP_BINS, available_bundle_bins, copy_file,
    create_zip, deb, ensure_runtime_crate, has_desktop_crates, host_triple,
    installed_rustup_targets, manifests, reset_dir, run_cmd, run_three_pass_cli_build,
    select_cargo_builder, target_bin_dir,
};
use crate::dispatch::command_exists;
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

fn deterministic_component_guid(component_id: &str) -> String {
    let mut input = Vec::with_capacity("sharbh-wix-component:".len() + component_id.len());
    input.extend_from_slice(b"sharbh-wix-component:");
    input.extend_from_slice(component_id.as_bytes());
    let mut b = crate::sha256::sha256_bytes(&input);
    // Mark as RFC 4122 version 5 and variant 1 (uppercase hex).
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        b[0],
        b[1],
        b[2],
        b[3],
        b[4],
        b[5],
        b[6],
        b[7],
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    )
}

fn render_cli_wxs(bins: &[&str]) -> Result<String, String> {
    let mut components = String::new();
    for bin in bins {
        deb::validate_bin_name(bin)?;
        let id_stem: String = bin.chars().filter(char::is_ascii_alphanumeric).collect();
        let comp_id = format!("Comp{id_stem}");
        let guid = deterministic_component_guid(&comp_id);
        components.push_str(&format!(
            r#"      <Component Id="{comp_id}" Guid="{guid}">
        <RegistryValue Root="HKCU" Key="Software\Sharbh\Components" Name="{comp_id}" Type="integer" Value="1" KeyPath="yes" />
        <File Id="File{id_stem}" Source="$(var.SourceDir)\{bin}.exe" />
      </Component>
"#
        ));
    }
    for (comp_id, file_id, file_name) in [
        ("CompLicense", "FileLicense", "LICENSE"),
        ("CompNotice", "FileNotice", "NOTICE"),
        ("CompReadme", "FileReadme", "README.md"),
    ] {
        let guid = deterministic_component_guid(comp_id);
        components.push_str(&format!(
            r#"      <Component Id="{comp_id}" Guid="{guid}">
        <RegistryValue Root="HKCU" Key="Software\Sharbh\Components" Name="{comp_id}" Type="integer" Value="1" KeyPath="yes" />
        <File Id="{file_id}" Source="$(var.SourceDir)\{file_name}" />
      </Component>
"#
        ));
    }
    let folders_guid = deterministic_component_guid("CompUserFolders");
    Ok(format!(
        r#"<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">
  <Package
      Name="Sharbh"
      Manufacturer="Sarvex Jatasra"
      Version="$(var.Version)"
      UpgradeCode="9F5A7B2E-4C1D-4E8B-9A3C-7D6E5F4A3B2C"
      Scope="perUser">
    <MajorUpgrade DowngradeErrorMessage="A newer version of Sharbh is already installed." />
    <MediaTemplate EmbedCab="yes" />
    <StandardDirectory Id="LocalAppDataFolder">
      <Directory Id="ProgramsFolder" Name="Programs">
        <Directory Id="INSTALLFOLDER" Name="Sharbh" />
      </Directory>
    </StandardDirectory>
    <ComponentGroup Id="SharbhRuntimeFiles" Directory="INSTALLFOLDER">
{components}      <Component Id="CompUserFolders" Guid="{folders_guid}">
        <RegistryValue Root="HKCU" Key="Software\Sharbh" Name="FoldersInstalled" Type="integer" Value="1" KeyPath="yes" />
        <RemoveFolder Id="RemoveInstallFolder" Directory="INSTALLFOLDER" On="uninstall" />
        <RemoveFolder Id="RemoveProgramsFolder" Directory="ProgramsFolder" On="uninstall" />
      </Component>
    </ComponentGroup>
    <Feature Id="MainFeature" Title="Sharbh Runtime" Level="1">
      <ComponentGroupRef Id="SharbhRuntimeFiles" />
    </Feature>
  </Package>
</Wix>
"#
    ))
}

pub fn package_triple(
    repo_root: &Path,
    version: &str,
    opts: &PackageOpts,
    triple: &str,
    builder: CargoBuilder,
    already_built: bool,
) -> Result<(), String> {
    deb::validate_package_version(version)?;
    if !already_built {
        run_three_pass_cli_build(repo_root, builder, &opts.profile, triple, false)?;
    }

    let desktop = has_desktop_crates(repo_root);
    let bins = available_bundle_bins(repo_root);
    let bin_dir = target_bin_dir(repo_root, triple, &opts.profile);

    let stage = opts.out_dir.join(format!("stage-win-{triple}"));
    reset_dir(&stage)?;
    for bin in bins {
        let exe = format!("{bin}.exe");
        copy_file(&bin_dir.join(&exe), &stage.join(&exe))?;
    }
    for doc in ["LICENSE", "NOTICE", "README.md"] {
        copy_file(&repo_root.join(doc), &stage.join(doc))?;
    }
    if desktop {
        let _ = super::stage_desktop_sidecar_fonts(repo_root, &stage.join("fonts"))?;
    }

    if let Ok(pfx) = env::var("SHARBH_PFX_PATH")
        && !pfx.is_empty()
        && command_exists("signtool")
    {
        if pfx.chars().any(char::is_control) {
            return Err("SHARBH_PFX_PATH contains control characters.".to_owned());
        }
        let pfx_meta = fs::symlink_metadata(Path::new(&pfx))
            .map_err(|e| format!("Cannot stat SHARBH_PFX_PATH '{pfx}': {e}"))?;
        if !pfx_meta.file_type().is_file() {
            return Err(
                "SHARBH_PFX_PATH must point to a regular file (not a symlink or directory)."
                    .to_owned(),
            );
        }
        let pass = env::var("SHARBH_PFX_PASS").unwrap_or_default();
        for bin in bins {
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
                "https://timestamp.digicert.com",
                "/td",
                "SHA256",
            ])
            .arg(stage.join(format!("{bin}.exe")));
            run_cmd(cs, "signtool")?;
        }
    }

    create_zip(
        &stage,
        &opts.out_dir.join(format!("sharbh-v{version}-{triple}.zip")),
    )?;

    if command_exists("wix") {
        let msi_path = opts.out_dir.join(format!("sharbh-v{version}-{triple}.msi"));
        let msi_version = deb::semver_to_msi_version(version);
        let wxs_path = if desktop {
            repo_root.join("scripts/sharbh.wxs")
        } else {
            // Stage CLI-only WiX manifest outside scripts/ to keep repo layout clean.
            let tmp_wxs = opts.out_dir.join(format!(".tmp-sharbh-cli-{triple}.wxs"));
            fs::write(&tmp_wxs, render_cli_wxs(bins)?)
                .map_err(|e| format!("Cannot write {}: {e}", tmp_wxs.display()))?;
            tmp_wxs
        };
        let wix_arch = if triple.starts_with("aarch64-") {
            "arm64"
        } else {
            "x64"
        };
        let mut wix = Command::new("wix");
        wix.args([
            "build",
            "-arch",
            wix_arch,
            "-d",
            &format!("Version={msi_version}"),
            "-d",
            &format!("SourceDir={}", stage.display()),
            "-o",
        ])
        .arg(&msi_path)
        .arg(&wxs_path);
        let res = run_cmd(wix, "wix");
        if !desktop {
            let _ = fs::remove_file(&wxs_path);
        }
        res?;
    } else {
        println!(
            "SKIP MSI for {triple}: WiX v4 (`wix`) not installed on this host (built on CI Windows runners)."
        );
    }

    if command_exists("makeappx") {
        let mut pack = Command::new("makeappx");
        pack.arg("pack")
            .arg("/d")
            .arg(&stage)
            .arg("/p")
            .arg(
                opts.out_dir
                    .join(format!("sharbh-v{version}-{triple}.msix")),
            )
            .arg("/o");
        run_cmd(pack, "makeappx")?;
    }
    let _ = fs::remove_dir_all(&stage);
    Ok(())
}

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    deb::validate_package_version(version)?;
    let desktop = has_desktop_crates(repo_root);
    let bins_list = if desktop {
        V01_DESKTOP_BINS.join(" ")
    } else {
        available_bundle_bins(repo_root).join(" ")
    };
    let targets: Vec<String> = if !opts.triples.is_empty() {
        opts.triples
            .iter()
            .filter(|t| t.contains("-windows-msvc"))
            .cloned()
            .collect()
    } else {
        selected_targets(&opts.arch)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };

    if opts.dry_run {
        println!(
            "[windows v{version}] Dry-run plan (3 isolated builds, {} binaries):",
            if desktop {
                V01_DESKTOP_BINS.len()
            } else {
                V01_CLI_BINS.len()
            }
        );
        let tool = if cfg!(windows) { "cargo" } else { "cargo xwin" };
        for t in &targets {
            println!("  - Target {t}:");
            println!(
                "      Pass 1: {tool} build --profile {} --target {t} -p srxd --no-default-features",
                opts.profile
            );
            println!(
                "      Pass 2: {tool} build --profile {} --target {t} -p srx-sandbox --bins --features proxy,jail",
                opts.profile
            );
            println!(
                "      Pass 3: remaining CLI/TUI{} crates",
                if desktop { " + desktop" } else { "" }
            );
            println!(
                "      Archive portable zip ({bins_list}) -> {}/sharbh-v{version}-{t}.zip",
                opts.out_dir.display()
            );
            println!("      Optional Authenticode signing via signtool (SHARBH_PFX_PATH)");
            println!(
                "      Optional MSI (WiX v4 per-user, version={}) -> {}/sharbh-v{version}-{t}.msi",
                deb::semver_to_msi_version(version),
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
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", opts.out_dir.display()))?;

    let host = host_triple();
    let installed = installed_rustup_targets();
    let mut built_any = false;
    for t in &targets {
        let builder = match select_cargo_builder(t, &host, &installed) {
            Ok(b) => b,
            Err(reason) => {
                if opts.strict_all || !opts.triples.is_empty() {
                    return Err(reason);
                }
                println!("SKIP windows target {t}: {reason}");
                continue;
            }
        };
        package_triple(repo_root, version, opts, t, builder, false)?;
        built_any = true;
    }

    if !built_any {
        return Err("No Windows targets available to build on this host.".to_owned());
    }

    if !opts.skip_manifests && opts.target == "windows" {
        manifests::assemble_dir(version, &opts.out_dir, false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::render_cli_wxs;
    use std::collections::BTreeSet;

    fn is_upper_uuid(s: &str) -> bool {
        let bytes = s.as_bytes();
        if bytes.len() != 36 {
            return false;
        }
        for (i, b) in bytes.iter().enumerate() {
            let ok = match i {
                8 | 13 | 18 | 23 => *b == b'-',
                14 => *b == b'5',
                19 => matches!(*b, b'8' | b'9' | b'A' | b'B'),
                _ => b.is_ascii_digit() || matches!(*b, b'A'..=b'F'),
            };
            if !ok {
                return false;
            }
        }
        true
    }

    #[test]
    fn cli_wxs_uses_unique_guids_and_peruser_hkcu_keypaths() {
        let wxs = match render_cli_wxs(&["srx", "srxd"]) {
            Ok(text) => text,
            Err(e) => panic!("render_cli_wxs failed: {e}"),
        };
        assert!(!wxs.contains("Guid=\"*\""), "must not emit Guid=\"*\"");
        assert!(wxs.contains("Directory=\"INSTALLFOLDER\" On=\"uninstall\""));
        assert!(wxs.contains("Directory=\"ProgramsFolder\" On=\"uninstall\""));
        for line in wxs.lines() {
            if line.trim_start().starts_with("<File ") {
                assert!(
                    !line.contains("KeyPath=\"yes\""),
                    "File element must not be KeyPath in perUser MSI: {line}"
                );
            }
        }
        let mut guids = BTreeSet::new();
        let mut component_count = 0usize;
        let mut hkcu_keypath_count = 0usize;
        for line in wxs.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("<Component ") {
                component_count += 1;
                let guid = trimmed
                    .split("Guid=\"")
                    .nth(1)
                    .and_then(|s| s.split('"').next())
                    .unwrap_or("");
                assert!(is_upper_uuid(guid), "invalid GUID '{guid}' in {trimmed}");
                assert!(guids.insert(guid.to_owned()), "duplicate GUID '{guid}'");
            } else if trimmed.starts_with("<RegistryValue ")
                && trimmed.contains("Root=\"HKCU\"")
                && trimmed.contains("KeyPath=\"yes\"")
            {
                hkcu_keypath_count += 1;
            }
        }
        assert_eq!(component_count, 6);
        assert_eq!(hkcu_keypath_count, component_count);
    }
}
