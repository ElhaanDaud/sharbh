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
    assert!(!sel.select_active("rust", "1.92.0;rm -rf /"));
    assert!(!sel.select_active("rust", "\x1b]52;c;abcd\x07"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn toolchain_scanner_hardens_manifests_roots_and_fifos() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("srx-idx-sec-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&base);

    // Inline comments stripped cleanly; ANSI/ZWSP/NUL/shell metachars rejected.
    let _ = fs::write(
        base.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.92.0\" # pinned\n",
    );
    let _ = fs::write(base.join(".nvmrc"), "22.0.0;id\n");
    let _ = fs::write(base.join(".python-version"), "3.13\u{200B}.1\n");
    let sel = ToolchainSelector::scan_workspace(&base);
    assert_eq!(sel.active_for("rust"), Some("1.92.0"));
    assert_eq!(sel.active_for("javascript"), None);
    assert_eq!(sel.active_for("python"), None);

    // ANSI ESC rejected.
    let _ = fs::write(base.join(".nvmrc"), "\x1b[31m22.0.0\x1b[0m\n");
    let sel2 = ToolchainSelector::scan_workspace(&base);
    assert_eq!(sel2.active_for("javascript"), None);

    // NUL byte rejected.
    let _ = fs::write(base.join(".nvmrc"), b"22.0.0\0bad\n");
    let sel3 = ToolchainSelector::scan_workspace(&base);
    assert_eq!(sel3.active_for("javascript"), None);

    // Parent traversal in workspace_root rejected.
    let trav = base.join("sub").join("..");
    assert!(
        ToolchainSelector::scan_workspace(&trav)
            .detected()
            .is_empty()
    );

    #[cfg(unix)]
    {
        // Symlink workspace_root rejected.
        let sym_root = base.join("sym-root");
        let _ = std::os::unix::fs::symlink(&base, &sym_root);
        assert!(
            ToolchainSelector::scan_workspace(&sym_root)
                .detected()
                .is_empty()
        );

        // FIFO named .python-version skipped without hanging.
        let fifo_dir = base.join("fifo-ws");
        let _ = fs::create_dir_all(&fifo_dir);
        let fifo_path = fifo_dir.join(".python-version");
        let mk = std::process::Command::new("mkfifo")
            .arg(&fifo_path)
            .status();
        if let Ok(status) = mk
            && status.success()
        {
            let sel_fifo = ToolchainSelector::scan_workspace(&fifo_dir);
            assert!(sel_fifo.detected().is_empty());
        }
    }

    let _ = fs::remove_dir_all(&base);
}
