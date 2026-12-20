use super::{
    PackageOpts, copy_file, create_tar_gz, ensure_runtime_crate, reset_dir, run_cargo_build,
    run_cmd,
};
use crate::dispatch::command_exists;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const WEB_PAYLOAD_WARN_BYTES: usize = 1_572_864;
pub const WEB_PAYLOAD_CAP_BYTES: usize = 2_097_152;

pub fn has_forbidden_web_deps(cargo_tree_output: &str) -> bool {
    cargo_tree_output.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.starts_with("wgpu ")
            || trimmed.starts_with("naga ")
            || trimmed.starts_with("vello ")
            || trimmed.starts_with("tree-sitter ")
    })
}

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    if opts.dry_run {
        println!("[web v{version}] Dry-run plan:");
        println!(
            "  - Assert zero excluded GPU/C deps (wgpu, naga, vello, tree-sitter) via cargo tree --prefix none -p srx-web --target wasm32-unknown-unknown -e normal"
        );
        println!("  - cargo build --release --target wasm32-unknown-unknown -p srx-web");
        println!(
            "  - Bundle via trunk or wasm-bindgen, then run wasm-opt -Oz (Binaryen >= 119 flags) on both paths"
        );
        println!(
            "  - Enforce <= 2.0 MiB (2,097,152 B) gzip hard cap (<= 1.5 MiB / 1,572,864 B warning target) on *.wasm, *.js, and *.html separately from static assets"
        );
        if let Some(ref stage) = opts.stage_dir {
            println!(
                "  - Stage output into {} without asset copies, tarball, Containerfile, or stage cleanup",
                stage.display()
            );
        } else {
            println!(
                "  - Include index.html (if present), LICENSE, NOTICE, and brand/assets/{{mark.svg,mono.svg,icon.jpg}}"
            );
            println!(
                "  - Emit {}/sharbh-web-v{version}.tar.gz and runnable srx web serve {}/Containerfile",
                opts.out_dir.display(),
                opts.out_dir.display()
            );
        }
        return Ok(());
    }

    package_web(repo_root, version, &opts.out_dir, opts.stage_dir.as_deref())
}

