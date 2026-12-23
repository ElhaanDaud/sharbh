use ed25519_dalek::SigningKey;
use srx_policy::hub::{
    HubSnapshotSigningKeys, HubSnapshotVersions, HubTrustError, HubVerifyOptions,
    authorize_user_pinned_weight, build_signed_hub_snapshot, decode_base64_bounded,
    is_allowed_hub_spdx, mirror_locator, sha256_hex_lower, sign_dsse_envelope,
    verify_static_hub_snapshot,
};
use srx_proto::{
    HUB_DSSE_MANIFEST_PAYLOAD_TYPE, HUB_DSSE_REVOCATION_PAYLOAD_TYPE, HUB_DSSE_ROOT_PAYLOAD_TYPE,
    HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE, HUB_DSSE_TARGETS_PAYLOAD_TYPE, HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
    HUB_MAX_SNAPSHOT_BYTES, HUB_SNAPSHOT_SCHEMA_VERSION, HUB_WEIGHT_CHUNK_BYTES, HubArtifactClass,
    HubManifest, HubTargetDigest, HubTrustTier, TrustRank, TufClientState, TufRevocationMetadata,
    TufRoleDelegation, TufRootMetadata, TufSnapshotMetadata, TufTargetFileMeta, TufTargetsMetadata,
    TufTimestampMetadata, UserPinnedWeightRequest,
};
use std::collections::BTreeMap;

fn key_hex(sk: &SigningKey) -> String {
    let bytes = sk.verifying_key().to_bytes();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

struct TestPki {
    root_a: SigningKey,
    root_b: SigningKey,
    root_c: SigningKey,
    ts: SigningKey,
    snap: SigningKey,
    rev: SigningKey,
    weights: SigningKey,
    cedar: SigningKey,
    themes: SigningKey,
    skills: SigningKey,
    wasi: SigningKey,
}

impl TestPki {
    fn new() -> Self {
        Self {
            root_a: SigningKey::from_bytes(&[1u8; 32]),
            root_b: SigningKey::from_bytes(&[2u8; 32]),
            root_c: SigningKey::from_bytes(&[3u8; 32]),
            ts: SigningKey::from_bytes(&[4u8; 32]),
            snap: SigningKey::from_bytes(&[5u8; 32]),
            rev: SigningKey::from_bytes(&[6u8; 32]),
            weights: SigningKey::from_bytes(&[7u8; 32]),
            cedar: SigningKey::from_bytes(&[8u8; 32]),
            themes: SigningKey::from_bytes(&[9u8; 32]),
            skills: SigningKey::from_bytes(&[10u8; 32]),
            wasi: SigningKey::from_bytes(&[11u8; 32]),
        }
    }

    fn root(&self, version: u64, expires_utc_secs: i64) -> TufRootMetadata {
        let mut keys = BTreeMap::new();
        keys.insert("root-a".to_owned(), key_hex(&self.root_a));
        keys.insert("root-b".to_owned(), key_hex(&self.root_b));
        keys.insert("root-c".to_owned(), key_hex(&self.root_c));
        keys.insert("ts-1".to_owned(), key_hex(&self.ts));
        keys.insert("snap-1".to_owned(), key_hex(&self.snap));
        keys.insert("rev-1".to_owned(), key_hex(&self.rev));
        keys.insert("weights-1".to_owned(), key_hex(&self.weights));
        keys.insert("cedar-1".to_owned(), key_hex(&self.cedar));
        keys.insert("themes-1".to_owned(), key_hex(&self.themes));
        keys.insert("skills-1".to_owned(), key_hex(&self.skills));
        keys.insert("wasi-1".to_owned(), key_hex(&self.wasi));

        let mut targets = BTreeMap::new();
        targets.insert(
            HubArtifactClass::ModelWeight,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["weights-1".to_owned()],
            },
        );
        targets.insert(
            HubArtifactClass::CedarPolicyPack,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["cedar-1".to_owned()],
            },
        );
        targets.insert(
            HubArtifactClass::Theme,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["themes-1".to_owned()],
            },
        );
        targets.insert(
            HubArtifactClass::Skill,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["skills-1".to_owned()],
            },
        );
        targets.insert(
            HubArtifactClass::WasiPlugin,
            TufRoleDelegation {
                threshold: 1,
                key_ids: vec!["wasi-1".to_owned()],
            },
        );

        TufRootMetadata {
            schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
            version,
            expires_utc_secs,
            keys,
            root: TufRoleDelegation {
                threshold: 2,
                key_ids: vec![
                    "root-a".to_owned(),
                    "root-b".to_owned(),
                    "root-c".to_owned(),
                ],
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
        }
    }

    fn signing_keys(&self) -> HubSnapshotSigningKeys<'_> {
        let mut targets = BTreeMap::new();
        targets.insert(
            HubArtifactClass::ModelWeight,
            vec![("weights-1", &self.weights)],
        );
        targets.insert(
            HubArtifactClass::CedarPolicyPack,
            vec![("cedar-1", &self.cedar)],
        );
        targets.insert(HubArtifactClass::Theme, vec![("themes-1", &self.themes)]);
        targets.insert(HubArtifactClass::Skill, vec![("skills-1", &self.skills)]);
        targets.insert(HubArtifactClass::WasiPlugin, vec![("wasi-1", &self.wasi)]);
        HubSnapshotSigningKeys {
            root: vec![("root-a", &self.root_a), ("root-b", &self.root_b)],
            timestamp: vec![("ts-1", &self.ts)],
            snapshot: vec![("snap-1", &self.snap)],
            revocation: vec![("rev-1", &self.rev)],
            targets,
        }
    }
}

