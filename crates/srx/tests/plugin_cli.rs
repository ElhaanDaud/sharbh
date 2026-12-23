#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx plugin` CLI subcommands and `--safe-mode`.

use std::path::PathBuf;
use std::process::Command;
use uuid::Uuid;

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-plugin-cli-{tag}-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn plugin_cli_end_to_end_and_safe_mode() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("e2e");
    let plugin_dir = base.join("lint");
    let state_dir = base.join("state");
    let foreign_dir = base.join("foreign");
    std::fs::create_dir_all(foreign_dir.join("hooks"))?;
    std::fs::write(foreign_dir.join("SKILL.md"), b"# Skill")?;
    std::fs::write(foreign_dir.join("hooks/pre.sh"), b"#!/bin/sh\necho hi")?;

    // init
    let out = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/lint",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // validate
    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        val_out.status.success(),
        "validate failed: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&val_out.stdout)?;
    let digest = val_json["bundle_cas_digest"]
        .as_str()
        .ok_or("missing bundle_cas_digest")?
        .to_owned();
    assert!(digest.starts_with("blake3:"));

    // preview
    let prev = Command::new(srx_bin())
        .args([
            "plugin",
            "preview",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(prev.status.success());

    // --safe-mode refuses install --activate
    let safe_fail = Command::new(srx_bin())
        .args([
            "--safe-mode",
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
        ])
        .output()?;
    assert!(!safe_fail.status.success());

    // install + activate
    let inst = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
            "--json",
        ])
        .output()?;
    assert!(
        inst.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&inst.stderr)
    );

    // list
    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(list.status.success());
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    assert_eq!(list_json["plugins"].as_array().map(Vec::len), Some(1));

    // approve
    let app = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "acme/lint",
            "--digest",
            &digest,
            "--repo",
            base.to_str().unwrap_or(""),
            "--surface",
            "cli",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        app.status.success(),
        "approve failed: {}",
        String::from_utf8_lossy(&app.stderr)
    );

    // explain
    let exp = Command::new(srx_bin())
        .args([
            "plugin",
            "explain",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(exp.status.success());

    // revoke
    let rev = Command::new(srx_bin())
        .args([
            "plugin",
            "revoke",
            "--kind",
            "plugin-id",
            "--value",
            "acme/lint",
            "--reason",
            "test-revoke",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rev.status.success(),
        "revoke failed: {}",
        String::from_utf8_lossy(&rev.stderr)
    );

    // remove
    let rm = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rm.status.success(),
        "remove failed: {}",
        String::from_utf8_lossy(&rm.stderr)
    );

    // hooks --list
    let hooks = Command::new(srx_bin())
        .args(["plugin", "hooks", "--list", "--json"])
        .output()?;
    assert!(hooks.status.success());

    // import --from claude --dry-run
    let imp = Command::new(srx_bin())
        .args([
            "plugin",
            "import",
            "--from",
            "claude",
            foreign_dir.to_str().unwrap_or(""),
            "--dry-run",
            "--json",
        ])
        .output()?;
    assert!(
        imp.status.success(),
        "import failed: {}",
        String::from_utf8_lossy(&imp.stderr)
    );
    let imp_json: serde_json::Value = serde_json::from_slice(&imp.stdout)?;
    assert_eq!(imp_json["imported_clean_count"].as_u64(), Some(1));
    assert_eq!(imp_json["quarantined_shell_hook_count"].as_u64(), Some(1));

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_tap_sync_age_gate_and_verify_repo() -> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_policy::hub::{
        HubSnapshotSigningKeys, HubSnapshotVersions, build_signed_hub_snapshot, mirror_locator,
    };
    use srx_proto::{
        HUB_SNAPSHOT_SCHEMA_VERSION, HubArtifactClass, HubManifest, TufRevocationMetadata,
        TufRoleDelegation, TufRootMetadata,
    };
    use std::collections::BTreeMap;

    fn key_hex(sk: &SigningKey) -> String {
        sk.verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    let base = temp_dir("tap-repo");
    let state_dir = base.join("state");
    let plugin_dir = base.join("plug");
    let repo_dir = base.join("repo");
    std::fs::create_dir_all(repo_dir.join(".srx"))?;

    // Init & validate a local plugin for age-gate and verify-repo tests.
    let init_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/check",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init_ok.status.success());
    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(val_out.status.success());
    let digest = serde_json::from_slice::<serde_json::Value>(&val_out.stdout)?["bundle_cas_digest"]
        .as_str()
        .ok_or("missing digest")?
        .to_owned();

    // 72h witness age-gate rejects recent tap install, accepts explicit --bypass-age-gate --reason.
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;
    let blocked = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "sharbh-hub",
            "--tap-first-seen-secs",
            &(now_secs - 60).to_string(),
        ])
        .output()?;
    assert!(!blocked.status.success());

    let bypassed = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "sharbh-hub",
            "--tap-first-seen-secs",
            &(now_secs - 60).to_string(),
            "--bypass-age-gate",
            "--reason",
            "incident-hotfix",
        ])
        .output()?;
    assert!(
        bypassed.status.success(),
        "bypass failed: {}",
        String::from_utf8_lossy(&bypassed.stderr)
    );

    // verify-repo rejects path: source, rejects unapproved pin, passes once approved.
    std::fs::write(
        repo_dir.join(".srx/plugins.toml"),
        format!(
            "schema_version = 1\n[[plugins]]\nid = \"acme/check\"\ndigest = \"{digest}\"\nsource = \"path:./local\"\n"
        ),
    )?;
    assert!(
        !Command::new(srx_bin())
            .args([
                "plugin",
                "verify-repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    std::fs::write(
        repo_dir.join(".srx/plugins.toml"),
        format!(
            "schema_version = 1\n[[plugins]]\nid = \"acme/check\"\ndigest = \"{digest}\"\nsource = \"https://github.com/acme/check.git#rev=deadbeef\"\n"
        ),
    )?;
    assert!(
        !Command::new(srx_bin())
            .args([
                "plugin",
                "verify-repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new(srx_bin())
            .args([
                "plugin",
                "approve",
                "acme/check",
                "--digest",
                &digest,
                "--repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    let ok_repo = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-repo",
            repo_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        ok_repo.status.success(),
        "verify-repo failed: {}",
        String::from_utf8_lossy(&ok_repo.stderr)
    );

    // Real Ed25519-signed Hub snapshot sync + list + rollback denial.
    let root_a = SigningKey::from_bytes(&[1u8; 32]);
    let root_b = SigningKey::from_bytes(&[2u8; 32]);
    let ts_sk = SigningKey::from_bytes(&[3u8; 32]);
    let snap_sk = SigningKey::from_bytes(&[4u8; 32]);
    let rev_sk = SigningKey::from_bytes(&[5u8; 32]);
    let skills_sk = SigningKey::from_bytes(&[6u8; 32]);
    let mut keys = BTreeMap::new();
    keys.insert("root-a".to_owned(), key_hex(&root_a));
    keys.insert("root-b".to_owned(), key_hex(&root_b));
    keys.insert("ts-1".to_owned(), key_hex(&ts_sk));
    keys.insert("snap-1".to_owned(), key_hex(&snap_sk));
    keys.insert("rev-1".to_owned(), key_hex(&rev_sk));
    keys.insert("skills-1".to_owned(), key_hex(&skills_sk));
    let mut targets = BTreeMap::new();
    targets.insert(
        HubArtifactClass::Skill,
        TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["skills-1".to_owned()],
        },
    );
    let root = TufRootMetadata {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        version: 1,
        expires_utc_secs: 2_000_000_000,
        keys,
        root: TufRoleDelegation {
            threshold: 2,
            key_ids: vec!["root-a".to_owned(), "root-b".to_owned()],
        },
        timestamp: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["ts-1".to_owned()],
        },
        snapshot: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["snap-1".to_owned()],
        },
        revocation: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["rev-1".to_owned()],
        },
        targets,
    };
    let manifest = HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "skills/demo".to_owned(),
        class: HubArtifactClass::Skill,
        version: "1.0.0".to_owned(),
        license_spdx: "MIT".to_owned(),
        sha256: "aa".repeat(32),
        byte_size: 16,
        chunk_size: 0,
        chunk_sha256s: vec![],
        mirrors: vec![mirror_locator(
            "https://hub.sharbh.dev/skills/demo.tar",
            None,
            "r2",
        )],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: None,
    };
    let mut targets_versions = BTreeMap::new();
    targets_versions.insert(HubArtifactClass::Skill, 1);
    let mut target_signing = BTreeMap::new();
    target_signing.insert(HubArtifactClass::Skill, vec![("skills-1", &skills_sk)]);
    let signing_keys = HubSnapshotSigningKeys {
        root: vec![("root-a", &root_a), ("root-b", &root_b)],
        timestamp: vec![("ts-1", &ts_sk)],
        snapshot: vec![("snap-1", &snap_sk)],
        revocation: vec![("rev-1", &rev_sk)],
        targets: target_signing,
    };
    let snap_v2 = build_signed_hub_snapshot(
        &root,
        &TufRevocationMetadata {
            epoch: 2,
            expires_utc_secs: 2_000_000_000,
            revoked_key_ids: vec!["old-key".to_owned()],
            revoked_manifest_sha256s: vec![],
        },
        std::slice::from_ref(&manifest),
        &HubSnapshotVersions {
            generated_utc_secs: 1_700_000_000,
            timestamp_version: 2,
            snapshot_version: 2,
            expires_utc_secs: 2_000_000_000,
            targets_versions: targets_versions.clone(),
        },
        &signing_keys,
    )?;
    let snap_v1 = build_signed_hub_snapshot(
        &root,
        &TufRevocationMetadata {
            epoch: 1,
            expires_utc_secs: 2_000_000_000,
            revoked_key_ids: vec![],
            revoked_manifest_sha256s: vec![],
        },
        &[manifest],
        &HubSnapshotVersions {
            generated_utc_secs: 1_700_000_000,
            timestamp_version: 1,
            snapshot_version: 1,
            expires_utc_secs: 2_000_000_000,
            targets_versions,
        },
        &signing_keys,
    )?;
    let root_path = base.join("root.json");
    let snap2_path = base.join("snap2.json");
    let snap1_path = base.join("snap1.json");
    std::fs::write(&root_path, serde_json::to_vec(&root)?)?;
    std::fs::write(&snap2_path, serde_json::to_vec(&snap_v2)?)?;
    std::fs::write(&snap1_path, serde_json::to_vec(&snap_v1)?)?;

    let sync_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "sync",
            "--tap-id",
            "sharbh-hub",
            "--snapshot",
            snap2_path.to_str().unwrap_or(""),
            "--root",
            root_path.to_str().unwrap_or(""),
            "--now-utc",
            "1800000000",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        sync_ok.status.success(),
        "tap sync failed: {}",
        String::from_utf8_lossy(&sync_ok.stderr)
    );
    let list_taps = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(list_taps.status.success());
    let taps_json: serde_json::Value = serde_json::from_slice(&list_taps.stdout)?;
    assert_eq!(taps_json["taps"][0]["crl_epoch"].as_u64(), Some(2));

    // Replaying older epoch=1 snapshot must fail closed.
    let rollback = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "sync",
            "--tap-id",
            "sharbh-hub",
            "--snapshot",
            snap1_path.to_str().unwrap_or(""),
            "--root",
            root_path.to_str().unwrap_or(""),
            "--now-utc",
            "1800000000",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!rollback.status.success());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_via_daemon_fails_closed_when_offline() -> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("via-daemon-offline");
    let out = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--via-daemon",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!out.status.success());
    assert!(!state_dir.join("srx-kernel.db").exists());
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}
