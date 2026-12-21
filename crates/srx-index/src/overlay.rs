//! Shared-base per-worktree delta overlays and skeleton-first reads (`V-IDX-11`).

use crate::store::SqliteSearchIndex;
use crate::types::{
    IndexError, MAX_INDEX_BLOB_BYTES, MAX_SEARCH_LIMIT, RRF_K, SKELETON_LINE_THRESHOLD, SearchHit,
    SearchIndex, SkeletonReadResult,
};
use srx_proto::{Oid, TrustRank};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

const MAX_SKELETON_LINES: usize = 200;

fn validate_id(value: &str, field: &str) -> Result<(), IndexError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(IndexError::InvalidInput(format!(
            "{field} must be non-empty and free of control characters"
        )));
    }
    Ok(())
}

fn lock_err() -> IndexError {
    IndexError::Storage {
        detail: "worktree overlay lock poisoned".to_owned(),
    }
}

fn tokenize_lower(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|tok| !tok.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn snippet_preview(body: &str, max_chars: usize) -> String {
    let mut out: String = body.chars().take(max_chars).collect();
    if body.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}

/// Shares one base `SqliteSearchIndex` across concurrent worktrees with isolated delta overlays (`V-IDX-11`).
pub struct WorktreeOverlayManager {
    base_tree_oid: Oid,
    base: Arc<SqliteSearchIndex>,
    overlays: Mutex<BTreeMap<String, BTreeMap<String, Option<String>>>>,
}

impl WorktreeOverlayManager {
    /// Creates an overlay manager anchored to one immutable `base_tree_oid`.
    pub fn new(base_tree_oid: Oid, base: Arc<SqliteSearchIndex>) -> Self {
        Self {
            base_tree_oid,
            base,
            overlays: Mutex::new(BTreeMap::new()),
        }
    }

    /// Returns the shared base tree object identifier.
    pub const fn base_tree_oid(&self) -> Oid {
        self.base_tree_oid
    }

    /// Returns the count of active worktree overlays.
    pub fn active_worktrees(&self) -> usize {
        self.overlays.lock().map(|g| g.len()).unwrap_or(0)
    }

    /// Records a modified or added file strictly inside `worktree_id`.
    pub fn set_worktree_file(
        &self,
        worktree_id: &str,
        rel_path: &str,
        content: String,
    ) -> Result<(), IndexError> {
        validate_id(worktree_id, "worktree_id")?;
        validate_id(rel_path, "rel_path")?;
        if content.len() > MAX_INDEX_BLOB_BYTES {
            return Err(IndexError::InvalidInput(format!(
                "overlay blob exceeds {MAX_INDEX_BLOB_BYTES} bytes"
            )));
        }
        let mut guard = self.overlays.lock().map_err(|_| lock_err())?;
        guard
            .entry(worktree_id.to_owned())
            .or_default()
            .insert(rel_path.to_owned(), Some(content));
        Ok(())
    }

    /// Records a tombstone hiding `rel_path` from the shared base strictly inside `worktree_id`.
    pub fn delete_worktree_file(
        &self,
        worktree_id: &str,
        rel_path: &str,
    ) -> Result<(), IndexError> {
        validate_id(worktree_id, "worktree_id")?;
        validate_id(rel_path, "rel_path")?;
        let mut guard = self.overlays.lock().map_err(|_| lock_err())?;
        guard
            .entry(worktree_id.to_owned())
            .or_default()
            .insert(rel_path.to_owned(), None);
        Ok(())
    }

    /// Removes all overlay state for `worktree_id`.
    pub fn drop_worktree(&self, worktree_id: &str) -> Result<(), IndexError> {
        validate_id(worktree_id, "worktree_id")?;
        let mut guard = self.overlays.lock().map_err(|_| lock_err())?;
        guard.remove(worktree_id);
        Ok(())
    }

    /// Searches the shared base merged strictly with `worktree_id`'s overlay (zero cross-branch taint).
    pub async fn search_worktree(
        &self,
        worktree_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, IndexError> {
        validate_id(worktree_id, "worktree_id")?;
        if limit == 0 {
            return Ok(Vec::new());
        }
        let capped_limit = limit.min(MAX_SEARCH_LIMIT);

        // Clone only this worktree's overlay and drop the mutex before any `.await`.
        let overlay = {
            let guard = self.overlays.lock().map_err(|_| lock_err())?;
            guard.get(worktree_id).cloned().unwrap_or_default()
        };

        let base_hits = self
            .base
            .search_rrf(query, capped_limit.saturating_add(overlay.len()), 0.0)
            .await?;

        let mut merged: Vec<SearchHit> = base_hits
            .into_iter()
            .filter(|hit| !overlay.contains_key(&hit.file_id))
            .collect();

        let query_tokens = tokenize_lower(query);
        if !query_tokens.is_empty() {
            for (rel_path, entry) in overlay {
                let Some(body) = entry else {
                    continue;
                };
                let body_tokens = tokenize_lower(&body);
                let matched_tokens = query_tokens
                    .iter()
                    .filter(|tok| body_tokens.contains(*tok))
                    .count();
                if matched_tokens > 0 {
                    let score = 1.0_f32 / (RRF_K + 1.0_f32) + matched_tokens as f32 * 0.01_f32;
                    let line_end = u32::try_from(body.lines().count().max(1)).unwrap_or(u32::MAX);
                    merged.push(SearchHit {
                        file_id: rel_path,
                        symbol_id: None,
                        line_start: 1,
                        line_end,
                        snippet: snippet_preview(&body, 160),
                        rrf_score: score,
                        trust_rank: TrustRank::RepoUnverified,
                    });
                }
            }
        }

        merged.sort_by(|a, b| {
            b.rrf_score
                .total_cmp(&a.rrf_score)
                .then_with(|| a.file_id.cmp(&b.file_id))
        });
        merged.truncate(capped_limit);
        Ok(merged)
    }
}

fn is_structural_line(trimmed: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "pub ",
        "fn ",
        "async fn ",
        "struct ",
        "enum ",
        "trait ",
        "impl ",
        "mod ",
        "type ",
        "const ",
        "use ",
        "class ",
        "def ",
        "export ",
        "function ",
        "interface ",
        "# ",
        "## ",
    ];
    PREFIXES.iter().any(|p| trimmed.starts_with(p))
}

/// Returns full content for short files or explicit `line_range`, and a structural skeleton otherwise (`V-IDX-11`).
pub fn read_file_skeleton_first(
    rel_path: &str,
    content: &str,
    line_range: Option<(u32, u32)>,
) -> SkeletonReadResult {
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();

    if let Some((start, end)) = line_range {
        if start == 0 || end < start || total_lines == 0 {
            return SkeletonReadResult {
                content: String::new(),
                is_skeleton: false,
                total_lines,
            };
        }
        let s_idx = usize::try_from(start - 1)
            .unwrap_or(total_lines)
            .min(total_lines);
        let e_idx = usize::try_from(end).unwrap_or(total_lines).min(total_lines);
        let sliced = if s_idx < e_idx {
            lines[s_idx..e_idx].join("\n")
        } else {
            String::new()
        };
        return SkeletonReadResult {
            content: sliced,
            is_skeleton: false,
            total_lines,
        };
    }

    if total_lines <= SKELETON_LINE_THRESHOLD {
        return SkeletonReadResult {
            content: content.to_owned(),
            is_skeleton: false,
            total_lines,
        };
    }

    let mut out = vec![format!(
        "// skeleton ({rel_path}, {total_lines} lines; pass line_range for full body)"
    )];
    let mut kept = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if is_structural_line(trimmed) {
            out.push(format!("L{}: {trimmed}", idx.saturating_add(1)));
            kept = kept.saturating_add(1);
            if kept >= MAX_SKELETON_LINES {
                break;
            }
        }
    }
    SkeletonReadResult {
        content: out.join("\n"),
        is_skeleton: true,
        total_lines,
    }
}