fn sample_weight_manifest() -> HubManifest {
    let chunk0 = sha256_hex_lower(b"chunk-zero");
    let chunk1 = sha256_hex_lower(b"chunk-one");
    let commit = "a".repeat(40);
    HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "weights/qwen3-coder-q4".to_owned(),
        class: HubArtifactClass::ModelWeight,
        version: "1.0.0".to_owned(),
        license_spdx: "CC-BY-4.0".to_owned(),
        sha256: sha256_hex_lower(b"full-weight-bytes"),
        byte_size: u64::from(HUB_WEIGHT_CHUNK_BYTES) + 128,
        chunk_size: HUB_WEIGHT_CHUNK_BYTES,
        chunk_sha256s: vec![chunk0, chunk1],
        mirrors: vec![mirror_locator(
            "https://huggingface.co/org/repo/resolve/aaaaaaaa/model.gguf",
            Some(&commit),
            "hf-weights",
        )],
        canonical_chat_template: Some("canonical-sharbh".to_owned()),
        is_blind_holdout: false,
        wasi_capability_proof: None,
    }
}

fn sample_cedar_manifest() -> HubManifest {
    HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "policies-cedar/strict-airgap".to_owned(),
        class: HubArtifactClass::CedarPolicyPack,
        version: "1.0.0".to_owned(),
        license_spdx: "MIT".to_owned(),
        sha256: sha256_hex_lower(b"cedar-pack"),
        byte_size: 2048,
        chunk_size: 0,
        chunk_sha256s: vec![],
        mirrors: vec![mirror_locator(
            "https://hub.sharbh.dev/policies-cedar/strict-airgap.tar",
            None,
            "r2",
        )],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: None,
    }
}

fn versions(ts: u64, snap: u64, expires: i64) -> HubSnapshotVersions {
    let mut targets_versions = BTreeMap::new();
    targets_versions.insert(HubArtifactClass::ModelWeight, 1);
    targets_versions.insert(HubArtifactClass::CedarPolicyPack, 1);
    targets_versions.insert(HubArtifactClass::Theme, 1);
    targets_versions.insert(HubArtifactClass::Skill, 1);
    targets_versions.insert(HubArtifactClass::WasiPlugin, 1);
    HubSnapshotVersions {
        generated_utc_secs: 1_700_000_000,
        expires_utc_secs: expires,
        timestamp_version: ts,
        snapshot_version: snap,
        targets_versions,
    }
}

