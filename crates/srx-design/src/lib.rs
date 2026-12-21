#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Design Mode overlays (`A`, `G`, `D`), workspace-confined Source Map v3 lookup,
//! and fail-closed DOM secret scrubbing over `srx-webview` (`FF-098`).

pub mod error;
pub mod overlay;
pub mod scrub;
pub mod session;
pub mod sourcemap;

pub use error::DesignError;
pub use overlay::{
    AlignmentGuide, BoxRect, BoxSpacing, DesignOverlayState, DimensionReadout, GuideAxis,
    MAX_ALIGNMENT_GUIDES, MAX_GRID_COLUMNS, OverlayGridConfig, OverlayMode,
};
pub use scrub::{
    CssTokenDiff, GeneratedSourceHint, MAX_CSS_DIFF_PROPS, MAX_CSS_PROP_NAME_BYTES,
    MAX_CSS_PROP_VALUE_BYTES, MAX_SELECTOR_BYTES, MAX_TAG_NAME_BYTES, MAX_TEXT_EXCERPT_BYTES,
    RawDomInspection, SanitizedDesignPayload, SanitizedSourceLocation, scrub_dom_inspection,
};
#[cfg(unix)]
pub use session::UnixSocketWebviewTransport;
pub use session::{
    DesignInspectionOutcome, DesignModeSession, DesignWebviewTransport, EditorNavigationResult,
    InProcessWebviewTransport, MAX_EDITOR_OPEN_BYTES, open_source_in_editor,
};
pub use sourcemap::{
    MAX_SOURCE_MAP_BYTES, MAX_SOURCE_MAP_MAPPINGS_BYTES, MAX_SOURCE_MAP_SEGMENTS,
    MAX_SOURCE_MAP_SOURCES, MAX_SOURCE_PATH_BYTES, RawSourceMapping, ResolvedWorkspacePath,
    SourceMapV3, SourceNavigationTarget, WorkspaceSourceResolver,
};
