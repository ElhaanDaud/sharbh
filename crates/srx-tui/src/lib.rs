#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust Ratatui terminal surface for Sharbh (`srx-tui`).

pub mod app;
pub mod render;
pub mod theme;

pub use app::{
    ApprovalDecisionOption, ApprovalModal, ComposerCycleMode, ComposerState, ContextAuditOverlay,
    ContextSegment, ContextSegmentKind, DEFAULT_UNDO_TOAST_TTL_MS, DiffReviewController,
    DiffScopeMode, ResourceMetricKind, ResourceSparkline, SubmitAction, TuiApp, TuiDiffReview,
    TuiError, TuiPane, UndoToast,
};
pub use render::{render_app, smoke_render_summary};
pub use theme::ansi_to_ratatui;
