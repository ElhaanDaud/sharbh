//! Typed error definitions for `srx-design`.

use thiserror::Error;

/// Failures produced by Design Mode overlays, source-map resolution, and editor navigation.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DesignError {
    #[error("invalid @eN element handle: {0}")]
    InvalidElementHandle(String),
    #[error("stale element ref epoch: expected {expected}, got {got}")]
    StaleElementEpoch { expected: u64, got: u64 },
    #[error("element ref not found in live snapshot: {0}")]
    ElementNotFound(String),
    #[error("invalid overlay config: {0}")]
    InvalidOverlayConfig(String),
    #[error("invalid source map: {0}")]
    InvalidSourceMap(String),
    #[error("source mapping not found for generated {line}:{column}")]
    SourceLocationNotFound { line: u32, column: u32 },
    #[error("source path escapes workspace root: {0}")]
    WorkspaceEscape(String),
    #[error("symlink rejected during source resolution: {0}")]
    SymlinkRejected(String),
    #[error("file size {bytes} exceeds limit {limit}")]
    FileTooLarge { bytes: usize, limit: usize },
    #[error("editor navigation error: {0}")]
    EditorNavigation(String),
    #[error("webview IPC error: {0}")]
    WebviewIpc(String),
    #[error("I/O error: {0}")]
    Io(String),
}
