//! Fail-closed workspace explorer, fuzzy quick-open, `RopeBuffer` editor, and pure-Rust previews.

use crate::security::{MAX_MARKDOWN_PREVIEW_BYTES, PreviewRenderOutput, PreviewRenderer};
#[cfg(not(target_arch = "wasm32"))]
use srx_editor::search_workspace_fs;
use srx_editor::{
    ByteOffset, GitIgnoreRules, LineEnding, RopeBuffer, SearchMatch, SearchQuery, TextBuffer,
    TextEdit, WorkspaceSearchConfig, WorkspaceSearchMatch, WorkspaceSearchStats, is_likely_binary,
    score_fuzzy, search_buffer,
};
use srx_kit::SurfaceError;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Maximum number of files indexed by [`WorkspaceExplorer::scan_dir`].
pub const MAX_WORKSPACE_FILES: usize = 2_048;
/// Maximum directory depth traversed by [`WorkspaceExplorer::scan_dir`].
pub const MAX_SCAN_DEPTH: usize = 10;
/// Maximum file size opened in [`EditorDocument`] (`512 KiB`).
pub const MAX_EDITOR_FILE_BYTES: u64 = 512 * 1024;
/// Maximum file size read by [`preview_confined`] (`10 MiB`).
pub const MAX_PREVIEW_FILE_BYTES: u64 = 10 * 1024 * 1024;
/// Maximum `.gitignore` file size parsed at workspace root (`256 KiB`).
const MAX_ROOT_GITIGNORE_BYTES: u64 = 256 * 1024;
/// Number of lines shown per page in the desktop editor viewport.
pub const DEFAULT_EDITOR_PAGE_LINES: usize = 40;
/// Maximum matches retained by [`EditorDocument::search`].
const MAX_EDITOR_SEARCH_MATCHES: usize = 256;
/// Maximum total matches retained by [`WorkspaceWorkbenchState::search_workspace`].
pub const MAX_WORKSPACE_SEARCH_MATCHES: usize = 200;
/// Maximum candidate files walked by [`WorkspaceWorkbenchState::search_workspace`].
pub const MAX_WORKSPACE_SEARCH_FILES: usize = 10_000;
/// Maximum single file size scanned by [`WorkspaceWorkbenchState::search_workspace`] (`2 MiB`).
pub const MAX_WORKSPACE_SEARCH_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Maximum cumulative bytes scanned by [`WorkspaceWorkbenchState::search_workspace`] (`32 MiB`).
pub const MAX_WORKSPACE_SEARCH_TOTAL_BYTES: u64 = 32 * 1024 * 1024;
/// Maximum matches retained per file by [`WorkspaceWorkbenchState::search_workspace`].
pub const MAX_WORKSPACE_SEARCH_MATCHES_PER_FILE: usize = 25;
/// Maximum byte length of a confined relative workspace path.
pub const MAX_WORKSPACE_PATH_BYTES: usize = 1_024;
/// Maximum byte length of a workspace search query.
pub const MAX_WORKSPACE_SEARCH_QUERY_BYTES: usize = 512;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

pub(crate) fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn is_sensitive_segment(lower: &str) -> bool {
    matches!(
        lower,
        ".git"
            | ".srx"
            | ".ssh"
            | ".aws"
            | ".gnupg"
            | ".env"
            | "id_rsa"
            | "id_ed25519"
            | "id_ecdsa"
            | "id_dsa"
            | "authorized_keys"
            | ".npmrc"
            | ".netrc"
            | "_netrc"
            | ".pgpass"
            | ".pypirc"
            | ".git-credentials"
            | ".my.cnf"
            | ".vault-token"
            | ".htpasswd"
            | ".pip.conf"
            | ".mcp.json"
            | "credentials"
            | "credentials.json"
            | "master.key"
            | "terraform.tfstate"
            | "shadow"
            | "secrets"
    ) || lower.starts_with(".env.")
        || lower.starts_with("secrets.")
        || lower.ends_with(".env")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".p8")
        || lower.ends_with(".jwk")
        || lower.ends_with(".p12")
        || lower.ends_with(".pfx")
        || lower.ends_with(".kdbx")
        || lower.ends_with(".jks")
        || lower.ends_with(".keystore")
}

