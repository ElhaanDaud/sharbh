use srx_pqc_sys::{
    COMPSIG_KEYGEN_SEED_BYTES, COMPSIG_MLDSA65_ED25519_LABEL, COMPSIG_RAND_BYTES,
    COMPSIG_SIG_BYTES, COMPSIG_SIGN_RAND_BYTES, COMPSIG_SK_BYTES, COMPSIG_VK_BYTES,
    HOST_SLAB_SLOT_BYTES, HostOsSlab, HostSlabError, MLDSA65_KEYGEN_SEED_BYTES, MLDSA65_SIG_BYTES,
    MLDSA65_SIGN_RAND_BYTES, MLDSA65_SK_BYTES, MLDSA65_VK_BYTES, MLKEM768_CT_BYTES,
    MLKEM768_DK_BYTES, MLKEM768_EK_BYTES, MLKEM768_ENCAP_SEED_BYTES, MLKEM768_KEYGEN_SEED_BYTES,
    MLKEM768_SS_BYTES, OID_MLDSA65_ED25519_SHA512, SRX_PQC_ABI_VERSION, SrxPqcSuiteMeta,
    X25519MLKEM768_CLIENT_SHARE_BYTES, X25519MLKEM768_SERVER_SHARE_BYTES, XWING_LABEL,
    compsig_keypair, compsig_sign, compsig_verify, compsig_verify_with_oid, ct_eq_slices,
    mldsa65_keypair, mldsa65_sign, mldsa65_verify, mlkem768_decapsulate, mlkem768_encapsulate,
    mlkem768_keypair, suite_metadata, xwing_combine, zeroize_slice,
};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn pinned_oq7_constants_and_c_abi_layout() {
    assert_eq!(std::mem::size_of::<SrxPqcSuiteMeta>(), 24);
    assert_eq!(std::mem::offset_of!(SrxPqcSuiteMeta, xwing_label), 16);
    assert_eq!(OID_MLDSA65_ED25519_SHA512, "1.3.6.1.5.5.7.6.48");
    assert_eq!(
        COMPSIG_MLDSA65_ED25519_LABEL,
        "COMPSIG-MLDSA65-Ed25519-SHA512"
    );
    assert_eq!(XWING_LABEL, *b"\\.//^\\");

    let meta = suite_metadata();
    assert_eq!(meta.abi_version, SRX_PQC_ABI_VERSION);
    assert_eq!(meta.client_share_bytes, X25519MLKEM768_CLIENT_SHARE_BYTES);
    assert_eq!(meta.server_share_bytes, X25519MLKEM768_SERVER_SHARE_BYTES);
    assert_eq!(meta.xwing_label_len, 6);
    assert_eq!(meta.xwing_label, XWING_LABEL);
}

#[test]
fn zeroize_and_ct_eq_behave_as_specified() {
    let mut secret = [0xA5u8; 64];
    zeroize_slice(&mut secret);
    assert!(secret.iter().all(|b| *b == 0));

    let a = [0x11u8; 32];
    let mut b = [0x11u8; 32];
    assert!(ct_eq_slices(&a, &b));
    b[31] = 0x12;
    assert!(!ct_eq_slices(&a, &b));
    assert!(!ct_eq_slices(&a, &[0x11u8; 31]));
    assert!(ct_eq_slices(&[], &[]));
}

#[test]
fn c11_abi_header_passes_strict_static_asserts() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let abi_dir = manifest_dir.join("abi");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("srx-pqc-abi-{nanos}"));
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let c_path = tmp.join("check.c");
    let o_path = tmp.join("check.o");
    fs::write(
        &c_path,
        "#include \"srx_pqc_sys.h\"\nint check_meta(void) { return (int)SRX_PQC_ABI_VERSION; }\n",
    )
    .map_err(|e| e.to_string())?;

    let cc = if Command::new("clang").arg("--version").output().is_ok() {
        "clang"
    } else {
        "cc"
    };
    let status = Command::new(cc)
        .args([
            "-std=c11",
            "-pedantic-errors",
            "-Werror",
            "-ffp-contract=off",
            "-I",
        ])
        .arg(&abi_dir)
        .args(["-c"])
        .arg(&c_path)
        .args(["-o"])
        .arg(&o_path)
        .status()
        .map_err(|e| format!("failed spawning {cc}: {e}"))?;
    let _ = fs::remove_dir_all(&tmp);
    if !status.success() {
        return Err(format!("{cc} failed strict C11 check on srx_pqc_sys.h"));
    }
    Ok(())
}

