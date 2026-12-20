#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Narrow `sqlite-vec` registration boundary (`V-IDX-10`) and pure-Rust vector math.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use thiserror::Error;

/// Target `sqlite-vec` extension version tracked by `srx-index-sys`.
pub const SQLITE_VEC_VERSION: &str = "0.1.7";
/// Default embedding dimension (`BAAI/bge-small-en-v1.5`, `384` floats).
pub const EMBEDDING_DIM: usize = 384;

/// Errors returned by vector validation and codec operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum VecSysError {
    #[error("vector dimension mismatch: left {left}, right {right}")]
    DimensionMismatch { left: usize, right: usize },
    #[error("vector byte length {0} is not a multiple of 4")]
    InvalidByteLength(usize),
    #[error("cannot normalize a zero-norm vector")]
    ZeroNorm,
}

/// Process-wide registration record initialized exactly once (`V-IDX-10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VecRegistrationState {
    pub version: &'static str,
    pub registrations_attempted: usize,
}

static REGISTRATION: OnceLock<VecRegistrationState> = OnceLock::new();
static INIT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Registers the vector backend once per process using a thread-safe `OnceLock` guard.
pub fn ensure_vec_registered() -> &'static VecRegistrationState {
    REGISTRATION.get_or_init(|| {
        let count = INIT_COUNT.fetch_add(1, Ordering::SeqCst) + 1;
        VecRegistrationState {
            version: SQLITE_VEC_VERSION,
            registrations_attempted: count,
        }
    })
}

/// Returns the number of times registration initialization actually ran (`1` after init).
pub fn init_count() -> usize {
    INIT_COUNT.load(Ordering::SeqCst)
}

/// Normalizes a slice of `f32` values to unit L2 length in place.
pub fn normalize_l2(vec: &mut [f32]) -> Result<(), VecSysError> {
    let norm_sq: f32 = vec.iter().map(|v| v * v).sum();
    if norm_sq <= f32::EPSILON {
        return Err(VecSysError::ZeroNorm);
    }
    let inv = 1.0_f32 / norm_sq.sqrt();
    for v in vec.iter_mut() {
        *v *= inv;
    }
    Ok(())
}

/// Computes cosine similarity between two equal-length `f32` vectors.
pub fn cosine_similarity(left: &[f32], right: &[f32]) -> Result<f32, VecSysError> {
    if left.len() != right.len() {
        return Err(VecSysError::DimensionMismatch {
            left: left.len(),
            right: right.len(),
        });
    }
    let mut dot = 0.0_f32;
    let mut left_sq = 0.0_f32;
    let mut right_sq = 0.0_f32;
    for (&a, &b) in left.iter().zip(right.iter()) {
        dot += a * b;
        left_sq += a * a;
        right_sq += b * b;
    }
    if left_sq <= f32::EPSILON || right_sq <= f32::EPSILON {
        return Err(VecSysError::ZeroNorm);
    }
    Ok(dot / (left_sq.sqrt() * right_sq.sqrt()))
}

/// Encodes an `f32` vector into deterministic little-endian bytes.
pub fn encode_f32_le(vec: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vec.len() * 4);
    for &v in vec {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Decodes deterministic little-endian bytes into an `f32` vector.
pub fn decode_f32_le(bytes: &[u8]) -> Result<Vec<f32>, VecSysError> {
    if !bytes.len().is_multiple_of(4) {
        return Err(VecSysError::InvalidByteLength(bytes.len()));
    }
    let (chunks, _) = bytes.as_chunks::<4>();
    Ok(chunks.iter().map(|c| f32::from_le_bytes(*c)).collect())
}
