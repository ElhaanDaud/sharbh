//! `PlanBoardModel`, deterministic DAG layout, and Mermaid sanitizer (`VER-SURF-60`).

use crate::SurfaceError;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Hard node cap for lean `plan/` DAG rendering (`specs/surfaces.md` Section 6.7).
pub const MAX_PLAN_DAG_NODES: usize = 250;
/// Hard byte cap for Mermaid DAG source (`32 KiB`).
pub const MAX_PLAN_DAG_BYTES: usize = 32 * 1024;

/// One task node inside [`PlanBoardModel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanNode {
    pub id: String,
    pub label: String,
    pub epic: String,
    pub status: String,
}

/// Directed dependency edge inside [`PlanBoardModel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanEdge {
    pub from: String,
    pub to: String,
    pub cycle_conflict: bool,
}

/// Deterministic layer/column coordinate assigned to one node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaidOutNode {
    pub id: String,
    pub layer: usize,
    pub order: usize,
}

/// Cached layout output keyed by `(topology_digest, direction_lr, collapsed_epics_hash)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDagLayout {
    pub cache_key: ([u8; 32], bool, [u8; 32]),
    pub nodes: Vec<LaidOutNode>,
    pub cycle_edges: usize,
    pub auto_collapsed: bool,
}

/// Headless Kanban and task DAG model (`VER-SURF-60`).
#[derive(Debug, Default)]
pub struct PlanBoardModel {
    pub nodes: Vec<PlanNode>,
    pub edges: Vec<PlanEdge>,
    cached: Option<PlanDagLayout>,
}

impl PlanBoardModel {
    /// Creates an empty plan board.
    pub fn new() -> Self {
        Self::default()
    }

    /// Computes a deterministic Sugiyama-style layered layout with cycle detection.
    pub fn compute_layout(
        &mut self,
        direction_lr: bool,
        collapsed_epics: &[String],
    ) -> PlanDagLayout {
        let key = (
            self.topology_digest(),
            direction_lr,
            hash_strings(collapsed_epics),
        );
        if let Some(cached) = &self.cached
            && cached.cache_key == key
        {
            return cached.clone();
        }

        let auto_collapsed = self.nodes.len() > MAX_PLAN_DAG_NODES;
        let mut layers: BTreeMap<String, usize> =
            self.nodes.iter().map(|n| (n.id.clone(), 0usize)).collect();

        // Bounded longest-path layering detects cycles without infinite loops.
        let max_iters = self.nodes.len().clamp(1, MAX_PLAN_DAG_NODES);
        for _ in 0..max_iters {
            let mut changed = false;
            for edge in &self.edges {
                let Some(from_layer) = layers.get(&edge.from).copied() else {
                    continue;
                };
                if let Some(to_layer) = layers.get_mut(&edge.to)
                    && from_layer + 1 > *to_layer
                    && from_layer + 1 < max_iters + 1
                {
                    *to_layer = from_layer + 1;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        let mut cycle_edges = 0usize;
        for edge in &mut self.edges {
            let (Some(from_l), Some(to_l)) = (
                layers.get(&edge.from).copied(),
                layers.get(&edge.to).copied(),
            ) else {
                edge.cycle_conflict = false;
                continue;
            };
            if edge.from == edge.to || from_l >= to_l {
                edge.cycle_conflict = true;
                cycle_edges += 1;
            } else {
                edge.cycle_conflict = false;
            }
        }

        let mut per_layer_counts: BTreeMap<usize, usize> = BTreeMap::new();
        let mut laid_out = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let layer = layers.get(&node.id).copied().unwrap_or(0);
            let order = per_layer_counts.entry(layer).or_insert(0);
            laid_out.push(LaidOutNode {
                id: node.id.clone(),
                layer,
                order: *order,
            });
            *order += 1;
        }

        let layout = PlanDagLayout {
            cache_key: key,
            nodes: laid_out,
            cycle_edges,
            auto_collapsed,
        };
        self.cached = Some(layout.clone());
        layout
    }

    fn topology_digest(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update((self.nodes.len() as u64).to_le_bytes());
        for n in &self.nodes {
            hasher.update((n.id.len() as u64).to_le_bytes());
            hasher.update(n.id.as_bytes());
        }
        hasher.update((self.edges.len() as u64).to_le_bytes());
        for e in &self.edges {
            hasher.update((e.from.len() as u64).to_le_bytes());
            hasher.update(e.from.as_bytes());
            hasher.update((e.to.len() as u64).to_le_bytes());
            hasher.update(e.to.as_bytes());
        }
        let d = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&d);
        out
    }
}

/// Strips dangerous Mermaid directives (`click`, `href`, `%%{init}%%`, URLs, raw HTML) (`VER-SURF-60`).
pub fn sanitize_mermaid_block(raw: &str) -> Result<String, SurfaceError> {
    if raw.len() > MAX_PLAN_DAG_BYTES {
        return Err(SurfaceError::PlanCapExceeded {
            detail: format!("Mermaid block {} B exceeds 32 KiB", raw.len()),
        });
    }
    let mut kept = Vec::new();
    for line in raw.lines() {
        if line.bytes().any(|b| (b < 0x20 && b != b'\t') || b == 0x7f) {
            continue;
        }
        let trimmed = line.trim();
        let blocked = is_dangerous_mermaid_segment(trimmed)
            || trimmed
                .split(';')
                .any(|seg| is_dangerous_mermaid_segment(seg.trim()));
        if blocked {
            continue;
        }
        kept.push(line);
    }
    Ok(kept.join("\n"))
}

fn is_dangerous_mermaid_segment(segment: &str) -> bool {
    let lower = segment.to_ascii_lowercase();
    let stripped_arrows = segment
        .replace("-.->", "")
        .replace("-->", "")
        .replace("==>", "")
        .replace("->", "");
    lower == "click"
        || lower.starts_with("click ")
        || lower.starts_with("click\t")
        || lower.starts_with("%%{")
        || lower.contains("href")
        || lower.contains("javascript:")
        || lower.contains("vbscript:")
        || lower.contains("data:")
        || lower.contains("url(")
        || lower.contains("callback")
        || lower.contains("&#")
        || ((lower.starts_with("classdef")
            || lower.starts_with("style")
            || lower.starts_with("linkstyle"))
            && (lower.contains("http") || lower.contains("url(")))
        || segment.contains('<')
        || stripped_arrows.contains('>')
}

fn hash_strings(items: &[String]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update((items.len() as u64).to_le_bytes());
    for item in items {
        hasher.update((item.len() as u64).to_le_bytes());
        hasher.update(item.as_bytes());
    }
    let d = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    out
}

/// Operator action on an interactive `PlanProposalBatch` diff review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalReviewAction {
    ApplyAll,
    SelectIndices(Vec<usize>),
    Discard,
}

