#![deny(unsafe_code)]

//! Excluded non-LTO C-ABI static archive for Track A and Track B PQC primitives (`ADR-0010`).

use core::hint::black_box;
use core::ptr;
use core::sync::atomic::{Ordering, compiler_fence};

/// Frozen C-ABI version exported by `srx-pqc-sys`.
pub const SRX_PQC_ABI_VERSION: u32 = 1;

/// `draft-ietf-lamps-pq-composite-sigs` OID for `id-MLDSA65-Ed25519-SHA512` (`ADR-0010`).
pub const OID_MLDSA65_ED25519_SHA512: &str = "1.3.6.1.5.5.7.6.48";

/// Domain-separation label for `COMPSIG-MLDSA65-Ed25519-SHA512` (`ADR-0010`).
pub const COMPSIG_MLDSA65_ED25519_LABEL: &str = "COMPSIG-MLDSA65-Ed25519-SHA512";

/// Trailing 6-byte `X-Wing` combiner label `\.//^\` (`draft-connolly-cfrg-xwing-kem` `-04`..`-11`).
pub const XWING_LABEL: [u8; 6] = [0x5c, 0x2e, 0x2f, 0x2f, 0x5e, 0x5c];

/// `RFC 10024` `X25519MLKEM768` client key share length in bytes.
pub const X25519MLKEM768_CLIENT_SHARE_BYTES: u32 = 1216;

/// `RFC 10024` `X25519MLKEM768` server key share length in bytes.
pub const X25519MLKEM768_SERVER_SHARE_BYTES: u32 = 1120;

/// FIPS 203 `ML-KEM-768` encapsulation (public) key length in bytes.
pub const MLKEM768_EK_BYTES: usize = 1184;

/// FIPS 203 `ML-KEM-768` decapsulation (private) key length in bytes.
pub const MLKEM768_DK_BYTES: usize = 2400;

/// FIPS 203 `ML-KEM-768` ciphertext length in bytes.
pub const MLKEM768_CT_BYTES: usize = 1088;

/// FIPS 203 `ML-KEM-768` shared secret length in bytes.
pub const MLKEM768_SS_BYTES: usize = 32;

/// FIPS 203 `ML-KEM-768` key generation seed length in bytes.
pub const MLKEM768_KEYGEN_SEED_BYTES: usize = 64;

/// FIPS 203 `ML-KEM-768` encapsulation randomness length in bytes.
pub const MLKEM768_ENCAP_SEED_BYTES: usize = 32;

/// C-ABI metadata descriptor matching `srx_pqc_suite_meta_t` in `abi/srx_pqc_sys.h`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPqcSuiteMeta {
    pub abi_version: u32,
    pub client_share_bytes: u32,
    pub server_share_bytes: u32,
    pub xwing_label_len: u32,
    pub xwing_label: [u8; 6],
    pub reserved: [u8; 2],
}

/// Returns the frozen C-ABI version (`SRX_PQC_ABI_VERSION`).
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn srx_pqc_abi_version() -> u32 {
    SRX_PQC_ABI_VERSION
}

/// Wipes `len` bytes starting at `ptr` using volatile writes and a full compiler fence.
///
/// # Safety
/// Callers must pass either a null pointer (no-op) or a valid writable buffer of `len` bytes.
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_zeroize(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let mut i = 0usize;
    while i < len {
        // SAFETY: Caller guarantees `ptr` is valid for `len` writable bytes when non-null.
        unsafe {
            ptr::write_volatile(ptr.add(i), 0u8);
        }
        i += 1;
    }
    compiler_fence(Ordering::SeqCst);
}

/// Compares `len` bytes at `a` and `b` in constant time, returning `1` when equal or `0` otherwise.
///
/// # Safety
/// Callers must pass either null pointers (returns `0`) or valid readable buffers of `len` bytes.
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_ct_eq(a: *const u8, b: *const u8, len: usize) -> u8 {
    if a.is_null() || b.is_null() {
        return 0;
    }
    let mut diff: u8 = 0;
    let mut i = 0usize;
    while i < len {
        // SAFETY: Caller guarantees both non-null pointers are valid for `len` readable bytes.
        let ba = unsafe { ptr::read_volatile(a.add(i)) };
        // SAFETY: Caller guarantees both non-null pointers are valid for `len` readable bytes.
        let bb = unsafe { ptr::read_volatile(b.add(i)) };
        diff |= ba ^ bb;
        i += 1;
    }
    u8::from(black_box(diff) == 0)
}

