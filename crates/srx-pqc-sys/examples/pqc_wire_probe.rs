#![forbid(unsafe_code)]

//! Cross-track PQC wire-parity probe for `srx-pqc-sys` (`ADR-0010`).

#[path = "../tests/vectors/slhdsa_192s_vec.rs"]
mod slhdsa_192s_vec;

use srx_pqc_sys::{
    COMPSIG_KEYGEN_SEED_BYTES, COMPSIG_SIG_BYTES, COMPSIG_SIGN_RAND_BYTES, COMPSIG_VK_BYTES,
    MLDSA65_KEYGEN_SEED_BYTES, MLDSA65_SIGN_RAND_BYTES, MLKEM768_ENCAP_SEED_BYTES,
    MLKEM768_KEYGEN_SEED_BYTES, OID_MLDSA65_ED25519_SHA512, SLHDSA_SHAKE_192S_PK_BYTES,
    SLHDSA_SHAKE_192S_SIG_BYTES, X25519MLKEM768_CLIENT_SHARE_BYTES, compsig_keypair, compsig_sign,
    compsig_verify_with_oid, mldsa65_keypair, mldsa65_sign, mlkem768_decapsulate,
    mlkem768_encapsulate, mlkem768_keypair, rustls_provider::X25519MLKEM768,
    slhdsa_shake_192s_verify, xwing_combine,
};
use std::env;

const MSG: &[u8] = b"sharbh-cross-track-pqc-wire-parity-v1";
const CTX: &[u8] = b"srx.cross-track";
const SLHDSA_MSG: &[u8] = b"shulni-fips205-release-manifest";
const SLHDSA_CTX: &[u8] = b"srx.firmware";

fn fill_affine<const N: usize>(mul: u8, add: u8) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0usize;
    while i < N {
        out[i] = (i as u8).wrapping_mul(mul).wrapping_add(add);
        i += 1;
    }
    out
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0x0f)] as char);
    }
    out
}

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

