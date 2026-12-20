//! Lossless in-memory CAS store and `FileTurnCheckpoint` undo ledger (`V-AGT-02`).

use crate::{AgentError, BlobDigest, CasStore};
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use srx_proto::ContentDigest;
use std::collections::BTreeMap;
use std::sync::RwLock;

/// Lossless content-addressed store supporting byte-exact `read_cas_span`.
#[derive(Debug, Default)]
pub struct MemoryCasStore {
    blobs: RwLock<BTreeMap<BlobDigest, Vec<u8>>>,
}

impl MemoryCasStore {
    /// Creates an empty in-memory CAS store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Computes SHA-256 digest and stores raw bytes synchronously.
    pub fn put_sync(&self, bytes: &[u8]) -> Result<BlobDigest, AgentError> {
        let digest = sha256_blob(bytes);
        let mut guard = self.blobs.write().map_err(|_| AgentError::CasNotFound)?;
        guard.entry(digest).or_insert_with(|| bytes.to_vec());
        Ok(digest)
    }

    /// Reads an exact byte slice `[offset, offset + len)` from the stored blob.
    pub fn read_span_sync(
        &self,
        hash: BlobDigest,
        offset: u64,
        len: u32,
    ) -> Result<Vec<u8>, AgentError> {
        let guard = self.blobs.read().map_err(|_| AgentError::CasNotFound)?;
        let data = guard.get(&hash).ok_or(AgentError::CasNotFound)?;
        let start = usize::try_from(offset)
            .unwrap_or(data.len())
            .min(data.len());
        let end = start.saturating_add(len as usize).min(data.len());
        Ok(data[start..end].to_vec())
    }
}

#[async_trait]
impl CasStore for MemoryCasStore {
    async fn put(&self, bytes: &[u8]) -> Result<BlobDigest, AgentError> {
        self.put_sync(bytes)
    }

    async fn read_cas_span(
        &self,
        hash: BlobDigest,
        offset: u64,
        len: u32,
    ) -> Result<Vec<u8>, AgentError> {
        self.read_span_sync(hash, offset, len)
    }
}

/// Pre-image snapshot saved before a file edit turn (`/undo [turn_id]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileTurnCheckpoint {
    pub turn_id: u64,
    pub path: String,
    pub pre_image_digest: BlobDigest,
}

/// Durable ledger mapping turns to CAS pre-image checkpoints.
#[derive(Debug, Default)]
pub struct CheckpointLedger {
    entries: BTreeMap<u64, Vec<FileTurnCheckpoint>>,
}

impl CheckpointLedger {
    /// Creates an empty checkpoint ledger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the pre-image bytes for `(turn_id, path)` inside `cas`.
    pub fn record(
        &mut self,
        cas: &MemoryCasStore,
        turn_id: u64,
        path: impl Into<String>,
        pre_image_bytes: &[u8],
    ) -> Result<FileTurnCheckpoint, AgentError> {
        let pre_image_digest = cas.put_sync(pre_image_bytes)?;
        let cp = FileTurnCheckpoint {
            turn_id,
            path: path.into(),
            pre_image_digest,
        };
        self.entries.entry(turn_id).or_default().push(cp.clone());
        Ok(cp)
    }

    /// Restores all pre-image file bytes captured for `turn_id` (`/undo [turn_id]`).
    pub fn undo_turn(
        &self,
        cas: &MemoryCasStore,
        turn_id: u64,
    ) -> Result<Vec<(String, Vec<u8>)>, AgentError> {
        let list = self
            .entries
            .get(&turn_id)
            .ok_or(AgentError::CheckpointNotFound { turn_id })?;
        let mut restored = Vec::with_capacity(list.len());
        for cp in list {
            let bytes = cas.read_span_sync(cp.pre_image_digest, 0, u32::MAX)?;
            restored.push((cp.path.clone(), bytes));
        }
        Ok(restored)
    }
}

/// Computes the canonical SHA-256 [`BlobDigest`] for `bytes`.
pub fn sha256_blob(bytes: &[u8]) -> BlobDigest {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    BlobDigest(ContentDigest(out))
}
