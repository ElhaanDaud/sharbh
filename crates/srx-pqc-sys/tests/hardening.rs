//! Hardening integration tests for `srx-pqc-sys`.

use core::mem::size_of;
use core::ptr;
use srx_pqc_sys::{
    COMPSIG_KEYGEN_SEED_BYTES, COMPSIG_SIG_BYTES, COMPSIG_SIGN_RAND_BYTES, COMPSIG_SK_BYTES,
    COMPSIG_VK_BYTES, MLDSA65_KEYGEN_SEED_BYTES, MLDSA65_SIGN_RAND_BYTES, MLDSA65_SK_BYTES,
    MLDSA65_VK_BYTES, MLKEM768_CT_BYTES, MLKEM768_DK_BYTES, MLKEM768_EK_BYTES,
    MLKEM768_ENCAP_SEED_BYTES, MLKEM768_KEYGEN_SEED_BYTES, MLKEM768_SS_BYTES, McuArch,
    McuStaticVault, SrxPqcSlab, SrxPqcSuiteMeta, compsig_keypair, compsig_sign, mldsa65_keypair,
    mlkem768_keypair, srx_pqc_compsig_keypair, srx_pqc_ct_eq, srx_pqc_mldsa65_keypair,
    srx_pqc_mldsa65_sign, srx_pqc_mldsa65_verify, srx_pqc_mlkem768_encapsulate,
    srx_pqc_mlkem768_keypair, srx_pqc_slab_alloc, srx_pqc_slab_ct_eq, srx_pqc_slab_destroy,
    srx_pqc_slab_reap_task, srx_pqc_slab_revoke_and_zeroize, srx_pqc_suite_metadata,
    srx_pqc_zeroize,
};

#[allow(unsafe_code)]
#[test]
fn c_abi_rejects_oversized_msg_len_and_zeroize_ct_eq_bounds() {
    let seed32 = [0x12u8; MLDSA65_KEYGEN_SEED_BYTES];
    let rand32 = [0x34u8; MLDSA65_SIGN_RAND_BYTES];
    let (vk, sk) = mldsa65_keypair(seed32);
    let msg = b"srx-pqc-hardening";
    let ctx = b"ctx";
    let mut sig_out = [0u8; 3309];

    // SAFETY: Valid buffers; oversized lengths must return 0 before dereferencing or slicing.
    unsafe {
        for bad_len in [usize::MAX, (isize::MAX as usize) + 1] {
            assert_eq!(
                srx_pqc_mldsa65_sign(
                    sk.as_ptr(),
                    msg.as_ptr(),
                    bad_len,
                    ctx.as_ptr(),
                    ctx.len(),
                    rand32.as_ptr(),
                    sig_out.as_mut_ptr(),
                ),
                0
            );
            assert_eq!(
                srx_pqc_mldsa65_verify(
                    vk.as_ptr(),
                    msg.as_ptr(),
                    bad_len,
                    ctx.as_ptr(),
                    ctx.len(),
                    sig_out.as_ptr(),
                ),
                0
            );
            assert_eq!(srx_pqc_ct_eq(msg.as_ptr(), msg.as_ptr(), bad_len), 0);
            let mut sentinel = [0xAAu8; 4];
            srx_pqc_zeroize(sentinel.as_mut_ptr(), bad_len);
            assert_eq!(sentinel, [0xAAu8; 4]);
        }
        srx_pqc_zeroize(ptr::null_mut(), 16);
        assert_eq!(srx_pqc_ct_eq(ptr::null(), msg.as_ptr(), 1), 0);
        assert_eq!(srx_pqc_ct_eq(msg.as_ptr(), ptr::null(), 1), 0);
    }
}