fn run_vectors() -> Result<(), String> {
    let mlkem_seed64 = fill_affine::<MLKEM768_KEYGEN_SEED_BYTES>(17, 3);
    let mlkem_encap_seed32 = fill_affine::<MLKEM768_ENCAP_SEED_BYTES>(23, 7);
    let (ek, dk) = mlkem768_keypair(mlkem_seed64);
    let (ct, ss) = mlkem768_encapsulate(&ek, mlkem_encap_seed32)
        .ok_or_else(|| "mlkem768_encapsulate failed".to_owned())?;
    let mut bad_ct = ct;
    bad_ct[0] ^= 0x01;
    let implicit_reject_ss = mlkem768_decapsulate(&dk, &bad_ct);

    let mldsa_seed32 = fill_affine::<MLDSA65_KEYGEN_SEED_BYTES>(29, 11);
    let mldsa_rnd_det = [0u8; MLDSA65_SIGN_RAND_BYTES];
    let mldsa_rnd_hedged = fill_affine::<MLDSA65_SIGN_RAND_BYTES>(31, 13);
    let (dsa_vk, dsa_sk) = mldsa65_keypair(mldsa_seed32);
    let dsa_sig_det = mldsa65_sign(&dsa_sk, MSG, CTX, mldsa_rnd_det)
        .ok_or_else(|| "mldsa65_sign (det) failed".to_owned())?;
    let dsa_sig_hedged = mldsa65_sign(&dsa_sk, MSG, CTX, mldsa_rnd_hedged)
        .ok_or_else(|| "mldsa65_sign (hedged) failed".to_owned())?;

    let ss_m = fill_affine::<32>(3, 1);
    let ss_x = fill_affine::<32>(5, 2);
    let ct_x = fill_affine::<32>(7, 4);
    let pk_x = fill_affine::<32>(11, 6);
    let xwing_ss = xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x);

    let compsig_seed64 = fill_affine::<COMPSIG_KEYGEN_SEED_BYTES>(37, 19);
    let compsig_rand64 = fill_affine::<COMPSIG_SIGN_RAND_BYTES>(41, 23);
    let (comp_vk, comp_sk) =
        compsig_keypair(compsig_seed64).ok_or_else(|| "compsig_keypair failed".to_owned())?;
    let comp_sig = compsig_sign(&comp_sk, MSG, CTX, compsig_rand64)
        .ok_or_else(|| "compsig_sign failed".to_owned())?;

    let slh_pk = hex_decode_exact::<SLHDSA_SHAKE_192S_PK_BYTES>(slhdsa_192s_vec::SLHDSA_PK_HEX)?;
    let slh_sig =
        hex_decode_exact::<SLHDSA_SHAKE_192S_SIG_BYTES>(slhdsa_192s_vec::SLHDSA_SIG_CTX_HEX)?;
    let slh_ok = slhdsa_shake_192s_verify(&slh_pk, SLHDSA_MSG, SLHDSA_CTX, &slh_sig);
    let mut slh_bad = slh_sig;
    slh_bad[24] ^= 0x01;
    let slh_tamper_reject = !slhdsa_shake_192s_verify(&slh_pk, SLHDSA_MSG, SLHDSA_CTX, &slh_bad);

    println!(
        "mlkem768_ek_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&ek))
    );
    println!(
        "mlkem768_dk_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&dk))
    );
    println!(
        "mlkem768_ct_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&ct))
    );
    println!("mlkem768_ss={}", hex_encode(&ss));
    println!(
        "mlkem768_implicit_reject_ss={}",
        hex_encode(&implicit_reject_ss)
    );
    println!(
        "mldsa65_vk_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&dsa_vk))
    );
    println!(
        "mldsa65_sk_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&dsa_sk))
    );
    println!(
        "mldsa65_sig_det_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&dsa_sig_det))
    );
    println!(
        "mldsa65_sig_hedged_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&dsa_sig_hedged))
    );
    println!("xwing_ss={}", hex_encode(&xwing_ss));
    println!(
        "compsig_vk_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&comp_vk))
    );
    println!(
        "compsig_sk_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&comp_sk))
    );
    println!(
        "compsig_sig_sha3={}",
        hex_encode(&libcrux_sha3::sha256(&comp_sig))
    );
    println!("compsig_vk_hex={}", hex_encode(&comp_vk));
    println!("compsig_sig_hex={}", hex_encode(&comp_sig));
    println!("slhdsa_192s_verify_ok={}", u8::from(slh_ok));
    println!("slhdsa_192s_tamper_reject={}", u8::from(slh_tamper_reject));
    Ok(())
}

fn run_encap_x25519mlkem768(client_share_hex: &str) -> Result<(), String> {
    let client_share =
        hex_decode_exact::<{ X25519MLKEM768_CLIENT_SHARE_BYTES as usize }>(client_share_hex)?;
    let completed = X25519MLKEM768
        .start_and_complete(&client_share)
        .map_err(|e| format!("X25519MLKEM768 start_and_complete failed: {e}"))?;
    println!(
        "x25519_mlkem768_server_share={}",
        hex_encode(&completed.pub_key)
    );
    println!(
        "x25519_mlkem768_server_ss={}",
        hex_encode(completed.secret.secret_bytes())
    );
    Ok(())
}

fn run_verify_compsig(vk_hex: &str, sig_hex: &str) -> Result<(), String> {
    let vk = hex_decode_exact::<COMPSIG_VK_BYTES>(vk_hex)?;
    let sig = hex_decode_exact::<COMPSIG_SIG_BYTES>(sig_hex)?;
    if !compsig_verify_with_oid(OID_MLDSA65_ED25519_SHA512, &vk, MSG, CTX, &sig) {
        return Err("compsig_verify_with_oid rejected signature".to_owned());
    }
    println!("compsig_cross_verify=1");
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("vectors") if args.len() == 1 => run_vectors(),
        Some("encap-x25519mlkem768") if args.len() == 2 => run_encap_x25519mlkem768(&args[1]),
        Some("verify-compsig") if args.len() == 3 => run_verify_compsig(&args[1], &args[2]),
        _ => Err(
            "usage: pqc_wire_probe <vectors | encap-x25519mlkem768 <hex> | verify-compsig <vk_hex> <sig_hex>>"
                .to_owned(),
        ),
    }
}
