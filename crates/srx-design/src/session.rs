//! Typed `srx-webview` IPC session and `srx-editor` source-map navigation (`FF-098`).

use crate::error::DesignError;
use crate::overlay::DesignOverlayState;
use crate::scrub::{RawDomInspection, SanitizedDesignPayload, scrub_dom_inspection};
use crate::sourcemap::{SourceMapV3, SourceNavigationTarget, WorkspaceSourceResolver};
use srx_editor::{CharOffset, CursorSelection, RopeBuffer, TextBuffer};
use srx_webview::{
    BrowserProfileId, ElementRef, IsolatedWebviewEngine, WebviewIpcRequest, WebviewIpcResponse,
    dispatch_ipc_request,
};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Component, PathBuf};

/// Maximum source file size loaded into `srx-editor::RopeBuffer` during Design Mode navigation.
pub const MAX_EDITOR_OPEN_BYTES: usize = 4 * 1024 * 1024;
/// Maximum byte length of `EditorNavigationResult::line_preview`.
pub const MAX_LINE_PREVIEW_BYTES: usize = 4_096;
/// Maximum element references decoded from a `SnapshotRefs` webview IPC response.
pub const MAX_SNAPSHOT_ELEMENTS: usize = 4_096;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const fn unix_o_nofollow() -> i32 {
    0x0100
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    any(target_arch = "aarch64", target_arch = "arm")
))]
const fn unix_o_nofollow() -> i32 {
    0o100000
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const fn unix_o_nofollow() -> i32 {
    0o400000
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const fn unix_o_nonblock() -> i32 {
    0x0004
}

#[cfg(target_os = "linux")]
const fn unix_o_nonblock() -> i32 {
    0o4000
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const fn unix_o_nonblock() -> i32 {
    0
}

/// Transport boundary keeping `srx-design` decoupled from OS WebView libraries.
pub trait DesignWebviewTransport: Send + Sync {
    /// Sends one typed [`WebviewIpcRequest`] to an `srx-webview` worker.
    fn send(&self, req: &WebviewIpcRequest) -> Result<WebviewIpcResponse, DesignError>;
}

/// In-process transport for headless tests and embedded previews over [`IsolatedWebviewEngine`].
pub struct InProcessWebviewTransport<'a>(pub &'a IsolatedWebviewEngine);

impl DesignWebviewTransport for InProcessWebviewTransport<'_> {
    fn send(&self, req: &WebviewIpcRequest) -> Result<WebviewIpcResponse, DesignError> {
        Ok(dispatch_ipc_request(self.0, req.clone()))
    }
}

/// Out-of-process Unix domain socket transport talking to the `srx-webview` daemon.
#[cfg(unix)]
pub struct UnixSocketWebviewTransport {
    pub sock_path: PathBuf,
}

#[cfg(unix)]
impl DesignWebviewTransport for UnixSocketWebviewTransport {
    fn send(&self, req: &WebviewIpcRequest) -> Result<WebviewIpcResponse, DesignError> {
        srx_webview::WebviewIpcClient::send(&self.sock_path, req)
            .map_err(|e| DesignError::WebviewIpc(e.to_string()))
    }
}

/// Cursor destination returned after opening a confined source target in `srx-editor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorNavigationResult {
    pub relative_path: PathBuf,
    pub line: u64,
    pub column_char: u64,
    pub cursor: CursorSelection,
    pub line_preview: String,
}