/// Writes pinned `ADR-0010` suite metadata into `out`, returning `1` on success or `0` on null.
///
/// # Safety
/// Callers must pass either null (returns `0`) or a valid writable `SrxPqcSuiteMeta` pointer.
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_suite_metadata(out: *mut SrxPqcSuiteMeta) -> u8 {
    if out.is_null() {
        return 0;
    }
    // SAFETY: Caller guarantees non-null `out` is aligned and writable for `SrxPqcSuiteMeta`.
    unsafe {
        ptr::write(out, suite_metadata());
    }
    1
}

/// Safe Rust wrapper over `srx_pqc_zeroize`.
#[allow(unsafe_code)]
pub fn zeroize_slice(buf: &mut [u8]) {
    // SAFETY: `buf.as_mut_ptr()` is valid for `buf.len()` writable bytes.
    unsafe {
        srx_pqc_zeroize(buf.as_mut_ptr(), buf.len());
    }
}

/// Safe Rust wrapper over `srx_pqc_ct_eq`.
#[allow(unsafe_code)]
pub fn ct_eq_slices(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    // SAFETY: `a` and `b` share equal length and are valid for readable bytes.
    unsafe { srx_pqc_ct_eq(a.as_ptr(), b.as_ptr(), a.len()) == 1 }
}

/// Returns pinned `ADR-0010` suite metadata.
pub const fn suite_metadata() -> SrxPqcSuiteMeta {
    SrxPqcSuiteMeta {
        abi_version: SRX_PQC_ABI_VERSION,
        client_share_bytes: X25519MLKEM768_CLIENT_SHARE_BYTES,
        server_share_bytes: X25519MLKEM768_SERVER_SHARE_BYTES,
        xwing_label_len: XWING_LABEL.len() as u32,
        xwing_label: XWING_LABEL,
        reserved: [0; 2],
    }
}

/// Generates a deterministic FIPS 203 `ML-KEM-768` keypair via `libcrux-ml-kem`.
///
/// # Safety
/// Callers must pass non-null valid pointers for `seed64` (64 B), `ek_out` (1,184 B), and `dk_out` (2,400 B).
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_mlkem768_keypair(
    seed64: *const u8,
    ek_out: *mut u8,
    dk_out: *mut u8,
) -> u8 {
    if seed64.is_null() || ek_out.is_null() || dk_out.is_null() {
        return 0;
    }
    let mut seed = [0u8; MLKEM768_KEYGEN_SEED_BYTES];
    // SAFETY: Caller guarantees non-null `seed64` is readable for `MLKEM768_KEYGEN_SEED_BYTES`.
    unsafe {
        ptr::copy_nonoverlapping(seed64, seed.as_mut_ptr(), MLKEM768_KEYGEN_SEED_BYTES);
    }
    let key_pair = libcrux_ml_kem::mlkem768::generate_key_pair(seed);
    zeroize_slice(&mut seed);
    // SAFETY: Caller guarantees non-null `ek_out` (1,184 B) and `dk_out` (2,400 B) are writable.
    unsafe {
        ptr::copy_nonoverlapping(
            key_pair.public_key().as_slice().as_ptr(),
            ek_out,
            MLKEM768_EK_BYTES,
        );
        ptr::copy_nonoverlapping(
            key_pair.private_key().as_slice().as_ptr(),
            dk_out,
            MLKEM768_DK_BYTES,
        );
    }
    1
}

/// Encapsulates a shared secret to an `ML-KEM-768` public key after FIPS 203 modulus validation.
///
/// Returns `1` on success or `0` on null pointer or invalid public key encoding.
///
/// # Safety
/// Callers must pass non-null valid pointers for `ek` (1,184 B), `seed32` (32 B), `ct_out` (1,088 B), and `ss_out` (32 B).
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_mlkem768_encapsulate(
    ek: *const u8,
    seed32: *const u8,
    ct_out: *mut u8,
    ss_out: *mut u8,
) -> u8 {
    if ek.is_null() || seed32.is_null() || ct_out.is_null() || ss_out.is_null() {
        return 0;
    }
    let mut ek_arr = [0u8; MLKEM768_EK_BYTES];
    let mut rand = [0u8; MLKEM768_ENCAP_SEED_BYTES];
    // SAFETY: Caller guarantees `ek` (1,184 B) and `seed32` (32 B) are readable.
    unsafe {
        ptr::copy_nonoverlapping(ek, ek_arr.as_mut_ptr(), MLKEM768_EK_BYTES);
        ptr::copy_nonoverlapping(seed32, rand.as_mut_ptr(), MLKEM768_ENCAP_SEED_BYTES);
    }
    let pk = libcrux_ml_kem::mlkem768::MlKem768PublicKey::from(ek_arr);
    if !libcrux_ml_kem::mlkem768::validate_public_key(&pk) {
        zeroize_slice(&mut rand);
        return 0;
    }
    let (ct, mut ss) = libcrux_ml_kem::mlkem768::encapsulate(&pk, rand);
    zeroize_slice(&mut rand);
    // SAFETY: Caller guarantees `ct_out` (1,088 B) and `ss_out` (32 B) are writable.
    unsafe {
        ptr::copy_nonoverlapping(ct.as_slice().as_ptr(), ct_out, MLKEM768_CT_BYTES);
        ptr::copy_nonoverlapping(ss.as_ptr(), ss_out, MLKEM768_SS_BYTES);
    }
    zeroize_slice(&mut ss);
    1
}

