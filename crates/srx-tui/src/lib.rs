#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust Ratatui terminal surface for Sharbh (`srx-tui`).

pub mod app;
pub mod daemon;
pub mod render;
pub mod report;
pub mod runtime;
pub mod theme;
pub mod workspace;

pub use app::{
    ApprovalDecisionOption, ApprovalModal, ComposerCycleMode, ComposerState, ContextAuditOverlay,
    ContextSegment, ContextSegmentKind, DEFAULT_UNDO_TOAST_TTL_MS, DiffReviewController,
    DiffScopeMode, LayoutMode, LeaderGroup, LeaderHud, ResourceMetricKind, ResourceSparkline,
    SlashCommandResult, SubmitAction, TuiApp, TuiDiffReview, TuiError, TuiPane, UndoToast,
    WorkerDiagState,
};
pub use daemon::DaemonBridge;
pub use render::{render_app, smoke_render_mini_summary, smoke_render_summary};
pub use report::{ReportComposerModal, ReportField};
pub use runtime::{
    MAX_COMPOSER_BUF_BYTES, TuiLoopAction, TuiRunOptions, dispatch_submitted_line,
    handle_key_event, run_interactive,
};
pub use theme::{
    MAX_THEME_JSON_BYTES, MIN_THEME_CONTRAST_RATIO, ThemeSchemaColors, ThemeSchemaDocument,
    ansi_to_ratatui, validate_theme_json, wcag_contrast_ratio,
};
pub use workspace::{
    DEFAULT_TUI_VIEW_LINES, MAX_TUI_FILE_BYTES, MAX_TUI_SEARCH_MATCHES, TuiFileExcerpt,
    TuiSearchHit, is_sensitive_path, read_tui_file_window, search_tui_workspace,
};
