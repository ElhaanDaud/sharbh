//! Bounded streaming CSV/TSV tabular previewer with formula-injection neutralization (`FF-049`).

use crate::markdown::is_unsafe_invisible_or_bidi;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum input bytes scanned per window call (`16 MiB`).
pub const MAX_TABULAR_SCAN_BYTES: usize = 16 * 1024 * 1024;
/// Maximum number of columns parsed per row.
pub const MAX_TABULAR_COLS: usize = 256;
/// Maximum raw byte length kept per cell (`8 KiB`).
pub const MAX_TABULAR_CELL_BYTES: usize = 8_192;
/// Maximum number of data rows returned in one preview window.
pub const MAX_TABULAR_WINDOW_ROWS: usize = 500;

/// Supported delimiter for tabular previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabularDelimiter {
    Csv,
    Tsv,
}

impl TabularDelimiter {
    fn as_byte(self) -> u8 {
        match self {
            Self::Csv => b',',
            Self::Tsv => b'\t',
        }
    }
}

/// One parsed cell with formula-prefix neutralization and truncation flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabularCell {
    pub raw: String,
    pub display: String,
    pub formula_neutralized: bool,
    pub truncated: bool,
}

/// Bounded row window returned by [`parse_tabular_window`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabularWindow {
    pub headers: Vec<TabularCell>,
    pub rows: Vec<Vec<TabularCell>>,
    pub offset_row: usize,
    pub total_rows_scanned: usize,
    pub truncated_file: bool,
}

/// Errors returned by [`parse_tabular_window`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum TabularError {
    #[error("tabular column count exceeds {MAX_TABULAR_COLS}")]
    TooManyColumns,
    #[error("unterminated quoted field in tabular input")]
    UnterminatedQuote,
}

fn sanitize_cell(raw: String, truncated: bool) -> TabularCell {
    let starts_ctrl = raw
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, '\t' | '\r' | '\n'));
    let trimmed = raw.trim_start_matches(|c: char| {
        c.is_whitespace() || c.is_control() || is_unsafe_invisible_or_bidi(c)
    });
    let dangerous = starts_ctrl
        || trimmed
            .chars()
            .next()
            .is_some_and(|ch| matches!(ch, '=' | '+' | '-' | '@' | '|'));
    if dangerous {
        TabularCell {
            display: format!("'{raw}"),
            raw,
            formula_neutralized: true,
            truncated,
        }
    } else {
        TabularCell {
            display: raw.clone(),
            raw,
            formula_neutralized: false,
            truncated,
        }
    }
}

/// Parses an RFC-4180 CSV/TSV preview window with bounded memory and zero formula evaluation.
///
/// The first row populates `headers`. `offset_row` and `limit_rows` select data rows.
pub fn parse_tabular_window(
    input: &str,
    delimiter: TabularDelimiter,
    offset_row: usize,
    limit_rows: usize,
) -> Result<TabularWindow, TabularError> {
    let effective_limit = limit_rows.min(MAX_TABULAR_WINDOW_ROWS);
    let truncated_file = input.len() > MAX_TABULAR_SCAN_BYTES;
    let slice_end = if truncated_file {
        let mut end = MAX_TABULAR_SCAN_BYTES;
        while end > 0 && !input.is_char_boundary(end) {
            end -= 1;
        }
        end
    } else {
        input.len()
    };
    let bytes = &input.as_bytes()[..slice_end];
    let delim = delimiter.as_byte();

    let mut headers: Vec<TabularCell> = Vec::new();
    let mut rows: Vec<Vec<TabularCell>> = Vec::with_capacity(effective_limit.min(64));
    let mut total_rows_scanned = 0usize;
    let mut saw_header = false;
    let mut i = 0usize;

    while i < bytes.len() {
        let mut current_row: Vec<TabularCell> = Vec::new();
        loop {
            if current_row.len() >= MAX_TABULAR_COLS {
                return Err(TabularError::TooManyColumns);
            }
            let mut field = Vec::new();
            let mut cell_truncated = false;
            if i < bytes.len() && bytes[i] == b'"' {
                i += 1;
                let mut closed = false;
                while i < bytes.len() {
                    if bytes[i] == b'"' {
                        if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                            push_bounded(&mut field, b'"', &mut cell_truncated);
                            i += 2;
                        } else {
                            i += 1;
                            closed = true;
                            break;
                        }
                    } else {
                        push_bounded(&mut field, bytes[i], &mut cell_truncated);
                        i += 1;
                    }
                }
                if !closed {
                    return Err(TabularError::UnterminatedQuote);
                }
                // Consume trailing non-delimiter bytes up to delimiter or newline.
                while i < bytes.len() && bytes[i] != delim && bytes[i] != b'\n' && bytes[i] != b'\r'
                {
                    i += 1;
                }
            } else {
                while i < bytes.len() && bytes[i] != delim && bytes[i] != b'\n' && bytes[i] != b'\r'
                {
                    push_bounded(&mut field, bytes[i], &mut cell_truncated);
                    i += 1;
                }
            }

            let raw = String::from_utf8_lossy(&field).into_owned();
            current_row.push(sanitize_cell(raw, cell_truncated));

            if i < bytes.len() && bytes[i] == delim {
                i += 1;
                if i == bytes.len() {
                    current_row.push(sanitize_cell(String::new(), false));
                    break;
                }
                continue;
            }
            if i < bytes.len() && bytes[i] == b'\r' {
                i += 1;
                if i < bytes.len() && bytes[i] == b'\n' {
                    i += 1;
                }
            } else if i < bytes.len() && bytes[i] == b'\n' {
                i += 1;
            }
            break;
        }

        if !saw_header {
            headers = current_row;
            saw_header = true;
        } else {
            let data_idx = total_rows_scanned;
            total_rows_scanned = total_rows_scanned.saturating_add(1);
            if data_idx >= offset_row && rows.len() < effective_limit {
                rows.push(current_row);
            }
        }
    }

    Ok(TabularWindow {
        headers,
        rows,
        offset_row,
        total_rows_scanned,
        truncated_file,
    })
}

fn push_bounded(buf: &mut Vec<u8>, b: u8, truncated: &mut bool) {
    if buf.len() < MAX_TABULAR_CELL_BYTES {
        buf.push(b);
    } else {
        *truncated = true;
    }
}
