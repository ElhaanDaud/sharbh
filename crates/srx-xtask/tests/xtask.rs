use srx_xtask::dispatch::prebuilt_is_fresh;
use srx_xtask::package::linux::{has_forbidden_ldd_libs, parse_glibc_violations};
use srx_xtask::package::mobile::has_16k_elf_alignment;
use srx_xtask::package::tv::parse_rustc_minor;
use srx_xtask::package::web::has_forbidden_web_deps;
use srx_xtask::package::{self, parse_opts};
use srx_xtask::sha256::sha256_hex;
use srx_xtask::validate;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-xtask-test-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    dir
}

fn seed_valid_repo(root: &Path) {
    for sub in ["scripts", "brand/assets", ".srx", ".githooks"] {
        if let Err(e) = fs::create_dir_all(root.join(sub)) {
            panic!("mkdir {sub}: {e}");
        }
    }
    let _ = fs::write(root.join("VERSION"), "0.0.1\n");
    let _ = fs::write(root.join("deny.toml"), "[licenses]\nallow = [\"MIT\"]\n");
    let _ = fs::write(
        root.join(".srx/ste-glossary.toml"),
        "technical_names = [\"ADE\"]\n",
    );
    let _ = fs::write(
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\n",
    );
    let _ = fs::write(root.join("scripts/sharbh.wxs"), "<Wix></Wix>\n");
    let _ = fs::write(root.join("scripts/README.md"), "# Scripts\n");
    let _ = fs::write(root.join("brand/assets/mark.svg"), "<svg></svg>\n");
    for hook in ["pre-commit", "pre-push", "reference-transaction"] {
        let _ = fs::write(
            root.join(".githooks").join(hook),
            format!("#!/bin/sh\nexec cargo xtask hook {hook} \"$@\"\n"),
        );
    }
}

#[test]
fn sha256_matches_nist_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn glibc_and_ldd_parsers_work() {
    let sample = "000000 GLIBC_2.2.5 GLIBC_2.34 GLIBC_2.35 GLIBC_2.36 GLIBC_3.0\n";
    let bad = parse_glibc_violations(sample);
    assert_eq!(bad, vec!["GLIBC_2.36", "GLIBC_3.0"]);
    assert!(parse_glibc_violations("GLIBC_2.17 GLIBC_2.35").is_empty());

    assert!(has_forbidden_ldd_libs(
        "libgtk-3.so.0 => /usr/lib/libgtk-3.so.0"
    ));
    assert!(has_forbidden_ldd_libs("libwebkit2gtk-4.1.so => found"));
    assert!(has_forbidden_ldd_libs("libssl.so.3 => found"));
    assert!(!has_forbidden_ldd_libs("libc.so.6 => /lib/libc.so.6"));
}

#[test]
fn web_dep_and_alignment_and_rustc_parsers_work() {
    assert!(has_forbidden_web_deps("srx-web v0.0.1\nwgpu v24.0.0\n"));
    assert!(has_forbidden_web_deps("naga v24.0.0\n"));
    assert!(has_forbidden_web_deps("vello v0.4.0\n"));
    assert!(!has_forbidden_web_deps("srx-web v0.0.1\nweb-sys v0.3.77\n"));

    assert!(has_16k_elf_alignment("  LOAD 0x000000 0x000000 0x4000\n"));
    assert!(has_16k_elf_alignment("  LOAD offset 0 align 2**14\n"));
    assert!(!has_16k_elf_alignment("  LOAD 0x000000 0x000000 0x1000\n"));

    assert_eq!(
        parse_rustc_minor("rustc 1.95.0 (abcd 2026-01-01)"),
        Some(95)
    );
    assert_eq!(parse_rustc_minor("rustc 1.92.1"), Some(92));
}

#[test]
fn prebuilt_freshness_detects_stale_manifest_and_nested_src() {
    let dir = temp_dir("fresh");
    let crate_dir = dir.join("crates/tool");
    let nested_dir = crate_dir.join("src/sub");
    if let Err(e) = fs::create_dir_all(&nested_dir) {
        panic!("mkdir: {e}");
    }
    let manifest = crate_dir.join("Cargo.toml");
    let nested_rs = nested_dir.join("mod.rs");
    let bin = dir.join("tool-bin");

    let _ = fs::write(&manifest, "[package]\nname = \"tool\"\n");
    let _ = fs::write(&nested_rs, "pub fn ok() {}\n");
    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&bin, "#!/bin/sh\nexit 0\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
    }
    assert!(prebuilt_is_fresh(&bin, &crate_dir));

    thread::sleep(Duration::from_millis(20));
    let _ = fs::write(&nested_rs, "pub fn updated() {}\n");
    assert!(!prebuilt_is_fresh(&bin, &crate_dir));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_accepts_pure_rust_and_rejects_shell_scripts() {
    let dir = temp_dir("validate");
    seed_valid_repo(&dir);
    assert!(validate::run(&dir).is_ok());

    let _ = fs::write(dir.join("scripts/foo.sh"), "#!/bin/sh\n");
    let _ = fs::write(dir.join("scripts/bar.ps1"), "Write-Host 'hi'\n");
    assert!(validate::run(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_dry_runs_succeed_and_invalid_target_fails() {
    let dir = temp_dir("pkg");
    seed_valid_repo(&dir);

    for args in [
        vec!["--target", "all", "--dry-run"],
        vec![
            "--target",
            "web",
            "--stage-dir",
            "/tmp/srx-stage",
            "--dry-run",
        ],
        vec!["--target", "tablet", "--dry-run"],
        vec!["--target", "tv", "--dry-run"],
        vec!["--target", "windows", "--arch", "arm64", "--dry-run"],
    ] {
        let owned: Vec<String> = args.into_iter().map(str::to_owned).collect();
        assert!(package::run(&dir, &owned).is_ok(), "failed for {owned:?}");
    }

    let bad: Vec<String> = vec![
        "--target".to_owned(),
        "bogus".to_owned(),
        "--dry-run".to_owned(),
    ];
    assert!(package::run(&dir, &bad).is_err());

    let bad_arch: Vec<String> = vec!["--arch".to_owned(), "mips".to_owned()];
    assert!(parse_opts(&dir, "0.0.1", &bad_arch).is_err());

    let _ = fs::remove_dir_all(&dir);
}
