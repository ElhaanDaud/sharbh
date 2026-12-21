#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_index::{
    SqliteSearchIndex, is_excluded_index_path, parse_external_conversation_bytes,
    validate_external_import_path,
};
use srx_onnx::OfflineEmbedder;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-index-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn open_enforces_0600_and_rejects_symlinks_and_sidecars() {
    let dir = temp_dir("db-open");
    let db_path = dir.join("srx-index.db");
    let idx = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    drop(idx);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta =
            std::fs::symlink_metadata(&db_path).unwrap_or_else(|e| panic!("stat db failed: {e}"));
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);

        let victim = dir.join("victim.txt");
        std::fs::write(&victim, "keep").unwrap_or_else(|e| panic!("write victim: {e}"));

        let sym_db = dir.join("sym.db");
        std::os::unix::fs::symlink(&victim, &sym_db).unwrap_or_else(|e| panic!("symlink db: {e}"));
        assert!(
            SqliteSearchIndex::open(&sym_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );

        let wal_db = dir.join("wal-attack.db");
        let wal_link = dir.join("wal-attack.db-wal");
        std::os::unix::fs::symlink(&victim, &wal_link)
            .unwrap_or_else(|e| panic!("symlink wal: {e}"));
        assert!(
            SqliteSearchIndex::open(&wal_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );

        let jrn_db = dir.join("jrn-attack.db");
        let jrn_link = dir.join("jrn-attack.db-journal");
        std::os::unix::fs::symlink(&victim, &jrn_link)
            .unwrap_or_else(|e| panic!("symlink journal: {e}"));
        assert!(
            SqliteSearchIndex::open(&jrn_db, Arc::new(OfflineEmbedder::unavailable())).is_err()
        );
    }

    let bidi_path = dir.join("bad\u{202E}db");
    assert!(SqliteSearchIndex::open(&bidi_path, Arc::new(OfflineEmbedder::unavailable())).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gitignore_loader_ignores_symlinked_gitignore() {
    let dir = temp_dir("gitignore-sym");
    let secret_target = dir.join("outside.txt");
    std::fs::write(&secret_target, "*.rs\n").unwrap_or_else(|e| panic!("write target: {e}"));

    #[cfg(unix)]
    {
        use srx_index::GitignoreMatcher;
        let gi = dir.join(".gitignore");
        std::os::unix::fs::symlink(&secret_target, &gi)
            .unwrap_or_else(|e| panic!("symlink .gitignore: {e}"));
        let matcher = GitignoreMatcher::load_root_gitignore(&dir);
        assert!(!matcher.is_ignored("src/main.rs", false));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn excluded_index_paths_block_expanded_sensitive_files() {
    for path in [
        ".srx/config.toml",
        ".SRX/state.db",
        ".ssh/id_dsa",
        ".aws/credentials",
        ".gnupg/secring.gpg",
        ".pgpass",
        ".git-credentials",
        ".my.cnf",
        ".vault-token",
        ".htpasswd",
        ".pip.conf",
        ".mcp.json",
        "_netrc",
        "authorized_keys",
        "master.key",
        "terraform.tfstate",
        "shadow",
        "cert.p8",
        "key.jwk",
        "app.keystore",
        "secrets.yaml",
        "secrets",
    ] {
        assert!(
            is_excluded_index_path(path),
            "expected path to be excluded: {path}"
        );
    }
    assert!(!is_excluded_index_path("src/main.rs"));
    assert!(!is_excluded_index_path("docs/guide.md"));
}

#[test]
fn vault_guards_reject_bidi_and_expanded_sensitive_paths() {
    let dir = temp_dir("vault-harden");
    let ssh_dir = dir.join(".ssh");
    std::fs::create_dir_all(&ssh_dir).unwrap_or_else(|e| panic!("mkdir .ssh: {e}"));
    let ssh_note = ssh_dir.join("note.md");
    std::fs::write(&ssh_note, "hello").unwrap_or_else(|e| panic!("write note: {e}"));
    assert!(validate_external_import_path(&ssh_note).is_err());

    let master_key = dir.join("master.key");
    std::fs::write(&master_key, "secret").unwrap_or_else(|e| panic!("write master.key: {e}"));
    assert!(validate_external_import_path(&master_key).is_err());

    let p8_file = dir.join("apple.p8");
    std::fs::write(&p8_file, "secret").unwrap_or_else(|e| panic!("write apple.p8: {e}"));
    assert!(validate_external_import_path(&p8_file).is_err());

    let bidi_file = dir.join("chat\u{202E}txt.md");
    std::fs::write(&bidi_file, "hello").unwrap_or_else(|e| panic!("write bidi: {e}"));
    assert!(validate_external_import_path(&bidi_file).is_err());

    let payload = b"# Turn\nhello world\n";
    assert!(parse_external_conversation_bytes("claude\u{202E}", "sess-1", payload, 1).is_err());
    assert!(parse_external_conversation_bytes("claude", "sess\u{2066}-1", payload, 1).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}
