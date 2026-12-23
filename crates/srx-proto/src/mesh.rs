//! Shared `#![no_std]` compute and inference mesh wire contracts (`design/mesh.md`).

use crate::{HoldReason, PressureLevel, SandboxTier};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Deterministic `WorkerId` bytes for persistent `srx-mesh` network worker (`..._0006`).
pub const WORKER_ID_MESH_NET_BYTES: [u8; 16] =
    0x0194_0000_0000_7000_8000_0000_0000_0006u128.to_be_bytes();

/// ALPN identifier negotiated over `iroh` QUIC for compute-mesh traffic.
pub const MESH_ALPN: &[u8] = b"sharbh/mesh/1";

/// ALPN identifier negotiated over wired `PersonalFleet` links for Phase 2 pipeline parallelism.
pub const TENSOR_ALPN: &[u8] = b"sharbh/tensor/1";

/// Maximum permitted RTT in microseconds for Phase 2 wired pipeline parallelism (`2 ms`).
pub const MAX_PIPELINE_RTT_US: u32 = 2_000;

/// Minimum permitted bandwidth in Mbps for Phase 2 wired pipeline parallelism (`5 Gbps`).
pub const MIN_PIPELINE_BW_MBPS: u32 = 5_000;

/// Binary frame magic prefix for `sharbh/mesh/1`.
pub const MESH_FRAME_MAGIC: [u8; 4] = *b"SRXM";

/// Current `sharbh/mesh/1` binary frame format version.
pub const MESH_FRAME_VERSION: u8 = 1;

/// Maximum control or archive chunk payload size on `sharbh/mesh/1` (`16 MiB`).
pub const MAX_MESH_CONTROL_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Maximum Phase 1.5 speculative draft/verify frame size on `sharbh/mesh/1` (`64 KiB`).
pub const MAX_SPEC_DRAFT_FRAME_BYTES: usize = 64 * 1024;

/// Maximum serialized `MeshHopTrailer` byte size per hop.
pub const MAX_MESH_TRAILER_BYTES: usize = 256;

/// Default `SelfHostedIrohRelay` per-transfer byte cap (`16 MiB`).
pub const DEFAULT_RELAY_TRANSFER_CAP_MIB: u32 = 16;

/// Default `SelfHostedIrohRelay` cumulative UTC-day byte cap (`256 MiB`).
pub const DEFAULT_RELAY_DAILY_CAP_MIB: u32 = 256;

/// Default `CapacityProbe` fanout timeout in milliseconds.
pub const DEFAULT_MESH_PROBE_TIMEOUT_MS: u32 = 250;

/// Default maximum requester retry count per peer.
pub const DEFAULT_MAX_MESH_RETRIES: u8 = 2;

/// Default donor cooldown duration after eviction in seconds.
pub const DEFAULT_DONOR_COOLDOWN_SECS: u32 = 60;

/// Frame `kind` byte inside the `sharbh/mesh/1` binary header.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum MeshFrameKind {
    CapacityProbe = 0x00,
    TryReserve = 0x01,
    JobSubmit = 0x02,
    InferStream = 0x03,
    TrailerOrAbort = 0x04,
    Cancel = 0x05,
    Heartbeat = 0x06,
    SpecDraftVerify = 0x07,
}

/// Persisted peer trust tier stored in `mesh_peer_trust.trust_tier`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum MeshTrustTier {
    PersonalFleet = 1,
    TeamPeer = 2,
}

impl MeshTrustTier {
    /// Returns the Cedar `Peer.trustTier` attribute string for this tier.
    pub const fn as_cedar_str(self) -> &'static str {
        match self {
            Self::PersonalFleet => "PersonalFleet",
            Self::TeamPeer => "TeamPeer",
        }
    }
}

/// Provenance origin stored in `resource_grants.lease_origin` (`KERNEL_V7_USER_VERSION = 7`).
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum LeaseOrigin {
    #[default]
    Local = 0,
    PersonalMesh = 1,
    TeamMesh = 2,
}

/// Host donor participation profile in `MeshConfig`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DonorProfile {
    #[default]
    Off,
    Opportunistic,
    Dedicated,
}

/// Explicit opt-in scope governing `ModelIntent::LocalPrivate` offload (`ADR-0011` amendment).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MeshPrivateScope {
    #[default]
    LocalOnly,
    PersonalFleet,
}

