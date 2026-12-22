#![forbid(unsafe_code)]

//! RFC 7748 X25519 key agreement in constant time for push decryption.

use crate::MobileError;
use ring::rand::{SecureRandom, SystemRandom};
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, Zeroizing};

/// RFC 7748 Curve25519 basepoint `u = 9`.
const BASEPOINT_U9: [u8; 32] = {
    let mut b = [0u8; 32];
    b[0] = 9;
    b
};

/// Mask for a 51-bit limb in radix-2^51 field representation.
const MASK51: u64 = (1u64 << 51) - 1;

/// Curve25519 constant `(A - 2) / 4 = (486662 - 2) / 4 = 121665`.
const A24: u128 = 121_665;

/// Trait for a device X25519 static key (software or hardware enclave).
pub trait DeviceX25519Key: Send + Sync {
    /// Returns the 32-byte Curve25519 public key in little-endian order.
    fn public_key(&self) -> [u8; 32];

    /// Computes a 32-byte shared secret with `peer_public`. Zeroizes on drop and rejects low-order points.
    fn agree_x25519(&self, peer_public: &[u8; 32]) -> Result<Zeroizing<[u8; 32]>, MobileError>;
}

/// Software static X25519 key that zeroizes on drop.
pub struct StaticX25519Key {
    secret: [u8; 32],
    public: [u8; 32],
}

impl std::fmt::Debug for StaticX25519Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StaticX25519Key")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

impl Drop for StaticX25519Key {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

impl StaticX25519Key {
    /// Builds a clamped static X25519 key (RFC 7748) from 32 secret bytes.
    pub fn from_secret_bytes(mut secret: [u8; 32]) -> Self {
        clamp_scalar(&mut secret);
        let public = x25519_scalar_mult(&secret, &BASEPOINT_U9);
        Self { secret, public }
    }

    /// Generates a fresh static X25519 key from the system CSPRNG.
    pub fn generate() -> Result<Self, MobileError> {
        let rng = SystemRandom::new();
        let mut raw = Zeroizing::new([0u8; 32]);
        rng.fill(raw.as_mut())
            .map_err(|_| MobileError::InvalidSignature)?;
        Ok(Self::from_secret_bytes(*raw))
    }
}

impl DeviceX25519Key for StaticX25519Key {
    fn public_key(&self) -> [u8; 32] {
        self.public
    }