/// Returns `true` for sensitive paths excluded from UI workspace search results.
pub fn is_sensitive_search_path(rel_path: &str) -> bool {
    rel_path
        .split(['/', '\\'])
        .any(|seg| is_sensitive_segment(&seg.to_ascii_lowercase()))
}

static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(1);

/// Preview classification assigned to a workspace file entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePreviewKind {
    Code,
    Markdown,
    Image,
    Pdf,
    Binary,
}

impl FilePreviewKind {
    /// Returns a short display label for UI badges.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Markdown => "markdown",
            Self::Image => "image",
            Self::Pdf => "pdf",
            Self::Binary => "binary",
        }
    }
}

/// Classifies a relative path by file extension.
pub fn classify_extension(rel_path: &str) -> FilePreviewKind {
    let lower = rel_path.to_ascii_lowercase();
    if lower.ends_with(".md") || lower.ends_with(".markdown") {
        FilePreviewKind::Markdown
    } else if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".webp")
    {
        FilePreviewKind::Image
    } else if lower.ends_with(".pdf") {
        FilePreviewKind::Pdf
    } else if lower.ends_with(".wasm")
        || lower.ends_with(".so")
        || lower.ends_with(".dylib")
        || lower.ends_with(".dll")
        || lower.ends_with(".exe")
        || lower.ends_with(".zip")
        || lower.ends_with(".tar")
        || lower.ends_with(".gz")
        || lower.ends_with(".ico")
        || lower.ends_with(".icns")
        || lower.ends_with(".db")
        || lower.ends_with(".sqlite")
    {
        FilePreviewKind::Binary
    } else {
        FilePreviewKind::Code
    }
}

/// Returns `true` when `rel_path` targets a path protected from desktop editor writes.
pub fn is_protected_write_path(rel_path: &str) -> bool {
    let slash = rel_path.replace('\\', "/");
    let mut trimmed = slash.as_str();
    while let Some(rest) = trimmed.strip_prefix("./") {
        trimmed = rest;
    }
    if trimmed.split('/').any(|seg| seg == "..") {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower == "cargo.toml"
        || lower == "deny.toml"
        || lower == ".srx"
        || lower.starts_with(".srx/")
        || lower == ".git"
        || lower.starts_with(".git/")
        || lower == ".github/workflows"
        || lower.starts_with(".github/workflows/")
        || lower == ".githooks"
        || lower.starts_with(".githooks/")
}

fn is_forbidden_component(name: &str) -> bool {
    name == ".." || is_sensitive_segment(&name.to_ascii_lowercase())
}

fn is_skipped_scan_dir(name: &str) -> bool {
    matches!(name, "target" | "node_modules") || is_forbidden_component(name)
}

/// Resolves `rel_path` safely inside `root`, rejecting traversal, sensitive names, and symlinks.
pub fn resolve_confined_path(root: &Path, rel_path: &str) -> Result<PathBuf, SurfaceError> {
    if rel_path.is_empty()
        || rel_path.len() > MAX_WORKSPACE_PATH_BYTES
        || rel_path
            .chars()
            .any(|c| c.is_control() || is_bidi_override(c))
        || rel_path.starts_with('/')
        || rel_path.contains('\\')
    {
        return Err(SurfaceError::Platform(format!(
            "invalid workspace path: {rel_path}"
        )));
    }

    let canon_root = fs::canonicalize(root).map_err(|e| {
        SurfaceError::Platform(format!(
            "workspace root unavailable '{}': {e}",
            root.display()
        ))
    })?;

    let mut current = canon_root.clone();
    let mut saw_normal = false;
    for comp in Path::new(rel_path).components() {
        match comp {
            Component::CurDir => continue,
            Component::Normal(os_name) => {
                let Some(name) = os_name.to_str() else {
                    return Err(SurfaceError::Platform(format!(
                        "non-UTF8 workspace path component: {rel_path}"
                    )));
                };
                if is_forbidden_component(name) {
                    return Err(SurfaceError::Platform(format!(
                        "sensitive or traversal path denied: {rel_path}"
                    )));
                }
                current.push(name);
                let meta = fs::symlink_metadata(&current).map_err(|e| {
                    SurfaceError::Platform(format!("path inaccessible '{rel_path}': {e}"))
                })?;
                if meta.file_type().is_symlink() {
                    return Err(SurfaceError::Platform(format!(
                        "symlink path rejected: {rel_path}"
                    )));
                }
                saw_normal = true;
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(SurfaceError::Platform(format!(
                    "path escape rejected: {rel_path}"
                )));
            }
        }
    }

    if !saw_normal || !current.starts_with(&canon_root) {
        return Err(SurfaceError::Platform(format!(
            "path escapes workspace root: {rel_path}"
        )));
    }

    let canon_target = fs::canonicalize(&current)
        .map_err(|e| SurfaceError::Platform(format!("cannot canonicalize '{rel_path}': {e}")))?;
    if !canon_target.starts_with(&canon_root) {
        return Err(SurfaceError::Platform(format!(
            "canonical path escapes workspace root: {rel_path}"
        )));
    }
    Ok(canon_target)
}

fn read_capped_regular_file(
    path: &Path,
    max_bytes: u64,
    label: &str,
) -> Result<Vec<u8>, SurfaceError> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| SurfaceError::Platform(format!("cannot inspect '{label}': {e}")))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SurfaceError::Platform(format!(
            "target is not a regular file: {label}"
        )));
    }
    if meta.len() > max_bytes {
        return Err(SurfaceError::Platform(format!(
            "file exceeds {max_bytes} B limit: {label} ({} B)",
            meta.len()
        )));
    }
    let file = {
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(UNIX_O_NOFOLLOW);
        }
        opts.open(path)
            .map_err(|e| SurfaceError::Platform(format!("cannot open '{label}': {e}")))?
    };
    let open_meta = file
        .metadata()
        .map_err(|e| SurfaceError::Platform(format!("cannot stat open '{label}': {e}")))?;
    if !open_meta.file_type().is_file() {
        return Err(SurfaceError::Platform(format!(
            "opened target is not a regular file: {label}"
        )));
    }
    if open_meta.len() > max_bytes {
        return Err(SurfaceError::Platform(format!(
            "file exceeds {max_bytes} B limit: {label} ({} B)",
            open_meta.len()
        )));
    }
    let mut bytes = Vec::with_capacity(open_meta.len().min(64 * 1024) as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| SurfaceError::Platform(format!("cannot read '{label}': {e}")))?;
    if bytes.len() as u64 > max_bytes {
        return Err(SurfaceError::Platform(format!(
            "file grew beyond {max_bytes} B limit while reading: {label}"
        )));
    }
    Ok(bytes)
}

