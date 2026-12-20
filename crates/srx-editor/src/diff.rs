//! Pure-Rust line diff engine with moved-block detection and `HashAnchoredAnnotation`
//! re-anchoring (`design/roadmap.md` §3.2, `specs/README.md`, `crates/srx-store/src/ddl.rs`).

use crate::buffer::TextBuffer;
use serde::{Deserialize, Serialize};
use srx_proto::{ByteOffset, Oid, TrustRank};
use std::collections::HashMap;

/// Line edit operation inside a diff hunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiffOp {
    Equal,
    Delete,
    Insert,
}

/// One line inside a computed diff report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub op: DiffOp,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

/// Contiguous changed hunk with `1`-based line ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_count: u32,
    pub new_start: u32,
    pub new_count: u32,
    pub lines: Vec<DiffLine>,
}

/// Detected block of lines moved without content edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovedLineBlock {
    pub old_start: u32,
    pub new_start: u32,
    pub line_count: u32,
}

/// Result of comparing two line sequences.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiffReport {
    pub hunks: Vec<DiffHunk>,
    pub moved_blocks: Vec<MovedLineBlock>,
    pub added_lines: u32,
    pub deleted_lines: u32,
}

/// Computes a pure-Rust line diff with prefix/suffix trimming and moved-block detection.
///
/// Clean-room implementation inspired by `Apache-2.0` RSCode `diff`.
pub fn compute_line_diff(old: &str, new: &str) -> DiffReport {
    let old_lines: Vec<&str> = split_lines_no_trailing_empty(old);
    let new_lines: Vec<&str> = split_lines_no_trailing_empty(new);

    let mut prefix = 0usize;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }

    let mut old_end = old_lines.len();
    let mut new_end = new_lines.len();
    while old_end > prefix && new_end > prefix && old_lines[old_end - 1] == new_lines[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }

    if prefix == old_end && prefix == new_end {
        return DiffReport::default();
    }

    let old_mid = &old_lines[prefix..old_end];
    let new_mid = &new_lines[prefix..new_end];
    let ops = lcs_diff_ops(old_mid, new_mid);

    let mut hunks = Vec::new();
    let mut added_lines = 0u32;
    let mut deleted_lines = 0u32;
    let mut deleted_map: HashMap<&str, Vec<u32>> = HashMap::new();
    let mut inserted_list: Vec<(u32, &str)> = Vec::new();

    let mut old_idx = prefix;
    let mut new_idx = prefix;
    let mut cur_lines: Vec<DiffLine> = Vec::new();
    let mut cur_old_start = u32::try_from(old_idx.saturating_add(1)).unwrap_or(u32::MAX);
    let mut cur_new_start = u32::try_from(new_idx.saturating_add(1)).unwrap_or(u32::MAX);
    let mut cur_old_count = 0u32;
    let mut cur_new_count = 0u32;

    for op in ops {
        match op {
            DiffOp::Equal => {
                if !cur_lines.is_empty() {
                    hunks.push(DiffHunk {
                        old_start: cur_old_start,
                        old_count: cur_old_count,
                        new_start: cur_new_start,
                        new_count: cur_new_count,
                        lines: std::mem::take(&mut cur_lines),
                    });
                    cur_old_count = 0;
                    cur_new_count = 0;
                }
                old_idx += 1;
                new_idx += 1;
            }
            DiffOp::Delete => {
                if cur_lines.is_empty() {
                    cur_old_start = u32::try_from(old_idx.saturating_add(1)).unwrap_or(u32::MAX);
                    cur_new_start = u32::try_from(new_idx.saturating_add(1)).unwrap_or(u32::MAX);
                }
                let text = old_lines[old_idx];
                let line_no = u32::try_from(old_idx.saturating_add(1)).unwrap_or(u32::MAX);
                deleted_map.entry(text).or_default().push(line_no);
                cur_lines.push(DiffLine {
                    op: DiffOp::Delete,
                    old_line: Some(line_no),
                    new_line: None,
                    text: text.to_owned(),
                });
                old_idx += 1;
                cur_old_count = cur_old_count.saturating_add(1);
                deleted_lines = deleted_lines.saturating_add(1);
            }
            DiffOp::Insert => {
                if cur_lines.is_empty() {
                    cur_old_start = u32::try_from(old_idx.saturating_add(1)).unwrap_or(u32::MAX);
                    cur_new_start = u32::try_from(new_idx.saturating_add(1)).unwrap_or(u32::MAX);
                }
                let text = new_lines[new_idx];
                let line_no = u32::try_from(new_idx.saturating_add(1)).unwrap_or(u32::MAX);
                inserted_list.push((line_no, text));
                cur_lines.push(DiffLine {
                    op: DiffOp::Insert,
                    old_line: None,
                    new_line: Some(line_no),
                    text: text.to_owned(),
                });
                new_idx += 1;
                cur_new_count = cur_new_count.saturating_add(1);
                added_lines = added_lines.saturating_add(1);
            }
        }
    }

    if !cur_lines.is_empty() {
        hunks.push(DiffHunk {
            old_start: cur_old_start,
            old_count: cur_old_count,
            new_start: cur_new_start,
            new_count: cur_new_count,
            lines: cur_lines,
        });
    }

    let moved_blocks = detect_moved_blocks(&deleted_map, &inserted_list);

    DiffReport {
        hunks,
        moved_blocks,
        added_lines,
        deleted_lines,
    }
}

/// Computes a line diff across two [`TextBuffer`] snapshots.
pub fn compute_buffer_diff(
    old: &dyn TextBuffer,
    new: &dyn TextBuffer,
) -> Result<DiffReport, crate::buffer::BufferError> {
    let old_text = old.slice_utf8(ByteOffset(0)..old.len_bytes())?;
    let new_text = new.slice_utf8(ByteOffset(0)..new.len_bytes())?;
    Ok(compute_line_diff(&old_text, &new_text))
}