#[test]
fn g17_1_mlkem768_deterministic_roundtrip_implicit_reject_and_bad_ek() {
    let seed64 = [0x11u8; MLKEM768_KEYGEN_SEED_BYTES];
    let seed32 = [0x22u8; MLKEM768_ENCAP_SEED_BYTES];
    let (ek1, dk1) = mlkem768_keypair(seed64);
    let (ek2, dk2) = mlkem768_keypair(seed64);
    assert_eq!(ek1, ek2);
    assert_eq!(dk1, dk2);

    let Some((ct, ss_enc)) = mlkem768_encapsulate(&ek1, seed32) else {
        panic!("expected valid encapsulation");
    };
    let ss_dec = mlkem768_decapsulate(&dk1, &ct);
    assert!(ct_eq_slices(&ss_enc, &ss_dec));

    // Flip 1 bit in ciphertext: FIPS 203 implicit rejection yields distinct pseudorandom secret.
    let mut bad_ct = ct;
    bad_ct[0] ^= 0x01;
    let ss_bad_1 = mlkem768_decapsulate(&dk1, &bad_ct);
    let ss_bad_2 = mlkem768_decapsulate(&dk1, &bad_ct);
    assert!(ct_eq_slices(&ss_bad_1, &ss_bad_2));
    assert!(!ct_eq_slices(&ss_enc, &ss_bad_1));

    // Invalid modulus public key fails closed.
    let invalid_ek = [0xFFu8; MLKEM768_EK_BYTES];
    assert!(mlkem768_encapsulate(&invalid_ek, seed32).is_none());

    // 100 varied-seed round-trips.
    for i in 0u8..100u8 {
        let mut kg = [i; MLKEM768_KEYGEN_SEED_BYTES];
        kg[0] = i.wrapping_mul(3).wrapping_add(1);
        let mut enc = [i.wrapping_add(7); MLKEM768_ENCAP_SEED_BYTES];
        enc[0] = i ^ 0x5A;
        let (ek, dk) = mlkem768_keypair(kg);
        let Some((c, s1)) = mlkem768_encapsulate(&ek, enc) else {
            panic!("roundtrip {i} encapsulate failed");
        };
        assert_eq!(c.len(), MLKEM768_CT_BYTES);
        assert_eq!(dk.len(), MLKEM768_DK_BYTES);
        assert_eq!(s1.len(), MLKEM768_SS_BYTES);
        let s2 = mlkem768_decapsulate(&dk, &c);
        assert!(ct_eq_slices(&s1, &s2));
    }
}

#[test]
fn g17_1_mldsa65_sign_verify_context_and_tamper_reject() {
    let seed32 = [0x33u8; MLDSA65_KEYGEN_SEED_BYTES];
    let rand32 = [0x44u8; MLDSA65_SIGN_RAND_BYTES];
    let (vk, sk) = mldsa65_keypair(seed32);
    assert_eq!(vk.len(), MLDSA65_VK_BYTES);
    assert_eq!(sk.len(), MLDSA65_SK_BYTES);

    let msg = b"sharbh-v2-release-manifest";
    let ctx = COMPSIG_MLDSA65_ED25519_LABEL.as_bytes();
    let Some(sig) = mldsa65_sign(&sk, msg, ctx, rand32) else {
        panic!("expected valid ML-DSA-65 signature");
    };
    assert_eq!(sig.len(), MLDSA65_SIG_BYTES);
    assert!(mldsa65_verify(&vk, msg, ctx, &sig));

    // Reject tampered message, tampered signature, and mismatched context.
    assert!(!mldsa65_verify(
        &vk,
        b"sharbh-v2-release-manifesT",
        ctx,
        &sig
    ));
    let mut bad_sig = sig;
    bad_sig[0] ^= 0x01;
    assert!(!mldsa65_verify(&vk, msg, ctx, &bad_sig));
    assert!(!mldsa65_verify(&vk, msg, b"wrong-ctx", &sig));

    // Reject oversized context (> 255 bytes).
    let long_ctx = [0xAAu8; 256];
    assert!(mldsa65_sign(&sk, msg, &long_ctx, rand32).is_none());
    assert!(!mldsa65_verify(&vk, msg, &long_ctx, &sig));

    // Empty message and empty context sign and verify cleanly.
    let Some(empty_sig) = mldsa65_sign(&sk, &[], &[], rand32) else {
        panic!("expected valid empty-message ML-DSA-65 signature");
    };
    assert!(mldsa65_verify(&vk, &[], &[], &empty_sig));
}

