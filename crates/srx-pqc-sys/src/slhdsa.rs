#![forbid(unsafe_code)]

//! Pure-Rust, zero-alloc, verify-only FIPS 205 `SLH-DSA-SHAKE-192s`
//! (NIST Category 3, stateless hash-based signature verification per `ADR-0010`).

use core::hint::black_box;

use crate::ct_eq_slices;

/// FIPS 205 `SLH-DSA-SHAKE-192s` public key length in bytes (`2 * n = 48`).
pub const SLHDSA_SHAKE_192S_PK_BYTES: usize = 48;

/// FIPS 205 `SLH-DSA-SHAKE-192s` signature length in bytes.
pub const SLHDSA_SHAKE_192S_SIG_BYTES: usize = 16_224;

/// Maximum context string length in bytes for pure FIPS 205 verification.
pub const SLHDSA_MAX_CTX_BYTES: usize = 255;

/// NIST OID for `id-slh-dsa-shake-192s` (`FIPS 205`).
pub const OID_SLHDSA_SHAKE_192S: &str = "2.16.840.1.101.3.4.3.28";

// FIPS 202 SHAKE256 sponge parameters.
const SHAKE256_RATE_BYTES: usize = 136;
const SHAKE_DOMAIN_SEP: u8 = 0x1F;

const RC: [u64; 24] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808a,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808b,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008a,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000a,
    0x0000_0000_8000_808b,
    0x8000_0000_0000_008b,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800a,
    0x8000_0000_8000_000a,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

const ROTC: [u32; 24] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

const PILN: [usize; 24] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

fn keccak_f1600(state: &mut [u64; 25]) {
    let mut bc = [0u64; 5];
    for &rc in &RC {
        // Theta
        for (x, slot) in bc.iter_mut().enumerate() {
            *slot = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        for x in 0..5 {
            let t = bc[(x + 4) % 5] ^ bc[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + y * 5] ^= t;
            }
        }

        // Rho and Pi
        let mut t = state[1];
        for i in 0..24 {
            let j = PILN[i];
            let tmp = state[j];
            state[j] = t.rotate_left(ROTC[i]);
            t = tmp;
        }

        // Chi
        for y in 0..5 {
            let base = y * 5;
            for (x, slot) in bc.iter_mut().enumerate() {
                *slot = state[base + x];
            }
            for x in 0..5 {
                state[base + x] ^= (!bc[(x + 1) % 5]) & bc[(x + 2) % 5];
            }
        }

        // Iota
        state[0] ^= rc;
    }
}

#[derive(Clone)]
struct KeccakSponge<const RATE: usize> {
    state: [u64; 25],
    buf: [u8; RATE],
    pos: usize,
}

impl<const RATE: usize> KeccakSponge<RATE> {
    const fn new() -> Self {
        Self {
            state: [0u64; 25],
            buf: [0u8; RATE],
            pos: 0,
        }
    }

    fn absorb_block(state: &mut [u64; 25], block: &[u8]) {
        let mut offset = 0usize;
        let mut lane = 0usize;
        while offset + 8 <= block.len() && lane < state.len() {
            let word = u64::from_le_bytes([
                block[offset],
                block[offset + 1],
                block[offset + 2],
                block[offset + 3],
                block[offset + 4],
                block[offset + 5],
                block[offset + 6],
                block[offset + 7],
            ]);
            state[lane] ^= word;
            offset += 8;
            lane += 1;
        }
        keccak_f1600(state);
    }

    fn update(&mut self, mut data: &[u8]) {
        while !data.is_empty() {
            let take = data.len().min(RATE - self.pos);
            self.buf[self.pos..self.pos + take].copy_from_slice(&data[..take]);
            self.pos += take;
            data = &data[take..];
            if self.pos == RATE {
                Self::absorb_block(&mut self.state, &self.buf);
                self.pos = 0;
            }
        }
    }

    fn finalize_pad(&mut self, domain_sep: u8) {
        self.buf[self.pos] = domain_sep;
        let mut i = self.pos + 1;
        while i < RATE {
            self.buf[i] = 0;
            i += 1;
        }
        self.buf[RATE - 1] |= 0x80;
        Self::absorb_block(&mut self.state, &self.buf);
        self.pos = 0;
    }