impl MeshPrivateScope {
    /// Returns the canonical policy/config slug for this scope.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LocalOnly => "local-only",
            Self::PersonalFleet => "personal-fleet",
        }
    }
}

/// On-demand `< 100 B` peer capacity probe request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapacityProbeReq {
    pub probe_id: [u8; 16],
    pub want_compute: bool,
    pub want_infer: bool,
    pub model_id: Option<String>,
    pub prefix_hash: Option<[u8; 32]>,
}

/// Donor response to [`CapacityProbeReq`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapacityProbeResp {
    pub probe_id: [u8; 16],
    pub free_ram_mib: u32,
    pub free_vram_mib: u32,
    pub gpu_backend: String,
    pub donor_profile: DonorProfile,
    pub pressure_level: PressureLevel,
    pub cooldown_remaining_ms: u32,
    pub prefix_warm: bool,
}

/// Donor-side lease reservation request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TryReserveReq {
    pub lease_id: [u8; 16],
    pub peer_device_id: [u8; 16],
    pub origin: LeaseOrigin,
    pub cpu_rss_bytes: u64,
    pub gpu_vram_bytes: u64,
    pub ttl_ms: u32,
    pub model_id: Option<String>,
}

/// Donor-side lease reservation reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TryReserveResp {
    pub lease_id: [u8; 16],
    pub granted: bool,
    pub hold_reason: Option<HoldReason>,
    pub cooldown_remaining_ms: u32,
}

/// Host toolchain and confinement descriptor exchanged over `sharbh/mesh/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolchainCapabilityManifest {
    pub target_triple: String,
    pub os: String,
    pub arch: String,
    pub rustc_semver: String,
    pub installed_targets: Vec<String>,
    pub xcode_sdk: Option<String>,
    pub sandbox_tier: SandboxTier,
}

/// Explicit archive and artifact transfer caps (`specs/compute.md`, `design/mesh.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferCaps {
    pub max_archive_bytes: u64,
    pub max_file_count: u32,
    pub max_single_file_bytes: u64,
    pub max_artifact_bytes: u64,
}

impl Default for TransferCaps {
    fn default() -> Self {
        Self {
            max_archive_bytes: 64 * 1024 * 1024,
            max_file_count: 10_000,
            max_single_file_bytes: 16 * 1024 * 1024,
            max_artifact_bytes: 128 * 1024 * 1024,
        }
    }
}

/// Monotonic per-hop telemetry trailer appended to `compute_receipts.ext_jcs` (`<= 256 B`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshHopTrailer {
    pub peer_short_id: String,
    pub transport_path: String,
    pub active_device: String,
    pub grammar_mode: String,
    pub cas_sync_ms: u32,
    pub queue_ms: u32,
    pub net_rtt_us: u32,
    pub compute_ms: u32,
    pub pressure_level: PressureLevel,
    pub abort_reason: Option<HoldReason>,
}

/// RPC payload for `CMD_MESH_UPDATE_PEER_TRUST` (`0x0B0E`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshPeerTrustUpdateReq {
    pub device_id: [u8; 16],
    pub trust_tier: MeshTrustTier,
    pub allow_compute: bool,
    pub allow_infer: bool,
    pub max_cache_mib: u32,
}

/// Phase 1.5 speculative draft token batch sent from a local draft model to one paired verifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecDraftBatchReq {
    pub session_id: [u8; 16],
    pub round_seq: u32,
    pub tokenizer_sha256: [u8; 32],
    pub prefix_len: u32,
    pub draft_tokens: Vec<u32>,
    pub draft_probs_bps: Vec<u16>,
}

/// Phase 1.5 speculative verifier reply accepting a prefix of draft tokens plus optional bonus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecVerifyBatchResp {
    pub session_id: [u8; 16],
    pub round_seq: u32,
    pub accepted_count: u16,
    pub bonus_token: Option<u32>,
    pub hold_reason: Option<HoldReason>,
}

/// Stateless token-frontier checkpoint for replay onto an equivalent paired peer after preemption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenFrontierSnapshot {
    pub session_id: [u8; 16],
    pub tokenizer_sha256: [u8; 32],
    pub prompt_tokens: Vec<u32>,
    pub emitted_tokens: Vec<u32>,
}

