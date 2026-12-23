//! Wave 2 Zed CLI open/diff/wait/add/new/stdin/SSH tests (`FF-165`).

use std::io::Write;
use std::process::{Command, Stdio};

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

#[test]
fn parses_path_line_col_diff_wait_add_new_and_ssh() -> Result<(), Box<dyn std::error::Error>> {
    let out = Command::new(srx_bin())
        .args([
            "--output-format",
            "json",
            "--wait",
            "--new",
            "--diff",
            "a.rs",
            "b.rs",
            "src/main.rs:42:7",
            "ssh://alice@dev.example.com:2222/srv/repo",
        ])
        .output()?;
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(json["wait"], true);
    assert_eq!(json["new_window"], true);
    assert_eq!(json["targets"][0]["kind"], "local_file");
    assert_eq!(json["targets"][0]["path"], "src/main.rs");
    assert_eq!(json["targets"][0]["line"], 42);
    assert_eq!(json["targets"][0]["col"], 7);
    assert_eq!(json["targets"][1]["kind"], "ssh_remote");
    assert_eq!(json["targets"][1]["user"], "alice");
    assert_eq!(json["targets"][1]["host"], "dev.example.com");
    assert_eq!(json["targets"][1]["port"], 2222);
    assert_eq!(json["diff_pair"][0]["path"], "a.rs");
    assert_eq!(json["diff_pair"][1]["path"], "b.rs");

    // Stdin `-`
    let mut child = Command::new(srx_bin())
        .args(["--output-format", "json", "--add", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(b"fn main() {}\n")?;
    }
    let stdin_out = child.wait_with_output()?;
    assert!(stdin_out.status.success());
    let sj: serde_json::Value = serde_json::from_slice(&stdin_out.stdout)?;
    assert_eq!(sj["add_to_window"], true);
    assert_eq!(sj["stdin_bytes"], 13);
    Ok(())
}

#[test]
fn rejects_unsafe_ssh_uris_and_conflicting_flags() -> Result<(), Box<dyn std::error::Error>> {
    for bad in [
        "ssh://-oProxyCommand=id/tmp",
        "ssh://host;id/tmp",
        "ssh://user@host\u{202E}/repo",
        "ssh://host:0/repo",
    ] {
        let out = Command::new(srx_bin()).args([bad]).output()?;
        assert_eq!(out.status.code(), Some(2), "expected exit 2 for `{bad}`");
    }
    let conflict = Command::new(srx_bin())
        .args(["--add", "--new", "a.rs"])
        .output()?;
    assert_eq!(conflict.status.code(), Some(2));
    Ok(())
}
