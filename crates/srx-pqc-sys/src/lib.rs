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