#[allow(unsafe_code)]
#[test]
fn c_abi_rejects_unaligned_and_overlapping_output_pointers() {
    // Unaligned suite metadata pointer rejected.
    let mut meta_buf = [0u64; size_of::<SrxPqcSuiteMeta>().div_ceil(8) + 2];
    let unaligned_meta = meta_buf
        .as_mut_ptr()
        .cast::<u8>()
        .wrapping_add(1)
        .cast::<SrxPqcSuiteMeta>();
    assert!(!unaligned_meta.is_aligned());
    // SAFETY: Function checks `is_aligned()` before writing.
    unsafe {
        assert_eq!(srx_pqc_suite_metadata(unaligned_meta), 0);
    }

    // Unaligned slab pointer rejected by all 5 slab exports without dereferencing.
    let mut slab_backing = [0u64; 8];
    let unaligned_slab = slab_backing
        .as_mut_ptr()
        .cast::<u8>()
        .wrapping_add(1)
        .cast::<SrxPqcSlab>();
    let secret = [0x55u8; 16];
    assert!(!unaligned_slab.is_aligned());
    // SAFETY: All five exports check `!slab.is_aligned()` before dereferencing.
    unsafe {
        assert_eq!(
            srx_pqc_slab_alloc(unaligned_slab, 1, secret.as_ptr(), secret.len()),
            0
        );
        assert_eq!(
            srx_pqc_slab_ct_eq(unaligned_slab, 1, secret.as_ptr(), secret.len()),
            0
        );
        assert_eq!(srx_pqc_slab_revoke_and_zeroize(unaligned_slab, 1), 0);
        assert_eq!(srx_pqc_slab_reap_task(unaligned_slab, 1), 0);
        srx_pqc_slab_destroy(unaligned_slab);
    }

    // Overlapping output buffers rejected for ML-KEM-768, ML-DSA-65, and composite keygen/encap.
    let seed64 = [0x21u8; MLKEM768_KEYGEN_SEED_BYTES];
    let seed32 = [0x43u8; MLKEM768_ENCAP_SEED_BYTES];
    let (ek, _dk) = mlkem768_keypair(seed64);
    let mut overlap_kem = [0u8; MLKEM768_EK_BYTES + MLKEM768_DK_BYTES];
    let mut overlap_enc = [0u8; MLKEM768_CT_BYTES + MLKEM768_SS_BYTES];
    let mut overlap_dsa = [0u8; MLDSA65_VK_BYTES + MLDSA65_SK_BYTES];
    let mut overlap_comp = [0u8; COMPSIG_VK_BYTES + COMPSIG_SK_BYTES];

    // SAFETY: Buffers are large enough for both pointers even with overlap.
    unsafe {
        assert_eq!(
            srx_pqc_mlkem768_keypair(
                seed64.as_ptr(),
                overlap_kem.as_mut_ptr(),
                overlap_kem.as_mut_ptr().add(16),
            ),
            0
        );
        assert_eq!(
            srx_pqc_mlkem768_encapsulate(
                ek.as_ptr(),
                seed32.as_ptr(),
                overlap_enc.as_mut_ptr(),
                overlap_enc.as_mut_ptr().add(8),
            ),
            0
        );
        assert_eq!(
            srx_pqc_mldsa65_keypair(
                seed32.as_ptr(),
                overlap_dsa.as_mut_ptr(),
                overlap_dsa.as_mut_ptr().add(32),
            ),
            0
        );
        assert_eq!(
            srx_pqc_compsig_keypair(
                seed64.as_ptr(),
                overlap_comp.as_mut_ptr(),
                overlap_comp.as_mut_ptr().add(64),
            ),
            0
        );
    }
}

#[test]
fn compsig_sign_rejects_zeroized_secret_key_components() {
    let seed64 = [0x61u8; COMPSIG_KEYGEN_SEED_BYTES];
    let rand64 = [0x72u8; COMPSIG_SIGN_RAND_BYTES];
    let Some((_vk, sk)) = compsig_keypair(seed64) else {
        panic!("expected valid composite keypair");
    };
    let msg = b"zero-sk-check";
    let ctx = b"ctx";

    let mut zero_mldsa_sk = sk;
    zero_mldsa_sk[..MLDSA65_SK_BYTES].fill(0);
    assert!(compsig_sign(&zero_mldsa_sk, msg, ctx, rand64).is_none());

    let mut zero_ed_seed = sk;
    zero_ed_seed[MLDSA65_SK_BYTES..].fill(0);
    assert!(compsig_sign(&zero_ed_seed, msg, ctx, rand64).is_none());

    let valid_sig = compsig_sign(&sk, msg, ctx, rand64);
    assert!(valid_sig.is_some());
    if let Some(s) = valid_sig {
        assert_eq!(s.len(), COMPSIG_SIG_BYTES);
    }
}