pub fn package_web(
    repo_root: &Path,
    version: &str,
    out_dir: &Path,
    stage_dir: Option<&Path>,
) -> Result<(), String> {
    ensure_runtime_crate(repo_root, "srx-web")?;
    if !command_exists("cargo") {
        return Err("cargo not found.".to_owned());
    }

    let tree_out = Command::new("cargo")
        .args([
            "tree",
            "--prefix",
            "none",
            "-p",
            "srx-web",
            "--target",
            "wasm32-unknown-unknown",
            "-e",
            "normal",
        ])
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("Failed to run cargo tree: {e}"))?;
    if !tree_out.status.success() {
        return Err("cargo tree failed for srx-web.".to_owned());
    }
    if has_forbidden_web_deps(&String::from_utf8_lossy(&tree_out.stdout)) {
        return Err("srx-web must not depend on wgpu, naga, vello, or tree-sitter.".to_owned());
    }

    let stage = if let Some(custom) = stage_dir {
        reset_dir(custom)?;
        custom.to_path_buf()
    } else {
        fs::create_dir_all(out_dir)
            .map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
        let s = out_dir.join("stage-web");
        reset_dir(&s)?;
        fs::create_dir_all(s.join("assets"))
            .map_err(|e| format!("Cannot create {}: {e}", s.join("assets").display()))?;
        s
    };

    if command_exists("trunk") {
        let mut cmd = Command::new("trunk");
        cmd.args(["build", "--release", "--dist"])
            .arg(&stage)
            .current_dir(repo_root);
        run_cmd(cmd, "trunk")?;
    } else {
        if !command_exists("wasm-bindgen") {
            return Err("Neither trunk nor wasm-bindgen found.".to_owned());
        }
        run_cargo_build(
            repo_root,
            "cargo",
            &["build"],
            Some("wasm32-unknown-unknown"),
            &["-p", "srx-web"],
        )?;
        let mut wb = Command::new("wasm-bindgen");
        wb.arg(repo_root.join("target/wasm32-unknown-unknown/release/srx_web.wasm"))
            .arg("--out-dir")
            .arg(&stage)
            .args(["--target", "web"]);
        run_cmd(wb, "wasm-bindgen")?;
    }

    if command_exists("wasm-opt") {
        for entry in fs::read_dir(&stage)
            .map_err(|e| format!("Cannot read {}: {e}", stage.display()))?
            .flatten()
        {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("wasm") {
                let mut opt = Command::new("wasm-opt");
                opt.args([
                    "-Oz",
                    "--enable-bulk-memory",
                    "--enable-nontrapping-float-to-int",
                    "--enable-sign-ext",
                    "--enable-mutable-globals",
                    "-o",
                ])
                .arg(&path)
                .arg(&path);
                run_cmd(opt, "wasm-opt")?;
            }
        }
    }

    let index_src = repo_root.join("crates/srx-web/index.html");
    let index_dst = stage.join("index.html");
    if index_src.is_file() && !index_dst.is_file() {
        copy_file(&index_src, &index_dst)?;
    }

    let payload_bytes = measure_gzip_payload(&stage)?;
    if payload_bytes > WEB_PAYLOAD_CAP_BYTES {
        return Err(format!(
            "srx-web gzip payload ({payload_bytes} B) exceeds 2.0 MiB (2,097,152 B) hard cap."
        ));
    }
    if payload_bytes > WEB_PAYLOAD_WARN_BYTES {
        eprintln!(
            "WARNING: srx-web gzip payload ({payload_bytes} B) exceeds 1.5 MiB (1,572,864 B) target."
        );
    }

    if stage_dir.is_some() {
        return Ok(());
    }

    for doc in ["LICENSE", "NOTICE"] {
        copy_file(&repo_root.join(doc), &stage.join(doc))?;
    }
    for asset in ["mark.svg", "mono.svg", "icon.jpg"] {
        copy_file(
            &repo_root.join("brand/assets").join(asset),
            &stage.join("assets").join(asset),
        )?;
    }
    create_tar_gz(
        &stage,
        &out_dir.join(format!("sharbh-web-v{version}.tar.gz")),
    )?;

    let containerfile = format!(
        "FROM gcr.io/distroless/cc-debian12:nonroot\nLABEL org.opencontainers.image.title=\"Sharbh Web\"\nLABEL org.opencontainers.image.version=\"{version}\"\nLABEL org.opencontainers.image.licenses=\"MIT\"\nCOPY srx /usr/local/bin/srx\nCOPY web /srv/sharbh-web\nEXPOSE 8443\nENTRYPOINT [\"/usr/local/bin/srx\", \"web\", \"serve\", \"--root\", \"/srv/sharbh-web\"]\n"
    );
    fs::write(out_dir.join("Containerfile"), containerfile)
        .map_err(|e| format!("Cannot write Containerfile: {e}"))?;
    let _ = fs::remove_dir_all(&stage);
    Ok(())
}

fn measure_gzip_payload(stage: &Path) -> Result<usize, String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(stage)
        .map_err(|e| format!("Cannot read {}: {e}", stage.display()))?
        .flatten()
    {
        let path = entry.path();
        if path.is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("wasm" | "js" | "html")
            )
        {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(format!(
            "No *.wasm, *.js, or *.html payload files produced in {}.",
            stage.display()
        ));
    }

    let mut gzip = Command::new("gzip")
        .args(["-9", "-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start gzip: {e}"))?;
    if let Some(mut stdin) = gzip.stdin.take() {
        for path in &files {
            let bytes =
                fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
            stdin
                .write_all(&bytes)
                .map_err(|e| format!("Failed writing to gzip stdin: {e}"))?;
        }
    }
    let out = gzip
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for gzip: {e}"))?;
    if !out.status.success() {
        return Err("gzip failed while measuring srx-web payload.".to_owned());
    }
    Ok(out.stdout.len())
}
