use srx_xtask::backlog;
use srx_xtask::dispatch::prebuilt_is_fresh;
use srx_xtask::package::linux::{has_forbidden_ldd_libs, parse_glibc_violations};
use srx_xtask::package::mobile::has_16k_elf_alignment;
use srx_xtask::package::tv::parse_rustc_minor;
use srx_xtask::package::web::has_forbidden_web_deps;
use srx_xtask::package::{self, parse_opts};
use srx_xtask::release::{
    BumpKind, bump_semver, cut_changelog_release, parse_semver, update_root_cargo_toml,
    update_standalone_cargo_toml,
};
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

#[test]
fn backlog_add_next_pick_status_sync_and_check_roundtrip() {
    let dir = temp_dir("backlog");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");

    let run = |args: &[&str]| {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        backlog::run(&dir, &owned)
    };

    assert!(
        run(&[
            "add",
            "--key",
            "e-alpha",
            "--title",
            "Alpha epic",
            "--kind",
            "epic",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--milestone",
            "v0.1.0-alpha.2",
        ])
        .is_ok()
    );
    assert!(
        run(&[
            "add",
            "--key",
            "t-first",
            "--title",
            "First ready task",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--epic",
            "e-alpha",
            "--milestone",
            "v0.1.0-alpha.2",
            "--crates",
            "srx,srx-kernel",
        ])
        .is_ok()
    );
    assert!(
        run(&[
            "add",
            "--key",
            "t-second",
            "--title",
            "Blocked follow-up task",
            "--priority",
            "p0",
            "--status",
            "todo",
            "--epic",
            "e-alpha",
            "--depends-on",
            "t-first",
            "--milestone",
            "v0.1.0-alpha.2",
        ])
        .is_ok()
    );

    // Sync generates plan/README.md and check passes.
    assert_eq!(backlog::sync_repo(&dir), Ok(true));
    assert!(backlog::check_repo(&dir).is_ok());
    assert_eq!(backlog::sync_repo(&dir), Ok(false));

    // Picking blocked task fails closed.
    assert!(run(&["pick", "t-second"]).is_err());

    // Picking next selects t-first and preserves [ext] and body verbatim.
    let before = fs::read_to_string(dir.join("plan/tasks/t-first.md")).unwrap_or_default();
    assert!(run(&["pick", "--next"]).is_ok());
    let after = fs::read_to_string(dir.join("plan/tasks/t-first.md")).unwrap_or_default();
    assert!(after.contains("status = \"in_progress\""));
    assert!(after.contains("crates = [\"srx\", \"srx-kernel\"]"));
    assert_eq!(
        before.split_once("## Scope").map(|p| p.1),
        after.split_once("## Scope").map(|p| p.1)
    );

    // Completing t-first unblocks t-second.
    assert!(run(&["set-status", "t-first", "done"]).is_ok());
    assert!(run(&["next"]).is_ok());
    assert!(run(&["pick", "t-second"]).is_ok());
    assert!(backlog::sync_repo(&dir).is_ok());
    assert!(backlog::check_repo(&dir).is_ok());

    // Drift detection catches stale content inside guarded blocks.
    let current_readme = fs::read_to_string(dir.join("plan/README.md")).unwrap_or_default();
    let drifted = current_readme.replace("**Epics:** 1", "**Epics:** 99");
    assert_ne!(current_readme, drifted);
    let _ = fs::write(dir.join("plan/README.md"), &drifted);
    assert!(backlog::check_repo(&dir).is_err());
    assert!(backlog::sync_repo(&dir).is_ok());

    // Missing guarded markers fail closed.
    let _ = fs::write(dir.join("plan/README.md"), "# Stale\n");
    assert!(backlog::sync_repo(&dir).is_err());
    let _ = fs::remove_file(dir.join("plan/README.md"));
    assert!(backlog::sync_repo(&dir).is_ok());

    // Forbidden K-INV-13 [ext] key fails closed.
    let bad_ext = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a7b\"\nkey = \"t-bad\"\nkind = \"task\"\ntitle = \"Bad ext\"\nstatus = \"todo\"\npriority = \"p1\"\n\n[ext]\nsandbox = \"off\"\n```\n";
    let _ = fs::write(dir.join("plan/tasks/t-bad.md"), bad_ext);
    assert!(backlog::check_repo(&dir).is_err());
    let _ = fs::remove_file(dir.join("plan/tasks/t-bad.md"));

    // Cycle detection fails closed.
    let cyc_a = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a01\"\nkey = \"t-ca\"\nkind = \"task\"\ntitle = \"Cycle A\"\nstatus = \"todo\"\npriority = \"p1\"\ndepends_on = [\"t-cb\"]\n```\n";
    let cyc_b = "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a02\"\nkey = \"t-cb\"\nkind = \"task\"\ntitle = \"Cycle B\"\nstatus = \"todo\"\npriority = \"p1\"\ndepends_on = [\"t-ca\"]\n```\n";
    let _ = fs::write(dir.join("plan/tasks/t-ca.md"), cyc_a);
    let _ = fs::write(dir.join("plan/tasks/t-cb.md"), cyc_b);
    let err = backlog::check_repo(&dir).err().unwrap_or_default();
    assert!(err.contains("cycle"), "expected cycle error, got: {err}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_semver_bumps_and_prepare_dry_run_and_apply() {
    let v_alpha = parse_semver("0.1.0-alpha.1").unwrap_or_else(|e| panic!("parse: {e}"));
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Alpha).map(|v| v.to_string()),
        Ok("0.1.0-alpha.2".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Beta).map(|v| v.to_string()),
        Ok("0.1.0-beta.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Rc).map(|v| v.to_string()),
        Ok("0.1.0-rc.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Graduate).map(|v| v.to_string()),
        Ok("0.1.0".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Minor).map(|v| v.to_string()),
        Ok("0.2.0".to_owned())
    );
    assert_eq!(
        bump_semver(&v_alpha, BumpKind::Major).map(|v| v.to_string()),
        Ok("1.0.0".to_owned())
    );

    let v_stable = parse_semver("0.1.0").unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(bump_semver(&v_stable, BumpKind::Graduate).is_err());
    assert_eq!(
        bump_semver(&v_stable, BumpKind::Patch).map(|v| v.to_string()),
        Ok("0.1.1".to_owned())
    );
    assert_eq!(
        bump_semver(&v_stable, BumpKind::Alpha).map(|v| v.to_string()),
        Ok("0.1.1-alpha.1".to_owned())
    );

    let root_toml = "[workspace.package]\nversion = \"0.1.0-alpha.1\"\nedition = \"2024\"\n\n[workspace.dependencies]\nsrx-proto = { path = \"crates/srx-proto\", version = \"0.1.0-alpha.1\" }\nserde = \"1\"\n";
    let updated_root =
        update_root_cargo_toml(root_toml, "0.1.0-alpha.2").unwrap_or_else(|e| panic!("{e}"));
    assert!(updated_root.contains("[workspace.package]\nversion = \"0.1.0-alpha.2\""));
    assert!(
        updated_root
            .contains("srx-proto = { path = \"crates/srx-proto\", version = \"0.1.0-alpha.2\" }")
    );
    assert!(updated_root.contains("serde = \"1\""));

    let standalone = "[package]\nname = \"srx-xtask\"\nversion = \"0.1.0-alpha.1\"\n";
    let updated_standalone =
        update_standalone_cargo_toml(standalone, "0.1.0-alpha.2").unwrap_or_else(|e| panic!("{e}"));
    assert!(updated_standalone.contains("version = \"0.1.0-alpha.2\""));

    let cl = "# Changelog\n\n## [Unreleased]\n\n### Added\n\n* Added backlog.\n\n## [0.0.1] - 2026-12-19\n\n### Added\n\n* Init.\n";
    let cut =
        cut_changelog_release(cl, "0.1.0-alpha.2", "2026-12-20").unwrap_or_else(|e| panic!("{e}"));
    assert!(cut.contains(
        "## [Unreleased]\n\n## [0.1.0-alpha.2] - 2026-12-20\n\n### Added\n\n* Added backlog."
    ));
    assert!(cut.contains("## [0.0.1] - 2026-12-19"));

    // Dry-run mutates zero files; apply updates VERSION, Cargo.toml, and CHANGELOG.md.
    let dir = temp_dir("release");
    seed_valid_repo(&dir);
    let _ = fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n");
    let _ = fs::write(dir.join("Cargo.toml"), root_toml);
    let _ = fs::write(dir.join("CHANGELOG.md"), cl);

    let dry: Vec<String> = [
        "prepare",
        "--bump",
        "alpha",
        "--dry-run",
        "--date",
        "2026-12-20",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert!(srx_xtask::release::run(&dir, &dry).is_ok());
    assert_eq!(
        fs::read_to_string(dir.join("VERSION")).ok().as_deref(),
        Some("0.1.0-alpha.1\n")
    );

    let apply: Vec<String> = [
        "prepare",
        "--bump",
        "alpha",
        "--date",
        "2026-12-20",
        "--skip-verify",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let res = srx_xtask::release::run(&dir, &apply);
    // In temp repo without real crate dirs, cargo metadata fails cleanly after updating VERSION/Cargo.toml/CHANGELOG.md.
    assert!(res.is_err());
    assert_eq!(
        fs::read_to_string(dir.join("VERSION")).ok().as_deref(),
        Some("0.1.0-alpha.2\n")
    );
    assert!(
        fs::read_to_string(dir.join("Cargo.toml"))
            .unwrap_or_default()
            .contains("version = \"0.1.0-alpha.2\"")
    );
    assert!(
        fs::read_to_string(dir.join("CHANGELOG.md"))
            .unwrap_or_default()
            .contains("## [0.1.0-alpha.2] - 2026-12-20")
    );

    let _ = fs::remove_dir_all(&dir);
}
