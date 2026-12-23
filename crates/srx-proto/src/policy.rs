//! Control axes, trust lattice, policy receipts, and execution-mode enums.

use crate::{ContentDigest, SessionId};
use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Session autonomy axis.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum AutonomyMode {
    Manual = 0,
    PairXp = 1,
    SupervisedWave = 2,
    DarkFactory = 3,
}

/// OS sandbox isolation axis (distinct from `VerifyLane`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum SandboxTier {
    Tier1MicroVm = 1,
    Tier2OsSandbox = 2,
    Tier3WorktreeOnly = 3,
}

/// Outbound network egress axis.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum EgressTier {
    AirgapLocal = 0,
    LanVpnMesh = 1,
    InternetRelay = 2,
}

/// Verification execution lane (distinct from `SandboxTier`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum VerifyLane {
    /// Under 200 ms: `cargo check`, `ast-grep-core`, `srx-lint`.
    Lane0 = 0,
    /// Seconds: `proptest`, `turmoil`, `Miri`, `cvc5`, `Kani`.
    Lane1 = 1,
    /// Async merge or burst: `Verus`, `Lean 4`, `VVAH`, `Strix`, `cargo-fuzz`.
    Lane2 = 2,
}

/// Source trust lattice ordered from lowest to highest trust.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum TrustRank {
    UntrustedExternal = 0,
    RepoUnverified = 1,
    ToolOutput = 2,
    VerifiedArtifact = 3,
    OperatorSigned = 4,
}

/// Tool or action risk classification ordered from lowest to highest risk.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum ActionRisk {
    ReadOnly = 0,
    LocalReversible = 1,
    LocalStateWrite = 2,
    NetworkRead = 3,
    ExternalMutation = 4,
    DestructiveOrPrivilege = 5,
}

/// Signed receipt permitting one tainted datum to cross a higher-risk boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclassificationReceipt {
    pub receipt_id: [u8; 16],
    pub source_digest: ContentDigest,
    pub destination_scope: String,
    pub action_risk: ActionRisk,
    pub approved_by: String,
    pub expires_ns: i64,
    #[serde(with = "crate::codec::fixed_bytes_64")]
    pub signature: [u8; 64],
}

/// Signed per-session override allowing `DarkFactory` paired with `SandboxTier 3`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionTierOverride {
    pub override_id: [u8; 16],
    pub session_id: SessionId,
    pub approved_by: String,
    pub expires_ns: i64,
    #[serde(with = "crate::codec::fixed_bytes_64")]
    pub signature: [u8; 64],
}

/// Canonical config precedence layer lattice (`OrgMdm = 4` is the immutable ceiling).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum ConfigLayer {
    BuiltIn = 0,
    UserGlobal = 1,
    TrustedRepoHead = 2,
    Cli = 3,
    OrgMdm = 4,
}

/// Canonical built-in agent execution mode (`Plan` and `Explore` stay read-only in `Cedar`).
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
#[non_exhaustive]
pub enum AgentMode {
    Build = 0,
    Plan = 1,
    General = 2,
    Explore = 3,
}

/// Three-tier execution badge for native versus external BYO CLI agents.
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
pub enum ByoExecutionTier {
    /// Default `srx-agent`: full per-tool `Cedar` gate and zero ambient secrets.
    NativeCedar = 1,
    /// API-key CLI confined in `srx-sandbox` behind loopback `ScopedReverseProxy`.
    ByoProxyInjected = 2,
    /// Explicit operator opt-in for OAuth subscription CLI inside `srx-sandbox`.
    ByoOAuthEscrow = 3,
}

/// Workspace isolation mode (`PlainFolder` disables `TrustedRepoHead` permanently).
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
pub enum WorkspaceKind {
    GitWorktree = 1,
    PlainFolder = 2,
}

/// Worker process lifecycle state (distinct from task DAG `Settled` outcome).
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
pub enum WorkerLifecycle {
    Active = 1,
    EndedResumable = 2,
    DestroyedConfirmed = 3,
}

/// Offline conflict policy for external non-CRDT forge `sync_queue` entries.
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
pub enum ConflictPolicy {
    Ours = 1,
    Theirs = 2,
    BranchIsolate = 3,
    PromptHuman = 4,
}

/// Offline mutation kind stored in `sync_queue`.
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
pub enum OfflineMutationKind {
    IssueComment = 1,
    ReviewComment = 2,
    DocPatch = 3,
    SafeApprovalDecision = 4,
    ForgeMetadata = 5,
}

/// Orthogonal IP egress axis (`ADR-0017`, `ADR-0018`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum IpEgress {
    None = 0,
    LanVpnMesh = 1,
    InternetRelay = 2,
}

/// Pre-pack offline bundle scan classification (`ADR-0017`).
/// Distinct from `srx_policy::secrets::ScrubStatus`.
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
pub enum ExportScanClass {
    Clean = 0,
    MatchedSecret = 1,
    OpaqueUnscannable = 2,
}

impl ExportScanClass {
    /// Returns the canonical `Cedar` context string representation.
    pub const fn as_cedar_str(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::MatchedSecret => "MatchedSecret",
            Self::OpaqueUnscannable => "OpaqueUnscannable",
        }
    }
}

/// Three-lane `0700` quarantine promotion classification (`ADR-0017`).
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
pub enum QuarantineLane {
    AutoPinned = 1,
    HumanReview = 2,
    Hardened = 3,
}

/// Host RF radio advisory reported by `srx doctor --airgap` (`ADR-0017`).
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
pub enum HostRadioAdvisory {
    Clear = 0,
    Active = 1,
    Partial = 2,
}

/// Single-use signed override receipt authorizing tainted or opaque bundle export (`ADR-0017`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirgapExportReceipt {
    pub receipt_id: String,
    #[serde(with = "crate::codec::fixed_bytes_48")]
    pub manifest_commitment_xof48: [u8; 48],
    pub issuer_key_id: String,
    pub org_mdm_authorized: bool,
    pub created_unix_ns: i64,
    pub export_ttl_ns: i64,
}

impl AirgapExportReceipt {
    /// Validates receipt TTL positivity, non-future creation time, overflow safety, and expiry.
    pub fn validate_timing(&self, now_ns: i64) -> bool {
        if self.export_ttl_ns <= 0 || self.created_unix_ns <= 0 || self.created_unix_ns > now_ns {
            return false;
        }
        match self.created_unix_ns.checked_add(self.export_ttl_ns) {
            Some(expires_ns) => now_ns <= expires_ns,
            None => false,
        }
    }
}
