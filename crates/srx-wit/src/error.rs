//! Typed errors for `srx-wit` capability checks, manifest verification, and Codemode schemas.

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum WitError {
    #[error("invalid WIT interface identifier: {0}")]
    InvalidInterfaceId(String),
    #[error("undeclared capability requested: {0}")]
    UndeclaredCapability(String),
    #[error("invalid plugin manifest: {0}")]
    InvalidManifest(String),
    #[error("plugin manifest is unsigned")]
    UnsignedManifest,
    #[error("plugin manifest signature verification failed: {0}")]
    InvalidSignature(String),
    #[error("plugin digest mismatch: {0}")]
    DigestMismatch(String),
    #[error("blob size {bytes} exceeds maximum {limit}")]
    BlobTooLarge { bytes: usize, limit: usize },
    #[error("invalid Codemode plan: {0}")]
    InvalidCodemodePlan(String),
}
