use super::{
    PackageOpts, V01_CLI_BINS, copy_file, create_tar_gz, create_zip, ensure_runtime_crate,
    reset_dir, run_cargo_build,
};
use crate::dispatch::command_exists;
use std::fs;
use std::path::Path;

const TRIPLES: &[&str] = &[
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    let bins_list = V01_CLI_BINS.join(" ");
    if opts.dry_run {
        println!("[cli v{version}] Dry-run plan (9 binaries across 3 isolated Cargo passes):");
        for t in TRIPLES {
            println!("  - Target {t}:");
            println!(
                "      Pass 1: cargo build --release --target {t} -p srxd --no-default-features"
            );
            println!(
                "      Pass 2: cargo build --release --target {t} -p srx-sandbox --bins --features proxy,jail"
            );
            println!(
                "      Pass 3: cargo build --release --target {t} -p srx-pty -p srx-llm -p srx-agent -p srx-lint -p srx -p srx-tui"
            );
            let ext = if t.contains("windows") {
                "zip"
            } else {
                "tar.gz"
            };
            println!(
                "      Archive ({bins_list}) -> {}/sharbh-cli-v{version}-{t}.{ext}",
                opts.out_dir.display()
            );
        }
        println!(
            "  - Emit Homebrew formula template (9 binaries) -> {}/sharbh.rb",
            opts.out_dir.display()
        );
        println!(
            "  - Emit Scoop manifest template (9 binaries) -> {}/sharbh.json",
            opts.out_dir.display()
        );
        return Ok(());
    }

    ensure_runtime_crate(repo_root, "srxd")?;
    if !command_exists("cargo") {
        return Err("cargo not found.".to_owned());
    }
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", opts.out_dir.display()))?;

    for t in TRIPLES {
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
        run_cargo_build(
            repo_root,
            "cargo",
            &["build"],
            Some(t),
            &[
                "-p",
                "srx-pty",
                "-p",
                "srx-llm",
                "-p",
                "srx-agent",
                "-p",
                "srx-lint",
                "-p",
                "srx",
                "-p",
                "srx-tui",
            ],
        )?;

        let stage = opts.out_dir.join(format!("stage-cli-{t}"));
        reset_dir(&stage)?;
        for doc in ["LICENSE", "NOTICE", "README.md"] {
            copy_file(&repo_root.join(doc), &stage.join(doc))?;
        }
        let is_win = t.contains("windows");
        for bin in V01_CLI_BINS {
            let name = if is_win {
                format!("{bin}.exe")
            } else {
                (*bin).to_owned()
            };
            copy_file(
                &repo_root.join("target").join(t).join("release").join(&name),
                &stage.join(&name),
            )?;
        }
        if is_win {
            create_zip(
                &stage,
                &opts.out_dir.join(format!("sharbh-cli-v{version}-{t}.zip")),
            )?;
        } else {
            create_tar_gz(
                &stage,
                &opts
                    .out_dir
                    .join(format!("sharbh-cli-v{version}-{t}.tar.gz")),
            )?;
        }
        let _ = fs::remove_dir_all(&stage);
    }

    let brew = format!(
        "class Sharbh < Formula\n  desc \"Modular pure-Rust Agentic Development Environment (CLI and TUI)\"\n  homepage \"https://github.com/sarvex/sharbh\"\n  version \"{version}\"\n  license \"MIT\"\n  url \"https://github.com/sarvex/sharbh/releases/download/v{version}/sharbh-cli-v{version}-aarch64-apple-darwin.tar.gz\"\n  def install\n    bin.install \"srxd\", \"srx-proxy\", \"srx-jail\", \"srx-pty\", \"srx-llm\", \"srx-agent\", \"srx-lint\", \"srx\", \"srx-tui\"\n  end\nend\n"
    );
    fs::write(opts.out_dir.join("sharbh.rb"), brew)
        .map_err(|e| format!("Cannot write sharbh.rb: {e}"))?;

    let scoop = format!(
        "{{\n  \"version\": \"{version}\",\n  \"description\": \"Modular pure-Rust Agentic Development Environment (CLI and TUI)\",\n  \"homepage\": \"https://github.com/sarvex/sharbh\",\n  \"license\": \"MIT\",\n  \"architecture\": {{\n    \"64bit\": {{\n      \"url\": \"https://github.com/sarvex/sharbh/releases/download/v{version}/sharbh-cli-v{version}-x86_64-pc-windows-msvc.zip\",\n      \"bin\": [\"srxd.exe\", \"srx-proxy.exe\", \"srx-jail.exe\", \"srx-pty.exe\", \"srx-llm.exe\", \"srx-agent.exe\", \"srx-lint.exe\", \"srx.exe\", \"srx-tui.exe\"]\n    }}\n  }}\n}}\n"
    );
    fs::write(opts.out_dir.join("sharbh.json"), scoop)
        .map_err(|e| format!("Cannot write sharbh.json: {e}"))?;
    Ok(())
}