/// Metadata entry for a file discovered inside a workspace root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceFileEntry {
    pub rel_path: String,
    pub size_bytes: u64,
    pub preview_kind: FilePreviewKind,
}

/// Bounded workspace file explorer with `.gitignore` filtering and fuzzy quick-open.
#[derive(Debug, Default, Clone, Copy)]
pub struct WorkspaceExplorer;

impl WorkspaceExplorer {
    /// Scans `root` up to [`MAX_SCAN_DEPTH`] and [`MAX_WORKSPACE_FILES`], skipping symlinks and sensitive dirs.
    pub fn scan_dir(root: &Path) -> Result<Vec<WorkspaceFileEntry>, SurfaceError> {
        let canon_root = fs::canonicalize(root).map_err(|e| {
            SurfaceError::Platform(format!(
                "workspace root unavailable '{}': {e}",
                root.display()
            ))
        })?;
        let root_meta = fs::symlink_metadata(&canon_root).map_err(|e| {
            SurfaceError::Platform(format!(
                "cannot inspect workspace root '{}': {e}",
                root.display()
            ))
        })?;
        if !root_meta.file_type().is_dir() {
            return Err(SurfaceError::Platform(format!(
                "workspace root is not a directory: {}",
                root.display()
            )));
        }

        let mut gitignore = GitIgnoreRules::new();
        let gi_path = canon_root.join(".gitignore");
        if let Ok(gi_meta) = fs::symlink_metadata(&gi_path)
            && gi_meta.file_type().is_file()
            && !gi_meta.file_type().is_symlink()
            && gi_meta.len() <= MAX_ROOT_GITIGNORE_BYTES
            && let Ok(bytes) =
                read_capped_regular_file(&gi_path, MAX_ROOT_GITIGNORE_BYTES, ".gitignore")
            && let Ok(text) = std::str::from_utf8(&bytes)
        {
            gitignore.add_gitignore("", text);
        }

        let mut entries = Vec::new();
        let mut stack: Vec<(PathBuf, usize)> = vec![(canon_root.clone(), 0)];

        while let Some((dir, depth)) = stack.pop() {
            if entries.len() >= MAX_WORKSPACE_FILES {
                break;
            }
            let Ok(read_dir) = fs::read_dir(&dir) else {
                continue;
            };
            let mut children: Vec<_> = read_dir.filter_map(Result::ok).collect();
            children.sort_by_key(|e| e.file_name());
            for child in children {
                if entries.len() >= MAX_WORKSPACE_FILES {
                    break;
                }
                let os_name = child.file_name();
                let Some(name) = os_name.to_str() else {
                    continue;
                };
                if is_forbidden_component(name) {
                    continue;
                }
                let path = child.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    continue;
                }
                let Ok(rel) = path.strip_prefix(&canon_root) else {
                    continue;
                };
                let rel_path = rel.to_string_lossy().replace('\\', "/");

                if meta.file_type().is_dir() {
                    if is_skipped_scan_dir(name) || gitignore.is_ignored(&rel_path, true) {
                        continue;
                    }
                    if depth < MAX_SCAN_DEPTH {
                        stack.push((path, depth + 1));
                    }
                } else if meta.file_type().is_file() {
                    if gitignore.is_ignored(&rel_path, false) {
                        continue;
                    }
                    entries.push(WorkspaceFileEntry {
                        preview_kind: classify_extension(&rel_path),
                        size_bytes: meta.len(),
                        rel_path,
                    });
                }
            }
        }

