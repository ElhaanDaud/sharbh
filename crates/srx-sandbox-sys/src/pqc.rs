//! Narrow `G17.5` `id-MLDSA65-Ed25519-SHA512` FFI seam over excluded `srx-pqc-sys` (`ADR-0017`).

use crate::SandboxSysError;

/// Domain-separation context passed to `srx_pqc_compsig_{sign,verify}` for `.srx-depot/` manifests.
pub const PQC_BUNDLE_DOMAIN: &[u8] = b"SRX-BUNDLE-MANIFEST-V1\0";

/// Composite key generation seed length (`ML-DSA-65` 32 B + `Ed25519` 32 B).
pub const PQC_COMPSIG_KEYGEN_SEED_BYTES: usize = 64;

/// Composite signing randomness length (`r` 32 B + `ML-DSA-65` 32 B).
pub const PQC_COMPSIG_SIGN_RAND_BYTES: usize = 64;

/// Composite verification (public) key length (`1,952 + 32 = 1,984 B`).
pub const PQC_COMPSIG_VK_BYTES: usize = 1_984;

/// Composite signing (private) key length (`4,032 + 32 = 4,064 B`).
pub const PQC_COMPSIG_SK_BYTES: usize = 4_064;

/// Composite detached signature length (`r` 32 B + `ML-DSA-65` 3,309 B + `Ed25519` 64 B = `3,405 B`).
pub const PQC_COMPSIG_SIG_BYTES: usize = 3_405;

/// Maximum domain context length accepted by `srx-pqc-sys`.
pub const PQC_MAX_CTX_BYTES: usize = 255;

#[cfg(not(srx_pqc_sys_linked))]
const PQC_ARCHIVE_MISSING_MSG: &str = "srx-pqc-sys G17.5 archive absent; build libsrx_pqc_sys.a via `cargo xtask pqc verify-archive` and set SRX_PQC_SYS_LIB_DIR";

/// Returns `true` only when the excluded `srx-pqc-sys` static archive is linked at build time.
pub const fn is_pqc_archive_linked() -> bool {
    cfg!(srx_pqc_sys_linked)
}

#[cfg(srx_pqc_sys_linked)]
#[allow(unsafe_code)]
// SAFETY: These C-ABI symbols are exported by the excluded srx-pqc-sys static archive with matching signatures when srx_pqc_sys_linked is enabled.
unsafe extern "C" {
    fn srx_pqc_compsig_keypair(seed64: *const u8, vk_out: *mut u8, sk_out: *mut u8) -> u8;
    fn srx_pqc_compsig_sign(
        sk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        rand64: *const u8,
        sig_out: *mut u8,
    ) -> u8;
    fn srx_pqc_compsig_verify(
        vk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        sig: *const u8,
    ) -> u8;
}

