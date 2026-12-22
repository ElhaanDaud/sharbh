#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Narrow `sqlite-vec` registration boundary (`V-IDX-10`) and pure-Rust vector math.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use thiserror::Error;

/// Target `sqlite-vec` extension version tracked by `srx-index-sys`.
pub const SQLITE_VEC_VERSION: &str = "0.1.7";
/// Default embedding dimension (`BAAI/bge-small-en-v1.5`, `384` floats).
pub const EMBEDDING_DIM: usize = 384;
/// Maximum vector dimension accepted by math and codec helpers.
pub const MAX_VECTOR_DIM: usize = 65_536;

/// Errors returned by vector validation and codec operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum VecSysError {
    #[error("vector dimension mismatch: left {left}, right {right}")]
    DimensionMismatch { left: usize, right: usize },
    #[error("vector byte length {0} is not a multiple of 4")]
    InvalidByteLength(usize),
    #[error("cannot normalize a zero-norm vector")]
    ZeroNorm,
    #[error("vector contains non-finite float (NaN or Infinity)")]
    NonFiniteValue,
    #[error("vector dimension {dim} exceeds cap {max}")]
    DimensionTooLarge { dim: usize, max: usize },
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

/// Normalizes a slice of `f32` values to unit L2 length in place using `f64` accumulation.
pub fn normalize_l2(vec: &mut [f32]) -> Result<(), VecSysError> {
    if vec.len() > MAX_VECTOR_DIM {
        return Err(VecSysError::DimensionTooLarge {
            dim: vec.len(),
            max: MAX_VECTOR_DIM,
        });
    }
    if vec.iter().any(|v| !v.is_finite()) {
        return Err(VecSysError::NonFiniteValue);
    }
    let norm_sq: f64 = vec.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
    let norm = norm_sq.sqrt();
    if !norm.is_finite() || norm <= f64::from(f32::MIN_POSITIVE) {
        return Err(VecSysError::ZeroNorm);
    }
    for v in vec.iter_mut() {
        let scaled = (f64::from(*v) / norm) as f32;
        if !scaled.is_finite() {
            return Err(VecSysError::NonFiniteValue);
        }
        *v = scaled;
    }
    Ok(())
}

/// Computes cosine similarity between two equal-length `f32` vectors using `f64` accumulation.
pub fn cosine_similarity(left: &[f32], right: &[f32]) -> Result<f32, VecSysError> {
    if left.len() != right.len() {
        return Err(VecSysError::DimensionMismatch {
            left: left.len(),
            right: right.len(),
        });
    }
    if left.len() > MAX_VECTOR_DIM {
        return Err(VecSysError::DimensionTooLarge {
            dim: left.len(),
            max: MAX_VECTOR_DIM,
        });
    }
    let mut dot = 0.0_f64;
    let mut left_sq = 0.0_f64;
    let mut right_sq = 0.0_f64;
    for (&a, &b) in left.iter().zip(right.iter()) {
        if !a.is_finite() || !b.is_finite() {
            return Err(VecSysError::NonFiniteValue);
        }
        let af = f64::from(a);
        let bf = f64::from(b);
        dot += af * bf;
        left_sq += af * af;
        right_sq += bf * bf;
    }
    let left_norm = left_sq.sqrt();
    let right_norm = right_sq.sqrt();
    if !left_norm.is_finite()
        || !right_norm.is_finite()
        || left_norm <= f64::from(f32::MIN_POSITIVE)
        || right_norm <= f64::from(f32::MIN_POSITIVE)
    {
        return Err(VecSysError::ZeroNorm);
    }
    let denom = left_norm * right_norm;
    if !denom.is_finite() || denom == 0.0 {
        return Err(VecSysError::ZeroNorm);
    }
    let sim = (dot / denom) as f32;
    if !sim.is_finite() {
        return Err(VecSysError::NonFiniteValue);
    }
    Ok(sim.clamp(-1.0_f32, 1.0_f32))
}

/// Validates dimension and finiteness before encoding an `f32` vector as little-endian bytes.
pub fn try_encode_f32_le(vec: &[f32]) -> Result<Vec<u8>, VecSysError> {
    if vec.len() > MAX_VECTOR_DIM {
        return Err(VecSysError::DimensionTooLarge {
            dim: vec.len(),
            max: MAX_VECTOR_DIM,
        });
    }
    if vec.iter().any(|v| !v.is_finite()) {
        return Err(VecSysError::NonFiniteValue);
    }
    Ok(encode_f32_le(vec))
}

/// Encodes an `f32` vector into deterministic little-endian bytes.
pub fn encode_f32_le(vec: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vec.len() * 4);
    for &v in vec {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Decodes deterministic little-endian bytes into a finite bounded `f32` vector.
pub fn decode_f32_le(bytes: &[u8]) -> Result<Vec<f32>, VecSysError> {
    if !bytes.len().is_multiple_of(4) {
        return Err(VecSysError::InvalidByteLength(bytes.len()));
    }
    let dim = bytes.len() / 4;
    if dim > MAX_VECTOR_DIM {
        return Err(VecSysError::DimensionTooLarge {
            dim,
            max: MAX_VECTOR_DIM,
        });
    }
    let (chunks, _) = bytes.as_chunks::<4>();
    let mut out = Vec::with_capacity(dim);
    for chunk in chunks {
        let v = f32::from_le_bytes(*chunk);
        if !v.is_finite() {
            return Err(VecSysError::NonFiniteValue);
        }
        out.push(v);
    }
    Ok(out)
}