        entries.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
        Ok(entries)
    }

    /// Returns up to `limit` files ranked by `srx_editor::score_fuzzy`.
    pub fn quick_open(
        entries: &[WorkspaceFileEntry],
        query: &str,
        limit: usize,
    ) -> Vec<(WorkspaceFileEntry, i64)> {
        if limit == 0 {
            return Vec::new();
        }
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return entries
                .iter()
                .take(limit)
                .cloned()
                .map(|e| (e, 0))
                .collect();
        }

        let mut scored: Vec<(WorkspaceFileEntry, i64)> = entries
            .iter()
            .filter_map(|entry| {
                score_fuzzy(trimmed, &entry.rel_path).map(|m| (entry.clone(), i64::from(m.score)))
            })
            .collect();
        scored.sort_by(|(ea, sa), (eb, sb)| sb.cmp(sa).then_with(|| ea.rel_path.cmp(&eb.rel_path)));
        scored.truncate(limit);
        scored
    }
}

/// Active desktop editor document backed by `srx_editor::RopeBuffer`.
#[derive(Debug, Clone)]
pub struct EditorDocument {
    pub rel_path: String,
    pub buffer: RopeBuffer,
    original_bytes: Vec<u8>,
    pub dirty: bool,
    pub cursor_line: usize,
    pub search_query: String,
    pub search_matches: Vec<SearchMatch>,
}

impl EditorDocument {
    /// Opens a UTF-8 non-binary file confined inside `root`.
    pub fn open_confined(root: &Path, rel_path: &str) -> Result<Self, SurfaceError> {
        let target = resolve_confined_path(root, rel_path)?;
        let bytes = read_capped_regular_file(&target, MAX_EDITOR_FILE_BYTES, rel_path)?;
        if is_likely_binary(&bytes) {
            return Err(SurfaceError::Platform(format!(
                "binary file cannot open in text editor: {rel_path}"
            )));
        }
        let buffer = RopeBuffer::from_bytes(&bytes).map_err(|e| {
            SurfaceError::Platform(format!(
                "non-UTF8 file cannot open in editor '{rel_path}': {e}"
            ))
        })?;
        Ok(Self {
            rel_path: rel_path.to_owned(),
            buffer,
            original_bytes: bytes,
            dirty: false,
            cursor_line: 0,
            search_query: String::new(),
            search_matches: Vec::new(),
        })
    }

    /// Returns total logical line count.
    pub fn line_count(&self) -> usize {
        self.buffer.len_lines() as usize
    }

    /// Returns current `RopeBuffer` revision counter.
    pub fn rev(&self) -> u64 {
        self.buffer.rev().0
    }