#[test]
fn hub_snapshot_happy_path_rotation_and_rollback_guards() {
    let pki = TestPki::new();
    let root_v1 = pki.root(1, 2_000_000_000);
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let manifests = vec![sample_weight_manifest(), sample_cedar_manifest()];
    let snap = build_signed_hub_snapshot(
        &root_v1,
        &rev,
        &manifests,
        &versions(2, 2, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build snapshot: {e}"));
    let json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("json: {e}"));
    let verified = verify_static_hub_snapshot(
        &json,
        &root_v1,
        &TufClientState::default(),
        1_800_000_000,
        HubVerifyOptions::default(),
    )
    .unwrap_or_else(|e| panic!("verify snapshot: {e}"));
    assert_eq!(verified.manifests.len(), 2);
    assert_eq!(verified.next_client_state.timestamp_version, 2);

    // Rollback rejected when incoming timestamp version is lower than local state.
    let older = build_signed_hub_snapshot(
        &root_v1,
        &rev,
        &manifests,
        &versions(1, 2, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build older: {e}"));
    let older_json = serde_json::to_vec(&older).unwrap_or_else(|e| panic!("json: {e}"));
    let err = verify_static_hub_snapshot(
        &older_json,
        &root_v1,
        &verified.next_client_state,
        1_800_000_000,
        HubVerifyOptions::default(),
    );
    assert!(matches!(err, Err(HubTrustError::RollbackDetected { .. })));

    // Expired metadata rejected (freeze attack).
    let expired = verify_static_hub_snapshot(
        &json,
        &root_v1,
        &TufClientState::default(),
        2_000_000_001,
        HubVerifyOptions::default(),
    );
    assert!(matches!(
        expired,
        Err(HubTrustError::MetadataExpired { .. })
    ));

    // Root rotation v1 -> v2 signed by threshold 2-of-3 succeeds.
    let root_v2 = pki.root(2, 2_100_000_000);
    let rotated = build_signed_hub_snapshot(
        &root_v2,
        &rev,
        &manifests,
        &versions(3, 3, 2_100_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build rotated: {e}"));
    let rotated_json = serde_json::to_vec(&rotated).unwrap_or_else(|e| panic!("json: {e}"));
    let ok_rot = verify_static_hub_snapshot(
        &rotated_json,
        &root_v1,
        &verified.next_client_state,
        1_800_000_000,
        HubVerifyOptions::default(),
    )
    .unwrap_or_else(|e| panic!("verify rotated: {e}"));
    assert_eq!(ok_rot.root.version, 2);
}

#[test]
fn hub_rejects_cross_class_revocation_spdx_holdout_wasi_and_size_violations() {
    let pki = TestPki::new();
    let root = pki.root(1, 2_000_000_000);
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let cedar = sample_cedar_manifest();
    let mut snap = build_signed_hub_snapshot(
        &root,
        &rev,
        std::slice::from_ref(&cedar),
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build snap: {e}"));

    // Cross-class escalation: sign Cedar policy pack with Theme key.
    let cedar_bytes = serde_json::to_vec(&cedar).unwrap_or_else(|e| panic!("json: {e}"));
    let evil_env = sign_dsse_envelope(
        HUB_DSSE_MANIFEST_PAYLOAD_TYPE,
        &cedar_bytes,
        &[("themes-1", &pki.themes)],
    )
    .unwrap_or_else(|e| panic!("sign evil: {e}"));
    snap.manifest_envelopes.insert(cedar.id.clone(), evil_env);
    let evil_json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &evil_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::CrossClassKeyViolation { .. })
    ));

    // Revoked target key rejected.
    let rev_key = TufRevocationMetadata {
        epoch: 2,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec!["cedar-1".to_owned()],
        revoked_manifest_sha256s: vec![],
    };
    let rev_key_snap = build_signed_hub_snapshot(
        &root,
        &rev_key,
        std::slice::from_ref(&cedar),
        &versions(2, 2, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build rev_key: {e}"));
    let rev_key_json = serde_json::to_vec(&rev_key_snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &rev_key_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::KeyRevoked { .. })
    ));

    // Revoked manifest digest rejected.
    let rev_man = TufRevocationMetadata {
        epoch: 2,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![cedar.sha256.clone()],
    };
    let rev_man_snap = build_signed_hub_snapshot(
        &root,
        &rev_man,
        std::slice::from_ref(&cedar),
        &versions(2, 2, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build rev_man: {e}"));
    let rev_man_json = serde_json::to_vec(&rev_man_snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &rev_man_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::ManifestRevoked { .. })
    ));

    // SPDX allowlist checks: CC-BY-4.0 only on ModelWeight; copyleft/source-available denied.
    assert!(is_allowed_hub_spdx(
        "CC-BY-4.0",
        HubArtifactClass::ModelWeight
    ));
    assert!(!is_allowed_hub_spdx("CC-BY-4.0", HubArtifactClass::Skill));
    assert!(!is_allowed_hub_spdx(
        "GPL-3.0",
        HubArtifactClass::ModelWeight
    ));
    assert!(!is_allowed_hub_spdx("BSL-1.1", HubArtifactClass::Skill));

    // Blind holdout forbidden.
    let mut holdout = cedar.clone();
    holdout.is_blind_holdout = true;
    let holdout_snap = build_signed_hub_snapshot(
        &root,
        &rev,
        &[holdout],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build holdout: {e}"));
    let holdout_json = serde_json::to_vec(&holdout_snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &holdout_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::BlindHoldoutForbidden { .. })
    ));

    // WASI 0.3 plugin rejected until v0.4.0 opt-in.
    let wasi = HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "plugins-wasi/demo".to_owned(),
        class: HubArtifactClass::WasiPlugin,
        version: "0.1.0".to_owned(),
        license_spdx: "MIT".to_owned(),
        sha256: sha256_hex_lower(b"wasi"),
        byte_size: 4096,
        chunk_size: 0,
        chunk_sha256s: vec![],
        mirrors: vec![mirror_locator(
            "https://hub.sharbh.dev/plugins-wasi/demo.wasm",
            None,
            "r2",
        )],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: None,
    };
    let wasi_snap = build_signed_hub_snapshot(
        &root,
        &rev,
        &[wasi],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build wasi: {e}"));
    let wasi_json = serde_json::to_vec(&wasi_snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &wasi_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::WasiPluginNotYetEnabled { .. })
    ));

    // Prefix mismatch rejected.
    let mut bad_prefix = cedar;
    bad_prefix.id = "themes/sneaky".to_owned();
    let bad_prefix_snap = build_signed_hub_snapshot(
        &root,
        &rev,
        &[bad_prefix],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build bad_prefix: {e}"));
    let bad_prefix_json =
        serde_json::to_vec(&bad_prefix_snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &bad_prefix_json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::DelegationPrefixViolation { .. })
    ));

    // Snapshot > 2 MiB rejected before parsing.
    let oversized = vec![b' '; HUB_MAX_SNAPSHOT_BYTES + 1];
    assert!(matches!(
        verify_static_hub_snapshot(
            &oversized,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::SnapshotTooLarge { .. })
    ));
}

