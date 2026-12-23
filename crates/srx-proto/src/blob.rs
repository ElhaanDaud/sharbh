//! Shared `#![no_std]` content-verified blob and torrent distribution DTOs (`ADR-0016`).

use crate::EgressTier;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Deterministic `WorkerId` bytes for `srx-blob --mode iroh-private` (`..._0004`).
pub const WORKER_ID_BLOB_IROH_BYTES: [u8; 16] =
    0x0194_0000_0000_7000_8000_0000_0000_0004u128.to_be_bytes();

/// Deterministic `WorkerId` bytes for `srx-blob --mode bt-public` (`..._0005`).
pub const WORKER_ID_BLOB_BT_BYTES: [u8; 16] =
    0x0194_0000_0000_7000_8000_0000_0000_0005u128.to_be_bytes();

/// Current `.srx/blobs/<name>.toml` pointer manifest schema version.
pub const BLOB_POINTER_SCHEMA_VERSION: u32 = 1;

/// Maximum `.srx/blobs/<name>.toml` pointer manifest size in bytes (`4 KiB`).
pub const MAX_BLOB_POINTER_BYTES: usize = 4096;

/// Minimum permitted `BEP 52` piece length (`16 KiB`).
pub const MIN_BLOB_PIECE_LENGTH: u32 = 16 * 1024;

/// Maximum permitted `BEP 52` piece length (`16 MiB`).
pub const MAX_BLOB_PIECE_LENGTH: u32 = 16 * 1024 * 1024;

/// Maximum permitted piece count per manifest (`262_144`).
pub const MAX_BLOB_PIECE_COUNT: u32 = 262_144;

/// Maximum permitted file count per manifest (`10_000`).
pub const MAX_BLOB_FILE_COUNT: u32 = 10_000;

/// Kind of artifact referenced by a `.srx/blobs/<name>.toml` pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobArtifactKind {
    Dataset,
    ModelGguf,
    Cache,
    Archive,
}

/// Content-verified root digest set (named `BlobDigestSet` to avoid colliding with `llm::BlobDigest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobDigestSet {
    pub btmh_sha256: String,
    pub iroh_blake3: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub btih_sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_sha256: Option<String>,
}

/// Advisory tracker and WebSeed hints (never hold policy authority; stripped unless allowlisted).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobHints {
    #[serde(default)]
    pub trackers: Vec<String>,
    #[serde(default)]
    pub webseeds: Vec<String>,
}

/// Canonical `.srx/blobs/<name>.toml` pointer manifest (`<= 4 KiB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobPointerManifest {
    pub schema_version: u32,
    pub name: String,
    pub private: bool,
    pub total_bytes: u64,
    pub piece_length: u32,
    pub file_count: u32,
    pub artifact_kind: BlobArtifactKind,
    pub digests: BlobDigestSet,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_meta_blake3: Option<String>,
    #[serde(default)]
    pub hints: BlobHints,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sshsig: Option<String>,
}

/// Worker execution mode isolating private `iroh` and public BitTorrent trust domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BlobWorkerMode {
    IrohPrivate,
    BtPublic,
}

/// Lifecycle state for a content-verified blob transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobStageState {
    Queued,
    Staging,
    Staged,
    Verifying,
    Committed,
    Seeding,
    Stopped,
    Failed,
}

/// Wire error returned by blob distribution RPCs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlobError {
    PointerOversized,
    UnsupportedSchemaVersion(u32),
    PointerEquivocation,
    V2WirePeersUnsupported,
    PolicyDenied(String),
    QuotaExceeded {
        requested_bytes: u64,
        cap_bytes: u64,
    },
    SsrfBlocked(String),
    InvalidPath(String),
    WorkerQuarantined,
    SoftUnloadTimeout,
    Io(String),
}

/// Request DTO for `CMD_BLOB_IMPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobImportRequest {
    pub source_path: String,
    pub name: String,
    pub private: bool,
    pub artifact_kind: BlobArtifactKind,
    pub sign_sshsig: bool,
}

/// Request DTO for `CMD_BLOB_EXPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExportRequest {
    pub name: String,
    pub out_path: String,
}

/// Response DTO for `CMD_BLOB_EXPORT` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExportResponse {
    pub out_path: String,
    pub bytes: u64,
    pub btmh_sha256: String,
}

/// Request DTO for `CMD_BLOB_FETCH` (`ClientPlane`) and `CMD_BLOB_WORKER_FETCH` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobFetchRequest {
    pub target: String,
    pub to_model: bool,
    pub seed_after: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_receipt_id: Option<[u8; 16]>,
}

/// Request DTO for `CMD_BLOB_SEED` (`ClientPlane`) and `CMD_BLOB_WORKER_SEED` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobSeedRequest {
    pub name: String,
    pub oneshot: bool,
    pub idle_timeout_s: u32,
}