    /// Returns a compact encoding and line-ending label (e.g. `"UTF-8 LF"`).
    pub fn encoding_label(&self) -> String {
        let enc = self.buffer.encoding();
        let bom = if enc.utf8_bom { " BOM" } else { "" };
        let eol = match enc.line_ending {
            LineEnding::Lf => "LF",
            LineEnding::Crlf => "CRLF",
        };
        format!("UTF-8{bom} {eol}")
    }

    /// Returns up to `max_lines` 1-indexed `(line_no, text)` pairs starting at 0-based `start_line`.
    pub fn visible_lines(&self, start_line: usize, max_lines: usize) -> Vec<(usize, String)> {
        if max_lines == 0 {
            return Vec::new();
        }
        let total = self.line_count();
        let end = start_line.saturating_add(max_lines).min(total);
        let mut out = Vec::with_capacity(end.saturating_sub(start_line));
        for line_idx in start_line..end {
            let Some(range) = self.buffer.line_byte_range(line_idx as u64) else {
                break;
            };
            let raw = self.buffer.slice_utf8(range).unwrap_or_default();
            let stripped = raw
                .strip_suffix("\r\n")
                .or_else(|| raw.strip_suffix('\n'))
                .unwrap_or(&raw)
                .to_owned();
            out.push((line_idx + 1, stripped));
        }
        out
    }

    /// Replaces one line (0-based) while preserving trailing newline if present.
    pub fn replace_line(
        &mut self,
        line_idx: usize,
        new_line_text: &str,
        kiosk_tv: bool,
    ) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(range) = self.buffer.line_byte_range(line_idx as u64) else {
            return Err(SurfaceError::Platform(format!(
                "line index out of range: {line_idx}"
            )));
        };
        let existing = self
            .buffer
            .slice_utf8(range.clone())
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let suffix = if existing.ends_with("\r\n") {
            "\r\n"
        } else if existing.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        let clean = new_line_text.trim_end_matches(['\r', '\n']);
        let replacement = format!("{clean}{suffix}");
        let expected = self.buffer.rev();
        self.buffer
            .apply_batch(expected, &[TextEdit { range, replacement }])
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        self.dirty = true;
        self.cursor_line = line_idx;
        Ok(())
    }

    /// Appends a line at the end of the buffer.
    pub fn append_line(&mut self, new_line_text: &str, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let len = self.buffer.len_bytes();
        let needs_leading_nl = if len.0 > 0 {
            let last_start = len.0.saturating_sub(1);
            let tail = self
                .buffer
                .slice_utf8(ByteOffset(last_start)..len)
                .unwrap_or_default();
            !tail.ends_with('\n')
        } else {
            false
        };
        let eol = match self.buffer.encoding().line_ending {
            LineEnding::Lf => "\n",
            LineEnding::Crlf => "\r\n",
        };
        let clean = new_line_text.trim_end_matches(['\r', '\n']);
        let replacement = if needs_leading_nl {
            format!("{eol}{clean}{eol}")
        } else {
            format!("{clean}{eol}")
        };
        let expected = self.buffer.rev();
        self.buffer
            .apply_batch(
                expected,
                &[TextEdit {
                    range: len..len,
                    replacement,
                }],
            )
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        self.dirty = true;
        self.cursor_line = self.line_count().saturating_sub(1);
        Ok(())
    }

    /// Discards unsaved edits and restores the last opened/saved buffer bytes.
    pub fn revert(&mut self, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.buffer = RopeBuffer::from_bytes(&self.original_bytes)
            .map_err(|e| SurfaceError::Platform(format!("revert failed: {e}")))?;
        self.dirty = false;
        self.cursor_line = 0;
        self.search_matches.clear();
        Ok(())
    }

    /// Runs bounded literal search over the active buffer.
    pub fn search(&mut self, query: &str) -> usize {
        self.search_query = query.to_owned();
        if query.is_empty() {
            self.search_matches.clear();
            return 0;
        }
        let sq = SearchQuery {
            needle: query.to_owned(),
            case_sensitive: false,
            max_results: MAX_EDITOR_SEARCH_MATCHES,
        };
        self.search_matches = search_buffer(&self.buffer, &sq).unwrap_or_default();
        self.search_matches.len()
    }

    /// Atomically saves the buffer to `root/rel_path` after kiosk, protected-path, secret, and symlink checks.
    pub fn save_confined(&mut self, root: &Path, kiosk_tv: bool) -> Result<usize, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if is_protected_write_path(&self.rel_path) {
            return Err(SurfaceError::Platform(format!(
                "protected path write denied: {}",
                self.rel_path
            )));
        }
        let bytes = self.buffer.to_bytes();
        let matcher = LinearSecretMatcher::default();
        if let ScrubStatus::SecretFound { .. } = matcher.scan(&bytes) {
            return Err(SurfaceError::SecretBlocked);
        }
        let target = resolve_confined_path(root, &self.rel_path)?;
        let parent = target.parent().ok_or_else(|| {
            SurfaceError::Platform(format!("invalid parent directory for '{}'", self.rel_path))
        })?;
        let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_name = format!(".srx-save-{}-{seq}.tmp", std::process::id());
        let tmp_path = parent.join(tmp_name);

        let write_res = (|| -> Result<(), std::io::Error> {
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.custom_flags(UNIX_O_NOFOLLOW);
            }
            let mut file = opts.open(&tmp_path)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp_path, &target)?;
            Ok(())
        })();
        if let Err(err) = write_res {
            let _ = fs::remove_file(&tmp_path);
            return Err(SurfaceError::Platform(format!(
                "save failed for '{}': {err}",
                self.rel_path
            )));
        }
        let written = bytes.len();
        self.original_bytes = bytes;
        self.dirty = false;
        Ok(written)
    }
}

