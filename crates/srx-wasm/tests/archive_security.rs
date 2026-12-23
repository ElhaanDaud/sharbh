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
        build_test_tar(&[("pax", b'x', b"path=foo\n")]),
        build_test_tar(&[("fifo", b'6', b"")]),
    ] {
        assert!(extract_extension_tar_confined(&tar).is_err());
    }
}