#[test]
fn g17_1_xwing_combiner_matches_draft_label_and_sensitivity() {
    let mut ss_m = [0x11u8; 32];
    let mut ss_x = [0x22u8; 32];
    let mut ct_x = [0x33u8; 32];
    let mut pk_x = [0x44u8; 32];

    let got = xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x);
    let mut expected_input = Vec::with_capacity(134);
    expected_input.extend_from_slice(&ss_m);
    expected_input.extend_from_slice(&ss_x);
    expected_input.extend_from_slice(&ct_x);
    expected_input.extend_from_slice(&pk_x);
    expected_input.extend_from_slice(b"\\.//^\\");
    let expected = libcrux_sha3::sha256(&expected_input);
    assert!(ct_eq_slices(&got, &expected));

    ss_m[0] ^= 0x01;
    assert!(!ct_eq_slices(
        &got,
        &xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x)
    ));
    ss_m[0] ^= 0x01;
    ss_x[0] ^= 0x01;
    assert!(!ct_eq_slices(
        &got,
        &xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x)
    ));
    ss_x[0] ^= 0x01;
    ct_x[0] ^= 0x01;
    assert!(!ct_eq_slices(
        &got,
        &xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x)
    ));
    ct_x[0] ^= 0x01;
    pk_x[0] ^= 0x01;
    assert!(!ct_eq_slices(
        &got,
        &xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x)
    ));
}

#[test]
fn g17_3_host_os_slab_mlock_revoke_zeroize_and_task_reaper() -> Result<(), HostSlabError> {
    assert_eq!(
        HostOsSlab::new(0).err(),
        Some(HostSlabError::InvalidSlotCount)
    );
    assert_eq!(
        HostOsSlab::new_with_simulated_mlock_failure(4, 12).err(),
        Some(HostSlabError::MlockFailed(12))
    );

    let mut slab = HostOsSlab::new(4)?;
    #[cfg(unix)]
    assert!(slab.is_mlocked());
    assert_eq!(slab.slot_count(), 4);

    let dk = [0x5Au8; MLKEM768_DK_BYTES];
    let sk = [0x3Cu8; MLDSA65_SK_BYTES];
    let s1 = [0x11u8; 32];
    let s2 = [0x22u8; 32];
    let overflow = [0x33u8; 32];

    let h_dk = slab.alloc_secret(1, &dk)?;
    let h_sk = slab.alloc_secret(1, &sk)?;
    let h_s1 = slab.alloc_secret(2, &s1)?;
    let h_s2 = slab.alloc_secret(2, &s2)?;
    assert_eq!(format!("{h_dk:?}"), "SecretHandle([REDACTED])");
    assert_eq!(slab.live_count(), 4);
    assert_eq!(
        slab.alloc_secret(3, &overflow).err(),
        Some(HostSlabError::SlabFull)
    );

    slab.with_secret(&h_dk, |bytes| assert!(ct_eq_slices(bytes, &dk)))?;
    slab.with_secret(&h_sk, |bytes| assert!(ct_eq_slices(bytes, &sk)))?;

    let raw_dk = h_dk.to_raw();
    let idx_dk = h_dk.index() as usize;
    let revoked_raw = slab.revoke(h_dk)?;
    assert_eq!(revoked_raw, raw_dk);
    assert_eq!(slab.revoked_count(), 1);
    assert!(!slab.ct_eq_raw(raw_dk, &dk));

    let wiped = slab.finish_drain_and_zeroize(revoked_raw)?;
    assert_eq!(wiped, HOST_SLAB_SLOT_BYTES);
    slab.assert_slot_zeroed_volatile(idx_dk)?;

    // ABA generation bump prevents stale handle reuse after slot reallocation.
    let h_reused = slab.alloc_secret(3, &overflow)?;
    assert_eq!(h_reused.index() as usize, idx_dk);
    assert_ne!(h_reused.to_raw(), raw_dk);
    assert!(!slab.ct_eq_raw(raw_dk, &overflow));
    assert!(slab.ct_eq_raw(h_reused.to_raw(), &overflow));

    // Task reaper clears task 1 (h_sk) while leaving task 2 and task 3 intact.
    assert_eq!(slab.reap_task(1)?, 1);
    assert_eq!(slab.live_count(), 3);
    assert!(slab.ct_eq_raw(h_s1.to_raw(), &s1));
    assert!(slab.ct_eq_raw(h_s2.to_raw(), &s2));
    assert!(slab.ct_eq_raw(h_reused.to_raw(), &overflow));
    assert_eq!(slab.reap_task(2)?, 2);
    assert_eq!(slab.live_count(), 1);
    assert_eq!(slab.reap_task(3)?, 1);
    assert_eq!(slab.live_count(), 0);
    for idx in 0..4 {
        slab.assert_slot_zeroed_volatile(idx)?;
    }
    Ok(())
}

