#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

#[cfg(unix)]
use srx_lint::LintError;
use srx_lint::discover_markdown_files;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

fn unique_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-lint-modes-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    if let Err(e) = fs::create_dir_all(&dir) {
        panic!("mkdir failed: {e}");
    }
    dir
}

#[test]
fn discover_markdown_files_is_deterministic_skips_ignored_and_rejects_symlink_root() {
    let dir = unique_dir("discover");
    for sub in ["sub", ".git", "target", "node_modules", ".srx"] {
        if let Err(e) = fs::create_dir_all(dir.join(sub)) {
            panic!("mkdir {sub}: {e}");
        }
    }
    for (rel, body) in [
        ("b.md", "Run the daemon.\n"),
        ("sub/a.markdown", "Run tests.\n"),
        ("ignore.txt", "We utilize it.\n"),
        (".git/hidden.md", "We utilize it.\n"),
        ("target/gen.md", "We utilize it.\n"),
        ("node_modules/pkg.md", "We utilize it.\n"),
        (".srx/cache.md", "We utilize it.\n"),
    ] {
        if let Err(e) = fs::write(dir.join(rel), body) {
            panic!("write {rel}: {e}");
        }
    }

    #[cfg(unix)]
    {
        let outside = unique_dir("outside");
        if let Err(e) = fs::write(outside.join("ext.md"), "We utilize it.\n") {
            panic!("write ext.md: {e}");
        }
        if let Err(e) = std::os::unix::fs::symlink(outside.join("ext.md"), dir.join("link.md")) {
            panic!("symlink file: {e}");
        }
        if let Err(e) = std::os::unix::fs::symlink(&outside, dir.join("link-dir")) {
            panic!("symlink dir: {e}");
        }

        let sym_root = unique_dir("sym-parent").join("root-link");
        if let Err(e) = std::os::unix::fs::symlink(&dir, &sym_root) {
            panic!("symlink root: {e}");
        }
        assert!(matches!(
            discover_markdown_files(&sym_root),
            Err(LintError::UntrustedDictPath(_))
        ));
        if let Some(p) = sym_root.parent() {
            let _ = fs::remove_dir_all(p);
        }
        let _ = fs::remove_dir_all(&outside);
    }

    let found = match discover_markdown_files(&dir) {
        Ok(list) => list,
        Err(e) => panic!("discover_markdown_files: {e}"),
    };
    let expected = vec![dir.join("b.md"), dir.join("sub/a.markdown")];
    assert_eq!(found, expected);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_dir_mode_lints_recursively_and_supports_json_and_sarif() {
    let bin = env!("CARGO_BIN_EXE_srx-lint");
    let clean_dir = unique_dir("dir-clean");
    if let Err(e) = fs::create_dir_all(clean_dir.join("nested")) {
        panic!("mkdir nested: {e}");
    }
    if let Err(e) = fs::write(clean_dir.join("nested/ok.md"), "Run the daemon.\n") {
        panic!("write ok.md: {e}");
    }

    let clean_out = match Command::new(bin)
        .args(["--dir"])
        .arg(&clean_dir)
        .arg("--json")
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("spawn clean --dir: {e}"),
    };
    assert_eq!(clean_out.status.code(), Some(0));

    let dirty_dir = unique_dir("dir-dirty");
    if let Err(e) = fs::create_dir_all(dirty_dir.join("nested")) {
        panic!("mkdir dirty nested: {e}");
    }
    if let Err(e) = fs::write(dirty_dir.join("nested/bad.md"), "We don't utilize it.\n") {
        panic!("write bad.md: {e}");
    }
    let sarif_out = match Command::new(bin)
        .args(["--dir"])
        .arg(&dirty_dir)
        .arg("--sarif")
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("spawn dirty --dir: {e}"),
    };
    assert_eq!(sarif_out.status.code(), Some(1));
    let sarif: serde_json::Value = match serde_json::from_slice(&sarif_out.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse sarif json: {e}"),
    };
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(
        sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["region"]["startLine"],
        1
    );

    #[cfg(unix)]
    {
        let sym_root = unique_dir("dir-sym-parent").join("link");
        if let Err(e) = std::os::unix::fs::symlink(&clean_dir, &sym_root) {
            panic!("symlink root: {e}");
        }
        let sym_out = match Command::new(bin).arg("--dir").arg(&sym_root).output() {
            Ok(o) => o,
            Err(e) => panic!("spawn symlink --dir: {e}"),
        };
        assert_eq!(sym_out.status.code(), Some(2));
        if let Some(p) = sym_root.parent() {
            let _ = fs::remove_dir_all(p);
        }
    }

    let _ = fs::remove_dir_all(&clean_dir);
    let _ = fs::remove_dir_all(&dirty_dir);
}

#[test]
fn cli_stdin_mode_lints_bounded_input_and_rejects_invalid_flag_combos() {
    let bin = env!("CARGO_BIN_EXE_srx-lint");

    // Clean stdin exits 0.
    let mut clean_child = match Command::new(bin)
        .arg("--stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => panic!("spawn clean stdin: {e}"),
    };
    if let Some(mut stdin) = clean_child.stdin.take() {
        let _ = stdin.write_all(b"Run the daemon.\n");
    }
    let clean_out = match clean_child.wait_with_output() {
        Ok(o) => o,
        Err(e) => panic!("wait clean stdin: {e}"),
    };
    assert_eq!(clean_out.status.code(), Some(0));

    // Dirty stdin with --stdin-name and --sarif exits 1 with expected URI and line.
    let mut dirty_child = match Command::new(bin)
        .args(["--stdin", "--stdin-name", "docs/sample.md", "--sarif"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => panic!("spawn dirty stdin: {e}"),
    };
    if let Some(mut stdin) = dirty_child.stdin.take() {
        let _ = stdin.write_all(b"We don't utilize it.\n");
    }
    let dirty_out = match dirty_child.wait_with_output() {
        Ok(o) => o,
        Err(e) => panic!("wait dirty stdin: {e}"),
    };
    assert_eq!(dirty_out.status.code(), Some(1));
    let sarif: serde_json::Value = match serde_json::from_slice(&dirty_out.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse stdin sarif: {e}"),
    };
    assert_eq!(
        sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "docs/sample.md"
    );
    assert_eq!(
        sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["region"]["startLine"],
        1
    );

    // Invalid flag combinations exit 2.
    for bad in [
        vec!["--stdin", "a.md"],
        vec!["--stdin", "--dir", "."],
        vec!["--stdin-name", "x.md", "a.md"],
        vec!["--self-test", "--stdin"],
        vec!["--self-test", "--dir", "."],
        vec!["--stdin", "--stdin-name", "a.md", "--stdin-name", "b.md"],
    ] {
        let out = match Command::new(bin).args(&bad).output() {
            Ok(o) => o,
            Err(e) => panic!("spawn bad {:?}: {e}", bad),
        };
        assert_eq!(out.status.code(), Some(2), "expected exit 2 for {bad:?}");
    }
}
