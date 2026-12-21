//! Trust-gated Jupyter notebook viewer and kernel spawn verifier (`FF-054`).
//!
//! Opens every notebook read-only with sanitized outputs and requires an
//! explicit, unexpired BLAKE3-pinned [`NotebookTrustGrant`] before kernel spawn.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Maximum accepted `.ipynb` byte length (`8 MiB`).
pub const MAX_NOTEBOOK_BYTES: usize = 8 * 1024 * 1024;
/// Maximum number of cells parsed from one notebook.
pub const MAX_NOTEBOOK_CELLS: usize = 512;
/// Maximum byte size kept for a single sanitized cell output (`256 KiB`).
pub const MAX_CELL_OUTPUT_BYTES: usize = 256 * 1024;

/// Supported Jupyter cell types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotebookCellKind {
    Markdown,
    Code,
    Raw,
}

/// Sanitized output attached to a [`NotebookCell`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedCellOutput {
    pub mime: String,
    pub text: String,
    pub html_stripped: bool,
    pub ansi_stripped: bool,
}

/// One parsed notebook cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookCell {
    pub id: String,
    pub kind: NotebookCellKind,
    pub source: String,
    pub outputs: Vec<SanitizedCellOutput>,
}

/// Parsed, sanitized, read-only Jupyter notebook document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookDocument {
    pub nbformat: u32,
    pub kernel_name: String,
    pub cells: Vec<NotebookCell>,
    pub content_blake3: [u8; 32],
    pub read_only: bool,
}

/// Explicit trust grant required before spawning a notebook kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookTrustGrant {
    pub notebook_blake3: [u8; 32],
    pub granted_by: String,
    pub issued_at_ns: u64,
    pub expires_at_ns: u64,
}

/// Verified sandboxed kernel spawn plan returned only after trust validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelSpawnPlan {
    pub kernel_name: String,
    pub notebook_blake3: [u8; 32],
    pub sandbox_tier: u8,
    pub zero_network: bool,
}

/// Errors returned by [`NotebookDocument`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum NotebookError {
    #[error("notebook exceeds {MAX_NOTEBOOK_BYTES} bytes")]
    TooLarge,
    #[error("notebook cell count exceeds {MAX_NOTEBOOK_CELLS}")]
    TooManyCells,
    #[error("invalid notebook JSON: {detail}")]
    InvalidFormat { detail: String },
    #[error("notebook kernel spawn denied: missing explicit trust grant")]
    TrustRequired,
    #[error("notebook trust grant digest mismatch")]
    TrustDigestMismatch,
    #[error("notebook trust grant issuer is empty")]
    TrustIssuerEmpty,
    #[error("notebook trust grant is expired or not yet valid")]
    TrustExpired,
}

impl NotebookDocument {
    /// Parses an `.ipynb` document read-only with HTML/script/ANSI output sanitization.
    pub fn parse_ipynb(raw: &str) -> Result<Self, NotebookError> {
        if raw.len() > MAX_NOTEBOOK_BYTES {
            return Err(NotebookError::TooLarge);
        }
        let val: Value = serde_json::from_str(raw).map_err(|e| NotebookError::InvalidFormat {
            detail: e.to_string(),
        })?;
        let nbformat = val
            .get("nbformat")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(4);
        let kernel_name = val
            .get("metadata")
            .and_then(|m| m.get("kernelspec"))
            .and_then(|k| k.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("python3")
            .to_owned();
        let raw_cells = val.get("cells").and_then(Value::as_array).ok_or_else(|| {
            NotebookError::InvalidFormat {
                detail: "missing `cells` array".to_owned(),
            }
        })?;
        if raw_cells.len() > MAX_NOTEBOOK_CELLS {
            return Err(NotebookError::TooManyCells);
        }

        let mut cells = Vec::with_capacity(raw_cells.len());
        for (idx, cell) in raw_cells.iter().enumerate() {
            let id = cell
                .get("id")
                .and_then(Value::as_str)
                .map_or_else(|| format!("cell-{idx}"), str::to_owned);
            let kind = match cell
                .get("cell_type")
                .and_then(Value::as_str)
                .unwrap_or("raw")
            {
                "markdown" => NotebookCellKind::Markdown,
                "code" => NotebookCellKind::Code,
                _ => NotebookCellKind::Raw,
            };
            let source = join_nb_text(cell.get("source"));
            let outputs = cell
                .get("outputs")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().filter_map(sanitize_output).collect())
                .unwrap_or_default();
            cells.push(NotebookCell {
                id,
                kind,
                source,
                outputs,
            });
        }

        let content_blake3 = *blake3::hash(raw.as_bytes()).as_bytes();
        Ok(Self {
            nbformat,
            kernel_name,
            cells,
            content_blake3,
            read_only: true,
        })
    }