/// Headless diff-review controller for `PlanProposalBatch` across TUI and Desktop surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanProposalReviewModel {
    pub batch: srx_proto::PlanProposalBatch,
    pub selected: Vec<bool>,
    pub expanded_alias: Option<(String, String)>,
    pub declassification: Option<srx_proto::DeclassificationReceipt>,
}

impl PlanProposalReviewModel {
    /// Initializes review state with every proposal entry selected by default.
    pub fn new(
        batch: srx_proto::PlanProposalBatch,
        expanded_alias: Option<(String, String)>,
    ) -> Self {
        let count = batch.entries.len();
        Self {
            batch,
            selected: vec![true; count],
            expanded_alias,
            declassification: None,
        }
    }

    /// Toggles selection for `index` and returns the new selection state.
    pub fn toggle_entry(&mut self, index: usize) -> bool {
        if let Some(flag) = self.selected.get_mut(index) {
            *flag = !*flag;
            *flag
        } else {
            false
        }
    }

    /// Returns `true` when any proposal input originated from a tainted external scout.
    pub fn has_tainted_sources(&self) -> bool {
        !self.batch.tainted_sources.is_empty()
    }

    /// Returns `true` when tainted sources still require a [`srx_proto::DeclassificationReceipt`].
    pub fn requires_declassification(&self) -> bool {
        self.has_tainted_sources() && self.declassification.is_none()
    }

    /// Records operator confirmation for tainted external inputs.
    pub fn confirm_declassification(&mut self, receipt: srx_proto::DeclassificationReceipt) {
        self.declassification = Some(receipt);
    }

    /// Returns all currently selected proposal entries.
    pub fn selected_entries(&self) -> Vec<srx_proto::PlanProposalEntry> {
        self.batch
            .entries
            .iter()
            .zip(&self.selected)
            .filter_map(|(entry, &sel)| if sel { Some(entry.clone()) } else { None })
            .collect()
    }

    /// Builds a validated apply request, failing closed if declassification or re-hashing is missing.
    pub fn build_apply_request(
        &self,
        refreshed_batch: Option<srx_proto::PlanProposalBatch>,
    ) -> Result<srx_proto::PlanProposalApplyRequest, SurfaceError> {
        if self.requires_declassification() {
            return Err(SurfaceError::Platform(
                "declassification receipt required for tainted_sources".to_owned(),
            ));
        }
        let all_selected = self.selected.iter().all(|&s| s);
        let batch = match refreshed_batch {
            Some(b) => b,
            None if all_selected => self.batch.clone(),
            None => {
                return Err(SurfaceError::Platform(
                    "recomputed batch required after selection edit".to_owned(),
                ));
            }
        };
        Ok(srx_proto::PlanProposalApplyRequest {
            batch,
            declassification: self.declassification.clone(),
        })
    }

    /// Renders a deterministic ASD-STE100 summary for diff-review headers.
    pub fn render_diff_summary(&self) -> String {
        let total = self.batch.entries.len();
        let selected = self.selected.iter().filter(|&&s| s).count();
        let tainted = self.batch.tainted_sources.len();
        let declass_state = if !self.has_tainted_sources() {
            "not-required"
        } else if self.declassification.is_some() {
            "confirmed"
        } else {
            "required"
        };
        let mut lines = vec![format!(
            "Proposal review: selected={selected}/{total} tainted_sources={tainted} declassification={declass_state}"
        )];
        if let Some((alias, expanded)) = &self.expanded_alias {
            lines.push(format!("Expanded alias: /{alias} -> {expanded}"));
        }
        lines.join("\n")
    }
}