    fn agree_x25519(&self, peer_public: &[u8; 32]) -> Result<Zeroizing<[u8; 32]>, MobileError> {
        let shared = Zeroizing::new(x25519_scalar_mult(&self.secret, peer_public));
        if bool::from(shared.ct_eq(&[0u8; 32])) {
            return Err(MobileError::InvalidSignature);
        }
        Ok(shared)
    }
}

/// Computes RFC 7748 `X25519(k, u)` in constant time without heap allocation.
pub(crate) fn x25519_scalar_mult(scalar: &[u8; 32], point: &[u8; 32]) -> [u8; 32] {
    let mut k = *scalar;
    clamp_scalar(&mut k);

    let x_1 = fe_from_bytes(point);
    let mut x_2 = FE_ONE;
    let mut z_2 = FE_ZERO;
    let mut x_3 = x_1;
    let mut z_3 = FE_ONE;
    let mut swap: u64 = 0;

    for t in (0..255usize).rev() {
        let k_t = u64::from((k[t >> 3] >> (t & 7)) & 1);
        swap ^= k_t;
        fe_cswap(&mut x_2, &mut x_3, swap);
        fe_cswap(&mut z_2, &mut z_3, swap);
        swap = k_t;

        let a = fe_add(&x_2, &z_2);
        let aa = fe_sq(&a);
        let b = fe_sub(&x_2, &z_2);
        let bb = fe_sq(&b);
        let e = fe_sub(&aa, &bb);
        let c = fe_add(&x_3, &z_3);
        let d = fe_sub(&x_3, &z_3);
        let da = fe_mul(&d, &a);
        let cb = fe_mul(&c, &b);
        let t0 = fe_add(&da, &cb);
        x_3 = fe_sq(&t0);
        let t1 = fe_sub(&da, &cb);
        let t2 = fe_sq(&t1);
        z_3 = fe_mul(&x_1, &t2);
        x_2 = fe_mul(&aa, &bb);
        let e_a24 = fe_mul_a24(&e);
        let t3 = fe_add(&aa, &e_a24);
        z_2 = fe_mul(&e, &t3);
    }

    fe_cswap(&mut x_2, &mut x_3, swap);
    fe_cswap(&mut z_2, &mut z_3, swap);
    k.zeroize();

    let mut inv_z2 = fe_invert(&z_2);
    let mut res = fe_mul(&x_2, &inv_z2);
    let out = fe_to_bytes(&res);
    x_2.zeroize();
    z_2.zeroize();
    x_3.zeroize();
    z_3.zeroize();
    inv_z2.zeroize();
    res.zeroize();
    out
}

#[inline]
fn clamp_scalar(k: &mut [u8; 32]) {
    k[0] &= 248;
    k[31] &= 127;
    k[31] |= 64;
}

/// Element of `GF(2^255 - 19)` stored as 5 radix-`2^51` limbs.
type Fe = [u64; 5];

const FE_ZERO: Fe = [0, 0, 0, 0, 0];
const FE_ONE: Fe = [1, 0, 0, 0, 0];

#[inline]
fn fe_from_bytes(bytes: &[u8; 32]) -> Fe {
    let load64 = |offset: usize| -> u64 {
        u64::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ])
    };
    let h0 = load64(0) & MASK51;
    let h1 = (load64(6) >> 3) & MASK51;
    let h2 = (load64(12) >> 6) & MASK51;
    let h3 = (load64(19) >> 1) & MASK51;
    // RFC 7748 §5: mask off the most significant bit (bit 255) of the u-coordinate.
    let h4 = (load64(24) >> 12) & MASK51;
    [h0, h1, h2, h3, h4]
}

#[inline]
fn fe_add(a: &Fe, b: &Fe) -> Fe {
    [
        a[0] + b[0],
        a[1] + b[1],
        a[2] + b[2],
        a[3] + b[3],
        a[4] + b[4],
    ]
}

#[inline]
fn fe_sub(a: &Fe, b: &Fe) -> Fe {
    // Add `2 * p` (each limb >= max limb of `b`) before subtraction to prevent underflow.
    const P0: u64 = 0x000f_ffff_ffff_ffda; // 2 * (2^51 - 19)
    const P1234: u64 = 0x000f_ffff_ffff_fffe; // 2 * (2^51 - 1)
    let mut r = [
        (a[0] + P0) - b[0],
        (a[1] + P1234) - b[1],
        (a[2] + P1234) - b[2],
        (a[3] + P1234) - b[3],
        (a[4] + P1234) - b[4],
    ];
    fe_reduce_weak(&mut r);
    r
}

#[inline]
fn fe_reduce_weak(a: &mut Fe) {
    let c0 = a[0] >> 51;
    a[0] &= MASK51;
    a[1] += c0;
    let c1 = a[1] >> 51;
    a[1] &= MASK51;
    a[2] += c1;
    let c2 = a[2] >> 51;
    a[2] &= MASK51;
    a[3] += c2;
    let c3 = a[3] >> 51;
    a[3] &= MASK51;
    a[4] += c3;
    let c4 = a[4] >> 51;
    a[4] &= MASK51;
    a[0] += c4 * 19;
}

#[inline]
fn fe_mul_a24(a: &Fe) -> Fe {
    let mut t0 = u128::from(a[0]) * A24;
    let mut t1 = u128::from(a[1]) * A24;
    let mut t2 = u128::from(a[2]) * A24;
    let mut t3 = u128::from(a[3]) * A24;
    let mut t4 = u128::from(a[4]) * A24;

    t1 += t0 >> 51;
    t0 &= u128::from(MASK51);
    t2 += t1 >> 51;
    t1 &= u128::from(MASK51);
    t3 += t2 >> 51;
    t2 &= u128::from(MASK51);
    t4 += t3 >> 51;
    t3 &= u128::from(MASK51);
    t0 += (t4 >> 51) * 19;
    t4 &= u128::from(MASK51);
    t1 += t0 >> 51;
    t0 &= u128::from(MASK51);

    [t0 as u64, t1 as u64, t2 as u64, t3 as u64, t4 as u64]
}

