use srx_pqc_sys::{
    COMPSIG_MLDSA65_ED25519_LABEL, OID_MLDSA65_ED25519_SHA512, SRX_PQC_ABI_VERSION,
    SrxPqcSuiteMeta, X25519MLKEM768_CLIENT_SHARE_BYTES, X25519MLKEM768_SERVER_SHARE_BYTES,
    XWING_LABEL, ct_eq_slices, suite_metadata, zeroize_slice,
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
