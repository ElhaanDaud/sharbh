#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-xtask`.

use srx_xtask::attest::audit_about_toml;
use srx_xtask::bench::{
    BenchReport, evaluate_parity, evaluate_pass, parse_args, parse_json, run_local_16gb,
};
use srx_xtask::dispatch::read_version;
use srx_xtask::package::mobile::has_16k_elf_alignment;
use srx_xtask::package::verify_sha256sums_sig;
use srx_xtask::release::{BumpKind, SemVer, bump_semver, parse_semver};
use srx_xtask::validate;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-xtask-hard-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("create_dir_all failed: {e}");
    }
    dir
}

fn seed_repo(root: &Path) {
    for sub in ["scripts", "brand/assets", ".srx", ".githooks", "crates/a"] {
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
    let _ = fs::write(
        root.join("crates/a/Cargo.toml"),
        "[package]\nname = \"a\"\nversion = \"0.0.1\"\n[lints]\nworkspace = true\n",
    );
    for hook in ["pre-commit", "pre-push", "reference-transaction"] {
        let _ = fs::write(
            root.join(".githooks").join(hook),
            format!("#!/bin/sh\nexec cargo xtask hook {hook} \"$@\"\n"),
        );
    }
}

#[test]
fn audit_about_toml_rejects_single_quoted_banned_and_comment_bracket_bypass() {
    let dir = temp_dir("about");
    let about = dir.join("about.toml");

    // Valid allowlist passes.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\",\n  'BSD-3-Clause',\n]\n");
    assert!(audit_about_toml(&dir).is_ok());

    // Single-quoted banned SPDX rejected.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\",\n  'GPL-3.0',\n]\n");
    assert!(audit_about_toml(&dir).is_err());

    // `# ]` inside a comment must not truncate array scanning before a banned entry.
    let _ = fs::write(&about, "accepted = [\n  \"MIT\", # ]\n  \"GPL-3.0\",\n]\n");
    assert!(audit_about_toml(&dir).is_err());

    // Missing top-level `accepted` before a section header rejected.
    let _ = fs::write(&about, "[exceptions.ring]\naccepted = [\"MIT\", \"ISC\"]\n");
    assert!(audit_about_toml(&dir).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_catches_multiline_toml_nested_scripts_commented_deny_and_unsafe_svg() {
    let base = temp_dir("validate");

    // Unbalanced '[' after a multiline """...""" string must fail.
    let r1 = base.join("ml");
    seed_repo(&r1);
    let _ = fs::write(
        r1.join("deny.toml"),
        "note = \"\"\"\nhello\n\"\"\"\nallow = [\"MIT\"\n",
    );
    assert!(validate::run(&r1).is_err());

    // Nested shell script in scripts/sub/evil.sh must fail.
    let r2 = base.join("script");
    seed_repo(&r2);
    let _ = fs::create_dir_all(r2.join("scripts/sub"));
    let _ = fs::write(r2.join("scripts/sub/evil.sh"), "#!/bin/sh\necho hi\n");
    assert!(validate::run(&r2).is_err());

    // Commented-out required entries in deny.toml must fail.
    let r3 = base.join("deny");
    seed_repo(&r3);
    let _ = fs::write(
        r3.join("deny.toml"),
        "[bans]\n# unknown-git = \"deny\"\n# crate = \"openssl-sys\"\n",
    );
    assert!(validate::run(&r3).is_err());

    // Commented `# unsafe_code = "forbid"` or single-quoted `'allow'` must fail.
    let r4 = base.join("lint");
    seed_repo(&r4);
    let _ = fs::write(
        r4.join("crates/a/Cargo.toml"),
        "[package]\nname = \"a\"\n# unsafe_code = \"forbid\"\n[lints.rust]\nunsafe_code = 'allow'\n",
    );
    assert!(validate::run(&r4).is_err());

    // Active script / inline event handler in brand SVG must fail.
    let r5 = base.join("svg");
    seed_repo(&r5);
    let _ = fs::write(
        r5.join("brand/assets/mark.svg"),
        "<svg onload=\"alert(1)\"><script>alert(1)</script></svg>",
    );
    assert!(validate::run(&r5).is_err());

    // Lowercase `private key` in allowed_signers must fail.
    let r6 = base.join("signers");
    seed_repo(&r6);
    let _ = fs::write(
        r6.join(".srx/allowed_signers"),
        "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAA\n# private key leak\n",
    );
    assert!(validate::run(&r6).is_err());

    // Clean seeded repo passes.
    let ok = base.join("ok");
    seed_repo(&ok);
    assert!(validate::run(&ok).is_ok());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn semver_and_version_hardening() {
    for bad in [
        "01.0.0",
        "0.01.0",
        "0.0.01",
        "0.1.0-alpha.01",
        "+1.0.0",
        "1.+2.0",
        "../evil",
    ] {
        assert!(parse_semver(bad).is_err(), "expected rejection for {bad}");
    }
    let max_patch = SemVer {
        major: 0,
        minor: 0,
        patch: u64::MAX,
        pre: None,
    };
    assert!(bump_semver(&max_patch, BumpKind::Patch).is_err());
    let max_major = SemVer {
        major: u64::MAX,
        minor: 0,
        patch: 0,
        pre: None,
    };
    assert!(bump_semver(&max_major, BumpKind::Major).is_err());

    let dir = temp_dir("ver");
    let _ = fs::write(dir.join("VERSION"), "../evil\n");
    assert!(read_version(&dir).is_err());
    let _ = fs::write(dir.join("VERSION"), "0.0.1\n");
    assert_eq!(read_version(&dir), Ok("0.0.1".to_owned()));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn package_and_mobile_hardening() {
    let mixed = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x001000 0x001000 0x001000 0x1000 0x1000 RW  0x1000\n"
    );
    assert!(!has_16k_elf_alignment(mixed));
    let good = concat!(
        "  LOAD 0x000000 0x000000 0x000000 0x1000 0x1000 R E 0x4000\n",
        "  LOAD 0x004000 0x004000 0x004000 0x1000 0x1000 RW  0x10000\n",
        "  LOAD 0x014000 0x014000 0x014000 0x1000 0x1000 R   align 2**14\n"
    );
    assert!(has_16k_elf_alignment(good));

    let dir = temp_dir("pkg");
    let signers = dir.join("allowed_signers");
    let _ = fs::write(&signers, "stub");
    for bad_principal in ["", "-bad", "a b", "a\nb", "a\u{202E}b"] {
        assert!(verify_sha256sums_sig(&dir, &signers, bad_principal).is_err());
    }

    #[cfg(unix)]
    {
        use srx_xtask::dispatch::prebuilt_is_fresh;
        use srx_xtask::package::{dir_size_bytes, write_sha256sums};
        use std::os::unix::fs::{PermissionsExt, symlink};
        use std::thread;
        use std::time::Duration;

        // write_sha256sums skips symlinks and hashes regular files only.
        let out = dir.join("out");
        let _ = fs::create_dir_all(&out);
        let reg = out.join("app.bin");
        let _ = fs::write(&reg, b"abc");
        let link = out.join("escape.bin");
        let _ = symlink(&reg, &link);
        if let Err(e) = write_sha256sums(&out) {
            panic!("write_sha256sums failed: {e}");
        }
        let sums = fs::read_to_string(out.join("SHA256SUMS")).unwrap_or_default();
        assert!(sums.contains("app.bin"));
        assert!(!sums.contains("escape.bin"));

        // dir_size_bytes ignores symlink loops.
        let loop_dir = dir.join("loop");
        let _ = fs::create_dir_all(&loop_dir);
        let _ = fs::write(loop_dir.join("data"), b"12345");
        let _ = symlink(&loop_dir, loop_dir.join("self"));
        assert_eq!(dir_size_bytes(&loop_dir), 5);

        // prebuilt_is_fresh rejects group/world-writable binaries.
        let cdir = dir.join("tool");
        let _ = fs::create_dir_all(cdir.join("src"));
        let _ = fs::write(cdir.join("Cargo.toml"), "[package]\nname = \"tool\"\n");
        let _ = fs::write(cdir.join("src/main.rs"), "fn main() {}\n");
        thread::sleep(Duration::from_millis(20));
        let bin = dir.join("tool-bin");
        let _ = fs::write(&bin, b"bin");
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o775));
        assert!(!prebuilt_is_fresh(&bin, &cdir));
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o777));
        assert!(!prebuilt_is_fresh(&bin, &cdir));
        let _ = fs::set_permissions(&bin, fs::Permissions::from_mode(0o755));
        assert!(prebuilt_is_fresh(&bin, &cdir));
    }

    let _ = fs::remove_dir_all(&dir);
}

