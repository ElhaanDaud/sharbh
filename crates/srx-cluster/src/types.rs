//! Core `srx-cluster` trait boundary and hold reasons (`specs/compute.md` §2.3).

use serde::{Deserialize, Serialize};
use srx_proto::{ContentDigest, IdempotencyKey};
use thiserror::Error;

/// POSIX exit code emitted for typed availability/policy holds (`EX_TEMPFAIL`).
pub const HOLD_EXIT_CODE: i32 = 75;

/// Typed hold/refusal reasons returned by `srx-cluster` without collapsing to build failures.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum HoldReason {
    #[error("platform unavailable: {0}")]
    PlatformUnavailable(String),
    #[error("transport lost: {0}")]
    TransportLost(String),
    #[error("SPIFFE identity mismatch for {0}")]
    SpiffeIdentityMismatch(String),
    #[error("SPIFFE identity not pinned: {0}")]
    SpiffeUnpinned(String),
    #[error("tenant cache isolation violation: {0}")]
    TenantCacheViolation(String),
    #[error("wildcard or invalid event bus topic rejected: {0}")]
    WildcardTopicRejected(String),
    #[error("stale fence token: active={active}, received={received}")]
    StaleFenceToken { active: u64, received: u64 },
    #[error("policy denied cluster dispatch: {0}")]
    PolicyDenied(String),
    #[error("spend cap held cluster dispatch: {0}")]
    SpendCapHeld(String),
    #[error("invalid K8s job spec: {0}")]
    InvalidJobSpec(String),
}

/// Opaque cluster principal identifier (`specs/compute.md` §2.3).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PrincipalId(pub String);

/// Fenced event envelope transmitted across [`ClusterEventBus`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BusEnvelope {
    pub idempotency_key: IdempotencyKey,
    pub fence_token: u64,
    pub topic: String,
    pub payload_digest: ContentDigest,
    pub payload_bytes: Vec<u8>,
}

/// 1. Local peer credentials or pinned SPIFFE SVID in cluster (`specs/compute.md` §2.3).
pub trait Principal: Send + Sync {
    fn identity(&self) -> &PrincipalId;
    fn verify_peer(
        &self,
        peer: &PrincipalId,
        token_digest: &ContentDigest,
    ) -> Result<(), HoldReason>;
}

/// 2. Local fenced event bus (`specs/compute.md` §2.3, zero `async-nats` in default builds).
pub trait ClusterEventBus: Send + Sync {
    fn publish(&self, env: &BusEnvelope) -> Result<u64, HoldReason>;
    fn ack(&self, topic: &str, seq: u64, fence_token: u64) -> Result<(), HoldReason>;
}