    /// Fails closed unless `grant` is present, unexpired, non-empty issuer, and pinned to this notebook digest.
    pub fn authorize_kernel_spawn(
        &self,
        grant: Option<&NotebookTrustGrant>,
        now_ns: u64,
    ) -> Result<KernelSpawnPlan, NotebookError> {
        let Some(grant) = grant else {
            return Err(NotebookError::TrustRequired);
        };
        if grant.granted_by.trim().is_empty() {
            return Err(NotebookError::TrustIssuerEmpty);
        }
        if grant.notebook_blake3 != self.content_blake3 {
            return Err(NotebookError::TrustDigestMismatch);
        }
        if now_ns < grant.issued_at_ns || now_ns >= grant.expires_at_ns {
            return Err(NotebookError::TrustExpired);
        }
        Ok(KernelSpawnPlan {
            kernel_name: self.kernel_name.clone(),
            notebook_blake3: self.content_blake3,
            sandbox_tier: 2,
            zero_network: true,
        })
    }
}

fn join_nb_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn sanitize_output(out: &Value) -> Option<SanitizedCellOutput> {
    let (mime, raw_text) = if let Some(text) = out.get("text") {
        ("text/plain".to_owned(), join_nb_text(Some(text)))
    } else if let Some(data) = out.get("data").and_then(Value::as_object) {
        if let Some(html) = data.get("text/html") {
            ("text/html".to_owned(), join_nb_text(Some(html)))
        } else if let Some(plain) = data.get("text/plain") {
            ("text/plain".to_owned(), join_nb_text(Some(plain)))
        } else {
            let first = data.iter().next()?;
            (first.0.clone(), join_nb_text(Some(first.1)))
        }
    } else {
        let tb = out.get("traceback")?;
        ("text/plain".to_owned(), join_nb_text(Some(tb)))
    };

    let (no_ansi, ansi_stripped) = strip_ansi_escapes(&raw_text);
    let (no_html, html_stripped) = strip_html_and_schemes(&no_ansi);
    let mut text = no_html;
    if text.len() > MAX_CELL_OUTPUT_BYTES {
        let mut end = MAX_CELL_OUTPUT_BYTES;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    Some(SanitizedCellOutput {
        mime: if html_stripped {
            "text/plain".to_owned()
        } else {
            mime
        },
        text,
        html_stripped,
        ansi_stripped,
    })
}

fn strip_ansi_escapes(input: &str) -> (String, bool) {
    let mut out = String::with_capacity(input.len());
    let mut stripped = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            stripped = true;
            if chars.peek() == Some(&'[') {
                let _ = chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(ch);
    }
    (out, stripped)
}

fn strip_html_and_schemes(input: &str) -> (String, bool) {
    let mut out = String::with_capacity(input.len());
    let mut stripped = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tag = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '>' {
                    closed = true;
                    break;
                }
                tag.push(next);
            }
            if closed {
                stripped = true;
                let lower = tag.trim().to_ascii_lowercase();
                if lower.starts_with("script") || lower.starts_with("iframe") {
                    let close_tag = if lower.starts_with("script") {
                        "</script>"
                    } else {
                        "</iframe>"
                    };
                    let mut rest = String::new();
                    rest.extend(chars.by_ref());
                    let rest_lower = rest.to_ascii_lowercase();
                    if let Some(end_idx) = rest_lower.find(close_tag) {
                        let tail = &rest[end_idx + close_tag.len()..];
                        let (cleaned_tail, more) = strip_html_and_schemes(tail);
                        out.push_str(&cleaned_tail);
                        stripped |= more;
                    }
                    break;
                }
                continue;
            }
            out.push('<');
            out.push_str(&tag);
        } else {
            out.push(ch);
        }
    }
    let lower = out.to_ascii_lowercase();
    if lower.contains("javascript:") || lower.contains("data:text/html") {
        stripped = true;
        out = out
            .replace("javascript:", "[blocked]:")
            .replace("JAVASCRIPT:", "[blocked]:")
            .replace("data:text/html", "[blocked]");
    }
    (out, stripped)
}