/// Measured link properties gating Phase 2 wired `--dedicated` pipeline parallelism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WiredLinkMetrics {
    pub wired: bool,
    pub rtt_us: u32,
    pub bandwidth_mbps: u32,
}

/// Contiguous layer assignment for one stage of a Phase 2 pipeline-parallel model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PipelineStagePlan {
    pub stage_index: u16,
    pub stage_count: u16,
    pub start_layer: u16,
    pub end_layer: u16,
    pub owns_embedding: bool,
    pub owns_lm_head: bool,
}

/// Header describing a group-wise `i8`-quantized 3D activation tensor over `sharbh/tensor/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivationQuantHeader {
    pub seq_len: u32,
    pub hidden_dim: u32,
    pub group_size: u16,
    pub stage_index: u16,
    pub scales_count: u32,
}

/// Deterministic `HashSeq` descriptor committing one stage's layer weight shard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TensorShardDescriptor {
    pub model_id: String,
    pub stage_index: u16,
    pub start_layer: u16,
    pub end_layer: u16,
    pub shard_sha256: [u8; 32],
    pub byte_len: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CapFlags, EXT_TAG_MESH_JOB_CTX, HOLD_EXIT_CODE, SpanBucket, TargetKind, rpc_kind};

    #[test]
    fn constants_and_enum_discriminants_match_contract() {
        assert_eq!(WORKER_ID_MESH_NET_BYTES[15], 0x06);
        assert_eq!(CapFlags::COMPUTE_MESH_V1.bits(), 1 << 24);
        assert_eq!(EXT_TAG_MESH_JOB_CTX, 0x0005);
        assert_eq!(HOLD_EXIT_CODE, 75);
        assert_eq!(SpanBucket::MeshOffload as u8, 8);
        assert_eq!(TargetKind::MeshPeer as u8, 6);
        assert_eq!(rpc_kind::CMD_MESH_ENABLE, 0x0B00);
        assert_eq!(rpc_kind::CMD_MESH_HEARTBEAT, 0x0B0F);
        assert_eq!(MeshFrameKind::Cancel as u8, 0x05);
        assert_eq!(MeshFrameKind::Heartbeat as u8, 0x06);
        assert_eq!(MeshFrameKind::SpecDraftVerify as u8, 0x07);
        assert_eq!(MAX_SPEC_DRAFT_FRAME_BYTES, 64 * 1024);
        assert_eq!(CapFlags::PIPELINE_INFER_V1.bits(), 1 << 25);
        assert_eq!(TENSOR_ALPN, b"sharbh/tensor/1");
        assert_eq!(MAX_PIPELINE_RTT_US, 2_000);
        assert_eq!(MIN_PIPELINE_BW_MBPS, 5_000);
        assert_eq!(LeaseOrigin::default(), LeaseOrigin::Local);
        assert_eq!(DonorProfile::default(), DonorProfile::Off);
        assert_eq!(MeshPrivateScope::default().as_str(), "local-only");
        assert_eq!(MeshPrivateScope::PersonalFleet.as_str(), "personal-fleet");
    }

    #[test]
    fn transfer_caps_defaults_and_deny_unknown_fields() {
        let caps = TransferCaps::default();
        assert_eq!(caps.max_archive_bytes, 64 * 1024 * 1024);
        assert_eq!(caps.max_file_count, 10_000);
        assert_eq!(caps.max_single_file_bytes, 16 * 1024 * 1024);
        assert_eq!(caps.max_artifact_bytes, 128 * 1024 * 1024);

        let bad_json = r#"{"probe_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"want_compute":true,"want_infer":false,"model_id":null,"prefix_hash":null,"extra":1}"#;
        let parsed: Result<CapacityProbeReq, _> = serde_json::from_str(bad_json);
        assert!(parsed.is_err());

        let scope_json = serde_json::to_string(&MeshPrivateScope::PersonalFleet)
            .unwrap_or_else(|e| panic!("serialize scope: {e}"));
        assert_eq!(scope_json, "\"personal-fleet\"");

        let hold = HoldReason::DonorPreempted;
        let hold_json =
            serde_json::to_string(&hold).unwrap_or_else(|e| panic!("serialize hold: {e}"));
        let hold_rt: HoldReason =
            serde_json::from_str(&hold_json).unwrap_or_else(|e| panic!("deserialize hold: {e}"));
        assert_eq!(hold_rt, HoldReason::DonorPreempted);
    }
}