#[test]
fn hub_user_pinned_weight_trust_lattice() {
    let valid_req = UserPinnedWeightRequest {
        mirror_url: "https://huggingface.co/org/repo/resolve/bbbbbbbb/model.gguf".to_owned(),
        commit_oid: "b".repeat(40),
        expected_sha256: "c".repeat(64),
        expected_bytes: 1024,
        license_spdx: "Apache-2.0".to_owned(),
    };
    let tier = authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &valid_req, false)
        .unwrap_or_else(|e| panic!("expected UserPinned: {e}"));
    assert_eq!(tier, HubTrustTier::UserPinned);
    assert_eq!(tier.to_policy_trust_rank(), TrustRank::RepoUnverified);

    // Non-weight classes denied.
    assert!(matches!(
        authorize_user_pinned_weight(HubArtifactClass::Skill, &valid_req, false),
        Err(HubTrustError::UserPinnedRequiresModelWeight)
    ));
    assert!(matches!(
        authorize_user_pinned_weight(HubArtifactClass::CedarPolicyPack, &valid_req, false),
        Err(HubTrustError::UserPinnedRequiresModelWeight)
    ));
    // OrgMdm denied.
    assert!(matches!(
        authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &valid_req, true),
        Err(HubTrustError::UserPinnedBlockedByOrgMdm)
    ));
    // Floating commit OID denied.
    let mut floating = valid_req.clone();
    floating.commit_oid = "main".to_owned();
    assert!(matches!(
        authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &floating, false),
        Err(HubTrustError::InvalidCommitOid { .. })
    ));
    // Pickle / .bin weight format denied.
    let mut pickle = valid_req;
    pickle.mirror_url =
        "https://huggingface.co/org/repo/resolve/bbbbbbbb/pytorch_model.bin".to_owned();
    assert!(matches!(
        authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &pickle, false),
        Err(HubTrustError::UnsafeArtifactFormat { .. })
    ));
}

#[test]
fn hub_phase4_wasi_plugin_manifests_and_cedar_capability_proofs() {
    use srx_policy::hub::verify_wasi_plugin_capability_proof;
    use srx_proto::WasiCapabilityProof;
    use std::collections::BTreeSet;

    let pki = TestPki::new();
    let root = pki.root(1, 2_000_000_000);
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let cedar_src = "permit(principal, action, resource);";
    let valid_wasi = HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "plugins-wasi/fmt-check".to_owned(),
        class: HubArtifactClass::WasiPlugin,
        version: "0.4.0".to_owned(),
        license_spdx: "Apache-2.0".to_owned(),
        sha256: sha256_hex_lower(b"wasi-module"),
        byte_size: 4096,
        chunk_size: 0,
        chunk_sha256s: vec![],
        mirrors: vec![mirror_locator(
            "https://hub.sharbh.dev/objects/plugins-wasi/fmt-check.wasm",
            None,
            "r2",
        )],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: Some(WasiCapabilityProof {
            wit_world: "sharbh:core/tool-host@1.0.0".to_owned(),
            declared_capabilities: vec!["blob_read".to_owned(), "tool_invoke:fmt.check".to_owned()],
            cedar_policy_sha256: sha256_hex_lower(cedar_src.as_bytes()),
            max_fuel_budget: 250_000,
            max_linear_memory_bytes: 32 * 1024 * 1024,
            max_wall_timeout_ms: 10_000,
            max_table_elements: 1_024,
        }),
    };

    // 1. Snapshot verifies when allow_wasi_plugins = true and proof is valid.
    let snap = build_signed_hub_snapshot(
        &root,
        &rev,
        std::slice::from_ref(&valid_wasi),
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build wasi: {e}"));
    let json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &json,
            &root,
            &TufClientState::default(),
            1_800_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::WasiPluginNotYetEnabled { .. })
    ));
    let verified = verify_static_hub_snapshot(
        &json,
        &root,
        &TufClientState::default(),
        1_800_000_000,
        HubVerifyOptions {
            allow_wasi_plugins: true,
        },
    )
    .unwrap_or_else(|e| panic!("verify wasi ok: {e}"));
    assert_eq!(verified.manifests.len(), 1);

    // 2. Cedar capability proof check passes with exact hash + allowed capability subset.
    let allowed: BTreeSet<String> = ["blob_read", "tool_invoke:fmt.check"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(verify_wasi_plugin_capability_proof(&valid_wasi, cedar_src, &allowed).is_ok());
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&valid_wasi, "permit(principal, action);", &allowed),
        Err(HubTrustError::DigestMismatch { .. })
    ));
    let narrow: BTreeSet<String> = ["blob_read"].into_iter().map(str::to_owned).collect();
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&valid_wasi, cedar_src, &narrow),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));

    // 3. Invalid Cedar syntax rejected even when SHA-256 matches.
    let bad_cedar = "not valid cedar {{{";
    let mut bad_cedar_wasi = valid_wasi.clone();
    if let Some(ref mut p) = bad_cedar_wasi.wasi_capability_proof {
        p.cedar_policy_sha256 = sha256_hex_lower(bad_cedar.as_bytes());
    }
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&bad_cedar_wasi, bad_cedar, &allowed),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));

    // 4. Missing proof, wildcard capability, non-.wasm URL, and oversized fuel rejected.
    let mut no_proof = valid_wasi.clone();
    no_proof.wasi_capability_proof = None;
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&no_proof, cedar_src, &allowed),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));

    let mut wildcard = valid_wasi.clone();
    if let Some(ref mut p) = wildcard.wasi_capability_proof {
        p.declared_capabilities = vec!["tool_invoke:*".to_owned()];
    }
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&wildcard, cedar_src, &allowed),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));

    let mut bad_ext = valid_wasi.clone();
    bad_ext.mirrors = vec![mirror_locator(
        "https://hub.sharbh.dev/objects/plugins-wasi/fmt-check.tar",
        None,
        "r2",
    )];
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&bad_ext, cedar_src, &allowed),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));

    let mut huge_fuel = valid_wasi;
    if let Some(ref mut p) = huge_fuel.wasi_capability_proof {
        p.max_fuel_budget = u64::MAX;
    }
    assert!(matches!(
        verify_wasi_plugin_capability_proof(&huge_fuel, cedar_src, &allowed),
        Err(HubTrustError::InvalidWasiCapabilityProof { .. })
    ));
}

