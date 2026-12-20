//! Core LLM route traits, redacted handles, cache taxonomy, and errors.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use thiserror::Error;

/// Opaque credential handle mapped inside the host keyring vault.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AccountHandle(pub String);

impl fmt::Debug for AccountHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccountHandle([redacted])")
    }
}

/// Content-addressed digest for prompt prefixes and catalog snapshots.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlobDigest(pub ContentDigest);

impl PartialOrd for BlobDigest {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BlobDigest {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.0.cmp(&other.0.0)
    }
}

impl fmt::Debug for BlobDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlobDigest([redacted-32b])")
    }
}

/// Retention policy for provider prompt caches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CacheRetention {
    Default,
    None,
}

/// Closed reason taxonomy for prompt-cache misses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CacheMissReason {
    PrefixChanged,
    CacheRetentionNone,
    AccountRotated,
    TtlExpired,
    ProviderEvicted,
}

/// Task intent for fallback ladder selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModelIntent {
    Quick,
    Standard,
    Deep,
    Verify,
    LocalPrivate,
}

/// Rotation strategy for the account pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RotationStrategy {
    StickyCache,
    FillFirst,
    WeightedTier,
    LeastLoaded,
}

/// Health and quarantine state for one account handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuarantineState {
    Active,
    Cooldown { until_ns: i64, retry_count: u8 },
    AuthExpired { refresh_in_flight: bool },
    Quarantined { reason_code: u16 },
}

/// Output grammar constraint enforced outside tool policy evaluation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrammarConstraint {
    None,
    JsonObject,
    JsonSchema(String),
    Ebnf(String),
}

/// Cooperative cancellation token for LLM streams (`V-LLM-11`).
#[derive(Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
    notify: Arc<tokio::sync::Notify>,
}

impl fmt::Debug for CancelToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CancelToken")
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

impl CancelToken {
    /// Creates an active cancellation token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Signals cancellation to the active stream and wakes all waiters.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    /// Returns `true` after a caller cancels this token.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Resolves when a caller cancels this token, with no lost wakeups.
    pub async fn cancelled(&self) {
        let notified = self.notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if self.is_cancelled() {
            return;
        }
        notified.await;
    }
}

/// Request payload dispatched through an [`LlmTransport`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmRequest {
    pub session: SessionId,
    pub idempotency_key: IdempotencyKey,
    pub prefix_hash: BlobDigest,
    pub model_id: String,
    pub intent: ModelIntent,
    pub cache_retention: CacheRetention,
    pub grammar: GrammarConstraint,
    pub max_output_tokens: u32,
    pub messages_json: String,
}

/// Token and cost usage returned by an [`LlmTransport`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmUsage {
    pub input_tokens: u32,
    pub cached_input_tokens: u32,
    pub output_tokens: u32,
    pub cache_miss_reason: Option<CacheMissReason>,
    pub estimated_usd_micros: u64,
}

/// One incremental delta from a stream response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamChunk {
    pub seq: u64,
    pub text_delta: String,
    pub done: bool,
}

/// Typed errors emitted by `srx-llm`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LlmError {
    #[error("account pool exhausted for provider {provider}")]
    PoolExhausted { provider: String },
    #[error("rate limited with retry delay {retry_after_ms} ms")]
    RateLimited { retry_after_ms: u64 },
    #[error("retry cap reached after {attempts} attempts")]
    RetryCapExceeded { attempts: u8 },
    #[error("billing cap reached")]
    BillingExhausted,
    #[error("permission denied with HTTP {status}")]
    PermissionDenied { status: u16 },
    #[error("grammar validation rejected payload")]
    GrammarRejected,
    #[error("VRAM soft unload timed out after {timeout_ms} ms")]
    UnloadTimeout { timeout_ms: u64 },
    #[error("model requires {required_mb} MB but host cap is {budget_mb} MB")]
    InsufficientMemory { required_mb: u32, budget_mb: u32 },
    #[error("unsupported KV quantization {kv_quant}; expected Q8_0")]
    UnsupportedKvQuant { kv_quant: String },
    #[error("residency transition blocked; wait {wait_ms} ms for hysteresis")]
    HysteresisActive { wait_ms: u64 },
    #[error("airgap policy blocked remote provider")]
    AirgapBlocked,
    #[error("stream cancelled before completion")]
    StreamCancelled,
    #[error("non-loopback endpoint rejected: {endpoint}")]
    NonLoopbackRejected { endpoint: String },
    #[error("no eligible model candidate for intent {intent:?}")]
    NoEligibleCandidate { intent: ModelIntent },
    #[error("transport failed: {detail}")]
    TransportFailed { detail: String },
}

/// Transport boundary for `.no_auth()` loopback proxy and local engine calls.
#[async_trait]
pub trait LlmTransport: Send + Sync + 'static {
    async fn complete(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError>;

    async fn stream(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError>;

    async fn soft_unload(&self, timeout_ms: u64) -> Result<(), LlmError>;
}

/// Pool manager with sticky-cache pins, cooldowns, and single-flight refresh.
#[async_trait]
pub trait CredentialPool: Send + Sync + 'static {
    async fn select(
        &self,
        provider: &str,
        strategy: RotationStrategy,
        prefix_hash: BlobDigest,
    ) -> Result<AccountHandle, LlmError>;

    async fn report_status(
        &self,
        account: &AccountHandle,
        http_status: u16,
        retry_after_ms: Option<u64>,
    ) -> QuarantineState;

    async fn refresh_once(&self, account: &AccountHandle) -> Result<(), LlmError>;
}

/// Offline catalog interface for bundled `models.dev` metadata.
pub trait ModelCatalog: Send + Sync + 'static {
    fn context_window(&self, model_id: &str) -> Option<u32>;
    fn price_micros_per_mtok(&self, model_id: &str) -> Option<(u64, u64)>;
    fn provider_count(&self) -> usize;
    fn catalog_digest(&self) -> BlobDigest;
}