#[test]
fn g17_5_composite_mldsa65_ed25519_strict_and_combiner_and_downgrade_reject() {
    assert_eq!(COMPSIG_VK_BYTES, 1984);
    assert_eq!(COMPSIG_SK_BYTES, 4064);
    assert_eq!(COMPSIG_SIG_BYTES, 3405);

    let seed64 = [0x61u8; COMPSIG_KEYGEN_SEED_BYTES];
    let rand64 = [0x72u8; COMPSIG_SIGN_RAND_BYTES];
    let Some((vk, sk)) = compsig_keypair(seed64) else {
        panic!("expected valid composite keypair");
    };
    let msg = b"sharbh-g17-5-release-manifest";
    let ctx = b"release-manifest";
    let Some(sig) = compsig_sign(&sk, msg, ctx, rand64) else {
        panic!("expected valid composite signature");
    };
    assert!(compsig_verify(&vk, msg, ctx, &sig));
    assert!(compsig_verify_with_oid(
        OID_MLDSA65_ED25519_SHA512,
        &vk,
        msg,
        ctx,
        &sig
    ));

    // Empty context also signs and verifies cleanly.
    let Some(empty_ctx_sig) = compsig_sign(&sk, msg, &[], rand64) else {
        panic!("expected valid empty-context composite signature");
    };
    assert!(compsig_verify(&vk, msg, &[], &empty_ctx_sig));

    // Oversized context fails closed.
    let long_ctx = [0xAAu8; 256];
    assert!(compsig_sign(&sk, msg, &long_ctx, rand64).is_none());
    assert!(!compsig_verify(&vk, msg, &long_ctx, &sig));

    // Flips in r, ML-DSA-65 sig, Ed25519 sig, or message fail closed.
    let mut bad_r = sig;
    bad_r[0] ^= 0x01;
    assert!(!compsig_verify(&vk, msg, ctx, &bad_r));

    let mut bad_mldsa = sig;
    bad_mldsa[COMPSIG_RAND_BYTES] ^= 0x01;
    assert!(!compsig_verify(&vk, msg, ctx, &bad_mldsa));

    let mut bad_ed = sig;
    bad_ed[COMPSIG_RAND_BYTES + MLDSA65_SIG_BYTES] ^= 0x01;
    assert!(!compsig_verify(&vk, msg, ctx, &bad_ed));

    assert!(!compsig_verify(&vk, b"tampered-manifest", ctx, &sig));

    // Stripped/all-zero ML-DSA-65 or Ed25519 component signatures fail closed.
    let mut zero_mldsa = sig;
    zero_mldsa[COMPSIG_RAND_BYTES..COMPSIG_RAND_BYTES + MLDSA65_SIG_BYTES].fill(0);
    assert!(!compsig_verify(&vk, msg, ctx, &zero_mldsa));

    let mut zero_ed = sig;
    zero_ed[COMPSIG_RAND_BYTES + MLDSA65_SIG_BYTES..].fill(0);
    assert!(!compsig_verify(&vk, msg, ctx, &zero_ed));

    // Downgraded single-algorithm OIDs fail closed.
    for bad_oid in ["1.3.101.112", "2.16.840.1.101.3.4.3.18", ""] {
        assert!(!compsig_verify_with_oid(bad_oid, &vk, msg, ctx, &sig));
    }
}

