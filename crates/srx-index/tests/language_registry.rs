//! Tests for `srx-index` clean-room 16-language registry and passive toolchain selector (`FF-158`).

use srx_index::{BUILTIN_LANGUAGES, ToolchainSelector, detect_language, language_by_id};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn language_registry_covers_16_core_languages_and_passive_toolchains() {
    assert_eq!(BUILTIN_LANGUAGES.len(), 16);
    assert_eq!(
        detect_language("src/main.rs", None).map(|l| l.id),
        Some("rust")
    );
    assert_eq!(
        detect_language("app.tsx", None).map(|l| l.id),
        Some("typescript")
    );
    assert_eq!(
        detect_language("file.txt", Some("py")).map(|l| l.id),
        Some("python")
    );
    assert_eq!(
        language_by_id("zig").and_then(|l| l.lsp_binary),
        Some("zls")
    );

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("srx-idx-tc-{nanos}"));
    let _ = fs::create_dir_all(&tmp);
    let _ = fs::write(
        tmp.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.92.0\"\n",
    );
    let _ = fs::write(tmp.join(".python-version"), "3.13.1\n");
    let mut sel = ToolchainSelector::scan_workspace(&tmp);
    assert_eq!(sel.active_for("rust"), Some("1.92.0"));
    assert_eq!(sel.active_for("python"), Some("3.13.1"));
    assert!(sel.select_active("rust", "nightly"));
    assert_eq!(sel.active_for("rust"), Some("nightly"));
    assert!(!sel.select_active("rust", "bad\u{202E}ver"));
    let _ = fs::remove_dir_all(&tmp);
}