/// Generates a deterministic composite `id-MLDSA65-Ed25519-SHA512` keypair.
pub fn compsig_keypair(
    seed64: &[u8; PQC_COMPSIG_KEYGEN_SEED_BYTES],
) -> Result<([u8; PQC_COMPSIG_VK_BYTES], [u8; PQC_COMPSIG_SK_BYTES]), SandboxSysError> {
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut vk = [0u8; PQC_COMPSIG_VK_BYTES];
        let mut sk = [0u8; PQC_COMPSIG_SK_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `seed64`, `vk`, and `sk` are valid non-overlapping buffers matching ABI lengths.
        let rc =
            unsafe { srx_pqc_compsig_keypair(seed64.as_ptr(), vk.as_mut_ptr(), sk.as_mut_ptr()) };
        if rc == 1 {
            Ok((vk, sk))
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_compsig_keypair failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = seed64;
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Signs `msg` under domain context `ctx` with composite `id-MLDSA65-Ed25519-SHA512`.
pub fn compsig_sign(
    sk: &[u8; PQC_COMPSIG_SK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    rand64: &[u8; PQC_COMPSIG_SIGN_RAND_BYTES],
) -> Result<[u8; PQC_COMPSIG_SIG_BYTES], SandboxSysError> {
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut sig = [0u8; PQC_COMPSIG_SIG_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `sk`, `rand64`, and `sig` match exact ABI sizes; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_compsig_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                rand64.as_ptr(),
                sig.as_mut_ptr(),
            )
        };
        if rc == 1 {
            Ok(sig)
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_compsig_sign failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (sk, msg, rand64);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Verifies a composite `id-MLDSA65-Ed25519-SHA512` signature (`Ok(true)` valid, `Ok(false)` rejected).
pub fn compsig_verify(
    vk: &[u8; PQC_COMPSIG_VK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8; PQC_COMPSIG_SIG_BYTES],
) -> Result<bool, SandboxSysError> {
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        #[allow(unsafe_code)]
        // SAFETY: `vk` and `sig` match exact ABI sizes; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            )
        };
        Ok(rc == 1)
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (vk, msg, sig);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_constants_match_header() {
        assert_eq!(PQC_COMPSIG_KEYGEN_SEED_BYTES, 64);
        assert_eq!(PQC_COMPSIG_SIGN_RAND_BYTES, 64);
        assert_eq!(PQC_COMPSIG_VK_BYTES, 1_984);
        assert_eq!(PQC_COMPSIG_SK_BYTES, 4_064);
        assert_eq!(PQC_COMPSIG_SIG_BYTES, 3_405);
        assert_eq!(PQC_BUNDLE_DOMAIN, b"SRX-BUNDLE-MANIFEST-V1\0");
    }

    #[test]
    fn rejects_oversized_context_and_fails_closed_without_archive() {
        let sk = [0u8; PQC_COMPSIG_SK_BYTES];
        let vk = [0u8; PQC_COMPSIG_VK_BYTES];
        let sig = [0u8; PQC_COMPSIG_SIG_BYTES];
        let rand = [0u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        let seed = [0u8; PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let long_ctx = [0x41u8; PQC_MAX_CTX_BYTES + 1];

        assert!(compsig_sign(&sk, b"m", &long_ctx, &rand).is_err());
        assert!(compsig_verify(&vk, b"m", &long_ctx, &sig).is_err());

        if !is_pqc_archive_linked() {
            assert!(matches!(
                compsig_keypair(&seed),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                compsig_sign(&sk, b"m", PQC_BUNDLE_DOMAIN, &rand),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                compsig_verify(&vk, b"m", PQC_BUNDLE_DOMAIN, &sig),
                Err(SandboxSysError::Unsupported(_))
            ));
        }
    }

    #[test]
    #[cfg(srx_pqc_sys_linked)]
    fn live_archive_compsig_roundtrip_and_tamper_rejection() -> Result<(), SandboxSysError> {
        assert!(is_pqc_archive_linked());
        let seed = [0x42u8; PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let rand = [0x77u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        let msg = b"format_version = 1\nbundle_id = \"live-g17-5\"\n";

        let (vk, sk) = compsig_keypair(&seed)?;
        let sig = compsig_sign(&sk, msg, PQC_BUNDLE_DOMAIN, &rand)?;
        assert_eq!(sig.len(), PQC_COMPSIG_SIG_BYTES);
        assert!(sig.iter().any(|&b| b != 0));
        assert!(compsig_verify(&vk, msg, PQC_BUNDLE_DOMAIN, &sig)?);

        let mut bad_msg = msg.to_vec();
        bad_msg[0] ^= 0x01;
        assert!(!compsig_verify(&vk, &bad_msg, PQC_BUNDLE_DOMAIN, &sig)?);

        let mut bad_ctx = PQC_BUNDLE_DOMAIN.to_vec();
        bad_ctx[0] ^= 0x01;
        assert!(!compsig_verify(&vk, msg, &bad_ctx, &sig)?);

        let mut bad_sig = sig;
        bad_sig[17] ^= 0x01;
        assert!(!compsig_verify(&vk, msg, PQC_BUNDLE_DOMAIN, &bad_sig)?);
        Ok(())
    }
}