#[allow(unsafe_code)]
#[test]
fn g17_3_c_abi_rejects_oversized_and_null_slab_inputs() {
    use srx_pqc_sys::{
        srx_pqc_slab_alloc, srx_pqc_slab_create, srx_pqc_slab_ct_eq, srx_pqc_slab_destroy,
    };

    let slab = srx_pqc_slab_create(2);
    assert!(!slab.is_null(), "srx_pqc_slab_create returned null");

    let one_byte = [0x42u8; 1];
    let valid_secret = [0xABu8; 32];

    // SAFETY: Null pointers and oversized lengths must be rejected before slice creation.
    unsafe {
        assert_eq!(
            srx_pqc_slab_alloc(std::ptr::null_mut(), 1, valid_secret.as_ptr(), 32),
            0
        );
        assert_eq!(srx_pqc_slab_alloc(slab, 1, std::ptr::null(), 32), 0);
        assert_eq!(srx_pqc_slab_alloc(slab, 1, one_byte.as_ptr(), 0), 0);
        assert_eq!(
            srx_pqc_slab_alloc(slab, 1, one_byte.as_ptr(), HOST_SLAB_SLOT_BYTES + 1),
            0
        );
        assert_eq!(
            srx_pqc_slab_alloc(slab, 1, one_byte.as_ptr(), usize::MAX),
            0
        );

        let handle = srx_pqc_slab_alloc(slab, 1, valid_secret.as_ptr(), valid_secret.len());
        assert_ne!(handle, 0);

        assert_eq!(
            srx_pqc_slab_ct_eq(std::ptr::null(), handle, valid_secret.as_ptr(), 32),
            0
        );
        assert_eq!(srx_pqc_slab_ct_eq(slab, handle, std::ptr::null(), 32), 0);
        assert_eq!(srx_pqc_slab_ct_eq(slab, handle, one_byte.as_ptr(), 0), 0);
        assert_eq!(
            srx_pqc_slab_ct_eq(slab, handle, one_byte.as_ptr(), HOST_SLAB_SLOT_BYTES + 1),
            0
        );
        assert_eq!(
            srx_pqc_slab_ct_eq(slab, handle, one_byte.as_ptr(), usize::MAX),
            0
        );
        assert_eq!(
            srx_pqc_slab_ct_eq(slab, handle, valid_secret.as_ptr(), valid_secret.len()),
            1
        );

        srx_pqc_slab_destroy(slab);
    }
}

#[allow(unsafe_code)]
#[test]
fn g17_5_compsig_rejects_zero_vk_and_oversized_c_abi_msg_len() {
    use srx_pqc_sys::{
        MLDSA65_MAX_CTX_BYTES, MLDSA65_VK_BYTES, srx_pqc_compsig_sign, srx_pqc_compsig_verify,
    };

    let seed64 = [0x61u8; COMPSIG_KEYGEN_SEED_BYTES];
    let rand64 = [0x72u8; COMPSIG_SIGN_RAND_BYTES];
    let Some((vk, sk)) = compsig_keypair(seed64) else {
        panic!("expected valid composite keypair");
    };
    let msg = b"sharbh-g17-5-c-abi-bounds";
    let ctx = b"release-manifest";
    let Some(sig) = compsig_sign(&sk, msg, ctx, rand64) else {
        panic!("expected valid composite signature");
    };

    let mut zero_mldsa_vk = vk;
    zero_mldsa_vk[..MLDSA65_VK_BYTES].fill(0);
    assert!(!compsig_verify(&zero_mldsa_vk, msg, ctx, &sig));

    let mut zero_ed_vk = vk;
    zero_ed_vk[MLDSA65_VK_BYTES..].fill(0);
    assert!(!compsig_verify(&zero_ed_vk, msg, ctx, &sig));

    let mut sig_out = [0u8; COMPSIG_SIG_BYTES];
    let long_ctx = [0xAAu8; MLDSA65_MAX_CTX_BYTES + 1];
    // SAFETY: Valid buffers; oversized `msg_len` and `ctx_len` must be rejected before slicing.
    unsafe {
        assert_eq!(
            srx_pqc_compsig_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                usize::MAX,
                ctx.as_ptr(),
                ctx.len(),
                rand64.as_ptr(),
                sig_out.as_mut_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                (isize::MAX as usize) + 1,
                ctx.as_ptr(),
                ctx.len(),
                rand64.as_ptr(),
                sig_out.as_mut_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                long_ctx.as_ptr(),
                long_ctx.len(),
                rand64.as_ptr(),
                sig_out.as_mut_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                usize::MAX,
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                (isize::MAX as usize) + 1,
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                long_ctx.as_ptr(),
                long_ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            ),
            1
        );
    }
}

