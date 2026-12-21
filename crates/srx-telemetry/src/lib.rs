#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Local-first Two-Class telemetry ring, rotating JSONL rollups, opt-in `OTLP`
//! (`semconv-genai-dev`), and scrubbed SARIF `2.1.0` diagnostics (`FF-115`).

pub mod distill;
pub mod error;
pub mod otlp;
pub mod ring;
pub mod sarif;
pub mod scrub;

pub use distill::{
    DISTILLATION_ALLOWED_LICENSES, export_clean_distillation_jsonl,
    filter_clean_distillation_records, is_allowed_distillation_license,
    validate_distillation_record,
};
pub use error::TelemetryError;
pub use otlp::{OtlpExportConfig, export_otlp_batch, map_span_to_otlp_json};
pub use ring::{
    DEFAULT_MAX_FILE_BYTES, DEFAULT_MAX_FILES, DiagTopReport, LocalTelemetryStore, MinuteRollup,
    RING_CAPACITY, RotatingSinkConfig, TelemetrySink,
};
pub use sarif::{SarifFinding, SarifSeverity, build_sarif_log};
pub use scrub::{scrub_span_event, scrub_text_value, validate_active_span_buckets};
pub use srx_proto::{
    ActiveSpanBuckets, AdeSpanEvent, DistillationRecord, ScrubStatus, SourceModelMeta, SpanBucket,
};