/// Safe pure-Rust preview payload produced for a confined workspace file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePreviewPayload {
    pub rel_path: String,
    pub kind: FilePreviewKind,
    pub size_bytes: u64,
    pub output: PreviewRenderOutput,
}

/// Generates a confined pure-Rust preview without `mupdf` or embedded WebViews.
pub fn preview_confined(
    root: &Path,
    rel_path: &str,
) -> Result<WorkspacePreviewPayload, SurfaceError> {
    let target = resolve_confined_path(root, rel_path)?;
    let bytes = read_capped_regular_file(&target, MAX_PREVIEW_FILE_BYTES, rel_path)?;
    let size_bytes = bytes.len() as u64;
    let ext_kind = classify_extension(rel_path);
    let renderer = PreviewRenderer::new();

    let (kind, output) = match ext_kind {
        FilePreviewKind::Markdown => {
            if is_likely_binary(&bytes) {
                (
                    FilePreviewKind::Binary,
                    PreviewRenderOutput::RawFallback {
                        reason: "binary content detected in markdown file".to_owned(),
                        bytes_len: bytes.len(),
                    },
                )
            } else {
                let text = std::str::from_utf8(&bytes).map_err(|e| {
                    SurfaceError::Platform(format!("non-UTF8 markdown '{rel_path}': {e}"))
                })?;
                (FilePreviewKind::Markdown, renderer.render_markdown(text)?)
            }
        }
        FilePreviewKind::Image => (
            FilePreviewKind::Image,
            renderer.inspect_image_header(&bytes)?,
        ),
        FilePreviewKind::Pdf => (FilePreviewKind::Pdf, renderer.inspect_pdf_header(&bytes)?),
        FilePreviewKind::Binary => (
            FilePreviewKind::Binary,
            PreviewRenderOutput::RawFallback {
                reason: "binary file preview unsupported".to_owned(),
                bytes_len: bytes.len(),
            },
        ),
        FilePreviewKind::Code => {
            if is_likely_binary(&bytes) {
                (
                    FilePreviewKind::Binary,
                    PreviewRenderOutput::RawFallback {
                        reason: "binary content detected".to_owned(),
                        bytes_len: bytes.len(),
                    },
                )
            } else if bytes.len() > MAX_MARKDOWN_PREVIEW_BYTES {
                (
                    FilePreviewKind::Code,
                    PreviewRenderOutput::RawFallback {
                        reason: "text exceeds 600 KiB preview cap".to_owned(),
                        bytes_len: bytes.len(),
                    },
                )
            } else {
                let text = std::str::from_utf8(&bytes).map_err(|e| {
                    SurfaceError::Platform(format!("non-UTF8 text '{rel_path}': {e}"))
                })?;
                (
                    FilePreviewKind::Code,
                    PreviewRenderOutput::Markdown {
                        safe_text: text.to_owned(),
                        mermaid_blocks: Vec::new(),
                    },
                )
            }
        }
    };

    Ok(WorkspacePreviewPayload {
        rel_path: rel_path.to_owned(),
        kind,
        size_bytes,
        output,
    })
}