#[test]
fn g17_4_mcu_static_vault_sram_budget_trustzone_mpu_and_rv32imac_waiver() {
    use srx_pqc_sys::{
        MCU_VAULT_MAX_SLOTS, MCU_VAULT_SRAM_BUDGET_BYTES, MLDSA65_SK_BYTES, MLKEM768_DK_BYTES,
        McuArch, McuStaticVault, McuVaultError,
    };

    assert_eq!(core::mem::size_of::<McuStaticVault>(), 16_448);
    assert!(core::mem::size_of::<McuStaticVault>() <= MCU_VAULT_SRAM_BUDGET_BYTES);
    assert_eq!(core::mem::offset_of!(McuStaticVault, slots), 64);

    // Unlocked hardware isolation always fails closed on both RP2350 cores.
    assert!(matches!(
        McuStaticVault::new(McuArch::CortexM33Thumb2, false),
        Err(McuVaultError::HardwareIsolationUnlocked)
    ));
    assert!(matches!(
        McuStaticVault::new(McuArch::Hazard3Rv32Imac, false),
        Err(McuVaultError::HardwareIsolationUnlocked)
    ));

    // Hazard3 RV32IMAC locked vault enforces the ADR-0010 §6 verify-only waiver.
    let mut rv = McuStaticVault::new(McuArch::Hazard3Rv32Imac, true)
        .unwrap_or_else(|e| panic!("rv32 init: {e:?}"));
    assert!(!rv.can_hold_secrets());
    assert_eq!(format!("{rv:?}"), "McuStaticVault([REDACTED])");
    assert!(matches!(
        rv.alloc_secret(1, &[0xAAu8; 32]),
        Err(McuVaultError::Rv32ImacSecretWaiverActive)
    ));

    // Cortex-M33 locked vault supports up to 4 full-size PQC private keys.
    let mut m33 = McuStaticVault::new(McuArch::CortexM33Thumb2, true)
        .unwrap_or_else(|e| panic!("m33 init: {e:?}"));
    assert!(m33.can_hold_secrets());

    let dk = [0x33u8; MLKEM768_DK_BYTES];
    let sk = [0x55u8; MLDSA65_SK_BYTES];
    let h_dk = m33
        .alloc_secret(7, &dk)
        .unwrap_or_else(|e| panic!("alloc dk: {e:?}"));
    let h_sk = m33
        .alloc_secret(7, &sk)
        .unwrap_or_else(|e| panic!("alloc sk: {e:?}"));
    let h_t9_a = m33
        .alloc_secret(9, &[0x77u8; 64])
        .unwrap_or_else(|e| panic!("alloc t9_a: {e:?}"));
    let _h_t9_b = m33
        .alloc_secret(9, &[0x88u8; 64])
        .unwrap_or_else(|e| panic!("alloc t9_b: {e:?}"));
    assert_eq!(m33.live_count(), MCU_VAULT_MAX_SLOTS);
    assert!(matches!(
        m33.alloc_secret(9, &[0x99u8; 16]),
        Err(McuVaultError::VaultFull)
    ));

    assert_eq!(m33.ct_eq_secret(&h_dk, &dk), Ok(true));
    assert_eq!(
        m33.ct_eq_secret(&h_dk, &[0x34u8; MLKEM768_DK_BYTES]),
        Ok(false)
    );
    assert_eq!(m33.ct_eq_secret(&h_sk, &sk), Ok(true));

    // Stale/ABA handle rejection after revoke_and_zeroize.
    let raw_dk = h_dk.to_raw();
    assert!(m33.revoke_and_zeroize(h_dk).is_ok());
    assert!(m33.slots[0].iter().all(|&b| b == 0));
    let stale_dk = srx_pqc_sys::SecretHandle::from_raw(raw_dk);
    assert_eq!(
        m33.ct_eq_secret(&stale_dk, &dk),
        Err(McuVaultError::StaleOrRevokedHandle)
    );
    let h_reused = m33
        .alloc_secret(11, &[0x11u8; 32])
        .unwrap_or_else(|e| panic!("realloc: {e:?}"));
    assert_ne!(h_reused.generation(), stale_dk.generation());
    assert_eq!(
        m33.ct_eq_secret(&stale_dk, &[0x11u8; 32]),
        Err(McuVaultError::StaleOrRevokedHandle)
    );

    // Task reaper clears only owned slots.
    assert_eq!(m33.reap_task(7), Ok(1));
    assert_eq!(m33.ct_eq_secret(&h_t9_a, &[0x77u8; 64]), Ok(true));
    assert_eq!(m33.reap_task(9), Ok(2));
    assert_eq!(m33.live_count(), 1);

    m33.zeroize_all();
    assert_eq!(m33.live_count(), 0);
    assert!(!m33.can_hold_secrets());
    assert!(m33.slots.iter().flatten().all(|&b| b == 0));
}

