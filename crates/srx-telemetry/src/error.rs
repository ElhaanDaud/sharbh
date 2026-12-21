//! Typed error definitions for `srx-telemetry`.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TelemetryError {
    #[error("invalid telemetry configuration: {0}")]
    InvalidConfig(String),
    #[error("OTLP export requires explicit user opt-in (telemetry.otlp.enabled = true)")]
    OptInRequired,
    #[error("active span bucket sum {sum_ms}ms exceeds duration {duration_ms}ms + 1ms tolerance")]
    ActiveSpanBudgetExceeded { sum_ms: u64, duration_ms: u64 },
    #[error("invalid telemetry or SARIF path: {0}")]
    InvalidPath(String),
    #[error("telemetry storage error: {0}")]
    Storage(String),
    #[error("telemetry serialization error: {0}")]
    Serialization(String),
    #[error("distillation record rejected: {0}")]
    DistillationRejected(String),
}
