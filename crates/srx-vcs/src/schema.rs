//! Canonical OID and UUID validation helpers aligned with SQLite checks (`VCS-14`).

use crate::VcsError;
use srx_proto::{Oid, RepoHashAlgo};

/// Verifies that `oid` has zero padding bytes past its algorithm length.
pub fn validate_canonical_oid(oid: &Oid) -> Result<(), VcsError> {
    if !oid.is_canonical() {
        return Err(VcsError::Io("non-canonical OID padding bytes".to_owned()));
    }
    Ok(())
}

/// Validates a SQLite row `(oid_algo, oid_bytes)` pair and returns a canonical [`Oid`].
/// Enforces `oid_algo IN (1, 2)`, `len == 32`, and zero padding bytes past byte 20 for SHA-1.
pub fn validate_sql_oid_check(oid_algo: u8, oid_bytes: &[u8]) -> Result<Oid, VcsError> {
    let algo = match oid_algo {
        1 => RepoHashAlgo::Sha1,
        2 => RepoHashAlgo::Sha256,
        other => {
            return Err(VcsError::Io(format!(
                "invalid OID algorithm tag {other}; expected 1 or 2"
            )));
        }
    };
    if oid_bytes.len() != 32 {
        return Err(VcsError::Io(format!(
            "invalid OID column length {}; expected 32",
            oid_bytes.len()
        )));
    }
    let algo_len = algo.byte_len();
    if oid_bytes[algo_len..].iter().any(|&b| b != 0) {
        return Err(VcsError::Io(
            "OID column contains non-zero bytes after the hash length".to_owned(),
        ));
    }
    Oid::from_slice(algo, &oid_bytes[..algo_len])
        .ok_or_else(|| VcsError::Io("invalid OID bytes".to_owned()))
}

/// Validates a `BLOB(16)` UUID key column and returns a fixed 16-byte array.
pub fn validate_uuid16(bytes: &[u8], field: &str) -> Result<[u8; 16], VcsError> {
    let arr: [u8; 16] = bytes.try_into().map_err(|_| {
        VcsError::Io(format!(
            "invalid UUID length {} for {field}; expected 16",
            bytes.len()
        ))
    })?;
    Ok(arr)
}
