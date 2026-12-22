//! Security hardening regression tests for `srx-mcp` stdio, read-only SQL, and schema guards.

use srx_mcp::{
    McpServerSpec, ReadOnlyDbGuard, compute_tool_fingerprint, verify_pinned_stdio_binary,
};
use srx_proto::{ActionRisk, ContentDigest};

#[test]
fn read_only_db_guard_blocks_tagged_dollar_quoting_control_and_bidi() {
    let bad_queries = [
        "SELECT $tag$DROP TABLE users$tag$",
        "SELECT $$SELECT 1$$",
        "SELECT 1\x07 FROM information_schema.tables",
        "SELECT '\u{202E}' FROM information_schema.tables",
    ];
    for sql in bad_queries {
        assert!(
            ReadOnlyDbGuard::validate_read_only_sql(sql).is_err(),
            "expected read-only SQL guard to reject: {sql:?}"
        );
    }

    assert!(
        ReadOnlyDbGuard::validate_read_only_sql(
            "SELECT table_name FROM information_schema.tables WHERE table_schema = $1"
        )
        .is_ok()
    );
}

#[test]
fn verify_pinned_stdio_binary_rejects_zero_digest_and_symlink() {
    let zero_path = std::env::temp_dir().join("srx-mcp-zero-digest.bin");
    let zero_spec = McpServerSpec {
        server_id: "zero-pin".to_owned(),
        binary_path: zero_path.to_string_lossy().into_owned(),
        expected_sha256: Some(ContentDigest([0u8; 32])),
        args: Vec::new(),
        env_allowlist: Vec::new(),
    };
    assert!(verify_pinned_stdio_binary(&zero_spec).is_err());

    #[cfg(unix)]
    {
        use sha2::{Digest, Sha256};
        use std::fs;
        use std::os::unix::fs::{PermissionsExt, symlink};
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};

        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "srx-mcp-harden-{}-{nanos}-{seq}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir dir: {e}"));

        let real_bin = dir.join("real-mcp-bin");
        let payload = b"#!/bin/sh\nexit 0\n";
        fs::write(&real_bin, payload).unwrap_or_else(|e| panic!("write bin: {e}"));
        fs::set_permissions(&real_bin, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod bin: {e}"));

        let link_bin = dir.join("link-mcp-bin");
        symlink(&real_bin, &link_bin).unwrap_or_else(|e| panic!("symlink bin: {e}"));

        let digest_bytes: [u8; 32] = Sha256::digest(payload).into();
        let sym_spec = McpServerSpec {
            server_id: "sym-pin".to_owned(),
            binary_path: link_bin.to_string_lossy().into_owned(),
            expected_sha256: Some(ContentDigest(digest_bytes)),
            args: Vec::new(),
            env_allowlist: Vec::new(),
        };
        assert!(verify_pinned_stdio_binary(&sym_spec).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn tool_fingerprint_handles_deeply_nested_schema_without_stack_overflow() {
    let depth = 100usize;
    let mut schema = String::with_capacity(depth * 8);
    for _ in 0..depth {
        schema.push_str(r#"{"a":"#);
    }
    schema.push('1');
    for _ in 0..depth {
        schema.push('}');
    }
    let fp = compute_tool_fingerprint(
        "srv",
        "tool",
        "nested schema",
        &schema,
        ActionRisk::ReadOnly,
    );
    assert_ne!(fp.0, [0u8; 32]);
}