/// Opens a validated [`SourceNavigationTarget`] in `srx-editor::RopeBuffer` at `(line, column)`.
pub fn open_source_in_editor(
    target: &SourceNavigationTarget,
    max_file_bytes: usize,
) -> Result<(RopeBuffer, EditorNavigationResult), DesignError> {
    if max_file_bytes == 0 {
        return Err(DesignError::FileTooLarge { bytes: 0, limit: 0 });
    }
    if target.relative_path.as_os_str().is_empty()
        || target.relative_path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
        || target
            .relative_path
            .to_string_lossy()
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        || crate::sourcemap::is_sensitive_source_path(&target.relative_path)
    {
        return Err(DesignError::WorkspaceEscape(format!(
            "rejected invalid or sensitive target relative_path: {}",
            crate::scrub::sanitize_error_text(&target.relative_path.to_string_lossy())
        )));
    }
    let meta = fs::symlink_metadata(&target.canonical_path).map_err(|e| {
        DesignError::Io(format!(
            "stat source file {} failed: {e}",
            target.relative_path.display()
        ))
    })?;
    if meta.file_type().is_symlink() {
        return Err(DesignError::SymlinkRejected(
            target.relative_path.to_string_lossy().into_owned(),
        ));
    }
    if !meta.file_type().is_file() {
        return Err(DesignError::EditorNavigation(format!(
            "source target is not a regular file: {}",
            target.relative_path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts.open(&target.canonical_path).map_err(|e| {
        DesignError::Io(format!(
            "open source file {} failed: {e}",
            target.relative_path.display()
        ))
    })?;
    let opened_meta = file.metadata().map_err(|e| {
        DesignError::Io(format!(
            "stat opened source file {} failed: {e}",
            target.relative_path.display()
        ))
    })?;
    if !opened_meta.file_type().is_file() {
        return Err(DesignError::EditorNavigation(format!(
            "source target is not a regular file: {}",
            target.relative_path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (opened_meta.dev(), opened_meta.ino()) != (meta.dev(), meta.ino()) {
            return Err(DesignError::WorkspaceEscape(format!(
                "source file changed between stat and open: {}",
                target.relative_path.display()
            )));
        }
    }
    let file_len = usize::try_from(opened_meta.len()).unwrap_or(usize::MAX);
    if file_len > max_file_bytes {
        return Err(DesignError::FileTooLarge {
            bytes: file_len,
            limit: max_file_bytes,
        });
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take((max_file_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| {
            DesignError::Io(format!(
                "read source file {} failed: {e}",
                target.relative_path.display()
            ))
        })?;
    if bytes.len() > max_file_bytes {
        return Err(DesignError::FileTooLarge {
            bytes: bytes.len(),
            limit: max_file_bytes,
        });
    }

    let buffer = RopeBuffer::from_bytes(&bytes).map_err(|e| {
        DesignError::EditorNavigation(format!(
            "source file {} is not valid UTF-8: {e}",
            target.relative_path.display()
        ))
    })?;

    let total_lines = buffer.len_lines();
    let line_idx = u64::from(target.line).min(total_lines.saturating_sub(1));
    let mut char_offset = 0u64;
    for prev in 0..line_idx {
        // `RopeBuffer::line_utf8` includes the trailing line terminator (`\n` or `\r\n`).
        if let Some(prev_line) = buffer.line_utf8(prev) {
            char_offset = char_offset.saturating_add(prev_line.chars().count() as u64);
        }
    }

    let raw_line = buffer.line_utf8(line_idx).unwrap_or_default();
    let no_lf = raw_line.strip_suffix('\n').unwrap_or(&raw_line);
    let no_cr = no_lf.strip_suffix('\r').unwrap_or(no_lf);
    let line_char_len = no_cr.chars().count() as u64;
    let clamped_col = u64::from(target.column).min(line_char_len);
    char_offset = char_offset
        .saturating_add(clamped_col)
        .min(buffer.len_chars().0);

    let line_preview = if no_cr.len() <= MAX_LINE_PREVIEW_BYTES {
        no_cr.to_owned()
    } else {
        let mut end = MAX_LINE_PREVIEW_BYTES;
        while end > 0 && !no_cr.is_char_boundary(end) {
            end -= 1;
        }
        no_cr[..end].to_owned()
    };

    let cursor = CursorSelection::caret(CharOffset(char_offset));
    Ok((
        buffer,
        EditorNavigationResult {
            relative_path: target.relative_path.clone(),
            line: line_idx,
            column_char: clamped_col,
            cursor,
            line_preview,
        },
    ))
}

/// Output of inspecting a live DOM element and optionally jumping into `srx-editor`.
#[derive(Debug, Clone)]
pub struct DesignInspectionOutcome {
    pub payload: SanitizedDesignPayload,
    pub editor_navigation: Option<(RopeBuffer, EditorNavigationResult)>,
}

/// Coordinates Design Mode overlays, `srx-webview` `@eN` checks, and workspace source navigation.
#[derive(Debug, Clone)]
pub struct DesignModeSession {
    pub overlay: DesignOverlayState,
    pub resolver: WorkspaceSourceResolver,
}

impl DesignModeSession {
    /// Creates a new Design Mode session anchored at `resolver`.
    pub fn new(resolver: WorkspaceSourceResolver) -> Self {
        Self {
            overlay: DesignOverlayState::new(),
            resolver,
        }
    }

    /// Queries live `@eN` accessibility references from `srx-webview`.
    pub fn snapshot_elements(
        &self,
        transport: &dyn DesignWebviewTransport,
        profile: &BrowserProfileId,
        max_tokens: u32,
    ) -> Result<Vec<ElementRef>, DesignError> {
        let resp = transport.send(&WebviewIpcRequest::SnapshotRefs {
            profile: profile.clone(),
            max_tokens,
        })?;
        if !resp.ok {
            let err_msg = resp
                .error
                .as_deref()
                .map(crate::scrub::sanitize_error_text)
                .unwrap_or_else(|| "unknown webview snapshot error".to_owned());
            return Err(DesignError::WebviewIpc(err_msg));
        }
        let payload = resp
            .payload
            .ok_or_else(|| DesignError::WebviewIpc("missing SnapshotRefs payload".to_owned()))?;
        let refs = serde_json::from_value::<Vec<ElementRef>>(payload)
            .map_err(|e| DesignError::WebviewIpc(format!("decode ElementRef list failed: {e}")))?;
        if refs.len() > MAX_SNAPSHOT_ELEMENTS {
            return Err(DesignError::WebviewIpc(format!(
                "SnapshotRefs count {} exceeds limit {MAX_SNAPSHOT_ELEMENTS}",
                refs.len()
            )));
        }
        Ok(refs)
    }

    /// Validates the inspected element against the live `srx-webview` snapshot, optionally
    /// resolves its source-map target in `srx-editor`, and returns a secret-scrubbed payload.
    pub fn inspect_and_navigate(
        &mut self,
        transport: &dyn DesignWebviewTransport,
        profile: &BrowserProfileId,
        inspection: &RawDomInspection,
        source_map: Option<&SourceMapV3>,
    ) -> Result<DesignInspectionOutcome, DesignError> {
        let live_refs = self.snapshot_elements(transport, profile, 2_048)?;
        let matched = live_refs
            .iter()
            .find(|r| r.handle == inspection.element_ref.handle)
            .ok_or_else(|| DesignError::ElementNotFound(inspection.element_ref.handle.clone()))?;

        self.overlay
            .select_element(inspection.element_ref.clone(), matched.frame_epoch)?;

        let mut resolved_source: Option<SourceNavigationTarget> = None;
        let mut editor_navigation: Option<(RopeBuffer, EditorNavigationResult)> = None;
        if let (Some(map), Some(hint)) = (source_map, inspection.source_hint) {
            let target = self.resolver.resolve_generated_position(
                map,
                hint.generated_line,
                hint.generated_column,
            )?;
            let nav = open_source_in_editor(&target, MAX_EDITOR_OPEN_BYTES)?;
            resolved_source = Some(target);
            editor_navigation = Some(nav);
        }

        let payload = scrub_dom_inspection(inspection, resolved_source.as_ref());
        Ok(DesignInspectionOutcome {
            payload,
            editor_navigation,
        })
    }
}