#[test]
fn hub_rejects_weak_ed25519_keys_same_version_root_mutation_and_malformed_mirror_urls() {
    let pki = TestPki::new();
    let root_v1 = pki.root(1, 2_000_000_000);
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: Vec::new(),
        revoked_manifest_sha256s: Vec::new(),
    };
    let manifests = vec![sample_weight_manifest()];

    // All-zero and small-order (identity point [1, 0, ...]) Ed25519 keys rejected.
    let mut zero_root = root_v1.clone();
    zero_root
        .keys
        .insert("weak-zero".to_owned(), "00".repeat(32));
    let zero_snap = build_signed_hub_snapshot(
        &root_v1,
        &rev,
        &manifests,
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build snapshot: {e}"));
    let zero_json =
        serde_json::to_vec(&zero_snap).unwrap_or_else(|e| panic!("serialize snapshot: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &zero_json,
            &zero_root,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::SignatureInvalid { .. })
    ));

    let mut small_order_bytes = [0u8; 32];
    small_order_bytes[0] = 1;
    let small_order_hex: String = small_order_bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut weak_root = root_v1.clone();
    weak_root
        .keys
        .insert("weak-torsion".to_owned(), small_order_hex);
    assert!(matches!(
        verify_static_hub_snapshot(
            &zero_json,
            &weak_root,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::SignatureInvalid { .. })
    ));

    // Version 0 root rejected.
    let v0_root = pki.root(0, 2_000_000_000);
    assert!(matches!(
        verify_static_hub_snapshot(
            &zero_json,
            &v0_root,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::InvalidEncoding { .. })
    ));

    // Same-version TUF root mutation (signed by pinned root keys with altered delegation) rejected.
    let mut mutated_root = root_v1.clone();
    mutated_root.expires_utc_secs = 2_050_000_000;
    let mut mutated_snap = build_signed_hub_snapshot(
        &mutated_root,
        &rev,
        &manifests,
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build mutated snapshot: {e}"));
    let mutated_bytes =
        serde_json::to_vec(&mutated_root).unwrap_or_else(|e| panic!("serialize root: {e}"));
    mutated_snap.root_envelope = sign_dsse_envelope(
        HUB_DSSE_ROOT_PAYLOAD_TYPE,
        &mutated_bytes,
        &[("root-a", &pki.root_a), ("root-b", &pki.root_b)],
    )
    .unwrap_or_else(|e| panic!("sign root: {e}"));
    let mutated_json =
        serde_json::to_vec(&mutated_snap).unwrap_or_else(|e| panic!("serialize mutated: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &mutated_json,
            &root_v1,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::SignatureInvalid { .. })
    ));

    // Malformed mirror URLs rejected (trailing dot HF bypass, IPv6 bracket suffix, bad ports).
    for bad_url in [
        "https://huggingface.co./org/repo/resolve/main/model.gguf",
        "https://[::1]evil.com/model.gguf",
        "https://cdn.example.com:0/model.gguf",
        "https://cdn.example.com:notaport/model.gguf",
        "https://cdn.example.com:443:80/model.gguf",
    ] {
        let req = UserPinnedWeightRequest {
            mirror_url: bad_url.to_owned(),
            commit_oid: "b".repeat(40),
            expected_sha256: "c".repeat(64),
            expected_bytes: 1024,
            license_spdx: "Apache-2.0".to_owned(),
        };
        assert!(
            matches!(
                authorize_user_pinned_weight(HubArtifactClass::ModelWeight, &req, false),
                Err(HubTrustError::InvalidMirrorUrl { .. })
            ),
            "expected InvalidMirrorUrl for {bad_url}"
        );
    }

    // Excessive mirrors count (> 16) rejected.
    let mut too_many = sample_weight_manifest();
    too_many.mirrors = (0..17)
        .map(|i| {
            mirror_locator(
                &format!("https://cdn.example.com/mirror-{i}/model.gguf"),
                None,
                "cdn",
            )
        })
        .collect();
    let many_snap = build_signed_hub_snapshot(
        &root_v1,
        &rev,
        &[too_many],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build too_many snapshot: {e}"));
    let many_json =
        serde_json::to_vec(&many_snap).unwrap_or_else(|e| panic!("serialize too_many: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &many_json,
            &root_v1,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::InvalidMirrorUrl { .. })
    ));
}