#[allow(unsafe_code)]
#[test]
fn g17_4_mcu_vault_c_abi_rejects_null_misaligned_and_corrupt_slot_len() {
    use srx_pqc_sys::{
        MCU_ARCH_CORTEX_M33_THUMB2, MCU_VAULT_SLOT_BYTES, McuArch, McuStaticVault, McuVaultError,
        srx_pqc_mcu_vault_alloc, srx_pqc_mcu_vault_ct_eq, srx_pqc_mcu_vault_init,
        srx_pqc_mcu_vault_reap_task, srx_pqc_mcu_vault_revoke_and_zeroize,
        srx_pqc_mcu_vault_zeroize_all,
    };

    let secret = [0xA5u8; 32];
    let mut backing = vec![0xFFu8; core::mem::size_of::<McuStaticVault>() + 16];
    let base_addr = backing.as_mut_ptr() as usize;
    let align = core::mem::align_of::<McuStaticVault>();
    let aligned_addr = (base_addr + align - 1) & !(align - 1);
    let misaligned_ptr = (aligned_addr + 1) as *mut McuStaticVault;
    let aligned_ptr = aligned_addr as *mut McuStaticVault;

    // SAFETY: Null and misaligned pointers must be rejected before dereference.
    unsafe {
        assert_eq!(
            srx_pqc_mcu_vault_init(core::ptr::null_mut(), MCU_ARCH_CORTEX_M33_THUMB2, 1),
            0
        );
        assert_eq!(
            srx_pqc_mcu_vault_init(misaligned_ptr, MCU_ARCH_CORTEX_M33_THUMB2, 1),
            0
        );
        assert_eq!(
            srx_pqc_mcu_vault_alloc(misaligned_ptr, 1, secret.as_ptr(), secret.len()),
            0
        );
        assert_eq!(
            srx_pqc_mcu_vault_ct_eq(misaligned_ptr, 1, secret.as_ptr(), secret.len()),
            0
        );
        assert_eq!(srx_pqc_mcu_vault_revoke_and_zeroize(misaligned_ptr, 1), 0);
        assert_eq!(srx_pqc_mcu_vault_reap_task(misaligned_ptr, 1), 0);
        srx_pqc_mcu_vault_zeroize_all(core::ptr::null_mut());
        srx_pqc_mcu_vault_zeroize_all(misaligned_ptr);

        // Invalid arch / unlocked hw still volatile-wipes stale bytes in `aligned_ptr`.
        assert_eq!(srx_pqc_mcu_vault_init(aligned_ptr, 99, 1), 0);
        let wiped = core::slice::from_raw_parts(
            aligned_ptr.cast::<u8>(),
            core::mem::size_of::<McuStaticVault>(),
        );
        assert!(wiped.iter().all(|&b| b == 0));

        assert_eq!(
            srx_pqc_mcu_vault_init(aligned_ptr, MCU_ARCH_CORTEX_M33_THUMB2, 0),
            0
        );
        assert!(wiped.iter().all(|&b| b == 0));
    }

    // Corrupted slot length must return Err instead of panicking on slice bounds.
    let mut vault = McuStaticVault::new(McuArch::CortexM33Thumb2, true)
        .unwrap_or_else(|e| panic!("m33 init: {e:?}"));
    let handle = vault
        .alloc_secret(1, &secret)
        .unwrap_or_else(|e| panic!("alloc: {e:?}"));
    vault.meta[0].len = (MCU_VAULT_SLOT_BYTES + 1) as u16;
    assert_eq!(
        vault.ct_eq_secret(&handle, &secret),
        Err(McuVaultError::InvalidSecretLength)
    );
    // SAFETY: `vault` is a valid aligned initialized local value.
    unsafe {
        assert_eq!(
            srx_pqc_mcu_vault_ct_eq(&vault, handle.to_raw(), secret.as_ptr(), secret.len()),
            0
        );
    }
}

#[path = "vectors/slhdsa_192s_vec.rs"]
mod slhdsa_192s_vec;

