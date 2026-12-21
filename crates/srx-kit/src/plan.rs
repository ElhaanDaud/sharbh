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

fn strip_mermaid_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(after_open) = trimmed.strip_prefix("```mermaid") {
        let body = after_open
            .strip_prefix('\r')
            .unwrap_or(after_open)
            .strip_prefix('\n')
            .unwrap_or(after_open);
        if let Some(end) = body.rfind("```") {
            return body[..end].trim();
        }
        return body.trim();
    }
    if let Some(after_open) = trimmed.strip_prefix("```") {
        let body = after_open
            .strip_prefix('\r')
            .unwrap_or(after_open)
            .strip_prefix('\n')
            .unwrap_or(after_open);
        if let Some(end) = body.rfind("```") {
            return body[..end].trim();
        }
        return body.trim();
    }
    trimmed
}

fn extract_status_and_label(raw_label: &str) -> (String, String) {
    let trimmed = raw_label.trim();
    if let Some(rest) = trimmed.strip_prefix('[')
        && let Some((tag, after)) = rest.split_once(']')
    {
        let status = tag.trim().to_ascii_lowercase();
        let label = after.trim();
        if !status.is_empty() {
            return (
                status,
                if label.is_empty() {
                    trimmed.to_owned()
                } else {
                    label.to_owned()
                },
            );
        }
    }
    ("todo".to_owned(), trimmed.to_owned())
}

fn parse_mermaid_node_token(raw_token: &str) -> Option<(String, Option<String>, Option<String>)> {
    let token = raw_token.trim().trim_end_matches(';').trim();
    if token.is_empty() {
        return None;
    }
    // Strip leading Mermaid edge label suffix like `|text|`.
    let token = if let Some(rest) = token.strip_prefix('|')
        && let Some((_, after)) = rest.split_once('|')
    {
        after.trim()
    } else {
        token
    };
    let (id_part, label_part) = if let Some(idx) = token.find('[') {
        let rest = &token[idx + 1..];
        let inner = rest.strip_suffix(']').unwrap_or(rest);
        let unquoted = inner
            .trim()
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or_else(|| inner.trim());
        (&token[..idx], Some(unquoted))
    } else if let Some(idx) = token.find('(') {
        let rest = &token[idx + 1..];
        let inner = rest.strip_suffix(')').unwrap_or(rest);
        let unquoted = inner
            .trim()
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or_else(|| inner.trim());
        (&token[..idx], Some(unquoted))
    } else {
        (token, None)
    };
    let id = id_part.trim().to_owned();
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    if let Some(lbl) = label_part {
        let (status, clean_label) = extract_status_and_label(lbl);
        Some((id, Some(clean_label), Some(status)))
    } else {
        Some((id, None, None))
    }
}

fn upsert_mermaid_node(
    nodes: &mut Vec<PlanNode>,
    index: &mut BTreeMap<String, usize>,
    id: String,
    label: Option<String>,
    status: Option<String>,
) {
    if let Some(&idx) = index.get(&id) {
        if let Some(existing) = nodes.get_mut(idx) {
            if let Some(lbl) = label {
                existing.label = lbl;
            }
            if let Some(st) = status {
                existing.status = st;
            }
        }
        return;
    }
    if nodes.len() >= MAX_PLAN_DAG_NODES {
        return;
    }
    let idx = nodes.len();
    nodes.push(PlanNode {
        id: id.clone(),
        label: label.unwrap_or_else(|| id.clone()),
        epic: String::new(),
        status: status.unwrap_or_else(|| "todo".to_owned()),
    });
    index.insert(id, idx);
}

fn find_mermaid_edge_op(line: &str) -> Option<(usize, usize)> {
    let mut in_quotes = false;
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes {
            if line[i..].starts_with("-.->") {
                return Some((i, 4));
            }
            if line[i..].starts_with("-->") || line[i..].starts_with("==>") {
                return Some((i, 3));
            }
        }
        i += 1;
    }
    None
}