/// Request DTO for `CMD_BLOB_STATUS` (`ClientPlane`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStatusRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Summary row for one active or recent blob swarm transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobSwarmSummary {
    pub name: String,
    pub root_digest: String,
    pub mode: BlobWorkerMode,
    pub state: BlobStageState,
    pub bytes_done: u64,
    pub total_bytes: u64,
    pub peers: u32,
}

/// Response DTO for `CMD_BLOB_STATUS` (`ClientPlane`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStatusResponse {
    pub active: Vec<BlobSwarmSummary>,
}

/// Request DTO for `CMD_BLOB_STOP` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobStopRequest {
    pub id: String,
}

/// Request DTO for `CMD_BLOB_EXPLAIN` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExplainRequest {
    pub target: String,
}

/// Response DTO for `CMD_BLOB_EXPLAIN` (`ClientPlane`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobExplainResponse {
    pub target: String,
    pub egress_tier: EgressTier,
    pub allowed: bool,
    pub reason: String,
    pub stripped_hints: u32,
}

/// Progress event push DTO for `CMD_BLOB_WORKER_PROGRESS` (`WorkerPipe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobWorkerProgress {
    pub transfer_id: [u8; 16],
    pub state: BlobStageState,
    pub bytes_done: u64,
    pub total_bytes: u64,
    pub peers: u32,
}

/// One flat staging slot emitted by `srx-blob` before exit-before-verify promotion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedBlobFile {
    pub file_idx: u32,
    pub rel_path: String,
    pub byte_len: u64,
    pub staging_slot: String,
}

/// Privacy-invariant audit counters appended to `srx-audit.db` (`ext_jcs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlobAuditCounters {
    pub dht_packets_sent: u64,
    pub pex_peers_exchanged: u64,
    pub lsd_packets_sent: u64,
    pub ssrf_tracker_blocks: u64,
    pub byzantine_pieces_dropped: u64,
    pub egress_enforcement: String,
    pub tracker_hosts_sanitized: Vec<String>,
}

/// Completion report returned by `srx-blob` before exit and `srxd` verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StagedBlobReport {
    pub transfer_id: [u8; 16],
    pub manifest: BlobPointerManifest,
    pub staging_dir: String,
    pub files: Vec<StagedBlobFile>,
    pub audit: BlobAuditCounters,
}

/// Statistics returned when a seeding session exits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedSessionStats {
    pub root_digest: String,
    pub bytes_uploaded: u64,
    pub peers_served: u32,
    pub duration_ms: u64,
}

/// Request DTO for `CMD_BLOB_WORKER_SOFT_UNLOAD` (`WorkerPipe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoftUnloadRequest {
    pub deadline_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::{
        WORKER_ID_LLAMA_SERVER_BYTES, WORKER_ID_LLM_LOCAL_BYTES, WORKER_ID_LLM_SERVE_BYTES,
    };
    use crate::version::CapFlags;
    use alloc::vec;

    #[test]
    fn worker_ids_are_distinct_from_llm_workers() {
        let all = [
            WORKER_ID_LLM_LOCAL_BYTES,
            WORKER_ID_LLAMA_SERVER_BYTES,
            WORKER_ID_LLM_SERVE_BYTES,
            WORKER_ID_BLOB_IROH_BYTES,
            WORKER_ID_BLOB_BT_BYTES,
        ];
        for i in 0..all.len() {
            for j in (i + 1)..all.len() {
                assert_ne!(all[i], all[j]);
            }
        }
        assert_eq!(CapFlags::BLOB_SWARM_V1.bits(), 1 << 19);
    }

    #[test]
    fn blob_pointer_manifest_round_trips_and_denies_unknown_fields() {
        let manifest = BlobPointerManifest {
            schema_version: BLOB_POINTER_SCHEMA_VERSION,
            name: String::from("eval-corpus"),
            private: true,
            total_bytes: 4096,
            piece_length: MIN_BLOB_PIECE_LENGTH,
            file_count: 1,
            artifact_kind: BlobArtifactKind::Dataset,
            digests: BlobDigestSet {
                btmh_sha256: String::from("aa"),
                iroh_blake3: String::from("bb"),
                btih_sha1: None,
                file_sha256: None,
            },
            torrent_meta_blake3: Some(String::from("cc")),
            hints: BlobHints {
                trackers: vec![],
                webseeds: vec![],
            },
            sshsig: None,
        };
        let encoded = match serde_json::to_vec(&manifest) {
            Ok(b) => b,
            Err(e) => panic!("encode manifest: {e}"),
        };
        let decoded: BlobPointerManifest = match serde_json::from_slice(&encoded) {
            Ok(m) => m,
            Err(e) => panic!("decode manifest: {e}"),
        };
        assert_eq!(decoded, manifest);

        let unknown = br#"{"schema_version":1,"name":"x","private":true,"total_bytes":1,"piece_length":16384,"file_count":1,"artifact_kind":"dataset","digests":{"btmh_sha256":"a","iroh_blake3":"b"},"evil":true}"#;
        assert!(serde_json::from_slice::<BlobPointerManifest>(unknown).is_err());
    }
}