/// Decapsulates an `ML-KEM-768` ciphertext with FIPS 203 implicit rejection.
///
/// # Safety
/// Callers must pass non-null valid pointers for `dk` (2,400 B), `ct` (1,088 B), and `ss_out` (32 B).
#[inline(never)]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn srx_pqc_mlkem768_decapsulate(
    dk: *const u8,
    ct: *const u8,
    ss_out: *mut u8,
) -> u8 {
    if dk.is_null() || ct.is_null() || ss_out.is_null() {
        return 0;
    }
    let mut dk_arr = [0u8; MLKEM768_DK_BYTES];
    let mut ct_arr = [0u8; MLKEM768_CT_BYTES];
    // SAFETY: Caller guarantees `dk` (2,400 B) and `ct` (1,088 B) are readable.
    unsafe {
        ptr::copy_nonoverlapping(dk, dk_arr.as_mut_ptr(), MLKEM768_DK_BYTES);
        ptr::copy_nonoverlapping(ct, ct_arr.as_mut_ptr(), MLKEM768_CT_BYTES);
    }
    let sk = libcrux_ml_kem::mlkem768::MlKem768PrivateKey::from(dk_arr);
    let ct_val = libcrux_ml_kem::mlkem768::MlKem768Ciphertext::from(ct_arr);
    zeroize_slice(&mut dk_arr);
    let mut ss = libcrux_ml_kem::mlkem768::decapsulate(&sk, &ct_val);
    // SAFETY: Caller guarantees `ss_out` (32 B) is writable.
    unsafe {
        ptr::copy_nonoverlapping(ss.as_ptr(), ss_out, MLKEM768_SS_BYTES);
    }
    zeroize_slice(&mut ss);
    1
}

/// Safe Rust wrapper for deterministic FIPS 203 `ML-KEM-768` keypair generation.
#[allow(unsafe_code)]
pub fn mlkem768_keypair(
    mut seed64: [u8; MLKEM768_KEYGEN_SEED_BYTES],
) -> ([u8; MLKEM768_EK_BYTES], [u8; MLKEM768_DK_BYTES]) {
    let mut ek = [0u8; MLKEM768_EK_BYTES];
    let mut dk = [0u8; MLKEM768_DK_BYTES];
    // SAFETY: Fixed-size arrays match the C-ABI buffer lengths exactly.
    unsafe {
        srx_pqc_mlkem768_keypair(seed64.as_ptr(), ek.as_mut_ptr(), dk.as_mut_ptr());
    }
    zeroize_slice(&mut seed64);
    (ek, dk)
}

/// Safe Rust wrapper for FIPS 203 `ML-KEM-768` encapsulation (returns `None` on invalid public key).
#[allow(unsafe_code)]
pub fn mlkem768_encapsulate(
    ek: &[u8; MLKEM768_EK_BYTES],
    mut seed32: [u8; MLKEM768_ENCAP_SEED_BYTES],
) -> Option<([u8; MLKEM768_CT_BYTES], [u8; MLKEM768_SS_BYTES])> {
    let mut ct = [0u8; MLKEM768_CT_BYTES];
    let mut ss = [0u8; MLKEM768_SS_BYTES];
    // SAFETY: Fixed-size arrays match the C-ABI buffer lengths exactly.
    let rc = unsafe {
        srx_pqc_mlkem768_encapsulate(ek.as_ptr(), seed32.as_ptr(), ct.as_mut_ptr(), ss.as_mut_ptr())
    };
    zeroize_slice(&mut seed32);
    if rc == 1 {
        Some((ct, ss))
    } else {
        None
    }
}

/// Safe Rust wrapper for FIPS 203 `ML-KEM-768` decapsulation with implicit rejection.
#[allow(unsafe_code)]
pub fn mlkem768_decapsulate(
    dk: &[u8; MLKEM768_DK_BYTES],
    ct: &[u8; MLKEM768_CT_BYTES],
) -> [u8; MLKEM768_SS_BYTES] {
    let mut ss = [0u8; MLKEM768_SS_BYTES];
    // SAFETY: Fixed-size arrays match the C-ABI buffer lengths exactly.
    unsafe {
        srx_pqc_mlkem768_decapsulate(dk.as_ptr(), ct.as_ptr(), ss.as_mut_ptr());
    }
    ss
}