#[test]
fn spdx_boolean_algebra_and_artifact_class_forward_compat() {
    // Compound SPDX expressions obey AND = both required, OR = either suffices, zero exceptions.
    assert!(is_allowed_hub_spdx(
        "MIT OR Apache-2.0",
        HubArtifactClass::Skill
    ));
    assert!(is_allowed_hub_spdx(
        "MIT AND Apache-2.0",
        HubArtifactClass::Skill
    ));
    assert!(is_allowed_hub_spdx(
        "(GPL-3.0-only OR MIT)",
        HubArtifactClass::Skill
    ));
    assert!(!is_allowed_hub_spdx(
        "MIT AND GPL-3.0-only",
        HubArtifactClass::Skill
    ));
    assert!(!is_allowed_hub_spdx(
        "(GPL-3.0-only OR Apache-2.0) AND BSL-1.1",
        HubArtifactClass::ModelWeight
    ));
    assert!(is_allowed_hub_spdx(
        "CC-BY-4.0",
        HubArtifactClass::ModelWeight
    ));
    assert!(!is_allowed_hub_spdx("CC-BY-4.0", HubArtifactClass::Skill));
    assert!(!is_allowed_hub_spdx(
        "MIT AND ISC AND OpenSSL",
        HubArtifactClass::Skill
    ));
    assert!(!is_allowed_hub_spdx("Zlib", HubArtifactClass::Skill));
    assert!(!is_allowed_hub_spdx(
        "MIT",
        HubArtifactClass::Unknown("mcp_server".to_owned())
    ));

    // HubArtifactClass::Unknown round-trips cleanly and rejects unsafe class names.
    let unknown: HubArtifactClass = serde_json::from_str(r#""mcp_server""#)
        .unwrap_or_else(|e| panic!("deserialize unknown class: {e}"));
    assert_eq!(unknown, HubArtifactClass::Unknown("mcp_server".to_owned()));
    assert!(!unknown.is_known());
    assert!(unknown.is_executable());
    assert!(!unknown.allows_user_pinned());
    assert_eq!(
        serde_json::to_string(&unknown).unwrap_or_else(|e| panic!("serialize unknown: {e}")),
        r#""mcp_server""#
    );
    for bad in [r#""""#, r#""UPPER""#, r#""../evil""#, r#""bad name""#] {
        assert!(
            serde_json::from_str::<HubArtifactClass>(bad).is_err(),
            "expected invalid class {bad} rejected"
        );
    }

    // Snapshot containing a known ModelWeight plus a future Unknown("mcp_server") role verifies cleanly.
    let pki = TestPki::new();
    let mut root = pki.root(1, 2_000_000_000);
    let mcp_key = SigningKey::from_bytes(&[77u8; 32]);
    let mcp_pk = key_hex(&mcp_key);
    root.keys.insert("mcp-1".to_owned(), mcp_pk);
    root.targets.insert(
        unknown.clone(),
        TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["mcp-1".to_owned()],
        },
    );
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let weight = sample_weight_manifest();
    let weight_id = weight.id.clone();
    let mut snap = build_signed_hub_snapshot(
        &root,
        &rev,
        &[weight],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build base snap: {e}"));

    // Inject future unknown-class role and manifest containing extra unknown JSON field.
    let future_manifest_bytes = br#"{"schema_version":2,"id":"mcp/demo","future_field":true}"#;
    let future_m_sha = sha256_hex_lower(future_manifest_bytes);
    let future_m_env = sign_dsse_envelope(
        HUB_DSSE_MANIFEST_PAYLOAD_TYPE,
        future_manifest_bytes,
        &[("mcp-1", &mcp_key)],
    )
    .unwrap_or_else(|e| panic!("sign future manifest: {e}"));
    let mut future_map = BTreeMap::new();
    future_map.insert(
        "mcp/demo".to_owned(),
        HubTargetDigest {
            sha256: future_m_sha.clone(),
            byte_size: 42,
            license_spdx: "MIT".to_owned(),
        },
    );
    let future_targets = TufTargetsMetadata {
        class: unknown.clone(),
        version: 3,
        expires_utc_secs: 2_000_000_000,
        manifests: future_map,
    };
    let future_t_bytes =
        serde_json::to_vec(&future_targets).unwrap_or_else(|e| panic!("future targets json: {e}"));
    let future_t_env = sign_dsse_envelope(
        HUB_DSSE_TARGETS_PAYLOAD_TYPE,
        &future_t_bytes,
        &[("mcp-1", &mcp_key)],
    )
    .unwrap_or_else(|e| panic!("sign future targets: {e}"));

    let mut snap_meta: TufSnapshotMetadata = serde_json::from_slice(
        &decode_base64_bounded(&snap.snapshot_envelope.payload, 1024 * 1024)
            .unwrap_or_else(|e| panic!("b64 snap: {e}")),
    )
    .unwrap_or_else(|e| panic!("snap meta: {e}"));
    snap_meta.targets_versions.insert(
        unknown.clone(),
        TufTargetFileMeta {
            version: 3,
            sha256: sha256_hex_lower(&future_t_bytes),
            bytes: future_t_bytes.len() as u64,
        },
    );
    let new_snap_bytes =
        serde_json::to_vec(&snap_meta).unwrap_or_else(|e| panic!("new snap json: {e}"));
    snap.snapshot_envelope = sign_dsse_envelope(
        HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
        &new_snap_bytes,
        &[("snap-1", &pki.snap)],
    )
    .unwrap_or_else(|e| panic!("sign new snap: {e}"));
    let mut ts_meta: TufTimestampMetadata = serde_json::from_slice(
        &decode_base64_bounded(&snap.timestamp_envelope.payload, 1024 * 1024)
            .unwrap_or_else(|e| panic!("b64 ts: {e}")),
    )
    .unwrap_or_else(|e| panic!("ts meta: {e}"));
    ts_meta.snapshot_sha256 = sha256_hex_lower(&new_snap_bytes);
    let new_ts_bytes = serde_json::to_vec(&ts_meta).unwrap_or_else(|e| panic!("new ts json: {e}"));
    snap.timestamp_envelope = sign_dsse_envelope(
        HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
        &new_ts_bytes,
        &[("ts-1", &pki.ts)],
    )
    .unwrap_or_else(|e| panic!("sign new ts: {e}"));
    snap.targets_envelopes.insert(unknown.clone(), future_t_env);
    snap.manifest_envelopes
        .insert("mcp/demo".to_owned(), future_m_env);

    let snap_json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("snap json: {e}"));
    let verified = verify_static_hub_snapshot(
        &snap_json,
        &root,
        &TufClientState::default(),
        1_900_000_000,
        HubVerifyOptions::default(),
    )
    .unwrap_or_else(|e| panic!("verify skew snap: {e}"));
    assert_eq!(verified.manifests.len(), 1);
    assert!(verified.manifests.contains_key(&weight_id));
    assert_eq!(
        verified.next_client_state.targets_versions.get(&unknown),
        Some(&3)
    );

    // Revoking the unknown-class manifest digest still fails verification closed.
    let mut rev_future = rev;
    rev_future.epoch = 2;
    rev_future.revoked_manifest_sha256s.push(future_m_sha);
    let rev_future_bytes =
        serde_json::to_vec(&rev_future).unwrap_or_else(|e| panic!("rev json: {e}"));
    snap.revocation_envelope = sign_dsse_envelope(
        HUB_DSSE_REVOCATION_PAYLOAD_TYPE,
        &rev_future_bytes,
        &[("rev-1", &pki.rev)],
    )
    .unwrap_or_else(|e| panic!("sign rev: {e}"));
    snap_meta.revocation_epoch = 2;
    snap_meta.revocation_sha256 = sha256_hex_lower(&rev_future_bytes);
    let new_snap2 = serde_json::to_vec(&snap_meta).unwrap_or_else(|e| panic!("snap2: {e}"));
    snap.snapshot_envelope = sign_dsse_envelope(
        HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
        &new_snap2,
        &[("snap-1", &pki.snap)],
    )
    .unwrap_or_else(|e| panic!("sign snap2: {e}"));
    ts_meta.revocation_epoch = 2;
    ts_meta.snapshot_sha256 = sha256_hex_lower(&new_snap2);
    let new_ts2 = serde_json::to_vec(&ts_meta).unwrap_or_else(|e| panic!("ts2: {e}"));
    snap.timestamp_envelope = sign_dsse_envelope(
        HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
        &new_ts2,
        &[("ts-1", &pki.ts)],
    )
    .unwrap_or_else(|e| panic!("sign ts2: {e}"));
    let rev_json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("rev snap json: {e}"));
    assert!(matches!(
        verify_static_hub_snapshot(
            &rev_json,
            &root,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        ),
        Err(HubTrustError::ManifestRevoked { .. })
    ));
}