    fn squeeze_bytes(&mut self, out: &mut [u8]) {
        let mut written = 0usize;
        while written < out.len() {
            if self.pos == RATE {
                keccak_f1600(&mut self.state);
                self.pos = 0;
            }
            let lane_idx = self.pos / 8;
            let lane_off = self.pos % 8;
            let lane_bytes = self.state[lane_idx].to_le_bytes();
            let avail_in_lane = 8 - lane_off;
            let avail_in_rate = RATE - self.pos;
            let take = (out.len() - written).min(avail_in_lane).min(avail_in_rate);
            out[written..written + take].copy_from_slice(&lane_bytes[lane_off..lane_off + take]);
            self.pos += take;
            written += take;
        }
    }
}

#[derive(Clone)]
struct Shake256 {
    sponge: KeccakSponge<SHAKE256_RATE_BYTES>,
}

impl Shake256 {
    const fn new() -> Self {
        Self {
            sponge: KeccakSponge::new(),
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.sponge.update(data);
    }

    fn finalize_xof(mut self) -> Shake256Reader {
        self.sponge.finalize_pad(SHAKE_DOMAIN_SEP);
        Shake256Reader {
            sponge: self.sponge,
        }
    }
}

#[derive(Clone)]
struct Shake256Reader {
    sponge: KeccakSponge<SHAKE256_RATE_BYTES>,
}

impl Shake256Reader {
    fn squeeze(&mut self, out: &mut [u8]) {
        self.sponge.squeeze_bytes(out);
    }
}

// FIPS 205 Table 2 parameters for SLH-DSA-SHAKE-192s (Category 3, small signature).
const N: usize = 24;
const H: usize = 63;
const D: usize = 7;
const H_PRIME: usize = H / D; // 9
const A: usize = 14;
const K: usize = 17;
const LG_W: usize = 4;
const W: u32 = 1 << LG_W; // 16
const M: usize = 39;
const LEN1: usize = (8 * N) / LG_W; // 48
const LEN2: usize = 3;
const LEN: usize = LEN1 + LEN2; // 51

const MD_BYTES: usize = 30;
const IDX_TREE_BYTES: usize = 7;
const IDX_LEAF_BYTES: usize = 2;
const TREE_INDEX_MASK: u64 = (1u64 << (H - H_PRIME)) - 1; // 54 bits
const LEAF_INDEX_MASK: u32 = (1u32 << H_PRIME) - 1; // 9 bits

const WOTS_SIG_BYTES: usize = LEN * N; // 1_224
const FORS_TREE_SIG_BYTES: usize = (1 + A) * N; // 360
const FORS_SIG_BYTES: usize = K * FORS_TREE_SIG_BYTES; // 6_120
const XMSS_SIG_BYTES: usize = (LEN + H_PRIME) * N; // 1_440
const HT_SIG_BYTES: usize = D * XMSS_SIG_BYTES; // 10_080

const _: () = {
    assert!(MD_BYTES + IDX_TREE_BYTES + IDX_LEAF_BYTES == M);
    assert!(N + FORS_SIG_BYTES + HT_SIG_BYTES == SLHDSA_SHAKE_192S_SIG_BYTES);
    assert!(2 * N == SLHDSA_SHAKE_192S_PK_BYTES);
};

// FIPS 205 Section 4.2 ADRS type constants.
const ADRS_WOTS_HASH: u32 = 0;
const ADRS_WOTS_PK: u32 = 1;
const ADRS_TREE: u32 = 2;
const ADRS_FORS_TREE: u32 = 3;
const ADRS_FORS_ROOTS: u32 = 4;

#[derive(Clone, Copy)]
struct Adrs {
    bytes: [u8; 32],
}

impl Adrs {
    const fn new() -> Self {
        Self { bytes: [0u8; 32] }
    }

    fn set_layer(&mut self, layer: u32) {
        self.bytes[0..4].copy_from_slice(&layer.to_be_bytes());
    }

    fn set_tree(&mut self, tree: u64) {
        self.bytes[4..8].fill(0);
        self.bytes[8..16].copy_from_slice(&tree.to_be_bytes());
    }

    fn set_type_and_clear(&mut self, ty: u32) {
        self.bytes[16..20].copy_from_slice(&ty.to_be_bytes());
        self.bytes[20..32].fill(0);
    }

    fn set_keypair(&mut self, keypair: u32) {
        self.bytes[20..24].copy_from_slice(&keypair.to_be_bytes());
    }

