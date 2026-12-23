//! Symlink-safe extension tar extraction tests (`CVE-2026-27976`, `FF-116`, `FF-166`).

use srx_wasm::{
    WasmError, build_test_tar, extract_extension_tar_confined, stage_extension_archive_to_dir,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn extracts_clean_extension_archive_and_stages_confined() -> Result<(), WasmError> {
    let tar = build_test_tar(&[
        ("ext/", b'5', b""),
        ("ext/manifest.toml", b'0', b"name = \"demo\"\n"),
        ("ext/plugin.wasm", b'0', b"\0asm\x01\x00\x00\x00"),
    ]);
    let parsed = extract_extension_tar_confined(&tar)?;
    assert_eq!(parsed.files.len(), 2);
    assert!(parsed.files.contains_key("ext/manifest.toml"));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("srx-wasm-tar-{nanos}"));
    let staged = stage_extension_archive_to_dir(&tar, &tmp)?;
    assert_eq!(staged.total_bytes, parsed.total_bytes);
    assert!(tmp.join("ext/plugin.wasm").is_file());
    let _ = fs::remove_dir_all(&tmp);
    Ok(())
}

#[test]
fn rejects_symlinks_hardlinks_traversal_duplicates_and_pax_headers() {
    for tar in [
        build_test_tar(&[("evil_link", b'2', b"")]),
        build_test_tar(&[("hard_link", b'1', b"")]),
        build_test_tar(&[("../escape.wasm", b'0', b"x")]),
        build_test_tar(&[("/etc/passwd", b'0', b"x")]),
        build_test_tar(&[("a.wasm", b'0', b"1"), ("a.wasm", b'0', b"2")]),
        build_test_tar(&[
            ("Ext/Plugin.wasm", b'0', b"1"),
            ("ext/plugin.wasm", b'0', b"2"),
        ]),
        build_test_tar(&[("ext/foo", b'0', b"1"), ("ext/foo/bar", b'0', b"2")]),
        build_test_tar(&[("ext/dir/", b'5', b"hidden")]),
        build_test_tar(&[("ext/a:stream", b'0', b"x")]),
        build_test_tar(&[("ext/a.", b'0', b"x")]),
        build_test_tar(&[("ext/CON.wasm", b'0', b"x")]),
        build_test_tar(&[("ext/a\u{2028}b.wasm", b'0', b"x")]),
        build_test_tar(&[("ext/a\u{E0001}b.wasm", b'0', b"x")]),
        build_test_tar(&[("pax", b'x', b"path=foo\n")]),
        build_test_tar(&[("fifo", b'6', b"")]),
    ] {
        assert!(extract_extension_tar_confined(&tar).is_err());
    }

    // Empty / truncated tar.
    assert!(extract_extension_tar_confined(b"").is_err());
    assert!(extract_extension_tar_confined(&[0u8; 100]).is_err());

    // Invalid USTAR magic.
    let mut bad_magic = build_test_tar(&[("a.wasm", b'0', b"1")]);
    bad_magic[257..262].copy_from_slice(b"NOPE!");
    bad_magic[148..156].copy_from_slice(b"        ");
    let chk: usize = bad_magic[..512].iter().map(|&b| usize::from(b)).sum();
    bad_magic[148..156].copy_from_slice(format!("{chk:06o}\0 ").as_bytes());
    assert!(extract_extension_tar_confined(&bad_magic).is_err());

    // Signed octal size prefix `+000010`.
    let mut signed_oct = build_test_tar(&[("a.wasm", b'0', b"12345678")]);
    signed_oct[124..136].copy_from_slice(b"+0000000010\0");
    signed_oct[148..156].copy_from_slice(b"        ");
    let chk2: usize = signed_oct[..512].iter().map(|&b| usize::from(b)).sum();
    signed_oct[148..156].copy_from_slice(format!("{chk2:06o}\0 ").as_bytes());
    assert!(extract_extension_tar_confined(&signed_oct).is_err());

    // Depth cap.
    let deep_path = format!(
        "{}/f.wasm",
        vec!["d"; srx_wasm::MAX_TAR_PATH_DEPTH].join("/")
    );
    assert!(extract_extension_tar_confined(&build_test_tar(&[(&deep_path, b'0', b"x")])).is_err());

    // dest_dir traversal and invisible chars.
    let clean = build_test_tar(&[("a.wasm", b'0', b"1")]);
    assert!(
        stage_extension_archive_to_dir(&clean, std::path::Path::new("/tmp/../escape")).is_err()
    );
    assert!(
        stage_extension_archive_to_dir(&clean, std::path::Path::new("/tmp/bad\u{2028}d")).is_err()
    );
}

#[cfg(unix)]
#[test]
fn staging_rejects_symlinks_and_sets_0600_mode() -> Result<(), WasmError> {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("srx-wasm-sym-{nanos}"));
    let real_dir = base.join("real");
    let link_dir = base.join("link");
    let clean_dir = base.join("clean");
    fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir real failed: {e}"));
    symlink(&real_dir, &link_dir).unwrap_or_else(|e| panic!("symlink dest failed: {e}"));

    let tar = build_test_tar(&[("plugin.wasm", b'0', b"\0asm\x01\x00\x00\x00")]);
    assert!(stage_extension_archive_to_dir(&tar, &link_dir).is_err());

    fs::create_dir_all(&clean_dir).unwrap_or_else(|e| panic!("mkdir clean failed: {e}"));
    let _ = stage_extension_archive_to_dir(&tar, &clean_dir)?;
    let mode = fs::metadata(clean_dir.join("plugin.wasm"))
        .unwrap_or_else(|e| panic!("stat staged failed: {e}"))
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);

    let pre_link = real_dir.join("plugin.wasm");
    symlink(clean_dir.join("plugin.wasm"), &pre_link)
        .unwrap_or_else(|e| panic!("symlink target failed: {e}"));
    assert!(stage_extension_archive_to_dir(&tar, &real_dir).is_err());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