fn split_lines_no_trailing_empty(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect()
}

fn lcs_diff_ops(old: &[&str], new: &[&str]) -> Vec<DiffOp> {
    let n = old.len();
    let m = new.len();
    // Guard memory for very large middle sections: fall back to delete-all/insert-all.
    if n.saturating_mul(m) > 250_000 {
        let mut out = Vec::with_capacity(n + m);
        out.extend(std::iter::repeat_n(DiffOp::Delete, n));
        out.extend(std::iter::repeat_n(DiffOp::Insert, m));
        return out;
    }

    let cols = m + 1;
    let mut dp = vec![0u32; (n + 1) * cols];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let val = if old[i] == new[j] {
                dp[(i + 1) * cols + (j + 1)] + 1
            } else {
                dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
            };
            dp[i * cols + j] = val;
        }
    }

    let mut ops = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if old[i] == new[j] {
            ops.push(DiffOp::Equal);
            i += 1;
            j += 1;
        } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
            ops.push(DiffOp::Delete);
            i += 1;
        } else {
            ops.push(DiffOp::Insert);
            j += 1;
        }
    }
    while i < n {
        ops.push(DiffOp::Delete);
        i += 1;
    }
    while j < m {
        ops.push(DiffOp::Insert);
        j += 1;
    }
    ops
}

fn detect_moved_blocks(
    deleted_map: &HashMap<&str, Vec<u32>>,
    inserted_list: &[(u32, &str)],
) -> Vec<MovedLineBlock> {
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < inserted_list.len() {
        let (new_start, text) = inserted_list[i];
        let Some(old_candidates) = deleted_map.get(text) else {
            i += 1;
            continue;
        };
        if old_candidates.len() > 64 {
            i += 1;
            continue;
        }
        let mut best_old = 0u32;
        let mut best_len = 0u32;
        for &old_start in old_candidates {
            let mut len = 1u32;
            while i.saturating_add(len as usize) < inserted_list.len() {
                let (next_new, next_text) = inserted_list[i + (len as usize)];
                if next_new != new_start.saturating_add(len) {
                    break;
                }
                let target_old = old_start.saturating_add(len);
                let matches_old = deleted_map
                    .get(next_text)
                    .is_some_and(|olds| olds.binary_search(&target_old).is_ok());
                if !matches_old {
                    break;
                }
                len = len.saturating_add(1);
            }
            if len > best_len {
                best_len = len;
                best_old = old_start;
            }
        }
        if best_len >= 2 {
            blocks.push(MovedLineBlock {
                old_start: best_old,
                new_start,
                line_count: best_len,
            });
            i += best_len as usize;
        } else {
            i += 1;
        }
    }
    blocks
}

/// Inline review comment anchored to a BLAKE3 line-slice prefix (`specs/README.md`, `diff_annotations`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashAnchoredAnnotation {
    pub annotation_id: [u8; 16],
    pub file_path: String,
    pub base_oid: Oid,
    pub line_start: u32,
    pub line_end: u32,
    pub line_blake3_prefix: [u8; 8],
    pub trust_rank: TrustRank,
    pub body: String,
}

/// Result of attempting to re-anchor a [`HashAnchoredAnnotation`] onto updated buffer text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationAnchorStatus {
    Exact,
    Relocated { new_start: u32, new_end: u32 },
    Orphaned,
}

/// Computes the canonical 8-byte BLAKE3 prefix over a normalized slice of lines.
pub fn compute_line_blake3_prefix(slice: &str) -> [u8; 8] {
    let digest = blake3::hash(slice.as_bytes());
    let mut prefix = [0u8; 8];
    prefix.copy_from_slice(&digest.as_bytes()[..8]);
    prefix
}

/// Re-anchors an annotation against `new_text` (`1`-based inclusive line numbers).
pub fn reanchor_annotation(
    annotation: &HashAnchoredAnnotation,
    new_text: &str,
) -> AnnotationAnchorStatus {
    if annotation.line_start == 0 || annotation.line_end < annotation.line_start {
        return AnnotationAnchorStatus::Orphaned;
    }
    let lines = split_lines_no_trailing_empty(new_text);
    let span_len_u64 = u64::from(annotation.line_end) - u64::from(annotation.line_start) + 1;
    let Ok(span_len) = usize::try_from(span_len_u64) else {
        return AnnotationAnchorStatus::Orphaned;
    };
    if span_len > lines.len() {
        return AnnotationAnchorStatus::Orphaned;
    }

    let exact_start = (annotation.line_start - 1) as usize;
    if let Some(exact_end) = exact_start.checked_add(span_len)
        && exact_end <= lines.len()
    {
        let joined = lines[exact_start..exact_end].join("\n");
        if compute_line_blake3_prefix(&joined) == annotation.line_blake3_prefix {
            return AnnotationAnchorStatus::Exact;
        }
    }

    for start_idx in 0..=(lines.len() - span_len) {
        if start_idx == exact_start {
            continue;
        }
        let joined = lines[start_idx..start_idx + span_len].join("\n");
        if compute_line_blake3_prefix(&joined) == annotation.line_blake3_prefix {
            let Ok(new_start) = u32::try_from(start_idx.saturating_add(1)) else {
                return AnnotationAnchorStatus::Orphaned;
            };
            let Ok(new_end) = u32::try_from(start_idx.saturating_add(span_len)) else {
                return AnnotationAnchorStatus::Orphaned;
            };
            return AnnotationAnchorStatus::Relocated { new_start, new_end };
        }
    }

    AnnotationAnchorStatus::Orphaned
}