    fn keypair(&self) -> u32 {
        u32::from_be_bytes([
            self.bytes[20],
            self.bytes[21],
            self.bytes[22],
            self.bytes[23],
        ])
    }

    fn set_chain(&mut self, chain: u32) {
        self.bytes[24..28].copy_from_slice(&chain.to_be_bytes());
    }

    fn set_tree_height(&mut self, height: u32) {
        self.bytes[24..28].copy_from_slice(&height.to_be_bytes());
    }

    fn set_hash(&mut self, hash: u32) {
        self.bytes[28..32].copy_from_slice(&hash.to_be_bytes());
    }

    fn set_tree_index(&mut self, index: u32) {
        self.bytes[28..32].copy_from_slice(&index.to_be_bytes());
    }

    fn tree_index(&self) -> u32 {
        u32::from_be_bytes([
            self.bytes[28],
            self.bytes[29],
            self.bytes[30],
            self.bytes[31],
        ])
    }
}

fn is_all_zero(slice: &[u8]) -> bool {
    let mut acc = 0u8;
    for &b in slice {
        acc |= b;
    }
    black_box(acc) == 0
}

fn hash_f(pk_seed: &[u8; N], adrs: &Adrs, m1: &[u8; N]) -> [u8; N] {
    let mut xof = Shake256::new();
    xof.update(pk_seed);
    xof.update(&adrs.bytes);
    xof.update(m1);
    let mut out = [0u8; N];
    xof.finalize_xof().squeeze(&mut out);
    out
}

fn hash_h(pk_seed: &[u8; N], adrs: &Adrs, left: &[u8; N], right: &[u8; N]) -> [u8; N] {
    let mut xof = Shake256::new();
    xof.update(pk_seed);
    xof.update(&adrs.bytes);
    xof.update(left);
    xof.update(right);
    let mut out = [0u8; N];
    xof.finalize_xof().squeeze(&mut out);
    out
}

/// FIPS 205 Algorithm 4 (`base_2b`).
fn base_2b<const OUT: usize>(input: &[u8], b: usize) -> [u32; OUT] {
    let mut out = [0u32; OUT];
    let mut in_idx = 0usize;
    let mut bits = 0usize;
    let mut total = 0u32;
    let mask = (1u32 << b) - 1;
    for slot in &mut out {
        while bits < b {
            let byte = input.get(in_idx).copied().unwrap_or(0);
            total = (total << 8) | u32::from(byte);
            in_idx += 1;
            bits += 8;
        }
        bits -= b;
        *slot = (total >> bits) & mask;
    }
    out
}

/// FIPS 205 Algorithm 5 (`chain`).
fn chain(x: &[u8; N], start: u32, steps: u32, pk_seed: &[u8; N], adrs: &mut Adrs) -> [u8; N] {
    let mut tmp = *x;
    let mut step = 0u32;
    while step < steps {
        adrs.set_hash(start + step);
        tmp = hash_f(pk_seed, adrs, &tmp);
        step += 1;
    }
    tmp
}

/// FIPS 205 Algorithm 8 (`wots_pkFromSig`), streaming chain outputs into `T_len`.
fn wots_pk_from_sig(sig: &[u8], msg: &[u8; N], pk_seed: &[u8; N], adrs: &Adrs) -> [u8; N] {
    let mut chain_adrs = *adrs;
    let msg_digits: [u32; LEN1] = base_2b(msg, LG_W);
    let mut csum = 0u32;
    for &d in &msg_digits {
        csum += (W - 1) - d;
    }
    let csum_bytes = ((csum as u16) << 4).to_be_bytes();
    let csum_digits: [u32; LEN2] = base_2b(&csum_bytes, LG_W);

    let mut pk_adrs = *adrs;
    pk_adrs.set_type_and_clear(ADRS_WOTS_PK);
    pk_adrs.set_keypair(adrs.keypair());
    let mut t_xof = Shake256::new();
    t_xof.update(pk_seed);
    t_xof.update(&pk_adrs.bytes);

    for (i, &digit) in msg_digits.iter().chain(csum_digits.iter()).enumerate() {
        chain_adrs.set_chain(i as u32);
        let mut elem = [0u8; N];
        let start = i * N;
        elem.copy_from_slice(&sig[start..start + N]);
        let leaf = chain(&elem, digit, (W - 1) - digit, pk_seed, &mut chain_adrs);
        t_xof.update(&leaf);
    }

    let mut out = [0u8; N];
    t_xof.finalize_xof().squeeze(&mut out);
    out
}

/// FIPS 205 Algorithm 11 (`xmss_pkFromSig`).
fn xmss_pk_from_sig(
    idx: u32,
    sig_xmss: &[u8],
    msg: &[u8; N],
    pk_seed: &[u8; N],
    adrs: &Adrs,
) -> [u8; N] {
    let mut work_adrs = *adrs;
    work_adrs.set_type_and_clear(ADRS_WOTS_HASH);
    work_adrs.set_keypair(idx);

    let sig_wots = &sig_xmss[..WOTS_SIG_BYTES];
    let auth = &sig_xmss[WOTS_SIG_BYTES..];
    let mut node = wots_pk_from_sig(sig_wots, msg, pk_seed, &work_adrs);

    work_adrs.set_type_and_clear(ADRS_TREE);
    work_adrs.set_tree_index(idx);
    for k in 0..H_PRIME {
        work_adrs.set_tree_height((k + 1) as u32);
        let mut auth_node = [0u8; N];
        let start = k * N;
        auth_node.copy_from_slice(&auth[start..start + N]);
        if ((idx >> k) & 1) == 0 {
            work_adrs.set_tree_index(work_adrs.tree_index() / 2);
            node = hash_h(pk_seed, &work_adrs, &node, &auth_node);
        } else {
            work_adrs.set_tree_index((work_adrs.tree_index() - 1) / 2);
            node = hash_h(pk_seed, &work_adrs, &auth_node, &node);
        }
    }
    node
}

/// FIPS 205 Algorithm 17 (`fors_pkFromSig`), streaming tree roots into `T_k`.
fn fors_pk_from_sig(
    sig_fors: &[u8],
    md: &[u8; MD_BYTES],
    pk_seed: &[u8; N],
    adrs: &Adrs,
) -> [u8; N] {
    let indices: [u32; K] = base_2b(md, A);
    let mut work_adrs = *adrs;

    let mut pk_adrs = *adrs;
    pk_adrs.set_type_and_clear(ADRS_FORS_ROOTS);
    pk_adrs.set_keypair(adrs.keypair());
    let mut t_xof = Shake256::new();
    t_xof.update(pk_seed);
    t_xof.update(&pk_adrs.bytes);

    for (i, &leaf_idx) in indices.iter().enumerate() {
        let chunk_start = i * FORS_TREE_SIG_BYTES;
        let chunk = &sig_fors[chunk_start..chunk_start + FORS_TREE_SIG_BYTES];
        let mut sk = [0u8; N];
        sk.copy_from_slice(&chunk[..N]);
        let auth = &chunk[N..];

        work_adrs.set_tree_height(0);
        work_adrs.set_tree_index((i as u32) * (1u32 << A) + leaf_idx);
        let mut node = hash_f(pk_seed, &work_adrs, &sk);

        for j in 0..A {
            work_adrs.set_tree_height((j + 1) as u32);
            let mut auth_node = [0u8; N];
            let start = j * N;
            auth_node.copy_from_slice(&auth[start..start + N]);
            if ((leaf_idx >> j) & 1) == 0 {
                work_adrs.set_tree_index(work_adrs.tree_index() / 2);
                node = hash_h(pk_seed, &work_adrs, &node, &auth_node);
            } else {
                work_adrs.set_tree_index((work_adrs.tree_index() - 1) / 2);
                node = hash_h(pk_seed, &work_adrs, &auth_node, &node);
            }
        }
        t_xof.update(&node);
    }

    let mut out = [0u8; N];
    t_xof.finalize_xof().squeeze(&mut out);
    out
}

fn verify_from_digest(
    pk_seed: &[u8; N],
    pk_root: &[u8; N],
    digest: &[u8; M],
    sig_fors: &[u8],
    sig_ht: &[u8],
) -> bool {
    let mut md = [0u8; MD_BYTES];
    md.copy_from_slice(&digest[..MD_BYTES]);
    let mut idx_tree = u64::from_be_bytes([
        0, digest[30], digest[31], digest[32], digest[33], digest[34], digest[35], digest[36],
    ]) & TREE_INDEX_MASK;
    let mut idx_leaf = u32::from(u16::from_be_bytes([digest[37], digest[38]])) & LEAF_INDEX_MASK;

    let mut fors_adrs = Adrs::new();
    fors_adrs.set_tree(idx_tree);
    fors_adrs.set_type_and_clear(ADRS_FORS_TREE);
    fors_adrs.set_keypair(idx_leaf);
    let pk_fors = fors_pk_from_sig(sig_fors, &md, pk_seed, &fors_adrs);

    let mut ht_adrs = Adrs::new();
    ht_adrs.set_tree(idx_tree);
    let mut node = xmss_pk_from_sig(
        idx_leaf,
        &sig_ht[..XMSS_SIG_BYTES],
        &pk_fors,
        pk_seed,
        &ht_adrs,
    );
    for layer in 1..D {
        idx_leaf = (idx_tree as u32) & LEAF_INDEX_MASK;
        idx_tree >>= H_PRIME;
        ht_adrs.set_layer(layer as u32);
        ht_adrs.set_tree(idx_tree);
        let start = layer * XMSS_SIG_BYTES;
        node = xmss_pk_from_sig(
            idx_leaf,
            &sig_ht[start..start + XMSS_SIG_BYTES],
            &node,
            pk_seed,
            &ht_adrs,
        );
    }

    ct_eq_slices(&node, pk_root)
}

/// FIPS 205 Algorithm 20 (`slh_verify_internal`) for `SLH-DSA-SHAKE-192s` (verify-only).
pub fn slhdsa_shake_192s_verify_internal(
    pk: &[u8; SLHDSA_SHAKE_192S_PK_BYTES],
    msg: &[u8],
    sig: &[u8; SLHDSA_SHAKE_192S_SIG_BYTES],
) -> bool {
    if is_all_zero(pk) || is_all_zero(sig) {
        return false;
    }
    let Ok(pk_seed): Result<&[u8; N], _> = pk[..N].try_into() else {
        return false;
    };
    let Ok(pk_root): Result<&[u8; N], _> = pk[N..].try_into() else {
        return false;
    };
    let r = &sig[..N];
    let sig_fors = &sig[N..N + FORS_SIG_BYTES];
    let sig_ht = &sig[N + FORS_SIG_BYTES..];

    let mut xof = Shake256::new();
    xof.update(r);
    xof.update(pk_seed);
    xof.update(pk_root);
    xof.update(msg);
    let mut digest = [0u8; M];
    xof.finalize_xof().squeeze(&mut digest);

    verify_from_digest(pk_seed, pk_root, &digest, sig_fors, sig_ht)
}

/// Pure FIPS 205 Algorithm 24 (`slh_verify`) for `SLH-DSA-SHAKE-192s` with context `ctx`.
pub fn slhdsa_shake_192s_verify(
    pk: &[u8; SLHDSA_SHAKE_192S_PK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8; SLHDSA_SHAKE_192S_SIG_BYTES],
) -> bool {
    if ctx.len() > SLHDSA_MAX_CTX_BYTES {
        return false;
    }
    if is_all_zero(pk) || is_all_zero(sig) {
        return false;
    }
    let Ok(pk_seed): Result<&[u8; N], _> = pk[..N].try_into() else {
        return false;
    };
    let Ok(pk_root): Result<&[u8; N], _> = pk[N..].try_into() else {
        return false;
    };
    let r = &sig[..N];
    let sig_fors = &sig[N..N + FORS_SIG_BYTES];
    let sig_ht = &sig[N + FORS_SIG_BYTES..];

    let mut xof = Shake256::new();
    xof.update(r);
    xof.update(pk_seed);
    xof.update(pk_root);
    xof.update(&[0u8, ctx.len() as u8]);
    xof.update(ctx);
    xof.update(msg);
    let mut digest = [0u8; M];
    xof.finalize_xof().squeeze(&mut digest);

    verify_from_digest(pk_seed, pk_root, &digest, sig_fors, sig_ht)
}

/// Verifies a `SLH-DSA-SHAKE-192s` signature only when `oid` equals `OID_SLHDSA_SHAKE_192S`.
pub fn slhdsa_shake_192s_verify_with_oid(
    oid: &str,
    pk: &[u8; SLHDSA_SHAKE_192S_PK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8; SLHDSA_SHAKE_192S_SIG_BYTES],
) -> bool {
    if !ct_eq_slices(oid.as_bytes(), OID_SLHDSA_SHAKE_192S.as_bytes()) {
        return false;
    }
    slhdsa_shake_192s_verify(pk, msg, ctx, sig)
}