#[inline]
fn fe_mul(a: &Fe, b: &Fe) -> Fe {
    let a0 = u128::from(a[0]);
    let a1 = u128::from(a[1]);
    let a2 = u128::from(a[2]);
    let a3 = u128::from(a[3]);
    let a4 = u128::from(a[4]);

    let b0 = u128::from(b[0]);
    let b1 = u128::from(b[1]);
    let b2 = u128::from(b[2]);
    let b3 = u128::from(b[3]);
    let b4 = u128::from(b[4]);

    let b1_19 = b1 * 19;
    let b2_19 = b2 * 19;
    let b3_19 = b3 * 19;
    let b4_19 = b4 * 19;

    let mut t0 = a0 * b0 + a1 * b4_19 + a2 * b3_19 + a3 * b2_19 + a4 * b1_19;
    let mut t1 = a0 * b1 + a1 * b0 + a2 * b4_19 + a3 * b3_19 + a4 * b2_19;
    let mut t2 = a0 * b2 + a1 * b1 + a2 * b0 + a3 * b4_19 + a4 * b3_19;
    let mut t3 = a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0 + a4 * b4_19;
    let mut t4 = a0 * b4 + a1 * b3 + a2 * b2 + a3 * b1 + a4 * b0;

    t1 += t0 >> 51;
    t0 &= u128::from(MASK51);
    t2 += t1 >> 51;
    t1 &= u128::from(MASK51);
    t3 += t2 >> 51;
    t2 &= u128::from(MASK51);
    t4 += t3 >> 51;
    t3 &= u128::from(MASK51);
    t0 += (t4 >> 51) * 19;
    t4 &= u128::from(MASK51);
    t1 += t0 >> 51;
    t0 &= u128::from(MASK51);

    [t0 as u64, t1 as u64, t2 as u64, t3 as u64, t4 as u64]
}

#[inline]
fn fe_sq(a: &Fe) -> Fe {
    fe_mul(a, a)
}

#[inline]
fn fe_cswap(a: &mut Fe, b: &mut Fe, choice: u64) {
    let mask = 0u64.wrapping_sub(choice & 1);
    for i in 0..5 {
        let diff = mask & (a[i] ^ b[i]);
        a[i] ^= diff;
        b[i] ^= diff;
    }
}

/// Computes `z^(2^255 - 21)` with the Curve25519 addition chain.
fn fe_invert(z: &Fe) -> Fe {
    let mut t0 = fe_sq(z);
    let mut t1 = fe_sq(&t0);
    t1 = fe_sq(&t1);
    t1 = fe_mul(z, &t1);
    t0 = fe_mul(&t0, &t1);
    let mut t2 = fe_sq(&t0);
    t1 = fe_mul(&t1, &t2);
    t2 = fe_sq(&t1);
    for _ in 0..4 {
        t2 = fe_sq(&t2);
    }
    t1 = fe_mul(&t2, &t1);
    t2 = fe_sq(&t1);
    for _ in 0..9 {
        t2 = fe_sq(&t2);
    }
    t2 = fe_mul(&t2, &t1);
    let mut t3 = fe_sq(&t2);
    for _ in 0..19 {
        t3 = fe_sq(&t3);
    }
    t2 = fe_mul(&t3, &t2);
    t2 = fe_sq(&t2);
    for _ in 0..9 {
        t2 = fe_sq(&t2);
    }
    t1 = fe_mul(&t2, &t1);
    t2 = fe_sq(&t1);
    for _ in 0..49 {
        t2 = fe_sq(&t2);
    }
    t2 = fe_mul(&t2, &t1);
    t3 = fe_sq(&t2);
    for _ in 0..99 {
        t3 = fe_sq(&t3);
    }
    t2 = fe_mul(&t3, &t2);
    t2 = fe_sq(&t2);
    for _ in 0..49 {
        t2 = fe_sq(&t2);
    }
    t1 = fe_mul(&t2, &t1);
    t1 = fe_sq(&t1);
    for _ in 0..4 {
        t1 = fe_sq(&t1);
    }
    fe_mul(&t1, &t0)
}

