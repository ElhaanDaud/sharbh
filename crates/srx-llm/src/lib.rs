#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Airgap-safe LLM router, sticky credential pool, VRAM lease guard, offline catalog, and loopback probe.

pub mod catalog;
pub mod guard;
pub mod pool;
pub mod probe;
pub mod quota;
pub mod router;
pub mod sse;
pub mod types;

pub use catalog::{CatalogEntry, STATIC_PROVIDERS, StaticModelCatalog};
pub use guard::{
    AirgapLlmGate, DEFAULT_SOFT_UNLOAD_MS, GrammarValidator, ModelResidencyRequest, OS_HEADROOM_MB,
    TWO_TIER_HYSTERESIS_MS, UNIFIED_16GB_MB, VramLeaseGuard,
};
pub use pool::{
    DEFAULT_REFRESH_TIMEOUT_MS, MAX_ACCOUNTS_PER_PROVIDER, MAX_CONSECUTIVE_FAULTS, MAX_PROVIDERS,
    MAX_RETRY_ATTEMPTS, MAX_RETRY_WALL_MS, MAX_STICKY_PINS, StickyCredentialPool, TokenRefresher,
};
pub use probe::{
    DEFAULT_PROBE_PORTS, DiscoveredLocalEngine, LocalEndpointProbe, LoopbackProxyTransport,
    MAX_HTTP_HEADER_BYTES, MAX_HTTP_HEADER_COUNT, MAX_HTTP_RESPONSE_BYTES, MAX_PROBE_BUDGET_MS,
};
pub use quota::{
    DEFAULT_FALLBACK_RESET_MS, DEFAULT_LOW_RATIO_BPS, DEFAULT_MAX_PAUSE_MS,
    DEFAULT_MAX_TRACKED_KEYS, DEFAULT_MIN_REMAINING_REQUESTS, DEFAULT_MIN_REMAINING_TOKENS,
    MAX_HEADER_VALUE_BYTES, MAX_PARSED_DURATION_MS, MAX_QUOTA_KEY_BYTES, QuotaDecision,
    QuotaPolicy, QuotaSnapshot, QuotaTracker, QuotaWindow, RateLimitHeaders, parse_duration_ms,
    parse_reset_delay_ms, quota_key,
};
pub use router::{
    CacheSwitchEstimate, DEFAULT_CACHED_INPUT_DISCOUNT_BPS, DEFAULT_TTL_EXPIRY_NS, FallbackLadder,
    LlmRouter, MAX_POOL_ROTATIONS_PER_CANDIDATE, MAX_ROUTE_ATTEMPTS, MAX_TRACKED_SESSIONS,
    RouteCandidate, RouteOutcome, estimate_cost_micros,
};
pub use sse::{
    ChunkedDecoder, MAX_SSE_EVENT_BYTES, ParsedSseDelta, SseEvent, SseParser, WireProtocol,
    build_provider_request_body, parse_non_stream_response, parse_sse_event,
};
pub use types::{
    AccountHandle, BlobDigest, CacheMissReason, CacheRetention, CancelToken, CredentialPool,
    GrammarConstraint, LlmError, LlmRequest, LlmTransport, LlmUsage, ModelCatalog, ModelIntent,
    QuarantineState, RotationStrategy, StreamChunk,
};