#[test]
fn display_shard_validation_and_snapshot_digest_bounds() {
    use srx_policy::hub::validate_display_shard;
    use srx_proto::{
        HUB_DISPLAY_SHARD_SCHEMA_VERSION, HUB_MAX_DISPLAY_SHARD_GZIP_BYTES,
        HUB_MAX_DISPLAY_SHARD_ROWS, HubDisplayRow, HubDisplayShard, HubDisplayShardDigest,
        HubListingStatus,
    };

    let active_row = HubDisplayRow {
        coordinate: "hub/skills/lint@1.0.0".to_owned(),
        id: "skills/lint".to_owned(),
        class: HubArtifactClass::Skill,
        version: "1.0.0".to_owned(),
        summary: "Static lint helper".to_owned(),
        license_spdx: "MIT".to_owned(),
        trust_tier: HubTrustTier::SignedManifest,
        status: HubListingStatus::Active,
        byte_size: 1024,
        sha256: sha256_hex_lower(b"lint"),
    };
    assert_eq!(
        active_row.install_command().as_deref(),
        Some("srx plugin add hub/skills/lint@1.0.0")
    );
    let yanked_row = HubDisplayRow {
        status: HubListingStatus::Yanked,
        ..active_row.clone()
    };
    assert!(yanked_row.install_command().is_some());
    let tomb_row = HubDisplayRow {
        status: HubListingStatus::Tombstone,
        license_spdx: "GPL-3.0-only".to_owned(),
        ..active_row.clone()
    };
    assert!(tomb_row.install_command().is_none());
    let blocked_row = HubDisplayRow {
        trust_tier: HubTrustTier::Blocked,
        ..active_row.clone()
    };
    assert!(blocked_row.install_command().is_none());

    let shard = HubDisplayShard {
        schema_version: HUB_DISPLAY_SHARD_SCHEMA_VERSION,
        shard_id: "skills-0".to_owned(),
        facet: "skills".to_owned(),
        page: 0,
        total_pages: 1,
        rows: vec![active_row.clone(), yanked_row, tomb_row],
    };
    let shard_bytes = serde_json::to_vec(&shard).unwrap_or_else(|e| panic!("shard json: {e}"));
    let digest = HubDisplayShardDigest {
        shard_id: "skills-0".to_owned(),
        facet: "skills".to_owned(),
        page: 0,
        sha256: sha256_hex_lower(&shard_bytes),
        gzip_bytes: 2048,
        row_count: 3,
    };
    validate_display_shard(&shard, Some(&digest), Some(&shard_bytes))
        .unwrap_or_else(|e| panic!("valid shard: {e}"));

    // Reject SHA-256 mismatch, > 100 rows, oversized gzip_bytes, bad coordinate, BiDi, disallowed SPDX.
    let mut bad_sha = digest.clone();
    bad_sha.sha256 = "0".repeat(64);
    assert!(matches!(
        validate_display_shard(&shard, Some(&bad_sha), Some(&shard_bytes)),
        Err(HubTrustError::DigestMismatch { .. })
    ));

    let too_many_rows = HubDisplayShard {
        rows: vec![active_row.clone(); HUB_MAX_DISPLAY_SHARD_ROWS + 1],
        ..shard.clone()
    };
    assert!(validate_display_shard(&too_many_rows, None, None).is_err());

    let mut big_gzip = digest.clone();
    big_gzip.gzip_bytes = (HUB_MAX_DISPLAY_SHARD_GZIP_BYTES + 1) as u32;
    assert!(validate_display_shard(&shard, Some(&big_gzip), Some(&shard_bytes)).is_err());

    let mut bad_coord = shard.clone();
    bad_coord.rows[0].coordinate = "../evil/skills/lint@1.0.0".to_owned();
    assert!(validate_display_shard(&bad_coord, None, None).is_err());

    let mut bidi_row = shard.clone();
    bidi_row.rows[0].summary = "safe\u{202e}evil".to_owned();
    assert!(validate_display_shard(&bidi_row, None, None).is_err());

    let mut copyleft_active = shard.clone();
    copyleft_active.rows[0].license_spdx = "GPL-3.0-only".to_owned();
    assert!(matches!(
        validate_display_shard(&copyleft_active, None, None),
        Err(HubTrustError::LicenseNotAllowed { .. })
    ));

    // Snapshot metadata validates display_shards digests and rejects duplicates.
    let pki = TestPki::new();
    let root = pki.root(1, 2_000_000_000);
    let rev = TufRevocationMetadata {
        epoch: 1,
        expires_utc_secs: 2_000_000_000,
        revoked_key_ids: vec![],
        revoked_manifest_sha256s: vec![],
    };
    let mut snap = build_signed_hub_snapshot(
        &root,
        &rev,
        &[sample_weight_manifest()],
        &versions(1, 1, 2_000_000_000),
        &pki.signing_keys(),
    )
    .unwrap_or_else(|e| panic!("build snap: {e}"));
    let mut snap_meta: TufSnapshotMetadata = serde_json::from_slice(
        &decode_base64_bounded(&snap.snapshot_envelope.payload, 1024 * 1024)
            .unwrap_or_else(|e| panic!("b64 snap: {e}")),
    )
    .unwrap_or_else(|e| panic!("snap meta: {e}"));
    snap_meta.display_shards = vec![digest.clone()];
    let new_snap = serde_json::to_vec(&snap_meta).unwrap_or_else(|e| panic!("snap json: {e}"));
    snap.snapshot_envelope = sign_dsse_envelope(
        HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
        &new_snap,
        &[("snap-1", &pki.snap)],
    )
    .unwrap_or_else(|e| panic!("sign snap: {e}"));
    let mut ts_meta: TufTimestampMetadata = serde_json::from_slice(
        &decode_base64_bounded(&snap.timestamp_envelope.payload, 1024 * 1024)
            .unwrap_or_else(|e| panic!("b64 ts: {e}")),
    )
    .unwrap_or_else(|e| panic!("ts meta: {e}"));
    ts_meta.snapshot_sha256 = sha256_hex_lower(&new_snap);
    let new_ts = serde_json::to_vec(&ts_meta).unwrap_or_else(|e| panic!("ts json: {e}"));
    snap.timestamp_envelope = sign_dsse_envelope(
        HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
        &new_ts,
        &[("ts-1", &pki.ts)],
    )
    .unwrap_or_else(|e| panic!("sign ts: {e}"));
    let ok_json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("ok json: {e}"));
    let verified = verify_static_hub_snapshot(
        &ok_json,
        &root,
        &TufClientState::default(),
        1_900_000_000,
        HubVerifyOptions::default(),
    )
    .unwrap_or_else(|e| panic!("verify shard snap: {e}"));
    assert_eq!(verified.snapshot.display_shards, vec![digest.clone()]);

    snap_meta.display_shards.push(digest);
    let dup_snap = serde_json::to_vec(&snap_meta).unwrap_or_else(|e| panic!("dup snap: {e}"));
    snap.snapshot_envelope = sign_dsse_envelope(
        HUB_DSSE_SNAPSHOT_PAYLOAD_TYPE,
        &dup_snap,
        &[("snap-1", &pki.snap)],
    )
    .unwrap_or_else(|e| panic!("sign dup snap: {e}"));
    ts_meta.snapshot_sha256 = sha256_hex_lower(&dup_snap);
    let dup_ts = serde_json::to_vec(&ts_meta).unwrap_or_else(|e| panic!("dup ts: {e}"));
    snap.timestamp_envelope = sign_dsse_envelope(
        HUB_DSSE_TIMESTAMP_PAYLOAD_TYPE,
        &dup_ts,
        &[("ts-1", &pki.ts)],
    )
    .unwrap_or_else(|e| panic!("sign dup ts: {e}"));
    let dup_json = serde_json::to_vec(&snap).unwrap_or_else(|e| panic!("dup json: {e}"));
    assert!(
        verify_static_hub_snapshot(
            &dup_json,
            &root,
            &TufClientState::default(),
            1_900_000_000,
            HubVerifyOptions::default(),
        )
        .is_err()
    );
}