/// Reduces `a` modulo `p = 2^255 - 19` and encodes it as 32 canonical little-endian bytes.
fn fe_to_bytes(a: &Fe) -> [u8; 32] {
    let mut h = *a;
    fe_reduce_weak(&mut h);
    fe_reduce_weak(&mut h);

    // Compute `q = (h + 19) >> 255` in constant time (`q` is 1 if and only if `h >= 2^255 - 19`).
    let mut q = (h[0] + 19) >> 51;
    q = (h[1] + q) >> 51;
    q = (h[2] + q) >> 51;
    q = (h[3] + q) >> 51;
    q = (h[4] + q) >> 51;

    // Add `19 * q` and propagate carries to subtract `q * (2^255 - 19)`.
    h[0] += 19 * q;
    let c0 = h[0] >> 51;
    h[0] &= MASK51;
    h[1] += c0;
    let c1 = h[1] >> 51;
    h[1] &= MASK51;
    h[2] += c1;
    let c2 = h[2] >> 51;
    h[2] &= MASK51;
    h[3] += c2;
    let c3 = h[3] >> 51;
    h[3] &= MASK51;
    h[4] += c3;
    h[4] &= MASK51;

    let mut out = [0u8; 32];
    let v0 = h[0] | (h[1] << 51);
    let v1 = (h[1] >> 13) | (h[2] << 38);
    let v2 = (h[2] >> 26) | (h[3] << 25);
    let v3 = (h[3] >> 39) | (h[4] << 12);
    out[0..8].copy_from_slice(&v0.to_le_bytes());
    out[8..16].copy_from_slice(&v1.to_le_bytes());
    out[16..24].copy_from_slice(&v2.to_le_bytes());
    out[24..32].copy_from_slice(&v3.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::x25519_scalar_mult;

    #[test]
    fn rfc7748_section_5_2_test_vectors() {
        let mut k = [0u8; 32];
        k[0] = 9;
        let u = k;

        let expected_iter1: [u8; 32] = [
            0x42, 0x2c, 0x8e, 0x7a, 0x62, 0x27, 0xd7, 0xbc, 0xa1, 0x35, 0x0b, 0x3e, 0x2b, 0xb7,
            0x27, 0x9f, 0x78, 0x97, 0xb8, 0x7b, 0xb6, 0x85, 0x4b, 0x78, 0x3c, 0x60, 0xe8, 0x03,
            0x11, 0xae, 0x30, 0x79,
        ];

        let r1 = x25519_scalar_mult(&k, &u);
        assert_eq!(r1, expected_iter1);

        // The 1,000-iteration RFC 7748 vector runs in ~24m under Miri's interpreter;
        // iteration 1 above exercises the full Montgomery ladder under Miri.
        #[cfg(not(miri))]
        {
            let expected_iter1000: [u8; 32] = [
                0x68, 0x4c, 0xf5, 0x9b, 0xa8, 0x33, 0x09, 0x55, 0x28, 0x00, 0xef, 0x56, 0x6f, 0x2f,
                0x4d, 0x3c, 0x1c, 0x38, 0x87, 0xc4, 0x93, 0x60, 0xe3, 0x87, 0x5f, 0x2e, 0xb9, 0x4d,
                0x99, 0x53, 0x2c, 0x51,
            ];
            let mut u_iter = k;
            let mut k_iter = r1;
            for _ in 1..1_000 {
                let r = x25519_scalar_mult(&k_iter, &u_iter);
                u_iter = k_iter;
                k_iter = r;
            }
            assert_eq!(k_iter, expected_iter1000);
        }
    }
}
