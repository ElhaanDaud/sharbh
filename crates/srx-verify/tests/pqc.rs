use ed25519_dalek::{Signer, SigningKey};
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, Disposition, Oid, RepoHashAlgo, Sha384Digest,
    VerificationStatus, VerifyLane,
};
use srx_verify::{
    COMPSIG_MLDSA65_ED25519_LABEL, DetachedSlhDsaSig, FailureAttribution, HybridManifestArtifact,
    HybridReleaseManifest, HybridSignerKey, MLDSA65_SIG_BYTES, MLDSA65_VK_BYTES, MlDsa65Verifier,
    NonceReplayStore, OID_MLDSA65_ED25519_SHA512, PQC_RELEASE_MANIFEST_SCHEMA_V1,
    PqcConstantTimeSample, Rp2350BudgetSample, Rp2350Isa, Rp2350PqcRole, SLH_DSA_MIN_SIG_BYTES,
    SlhDsaVerifier, SqliteVerifyCache, SupplyChainError, TrustRoot, TrustRootSigner,
    canonical_manifest_signing_bytes, composite_mldsa65_ed25519_prehash, encode_base64,
    evaluate_pqc_constant_time, evaluate_rp2350_pqc_budget, verify_hybrid_release_manifest,
};
use std::collections::BTreeSet;

struct StubMlDsa(bool);

impl MlDsa65Verifier for StubMlDsa {
    fn verify_mldsa65(
        &self,
        _vk: &[u8; MLDSA65_VK_BYTES],
        _msg: &[u8],
        _ctx: &[u8],
        _sig: &[u8; MLDSA65_SIG_BYTES],
    ) -> bool {
        self.0
    }
}

struct StubSlhDsa(bool);

impl SlhDsaVerifier for StubSlhDsa {
    fn verify_slh_dsa(&self, _vk: &[u8], _msg: &[u8], _sig: &[u8]) -> bool {
        self.0
    }
}

fn fixture(
    nonce: &str,
) -> (
    HybridReleaseManifest,
    HybridSignerKey,
    TrustRoot,
    SigningKey,
) {
    let sk = SigningKey::from_bytes(&[42u8; 32]);
    let ed_vk = sk.verifying_key().to_bytes();
    let trust_root = TrustRoot {
        version: 2,
        not_before_ns: 0,
        expires_ns: 10_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "rel-k1".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: ed_vk.to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let mut manifest = HybridReleaseManifest {
        schema_version: PQC_RELEASE_MANIFEST_SCHEMA_V1.to_owned(),
        release_version: "0.0.1".to_owned(),
        composite_oid: OID_MLDSA65_ED25519_SHA512.to_owned(),
        composite_label: COMPSIG_MLDSA65_ED25519_LABEL.to_owned(),
        min_envelope_version: 2,
        eval_utc: "2026-12-21T08:00:00Z".to_owned(),
        nonce: nonce.to_owned(),
        context: "srx-release-v1".to_owned(),
        key_id: "rel-k1".to_owned(),
        artifacts: vec![HybridManifestArtifact {
            rel_path: "bin/srx".to_owned(),
            sha256: [1u8; 32],
            sha384: Sha384Digest([2u8; 48]),
            size_bytes: 4_096,
        }],
        ed25519_sig_b64: String::new(),
        mldsa65_sig_b64: encode_base64(&[0x55u8; MLDSA65_SIG_BYTES]),
        slh_dsa: None,
    };
    sign_ed25519(&mut manifest, &sk);
    let key = HybridSignerKey {
        key_id: "rel-k1".to_owned(),
        ed25519_vk: ed_vk,
        mldsa65_vk: vec![0x77u8; MLDSA65_VK_BYTES],
    };
    (manifest, key, trust_root, sk)
}

fn sign_ed25519(manifest: &mut HybridReleaseManifest, sk: &SigningKey) {
    let canonical =
        canonical_manifest_signing_bytes(manifest).unwrap_or_else(|e| panic!("canonical: {e}"));
    let m_prime = composite_mldsa65_ed25519_prehash(manifest.context.as_bytes(), &canonical)
        .unwrap_or_else(|e| panic!("prehash: {e}"));
    manifest.ed25519_sig_b64 = encode_base64(&sk.sign(&m_prime).to_bytes());
}

fn sample_oid(seed: u8) -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [seed; 32],
    }
}

