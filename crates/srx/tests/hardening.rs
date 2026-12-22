#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-cli-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

#[test]
fn audit_verify_rejects_bidi_state_dir() {
    let out = Command::new(srx_bin())
        .args(["audit", "verify", "--state-dir", "/tmp/srx\u{202E}audit"])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx failed: {e}"));
    assert!(!out.status.success(), "BiDi state_dir must be rejected");
}

#[test]
fn mcp_add_rejects_blocked_env_keys_and_bad_paths() {
    let dir = temp_dir("mcp");
    let fake_bin = dir.join("fake-mcp");
    std::fs::write(&fake_bin, b"#!/bin/sh\n").unwrap_or_else(|e| panic!("write fake bin: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake_bin, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod fake bin: {e}"));
    }

    for env_pair in [
        "NODE_OPTIONS=--require=/tmp/pwn.js",
        "GIT_SSH_COMMAND=/tmp/pwn",
        "BASH_ENV=/tmp/pwn",
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=/tmp/pwn",
    ] {
        let out = Command::new(srx_bin())
            .args(["mcp", "add", "--state-dir"])
            .arg(&dir)
            .args(["--name", "t", "--command"])
            .arg(&fake_bin)
            .args(["--env", env_pair])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx mcp add: {e}"));
        assert!(
            !out.status.success(),
            "mcp add must reject env pair: {env_pair}"
        );
    }

    for bad_bin in ["/tmp/bad\u{202E}bin", "/tmp/../bin/sh"] {
        let out = Command::new(srx_bin())
            .args(["mcp", "add", "--state-dir"])
            .arg(&dir)
            .args(["--name", "t", "--command", bad_bin])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx mcp add bad bin: {e}"));
        assert!(
            !out.status.success(),
            "mcp add must reject binary path: {bad_bin:?}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn bots_upkeep_and_font_install_reject_symlinks() {
    let dir = temp_dir("symlinks");

    let real_mem = dir.join("real-memory.md");
    std::fs::write(&real_mem, b"# Memory\n").unwrap_or_else(|e| panic!("write mem: {e}"));
    let sym_mem = dir.join("sym-memory.md");
    std::os::unix::fs::symlink(&real_mem, &sym_mem).unwrap_or_else(|e| panic!("symlink mem: {e}"));
    let out_bots = Command::new(srx_bin())
        .args(["bots", "upkeep", "--memory"])
        .arg(&sym_mem)
        .output()
        .unwrap_or_else(|e| panic!("spawn srx bots upkeep: {e}"));
    assert!(
        !out_bots.status.success(),
        "bots upkeep must reject symlink"
    );

    let real_fonts = dir.join("real-fonts");
    let sym_fonts = dir.join("sym-fonts");
    let install_dst = dir.join("dst-fonts");
    std::fs::create_dir_all(&real_fonts).unwrap_or_else(|e| panic!("mkdir fonts: {e}"));
    std::os::unix::fs::symlink(&real_fonts, &sym_fonts)
        .unwrap_or_else(|e| panic!("symlink fonts: {e}"));
    let out_font = Command::new(srx_bin())
        .args(["font", "install", "--from"])
        .arg(&sym_fonts)
        .arg("--to")
        .arg(&install_dst)
        .output()
        .unwrap_or_else(|e| panic!("spawn srx font install: {e}"));
    assert!(
        !out_font.status.success(),
        "font install must reject symlink source dir"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