/// Parses a sanitized Mermaid flowchart (raw or fenced) into a bounded [`PlanBoardModel`].
pub fn parse_mermaid_flowchart_to_board(raw: &str) -> Result<PlanBoardModel, SurfaceError> {
    let unfenced = strip_mermaid_fence(raw);
    let sanitized = sanitize_mermaid_block(unfenced)?;
    let mut nodes: Vec<PlanNode> = Vec::new();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges: Vec<PlanEdge> = Vec::new();

    for line in sanitized.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty()
            || trimmed.starts_with("%%")
            || lower.starts_with("flowchart ")
            || lower == "flowchart"
            || lower.starts_with("graph ")
            || lower == "graph"
            || lower.starts_with("subgraph ")
            || lower == "end"
            || lower.starts_with("direction ")
            || lower.starts_with("classdef ")
            || lower.starts_with("class ")
            || lower.starts_with("style ")
            || lower.starts_with("linkstyle ")
        {
            continue;
        }

        if let Some((pos, len)) = find_mermaid_edge_op(trimmed) {
            let lhs = trimmed[..pos].trim();
            let rhs = trimmed[pos + len..].trim();
            if let (Some((from_id, from_lbl, from_st)), Some((to_id, to_lbl, to_st))) =
                (parse_mermaid_node_token(lhs), parse_mermaid_node_token(rhs))
            {
                upsert_mermaid_node(&mut nodes, &mut index, from_id.clone(), from_lbl, from_st);
                upsert_mermaid_node(&mut nodes, &mut index, to_id.clone(), to_lbl, to_st);
                if index.contains_key(&from_id) && index.contains_key(&to_id) {
                    edges.push(PlanEdge {
                        from: from_id,
                        to: to_id,
                        cycle_conflict: false,
                    });
                }
            }
        } else if let Some((id, lbl, st)) = parse_mermaid_node_token(trimmed) {
            upsert_mermaid_node(&mut nodes, &mut index, id, lbl, st);
        }
    }

    Ok(PlanBoardModel {
        nodes,
        edges,
        cached: None,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mermaid_fenced_and_raw_extracts_status_and_edges() {
        let fenced = "\
```mermaid
flowchart TD
    n_alpha[\"[DONE] Alpha task\"]
    n_beta[\"[IN-PROGRESS] Beta task\"]
    n_alpha --> n_beta
    click n_alpha \"javascript:alert(1)\"
    <script>alert(1)</script>
```";
        let mut board = parse_mermaid_flowchart_to_board(fenced)
            .unwrap_or_else(|e| panic!("fenced parse failed: {e}"));
        assert_eq!(board.nodes.len(), 2);
        assert_eq!(board.edges.len(), 1);
        assert_eq!(board.nodes[0].id, "n_alpha");
        assert_eq!(board.nodes[0].status, "done");
        assert_eq!(board.nodes[0].label, "Alpha task");
        assert_eq!(board.nodes[1].id, "n_beta");
        assert_eq!(board.nodes[1].status, "in-progress");
        assert_eq!(board.nodes[1].label, "Beta task");
        let layout = board.compute_layout(false, &[]);
        assert_eq!(layout.cycle_edges, 0);
        assert_eq!(layout.nodes[0].layer, 0);
        assert_eq!(layout.nodes[1].layer, 1);

        let raw = "flowchart LR\na[\"[TODO] A\"] --> b[\"[BLOCKED] B\"]\n";
        let mut raw_board =
            parse_mermaid_flowchart_to_board(raw).unwrap_or_else(|e| panic!("raw parse: {e}"));
        assert_eq!(raw_board.nodes.len(), 2);
        assert_eq!(raw_board.edges.len(), 1);
        assert_eq!(raw_board.nodes[0].status, "todo");
        assert_eq!(raw_board.nodes[1].status, "blocked");
        let raw_layout = raw_board.compute_layout(true, &[]);
        assert_eq!(raw_layout.cycle_edges, 0);
        assert_eq!(raw_layout.nodes[1].layer, 1);
    }

    #[test]
    fn parse_mermaid_detects_cycles_without_looping() {
        let cyclic = "\
flowchart TD
    a[\"[TODO] A\"] --> b[\"[TODO] B\"]
    b --> a
";
        let mut board = parse_mermaid_flowchart_to_board(cyclic)
            .unwrap_or_else(|e| panic!("cyclic parse: {e}"));
        let layout = board.compute_layout(false, &[]);
        assert!(layout.cycle_edges >= 1);
        assert!(board.edges.iter().any(|e| e.cycle_conflict));
    }
}