#[test]
fn valid_hybrid_manifest_passes_and_blocks_replay() {
    let (manifest, key, root, _) = fixture("nonce-valid-1");
    let mut replay = NonceReplayStore::new(16);

    verify_hybrid_release_manifest(
        &manifest,
        &key,
        "0.0.1",
        500,
        &root,
        2,
        false,
        &StubMlDsa(true),
        None,
        &mut replay,
    )
    .unwrap_or_else(|e| panic!("expected valid manifest: {e}"));

    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::ReplayDetected(_))
    ));
}

#[test]
fn strict_and_combiner_fails_closed_without_poisoning_nonce_store() {
    let (mut manifest, key, root, _) = fixture("nonce-and-1");
    let mut replay = NonceReplayStore::new(16);

    // Valid Ed25519 + invalid ML-DSA-65.
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(false),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
    assert!(!replay.contains("nonce-and-1"));

    // Invalid Ed25519 + valid ML-DSA-65.
    manifest.ed25519_sig_b64 = encode_base64(&[0xAAu8; 64]);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
    assert!(!replay.contains("nonce-and-1"));
}

#[test]
fn g17_5_anti_downgrade_rejects_v1_wrong_oid_label_and_stripped_mldsa() {
    let (base, key, root, sk) = fixture("nonce-g17-5");
    let mut replay = NonceReplayStore::new(16);

    let mut v1 = base.clone();
    v1.min_envelope_version = 1;
    sign_ed25519(&mut v1, &sk);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &v1,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let mut bad_oid = base.clone();
    bad_oid.composite_oid = "1.2.3.4".to_owned();
    sign_ed25519(&mut bad_oid, &sk);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &bad_oid,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let mut bad_label = base.clone();
    bad_label.composite_label = "LEGACY".to_owned();
    sign_ed25519(&mut bad_label, &sk);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &bad_label,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let mut stripped = base;
    stripped.mldsa65_sig_b64 = String::new();
    assert!(matches!(
        verify_hybrid_release_manifest(
            &stripped,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
}

#[test]
fn detached_slh_dsa_slot_enforced_when_required_or_present() {
    let (mut manifest, key, root, _) = fixture("nonce-slh-1");
    let mut replay = NonceReplayStore::new(16);

    // Required but missing.
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(true)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Present but truncated.
    manifest.slh_dsa = Some(DetachedSlhDsaSig {
        parameter_set: "SLH-DSA-SHA2-128s".to_owned(),
        vk_b64: encode_base64(&[0x11u8; 32]),
        sig_b64: encode_base64(&[0x22u8; 128]),
    });
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(true)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Valid length but failing verifier.
    manifest.slh_dsa = Some(DetachedSlhDsaSig {
        parameter_set: "SLH-DSA-SHA2-128s".to_owned(),
        vk_b64: encode_base64(&[0x11u8; 32]),
        sig_b64: encode_base64(&vec![0x22u8; SLH_DSA_MIN_SIG_BYTES]),
    });
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(false)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Valid length and passing verifier.
    verify_hybrid_release_manifest(
        &manifest,
        &key,
        "0.0.1",
        500,
        &root,
        2,
        true,
        &StubMlDsa(true),
        Some(&StubSlhDsa(true)),
        &mut replay,
    )
    .unwrap_or_else(|e| panic!("expected SLH-DSA pass: {e}"));
}

#[test]
fn g17_2_constant_time_and_g17_4_rp2350_evaluators_and_cache() {
    let ct_clean = PqcConstantTimeSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: sample_oid(1),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T08:05:00Z".to_owned(),
        duration_ms: 400,
        target_arch: "x86_64-unknown-linux-gnu".to_owned(),
        ctgrind_secret_branches: 0,
        binsec_secret_branches: 0,
        dudect_traces: 1_000_000,
        dudect_abs_t_milli: 2_300,
        dwt_cyccnt_parity_ok: true,
        recorded_ns: 100,
    };
    let ct_pass = evaluate_pqc_constant_time(&ct_clean).unwrap_or_else(|e| panic!("ct pass: {e}"));
    assert_eq!(ct_pass.envelope.bucket, Bucket::Deterministic);
    assert_eq!(ct_pass.lane, VerifyLane::Lane2);
    assert_eq!(ct_pass.assurance_rank, AssuranceRank::DeterministicProof);
    assert_eq!(ct_pass.disposition, Disposition::ShipEligible);

    let mut ct_bad = ct_clean;
    ct_bad.ctgrind_secret_branches = 1;
    ct_bad.binsec_secret_branches = 2;
    ct_bad.dudect_traces = 100;
    ct_bad.dudect_abs_t_milli = 4_500;
    ct_bad.dwt_cyccnt_parity_ok = false;
    let ct_fail = evaluate_pqc_constant_time(&ct_bad).unwrap_or_else(|e| panic!("ct fail: {e}"));
    assert_eq!(ct_fail.envelope.status, VerificationStatus::Violated);
    assert_eq!(ct_fail.disposition, Disposition::Block);
    assert_eq!(ct_fail.findings.len(), 5);

    let rp_m33 = Rp2350BudgetSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T08:06:00Z".to_owned(),
        duration_ms: 90,
        isa: Rp2350Isa::CortexM33Thumb2,
        role: Rp2350PqcRole::FullSigner,
        crypto_arena_sram_bytes: 24 * 1024,
        flash_bytes: 64 * 1024,
        slh_dsa_sign_symbol_count: 0,
        trng_fault_fail_closed: true,
        soak_secs: 3_600,
        isolation_locks_active: true,
        rv32imac_ct_kernel_verified: false,
        latency_ms: 14,
        energy_mj: 3,
        recorded_ns: 200,
    };
    let m33_pass = evaluate_rp2350_pqc_budget(&rp_m33).unwrap_or_else(|e| panic!("m33: {e}"));
    assert_eq!(m33_pass.disposition, Disposition::ShipEligible);

    let mut rv_verify = rp_m33.clone();
    rv_verify.isa = Rp2350Isa::Hazard3Rv32imac;
    rv_verify.role = Rp2350PqcRole::VerifyOnlyNonSecret;
    assert_eq!(
        evaluate_rp2350_pqc_budget(&rv_verify)
            .unwrap_or_else(|e| panic!("rv verify: {e}"))
            .disposition,
        Disposition::ShipEligible
    );

    let mut rv_waiver = rp_m33.clone();
    rv_waiver.isa = Rp2350Isa::Hazard3Rv32imac;
    rv_waiver.role = Rp2350PqcRole::FullSigner;
    let waiver_rep = evaluate_rp2350_pqc_budget(&rv_waiver).unwrap_or_else(|e| panic!("rv: {e}"));
    assert_eq!(waiver_rep.disposition, Disposition::Block);
    assert_eq!(waiver_rep.attribution, FailureAttribution::PolicyDenied);
    assert_eq!(waiver_rep.findings[0].rule_id, "PQC-G17-4-RV32IMAC-WAIVER");

    let mut rp_bad = rp_m33;
    rp_bad.crypto_arena_sram_bytes = 24 * 1024 + 1;
    rp_bad.flash_bytes = 64 * 1024 + 1;
    rp_bad.slh_dsa_sign_symbol_count = 1;
    rp_bad.trng_fault_fail_closed = false;
    rp_bad.soak_secs = 60;
    rp_bad.isolation_locks_active = false;
    let bad_rep = evaluate_rp2350_pqc_budget(&rp_bad).unwrap_or_else(|e| panic!("rp bad: {e}"));
    assert_eq!(bad_rep.disposition, Disposition::Block);
    assert_eq!(bad_rep.findings.len(), 6);

    let cache = SqliteVerifyCache::open_in_memory().unwrap_or_else(|e| panic!("cache: {e}"));
    assert!(cache.insert(&ct_pass, 1).unwrap_or(false));
    assert!(cache.insert(&m33_pass, 2).unwrap_or(false));
    assert_eq!(cache.count().unwrap_or(0), 2);
}

#[test]
fn hybrid_manifest_rejects_duplicate_paths_drive_prefix_control_chars_and_zero_keys() {
    let (base, key, root, sk) = fixture("nonce-hardening-1");
    let mut replay = NonceReplayStore::new(16);

    // Duplicate artifact paths (after normalization) rejected.
    let mut dup_norm = base.clone();
    dup_norm.artifacts.push(HybridManifestArtifact {
        rel_path: "./bin\\srx".to_owned(),
        sha256: [9u8; 32],
        sha384: Sha384Digest([8u8; 48]),
        size_bytes: 128,
    });
    assert!(matches!(
        canonical_manifest_signing_bytes(&dup_norm),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Windows drive prefix rejected.
    let mut drive_prefix = base.clone();
    drive_prefix.artifacts[0].rel_path = "C:bin/srx".to_owned();
    assert!(matches!(
        canonical_manifest_signing_bytes(&drive_prefix),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Empty nonce rejected.
    let mut empty_nonce = base.clone();
    empty_nonce.nonce = String::new();
    assert!(matches!(
        canonical_manifest_signing_bytes(&empty_nonce),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Control characters in release_version and context rejected.
    let mut ctrl_ver = base.clone();
    ctrl_ver.release_version = "0.0.1\n".to_owned();
    assert!(matches!(
        canonical_manifest_signing_bytes(&ctrl_ver),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
    let mut ctrl_ctx = base.clone();
    ctrl_ctx.context = "ctx\x07bad".to_owned();
    assert!(matches!(
        canonical_manifest_signing_bytes(&ctrl_ctx),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // All-zero ML-DSA-65 verification key rejected.
    let mut zero_mldsa_key = key.clone();
    zero_mldsa_key.mldsa65_vk.fill(0);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &base,
            &zero_mldsa_key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // All-zero ML-DSA-65 signature rejected even with permissive stub verifier.
    let mut zero_mldsa_sig = base.clone();
    zero_mldsa_sig.mldsa65_sig_b64 = encode_base64(&vec![0u8; MLDSA65_SIG_BYTES]);
    sign_ed25519(&mut zero_mldsa_sig, &sk);
    assert!(matches!(
        verify_hybrid_release_manifest(
            &zero_mldsa_sig,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            false,
            &StubMlDsa(true),
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // All-zero SLH-DSA vk, all-zero SLH-DSA sig, and control-char parameter_set rejected.
    let mut zero_slh_vk = base.clone();
    zero_slh_vk.slh_dsa = Some(DetachedSlhDsaSig {
        parameter_set: "SLH-DSA-SHA2-128s".to_owned(),
        vk_b64: encode_base64(&[0u8; 32]),
        sig_b64: encode_base64(&vec![0x22u8; SLH_DSA_MIN_SIG_BYTES]),
    });
    assert!(matches!(
        verify_hybrid_release_manifest(
            &zero_slh_vk,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(true)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let mut zero_slh_sig = base.clone();
    zero_slh_sig.slh_dsa = Some(DetachedSlhDsaSig {
        parameter_set: "SLH-DSA-SHA2-128s".to_owned(),
        vk_b64: encode_base64(&[0x11u8; 32]),
        sig_b64: encode_base64(&vec![0u8; SLH_DSA_MIN_SIG_BYTES]),
    });
    assert!(matches!(
        verify_hybrid_release_manifest(
            &zero_slh_sig,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(true)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let mut ctrl_slh_param = base;
    ctrl_slh_param.slh_dsa = Some(DetachedSlhDsaSig {
        parameter_set: "SLH-DSA-SHA2-128s\x1b".to_owned(),
        vk_b64: encode_base64(&[0x11u8; 32]),
        sig_b64: encode_base64(&vec![0x22u8; SLH_DSA_MIN_SIG_BYTES]),
    });
    assert!(matches!(
        verify_hybrid_release_manifest(
            &ctrl_slh_param,
            &key,
            "0.0.1",
            500,
            &root,
            2,
            true,
            &StubMlDsa(true),
            Some(&StubSlhDsa(true)),
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
}

#[test]
fn pqc_cli_evaluates_g17_2_ct_and_g17_4_rp2350_reports() {
    use srx_proto::Verdict;
    use std::process::Command;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp =
        std::env::temp_dir().join(format!("srx-verify-pqc-cli-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir tmp: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let cache_db = tmp.join("pqc_verify.db");

    let ct_ok = PqcConstantTimeSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: sample_oid(1),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T08:05:00Z".to_owned(),
        duration_ms: 400,
        target_arch: "x86_64-unknown-linux-gnu".to_owned(),
        ctgrind_secret_branches: 0,
        binsec_secret_branches: 0,
        dudect_traces: 1_000_000,
        dudect_abs_t_milli: 2_300,
        dwt_cyccnt_parity_ok: true,
        recorded_ns: 100,
    };
    let mut ct_bad = ct_ok.clone();
    ct_bad.ctgrind_secret_branches = 1;

    let ct_ok_path = tmp.join("ct_ok.json");
    let ct_bad_path = tmp.join("ct_bad.json");
    std::fs::write(&ct_ok_path, serde_json::to_vec(&ct_ok).unwrap_or_default())
        .unwrap_or_else(|e| panic!("write ct_ok: {e}"));
    std::fs::write(
        &ct_bad_path,
        serde_json::to_vec(&ct_bad).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write ct_bad: {e}"));

    let ct_pass_out = Command::new(bin)
        .args(["pqc", "--ct-json"])
        .arg(&ct_ok_path)
        .arg("--cache-db")
        .arg(&cache_db)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ct ok: {e}"));
    assert!(
        ct_pass_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ct_pass_out.stderr)
    );
    let ct_pass_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&ct_pass_out.stdout).unwrap_or_else(|e| panic!("parse ct ok: {e}"));
    assert_eq!(ct_pass_rep.envelope.verdict, Verdict::Pass);
    assert_eq!(ct_pass_rep.disposition, Disposition::ShipEligible);

    let ct_fail_out = Command::new(bin)
        .args(["pqc", "--ct-json"])
        .arg(&ct_bad_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ct bad: {e}"));
    assert!(!ct_fail_out.status.success());
    let ct_fail_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&ct_fail_out.stdout).unwrap_or_else(|e| panic!("parse ct bad: {e}"));
    assert_eq!(ct_fail_rep.disposition, Disposition::Block);

    let rp_ok = Rp2350BudgetSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T08:06:00Z".to_owned(),
        duration_ms: 90,
        isa: Rp2350Isa::CortexM33Thumb2,
        role: Rp2350PqcRole::FullSigner,
        crypto_arena_sram_bytes: 24 * 1024,
        flash_bytes: 64 * 1024,
        slh_dsa_sign_symbol_count: 0,
        trng_fault_fail_closed: true,
        soak_secs: 3_600,
        isolation_locks_active: true,
        rv32imac_ct_kernel_verified: false,
        latency_ms: 14,
        energy_mj: 3,
        recorded_ns: 200,
    };
    let mut rp_bad = rp_ok.clone();
    rp_bad.isa = Rp2350Isa::Hazard3Rv32imac;
    rp_bad.role = Rp2350PqcRole::FullSigner;
    rp_bad.rv32imac_ct_kernel_verified = false;

    let rp_ok_path = tmp.join("rp_ok.json");
    let rp_bad_path = tmp.join("rp_bad.json");
    std::fs::write(&rp_ok_path, serde_json::to_vec(&rp_ok).unwrap_or_default())
        .unwrap_or_else(|e| panic!("write rp_ok: {e}"));
    std::fs::write(
        &rp_bad_path,
        serde_json::to_vec(&rp_bad).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write rp_bad: {e}"));

    let rp_pass_out = Command::new(bin)
        .args(["pqc", "--rp2350-json"])
        .arg(&rp_ok_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn rp ok: {e}"));
    assert!(
        rp_pass_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&rp_pass_out.stderr)
    );
    let rp_pass_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&rp_pass_out.stdout).unwrap_or_else(|e| panic!("parse rp ok: {e}"));
    assert_eq!(rp_pass_rep.envelope.verdict, Verdict::Pass);
    assert_eq!(rp_pass_rep.disposition, Disposition::ShipEligible);

    let rp_fail_out = Command::new(bin)
        .args(["pqc", "--rp2350-json"])
        .arg(&rp_bad_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn rp bad: {e}"));
    assert!(!rp_fail_out.status.success());
    let rp_fail_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&rp_fail_out.stdout).unwrap_or_else(|e| panic!("parse rp bad: {e}"));
    assert_eq!(rp_fail_rep.disposition, Disposition::Block);

    let dual_mode = Command::new(bin)
        .args(["pqc", "--ct-json"])
        .arg(&ct_ok_path)
        .arg("--rp2350-json")
        .arg(&rp_ok_path)
        .output()
        .unwrap_or_else(|e| panic!("spawn pqc dual: {e}"));
    assert!(!dual_mode.status.success());

    let _ = std::fs::remove_dir_all(&tmp);
}