fn spawn_raw_mock_server(response: Vec<u8>) -> (u16, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(e) => panic!("bind mock server: {e}"),
    };
    let port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(e) => panic!("local_addr mock server: {e}"),
    };
    let handle = thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut req_buf = [0u8; 4096];
            let _ = stream.read(&mut req_buf);
            let _ = stream.write_all(&response);
            let _ = stream.flush();
        }
    });
    (port, handle)
}

#[test]
fn bench_http_json_and_file_hardening() {
    // 1. parse_json rejects trailing garbage and overflowing/non-finite numbers.
    assert!(parse_json("{\"edit\":\"ok\"} trailing").is_err());
    assert!(parse_json("1e9999").is_err());
    assert!(parse_json("{\"x\":-1e9999}").is_err());

    // 2. evaluate_pass and evaluate_parity fail closed on NaN and Infinity metrics.
    let base_report = BenchReport {
        host_ram_gib: 16,
        duration_secs: 1,
        peak_rss_mib: Some(500.0),
        swap_in_mib_per_s_1m_mean_max: 0.1,
        oom_kills: 0,
        ttft_p95_ms: 100.0,
        warm_ttft_p95_ms: Some(50.0),
        prefix_hit_pct: Some(50.0),
        cancel_p95_ms: Some(20.0),
        decode_tok_per_s: 40.0,
        soft_unload_p95_ms: Some(100.0),
        reap_max_ms: Some(200.0),
        valid_tool_json_pct: 100.0,
        semantic_accuracy_pct: 100.0,
        per_intent: Default::default(),
        passed: false,
    };
    assert!(evaluate_pass(&base_report));
    assert!(evaluate_parity(&base_report, &base_report).passed);

    let mut nan_swap = base_report.clone();
    nan_swap.swap_in_mib_per_s_1m_mean_max = f64::NAN;
    assert!(!evaluate_pass(&nan_swap));

    let mut inf_ttft = base_report.clone();
    inf_ttft.ttft_p95_ms = f64::INFINITY;
    assert!(!evaluate_pass(&inf_ttft));

    let mut nan_rss = base_report.clone();
    nan_rss.peak_rss_mib = Some(f64::NAN);
    assert!(!evaluate_pass(&nan_rss));
    assert!(!evaluate_parity(&nan_rss, &base_report).passed);

    let mut nan_decode = base_report.clone();
    nan_decode.decode_tok_per_s = f64::NAN;
    assert!(!evaluate_pass(&nan_decode));
    assert!(!evaluate_parity(&nan_decode, &base_report).passed);

    let mut nan_json_pct = base_report.clone();
    nan_json_pct.valid_tool_json_pct = f64::NAN;
    assert!(!evaluate_parity(&nan_json_pct, &base_report).passed);

    // 3. Mock loopback TCP servers for oversized header line, chunk size, and cumulative SSE.
    let mut big_hdr = b"HTTP/1.1 200 OK\r\nX-Huge: ".to_vec();
    big_hdr.extend(std::iter::repeat_n(b'A', 70 * 1024));
    let (hdr_port, hdr_thr) = spawn_raw_mock_server(big_hdr);
    let hdr_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{hdr_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args hdr: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &hdr_cfg).is_err());
    let _ = hdr_thr.join();

    let big_chunk = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffff\r\n".to_vec();
    let (chk_port, chk_thr) = spawn_raw_mock_server(big_chunk);
    let chk_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{chk_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args chk: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &chk_cfg).is_err());
    let _ = chk_thr.join();

    let sse_line = "data: {\"choices\":[{\"delta\":{\"content\":\"aaaaaaaaaa\"}}]}\n\n";
    let mut big_sse = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n".to_vec();
    let mut sent = 0usize;
    while sent <= 4 * 1024 * 1024 + 4096 {
        big_sse.extend_from_slice(sse_line.as_bytes());
        sent += sse_line.len();
    }
    let (sse_port, sse_thr) = spawn_raw_mock_server(big_sse);
    let sse_cfg = match parse_args(
        Path::new("."),
        &[
            "--endpoint".to_owned(),
            format!("http://127.0.0.1:{sse_port}"),
            "--duration-secs".to_owned(),
            "0".to_owned(),
            "--no-cargo-check".to_owned(),
        ],
    ) {
        Ok(c) => c,
        Err(e) => panic!("parse_args sse: {e}"),
    };
    assert!(run_local_16gb(Path::new("."), &sse_cfg).is_err());
    let _ = sse_thr.join();

    // 4. Reject non-loopback, control-char, port-0 endpoints, and symlinked --corpus on Unix.
    for bad_ep in [
        "http://example.com:8080",
        "http://127.0.0.1:8080\r\nX-Injected: 1",
        "http://user@127.0.0.1:8080",
        "http://127.0.0.1:0",
    ] {
        let cfg = match parse_args(
            Path::new("."),
            &[
                "--endpoint".to_owned(),
                bad_ep.to_owned(),
                "--duration-secs".to_owned(),
                "0".to_owned(),
                "--no-cargo-check".to_owned(),
            ],
        ) {
            Ok(c) => c,
            Err(e) => panic!("parse_args bad_ep: {e}"),
        };
        assert!(
            run_local_16gb(Path::new("."), &cfg).is_err(),
            "expected error for endpoint `{bad_ep}`"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let dir = temp_dir("corpus");
        let real = dir.join("real.json");
        let link = dir.join("link.json");
        let _ = fs::write(
            &real,
            "[{\"id\":\"1\",\"intent\":\"Quick\",\"prompt\":\"hi\",\"expected_json_keys\":[]}]",
        );
        let _ = symlink(&real, &link);
        let cfg = match parse_args(
            Path::new("."),
            &[
                "--endpoint".to_owned(),
                "http://127.0.0.1:1".to_owned(),
                "--corpus".to_owned(),
                link.to_string_lossy().into_owned(),
                "--duration-secs".to_owned(),
                "0".to_owned(),
                "--no-cargo-check".to_owned(),
            ],
        ) {
            Ok(c) => c,
            Err(e) => panic!("parse_args corpus: {e}"),
        };
        assert!(run_local_16gb(Path::new("."), &cfg).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