/// Shared desktop workbench state for file exploration, quick-open, editor, and preview tabs.
#[derive(Debug, Default, Clone)]
pub struct WorkspaceWorkbenchState {
    pub root: Option<PathBuf>,
    pub files: Vec<WorkspaceFileEntry>,
    pub quick_open_query: String,
    pub workspace_search_query: String,
    pub workspace_search_case_sensitive: bool,
    pub workspace_search_matches: Vec<WorkspaceSearchMatch>,
    pub workspace_search_stats: WorkspaceSearchStats,
    pub workspace_search_truncated: bool,
    pub active_find_index: usize,
    pub active_doc: Option<EditorDocument>,
    pub active_preview: Option<WorkspacePreviewPayload>,
    pub editor_scroll_line: usize,
}

impl WorkspaceWorkbenchState {
    /// Creates an empty workbench state bound to an optional workspace directory.
    pub fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            files: Vec::new(),
            quick_open_query: String::new(),
            workspace_search_query: String::new(),
            workspace_search_case_sensitive: false,
            workspace_search_matches: Vec::new(),
            workspace_search_stats: WorkspaceSearchStats::default(),
            workspace_search_truncated: false,
            active_find_index: 0,
            active_doc: None,
            active_preview: None,
            editor_scroll_line: 0,
        }
    }

    /// Runs bounded two-pass workspace search via `srx-editor` and skips sensitive paths.
    pub fn search_workspace(&mut self) -> Result<usize, SurfaceError> {
        if self.workspace_search_query.is_empty() {
            self.workspace_search_matches.clear();
            self.workspace_search_stats = WorkspaceSearchStats::default();
            self.workspace_search_truncated = false;
            return Ok(0);
        }
        let Some(ref root) = self.root else {
            self.workspace_search_matches.clear();
            self.workspace_search_stats = WorkspaceSearchStats::default();
            self.workspace_search_truncated = false;
            return Ok(0);
        };
        #[cfg(target_arch = "wasm32")]
        {
            let _ = root;
            Err(SurfaceError::Platform(
                "workspace search is unavailable on wasm32".to_owned(),
            ))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.workspace_search_query.len() > MAX_WORKSPACE_SEARCH_QUERY_BYTES {
                return Err(SurfaceError::Platform(format!(
                    "workspace search query exceeds {MAX_WORKSPACE_SEARCH_QUERY_BYTES} B limit"
                )));
            }
            let mut query = SearchQuery::literal(self.workspace_search_query.clone());
            query.case_sensitive = self.workspace_search_case_sensitive;
            query.max_results = MAX_WORKSPACE_SEARCH_MATCHES;
            let config = WorkspaceSearchConfig {
                query,
                respect_gitignore: true,
                include_hidden: false,
                max_file_bytes: MAX_WORKSPACE_SEARCH_FILE_BYTES,
                max_total_bytes: MAX_WORKSPACE_SEARCH_TOTAL_BYTES,
                max_matches_per_file: MAX_WORKSPACE_SEARCH_MATCHES_PER_FILE,
                max_files: MAX_WORKSPACE_SEARCH_FILES,
                ..WorkspaceSearchConfig::default()
            };
            let report = search_workspace_fs(root, &config)
                .map_err(|e| SurfaceError::Platform(format!("workspace search failed: {e}")))?;
            let matcher = LinearSecretMatcher::default();
            let mut filtered: Vec<WorkspaceSearchMatch> = report
                .matches
                .into_iter()
                .filter(|m| !is_sensitive_search_path(&m.rel_path))
                .map(|mut m| {
                    let (redacted, _) = matcher.redact(&m.preview);
                    m.preview = redacted;
                    m
                })
                .collect();
            let exceeded_cap = filtered.len() > MAX_WORKSPACE_SEARCH_MATCHES;
            if exceeded_cap {
                filtered.truncate(MAX_WORKSPACE_SEARCH_MATCHES);
            }
            self.workspace_search_truncated = report.stats.truncated || exceeded_cap;
            self.workspace_search_matches = filtered;
            self.workspace_search_stats = report.stats;
            Ok(self.workspace_search_matches.len())
        }
    }

    /// Clears the workspace search query, matches, stats, and truncation flag.
    pub fn clear_workspace_search(&mut self) {
        self.workspace_search_query.clear();
        self.workspace_search_matches.clear();
        self.workspace_search_stats = WorkspaceSearchStats::default();
        self.workspace_search_truncated = false;
    }

    /// Advances to the next match in the active document and centers the viewport on that line.
    pub fn jump_to_next_doc_match(&mut self) -> Option<usize> {
        let doc = self.active_doc.as_mut()?;
        if doc.search_matches.is_empty() {
            return None;
        }
        let total = doc.search_matches.len();
        let idx = self.active_find_index % total;
        let line_1based = usize::try_from(doc.search_matches[idx].line).unwrap_or(1);
        let max_line = doc.line_count().saturating_sub(1);
        let target_line = line_1based.saturating_sub(1).min(max_line);
        doc.cursor_line = target_line;
        self.editor_scroll_line = target_line
            .saturating_sub(DEFAULT_EDITOR_PAGE_LINES / 2)
            .min(max_line);
        self.active_find_index = (idx + 1) % total;
        Some(target_line)
    }

    /// Rescans the bound workspace root and returns the discovered file count.
    pub fn rescan(&mut self) -> Result<usize, SurfaceError> {
        let Some(ref root) = self.root else {
            self.files.clear();
            return Ok(0);
        };
        let files = WorkspaceExplorer::scan_dir(root)?;
        let count = files.len();
        self.files = files;
        Ok(count)
    }

    /// Returns fuzzy-ranked quick-open matches for the current query.
    pub fn quick_open_results(&self, limit: usize) -> Vec<(WorkspaceFileEntry, i64)> {
        WorkspaceExplorer::quick_open(&self.files, &self.quick_open_query, limit)
    }

    /// Opens a confined file into `active_doc` and/or `active_preview` based on its kind.
    pub fn open_file(&mut self, rel_path: &str) -> Result<FilePreviewKind, SurfaceError> {
        let Some(ref root) = self.root else {
            return Err(SurfaceError::Platform(
                "no workspace directory configured".to_owned(),
            ));
        };
        let kind = classify_extension(rel_path);
        match kind {
            FilePreviewKind::Code => {
                let doc = EditorDocument::open_confined(root, rel_path)?;
                self.active_doc = Some(doc);
                self.editor_scroll_line = 0;
                self.active_find_index = 0;
                Ok(FilePreviewKind::Code)
            }
            FilePreviewKind::Markdown => {
                let doc = EditorDocument::open_confined(root, rel_path)?;
                let preview = preview_confined(root, rel_path)?;
                self.active_doc = Some(doc);
                self.active_preview = Some(preview);
                self.editor_scroll_line = 0;
                self.active_find_index = 0;
                Ok(FilePreviewKind::Markdown)
            }
            FilePreviewKind::Image | FilePreviewKind::Pdf | FilePreviewKind::Binary => {
                let preview = preview_confined(root, rel_path)?;
                let resolved_kind = preview.kind;
                self.active_preview = Some(preview);
                Ok(resolved_kind)
            }
        }
    }

    /// Generates and activates a preview for `rel_path`.
    pub fn open_preview(&mut self, rel_path: &str) -> Result<(), SurfaceError> {
        let Some(ref root) = self.root else {
            return Err(SurfaceError::Platform(
                "no workspace directory configured".to_owned(),
            ));
        };
        self.active_preview = Some(preview_confined(root, rel_path)?);
        Ok(())
    }

    /// Scrolls the editor viewport by `delta` lines, clamped to `[0, line_count - 1]`.
    pub fn scroll_editor(&mut self, delta: isize) {
        let max_start = self
            .active_doc
            .as_ref()
            .map(|d| d.line_count().saturating_sub(1))
            .unwrap_or(0);
        let cur = isize::try_from(self.editor_scroll_line).unwrap_or(isize::MAX);
        let next = cur.saturating_add(delta).max(0) as usize;
        self.editor_scroll_line = next.min(max_start);
    }
}
