#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Airgap-safe LLM router, sticky credential pool, VRAM lease guard, offline catalog, and probe.

pub mod catalog;
pub mod guard;
pub mod pool;
pub mod probe;
pub mod types;

pub use catalog::{CatalogEntry, STATIC_PROVIDERS, StaticModelCatalog};
pub use guard::{
    AirgapLlmGate, DEFAULT_SOFT_UNLOAD_MS, GrammarValidator, ModelResidencyRequest, OS_HEADROOM_MB,
    TWO_TIER_HYSTERESIS_MS, UNIFIED_16GB_MB, VramLeaseGuard,
};
pub use pool::{
    MAX_CONSECUTIVE_FAULTS, MAX_RETRY_ATTEMPTS, MAX_RETRY_WALL_MS, StickyCredentialPool,
    TokenRefresher,
};
pub use probe::{
    DEFAULT_PROBE_PORTS, DiscoveredLocalEngine, LocalEndpointProbe, LoopbackProxyTransport,
    MAX_PROBE_BUDGET_MS,
};
pub use types::{
    AccountHandle, BlobDigest, CacheMissReason, CacheRetention, CancelToken, CredentialPool,
    GrammarConstraint, LlmError, LlmRequest, LlmTransport, LlmUsage, ModelCatalog, ModelIntent,
    QuarantineState, RotationStrategy, StreamChunk,
};