fn hex_decode_exact<const N: usize>(hex: &str) -> Result<[u8; N], String> {
    let bytes = hex.as_bytes();
    if bytes.len() != N * 2 {
        return Err(format!("expected {} hex chars, got {}", N * 2, bytes.len()));
    }
    let nibble = |b: u8| -> Result<u8, String> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            b'A'..=b'F' => Ok(b - b'A' + 10),
            _ => Err(format!("invalid hex byte: {b:#x}")),
        }
    };
    let mut out = [0u8; N];
    for i in 0..N {
        let hi = nibble(bytes[i * 2])?;
        let lo = nibble(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

#[allow(unsafe_code)]
#[test]
fn g17_5_slhdsa_shake_192s_verify_only_openssl_oracle_and_c_abi() -> Result<(), String> {
    use srx_pqc_sys::{
        OID_SLHDSA_SHAKE_192S, SLHDSA_MAX_CTX_BYTES, SLHDSA_SHAKE_192S_PK_BYTES,
        SLHDSA_SHAKE_192S_SIG_BYTES, slhdsa_shake_192s_verify, slhdsa_shake_192s_verify_internal,
        slhdsa_shake_192s_verify_with_oid, srx_pqc_slhdsa_shake_192s_verify,
    };

    assert_eq!(OID_SLHDSA_SHAKE_192S, "2.16.840.1.101.3.4.3.28");
    assert_eq!(SLHDSA_SHAKE_192S_PK_BYTES, 48);
    assert_eq!(SLHDSA_SHAKE_192S_SIG_BYTES, 16_224);

    let pk = hex_decode_exact::<SLHDSA_SHAKE_192S_PK_BYTES>(slhdsa_192s_vec::SLHDSA_PK_HEX)?;
    let sig = hex_decode_exact::<SLHDSA_SHAKE_192S_SIG_BYTES>(slhdsa_192s_vec::SLHDSA_SIG_CTX_HEX)?;
    let msg = b"shulni-fips205-release-manifest";
    let ctx = b"srx.firmware";

    // Pure verify, OID-pinned verify, and C-ABI verify succeed on the OpenSSL 4.1.1 oracle vector.
    assert!(slhdsa_shake_192s_verify(&pk, msg, ctx, &sig));
    assert!(slhdsa_shake_192s_verify_with_oid(
        OID_SLHDSA_SHAKE_192S,
        &pk,
        msg,
        ctx,
        &sig
    ));
    // SAFETY: Fixed-size arrays and slices satisfy the C-ABI contract.
    let abi_rc = unsafe {
        srx_pqc_slhdsa_shake_192s_verify(
            pk.as_ptr(),
            msg.as_ptr(),
            msg.len(),
            ctx.as_ptr(),
            ctx.len(),
            sig.as_ptr(),
        )
    };
    assert_eq!(abi_rc, 1);

    // Internal verify accepts FIPS 205 pure M' = [0x00, ctx.len()] || ctx || msg.
    let mut m_prime = Vec::with_capacity(2 + ctx.len() + msg.len());
    m_prime.push(0x00);
    m_prime.push(ctx.len() as u8);
    m_prime.extend_from_slice(ctx);
    m_prime.extend_from_slice(msg);
    assert!(slhdsa_shake_192s_verify_internal(&pk, &m_prime, &sig));

    // Reject tampered message, wrong context, empty context, oversized context, and downgraded OIDs.
    assert!(!slhdsa_shake_192s_verify(&pk, b"tampered", ctx, &sig));
    assert!(!slhdsa_shake_192s_verify(&pk, msg, b"wrong-ctx", &sig));
    assert!(!slhdsa_shake_192s_verify(&pk, msg, &[], &sig));
    let long_ctx = [0xAAu8; SLHDSA_MAX_CTX_BYTES + 1];
    assert!(!slhdsa_shake_192s_verify(&pk, msg, &long_ctx, &sig));
    for bad_oid in [
        OID_MLDSA65_ED25519_SHA512,
        "1.3.101.112",
        "2.16.840.1.101.3.4.3.26",
        "",
    ] {
        assert!(!slhdsa_shake_192s_verify_with_oid(
            bad_oid, &pk, msg, ctx, &sig
        ));
    }

    // Reject all-zero key/signature and bit flips across pk, R, FORS, and XMSS hypertree.
    let zero_pk = [0u8; SLHDSA_SHAKE_192S_PK_BYTES];
    let zero_sig = [0u8; SLHDSA_SHAKE_192S_SIG_BYTES];
    assert!(!slhdsa_shake_192s_verify(&zero_pk, msg, ctx, &sig));
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &zero_sig));

    let mut bad_pk = pk;
    bad_pk[0] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&bad_pk, msg, ctx, &sig));

    let mut bad_r = sig;
    bad_r[0] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_r));

    let mut bad_fors = sig;
    bad_fors[24] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_fors));

    let mut bad_ht = sig;
    bad_ht[SLHDSA_SHAKE_192S_SIG_BYTES - 1] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_ht));

    Ok(())
}
