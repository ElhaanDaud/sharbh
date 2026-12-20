use super::{
    PackageOpts, copy_file, create_tar_gz, ensure_runtime_crate, reset_dir, run_cargo_build,
};
use crate::dispatch::command_exists;
use std::fs;
use std::path::Path;

pub fn run(repo_root: &Path, version: &str, opts: &PackageOpts) -> Result<(), String> {
    if opts.dry_run {
        println!("[relay v{version}] Dry-run plan:");
        println!("  - cargo build --release -p srx-relay");
        println!(
            "  - Bundle srx-relay, LICENSE, NOTICE, and sample srx-relay.toml -> {}/sharbh-relay-v{version}.tar.gz",
            opts.out_dir.display()
        );
        println!("  - Emit {}/Containerfile.relay", opts.out_dir.display());
        return Ok(());
    }

    ensure_runtime_crate(repo_root, "srx-relay")?;
    if !command_exists("cargo") {
        return Err("cargo not found.".to_owned());
    }
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", opts.out_dir.display()))?;
    run_cargo_build(repo_root, "cargo", &["build"], None, &["-p", "srx-relay"])?;

    let stage = opts.out_dir.join("stage-relay");
    reset_dir(&stage)?;
    let bin_name = if cfg!(windows) {
        "srx-relay.exe"
    } else {
        "srx-relay"
    };
    copy_file(
        &repo_root.join("target/release").join(bin_name),
        &stage.join(bin_name),
    )?;
    for doc in ["LICENSE", "NOTICE"] {
        copy_file(&repo_root.join(doc), &stage.join(doc))?;
    }
    fs::write(
        stage.join("srx-relay.toml"),
        "config_version = 1\nlisten_addr = \"0.0.0.0:443\"\nmax_client_hello_bytes = 4096\nhandshake_timeout_ms = 2000\nmax_streams_per_tenant = 32\nmax_bandwidth_mbps = 50\nmailbox_ttl_days = 14\n",
    )
    .map_err(|e| format!("Cannot write srx-relay.toml: {e}"))?;

    create_tar_gz(
        &stage,
        &opts.out_dir.join(format!("sharbh-relay-v{version}.tar.gz")),
    )?;
    let _ = fs::remove_dir_all(&stage);

    let containerfile = format!(
        "FROM gcr.io/distroless/cc-debian12:nonroot\nLABEL org.opencontainers.image.title=\"Sharbh Relay\"\nLABEL org.opencontainers.image.version=\"{version}\"\nLABEL org.opencontainers.image.licenses=\"MIT\"\nCOPY srx-relay /usr/local/bin/srx-relay\nCOPY srx-relay.toml /etc/srx/srx-relay.toml\nEXPOSE 443\nENTRYPOINT [\"/usr/local/bin/srx-relay\", \"--config\", \"/etc/srx/srx-relay.toml\"]\n"
    );
    fs::write(opts.out_dir.join("Containerfile.relay"), containerfile)
        .map_err(|e| format!("Cannot write Containerfile.relay: {e}"))?;
    Ok(())
}