#[allow(unsafe_code)]
#[test]
fn mcu_vault_zeroize_all_wipes_entire_struct_and_reaps_task() {
    let mut vault = match McuStaticVault::new(McuArch::CortexM33Thumb2, true) {
        Ok(v) => v,
        Err(e) => panic!("vault init failed: {e:?}"),
    };
    let h1 = match vault.alloc_secret(10, &[0xAAu8; 32]) {
        Ok(h) => h,
        Err(e) => panic!("alloc h1 failed: {e:?}"),
    };
    let h2 = match vault.alloc_secret(10, &[0xBBu8; 32]) {
        Ok(h) => h,
        Err(e) => panic!("alloc h2 failed: {e:?}"),
    };
    let h3 = match vault.alloc_secret(20, &[0xCCu8; 32]) {
        Ok(h) => h,
        Err(e) => panic!("alloc h3 failed: {e:?}"),
    };
    assert_eq!(vault.live_count(), 3);
    assert_eq!(vault.reap_task(10), Ok(2));
    assert_eq!(vault.live_count(), 1);
    assert!(vault.ct_eq_secret(&h1, &[0xAAu8; 32]).is_err());
    assert!(vault.ct_eq_secret(&h2, &[0xBBu8; 32]).is_err());
    assert_eq!(vault.ct_eq_secret(&h3, &[0xCCu8; 32]), Ok(true));

    vault.zeroize_all();
    let ptr = (&vault as *const McuStaticVault).cast::<u8>();
    // SAFETY: `vault` is initialized and valid for `size_of::<McuStaticVault>()` readable bytes.
    unsafe {
        for offset in 0..size_of::<McuStaticVault>() {
            assert_eq!(
                ptr::read_volatile(ptr.add(offset)),
                0,
                "residual non-zero byte at offset {offset}"
            );
        }
    }
}

#[cfg(feature = "rustls-provider")]
#[test]
fn rustls_x25519mlkem768_rejects_malformed_shares_and_tls12() {
    use rustls::ProtocolVersion;
    use srx_pqc_sys::rustls_provider::X25519MLKEM768;

    assert!(X25519MLKEM768.usable_for_version(ProtocolVersion::TLSv1_3));
    assert!(!X25519MLKEM768.usable_for_version(ProtocolVersion::TLSv1_2));

    // Truncated, oversized, and invalid-modulus ML-KEM EK client shares rejected.
    let short_client = [0u8; 100];
    let long_client = [0u8; 1217];
    let mut bad_ek_client = [0xFFu8; 1216];
    bad_ek_client[1184..].fill(0x11);
    assert!(X25519MLKEM768.start_and_complete(&short_client).is_err());
    assert!(X25519MLKEM768.start_and_complete(&long_client).is_err());
    assert!(X25519MLKEM768.start_and_complete(&bad_ek_client).is_err());

    // ActiveKeyExchange::complete rejects truncated and oversized server shares.
    let active1 = match X25519MLKEM768.start() {
        Ok(a) => a,
        Err(e) => panic!("start 1 failed: {e}"),
    };
    assert!(active1.complete(&[0u8; 100]).is_err());
    let active2 = match X25519MLKEM768.start() {
        Ok(a) => a,
        Err(e) => panic!("start 2 failed: {e}"),
    };
    assert!(active2.complete(&[0u8; 1121]).is_err());
}

#[allow(unsafe_code)]
#[test]
fn c_abi_slhdsa_rejects_null_and_oversized_bounds() {
    use srx_pqc_sys::{
        SLHDSA_MAX_CTX_BYTES, SLHDSA_SHAKE_192S_PK_BYTES, SLHDSA_SHAKE_192S_SIG_BYTES,
        srx_pqc_slhdsa_shake_192s_verify,
    };

    let vk = [0x11u8; SLHDSA_SHAKE_192S_PK_BYTES];
    let sig = vec![0x22u8; SLHDSA_SHAKE_192S_SIG_BYTES];
    let msg = b"srx-slhdsa-hardening";
    let ctx = b"srx.firmware";
    let long_ctx = [0xAAu8; SLHDSA_MAX_CTX_BYTES + 1];

    // SAFETY: Null pointers and oversized lengths must return 0 before dereferencing or slicing.
    unsafe {
        assert_eq!(
            srx_pqc_slhdsa_shake_192s_verify(
                ptr::null(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_slhdsa_shake_192s_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                ptr::null(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_slhdsa_shake_192s_verify(
                vk.as_ptr(),
                ptr::null(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        assert_eq!(
            srx_pqc_slhdsa_shake_192s_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ptr::null(),
                ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
        for bad_len in [usize::MAX, (isize::MAX as usize) + 1] {
            assert_eq!(
                srx_pqc_slhdsa_shake_192s_verify(
                    vk.as_ptr(),
                    msg.as_ptr(),
                    bad_len,
                    ctx.as_ptr(),
                    ctx.len(),
                    sig.as_ptr(),
                ),
                0
            );
        }
        assert_eq!(
            srx_pqc_slhdsa_shake_192s_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                long_ctx.as_ptr(),
                long_ctx.len(),
                sig.as_ptr(),
            ),
            0
        );
    }
}
