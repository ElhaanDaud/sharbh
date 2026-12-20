//! Pure in-memory Git-native `plan/` parser, graph validator, Mermaid emitter, and patcher.

use crate::KernelError;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use srx_proto::{
    ContentDigest, PlanDiagnostic, PlanEdge, PlanItemId, PlanItemSummary, PlanKind, PlanOp,
    PlanPriority, PlanScalarField, PlanStatus, Sha256Digest,
};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

pub const MAX_META_SLICE_BYTES: usize = 8 * 1024;
pub const MAX_PLAN_DOC_BYTES: usize = 256 * 1024;
pub const MAX_MERMAID_NODES: usize = 40;
pub const MAX_MERMAID_BYTES: usize = 32 * 1024;
pub const MAX_TITLE_BYTES: usize = 256;
pub const MAX_LABELS: usize = 16;
pub const MAX_LABEL_BYTES: usize = 48;
pub const MAX_DEPENDS_ON: usize = 64;
pub const MAX_EXT_DEPTH: usize = 4;
pub const MAX_EXT_KEYS: usize = 32;
pub const MAX_EXT_BYTES: usize = 2 * 1024;
pub const PLAN_BINARY_MAX_SCHEMA: u16 = 1;

const WINDOWS_RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Pure in-memory Git-native project management engine (zero `PathBuf`, HTTP, or YAML).
pub trait PlanEngine: Send + Sync {
    /// Parses the top `<!-- srx:plan:meta -->` fenced `toml` block capped at `8 KiB`.
    fn parse_meta_slice(
        &self,
        expected_key: &str,
        bytes: &[u8],
    ) -> Result<PlanItemSummary, KernelError>;

    /// Runs Tarjan SCC cycle detection, flags cyclic edges, and keeps all valid nodes.
    fn validate_graph(&self, items: &[PlanItemSummary], edges: &[PlanEdge]) -> Vec<PlanDiagnostic>;

    /// Emits deterministic guarded `<!-- srx:plan:start:* -->` blocks (`<= 40` nodes, `<= 32 KiB`).
    fn render_readme_blocks(
        &self,
        items: &[PlanItemSummary],
        edges: &[PlanEdge],
    ) -> Result<String, KernelError>;

    /// Applies one `PlanOp` after `expected_blake3` match and preserves `[ext]`, body bytes, and line endings.
    fn apply_plan_op(
        &self,
        raw_doc: &[u8],
        expected_blake3: ContentDigest,
        op: &PlanOp,
    ) -> Result<Vec<u8>, KernelError>;
}

/// Default pure-Rust implementation of [`PlanEngine`].
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultPlanEngine;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlPlanMeta {
    schema_version: u16,
    id: String,
    key: String,
    kind: String,
    title: String,
    status: String,
    priority: String,
    #[serde(default)]
    epic: Option<String>,
    #[serde(default)]
    depends_on: Vec<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    ext: BTreeMap<String, toml::Value>,
}

/// Validates a `plan/` item key slug and rejects Windows reserved device names.
pub fn is_valid_plan_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.len() < 2 || bytes.len() > 32 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
    {
        return false;
    }
    !WINDOWS_RESERVED.contains(&key)
}

fn find_meta_block(raw: &[u8]) -> Result<(usize, usize, bool), KernelError> {
    if raw.is_empty() {
        return Err(KernelError::PlanInvalid("empty plan document".into()));
    }
    let slice = &raw[..raw.len().min(MAX_META_SLICE_BYTES)];
    let mut pos = if slice.starts_with(&[0xEF, 0xBB, 0xBF]) {
        3
    } else {
        0
    };

    let (line1, after1) = next_raw_line(slice, pos)
        .ok_or_else(|| KernelError::PlanInvalid("missing meta marker line".into()))?;
    if trim_cr(line1) != b"<!-- srx:plan:meta -->" {
        return Err(KernelError::PlanInvalid(
            "line 1 must be <!-- srx:plan:meta -->".into(),
        ));
    }

    let (line2, after2) = next_raw_line(slice, after1)
        .ok_or_else(|| KernelError::PlanInvalid("missing opening toml fence".into()))?;
    let is_crlf = line2.ends_with(b"\r");
    if trim_cr(line2) != b"```toml" {
        return Err(KernelError::PlanInvalid("line 2 must be ```toml".into()));
    }

    pos = after2;
    let toml_start = pos;
    while let Some((line, next_pos)) = next_raw_line(slice, pos) {
        if trim_cr(line) == b"```" {
            return Ok((toml_start, pos, is_crlf));
        }
        pos = next_pos;
    }

    Err(KernelError::PlanInvalid(
        "unclosed or oversized (> 8 KiB) metadata block".into(),
    ))
}

fn next_raw_line(buf: &[u8], start: usize) -> Option<(&[u8], usize)> {
    if start >= buf.len() {
        return None;
    }
    if let Some(rel) = buf[start..].iter().position(|&b| b == b'\n') {
        Some((&buf[start..start + rel], start + rel + 1))
    } else {
        Some((&buf[start..], buf.len()))
    }
}

fn trim_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}

fn check_ext_limits(ext: &BTreeMap<String, toml::Value>) -> Result<(), KernelError> {
    let serialized = toml::to_string(ext)
        .map_err(|e| KernelError::PlanInvalid(format!("ext serialization failed: {e}")))?;
    if serialized.len() > MAX_EXT_BYTES {
        return Err(KernelError::PlanInvalid("ext exceeds 2 KiB cap".into()));
    }
    let mut key_count = 0usize;
    for (k, v) in ext {
        key_count += 1;
        if key_count > MAX_EXT_KEYS {
            return Err(KernelError::PlanInvalid("ext exceeds 32 keys cap".into()));
        }
        if k == "external_ref" {
            validate_external_ref(v)?;
            continue;
        }
        validate_ext_key_and_value(k, v, 1, &mut key_count)?;
    }
    Ok(())
}

fn validate_external_ref(v: &toml::Value) -> Result<(), KernelError> {
    let table = v
        .as_table()
        .ok_or_else(|| KernelError::PlanInvalid("external_ref must be a table".into()))?;
    for (k, val) in table {
        match k.as_str() {
            "provider" | "id" => {
                if val.as_str().is_none() {
                    return Err(KernelError::PlanInvalid(
                        "external_ref provider/id must be string".into(),
                    ));
                }
            }
            "url" => {
                let url = val.as_str().ok_or_else(|| {
                    KernelError::PlanInvalid("external_ref.url must be string".into())
                })?;
                if !url.starts_with("https://") {
                    return Err(KernelError::PlanInvalid(
                        "external_ref.url must use https://".into(),
                    ));
                }
            }
            other => {
                return Err(KernelError::ConfigWeakenDenied(format!(
                    "unknown external_ref key `{other}`"
                )));
            }
        }
    }
    Ok(())
}

fn is_forbidden_meta_key(lower: &str) -> bool {
    matches!(
        lower,
        "autonomy"
            | "sandbox"
            | "egress"
            | "tier3_override"
            | "command"
            | "cmd"
            | "hook"
            | "hooks"
            | "url"
            | "endpoint"
            | "base_url"
            | "token"
            | "secret"
            | "password"
            | "env"
    )
}

fn validate_ext_key_and_value(
    key: &str,
    val: &toml::Value,
    depth: usize,
    key_count: &mut usize,
) -> Result<(), KernelError> {
    if depth > MAX_EXT_DEPTH {
        return Err(KernelError::PlanInvalid("ext exceeds max depth 4".into()));
    }
    let lower = key.to_ascii_lowercase();
    if is_forbidden_meta_key(&lower) {
        return Err(KernelError::ConfigWeakenDenied(format!(
            "forbidden metadata key `{key}`"
        )));
    }
    match val {
        toml::Value::Table(map) => {
            for (ck, cv) in map {
                *key_count += 1;
                if *key_count > MAX_EXT_KEYS {
                    return Err(KernelError::PlanInvalid("ext exceeds 32 keys cap".into()));
                }
                validate_ext_key_and_value(ck, cv, depth + 1, key_count)?;
            }
        }
        toml::Value::Array(items) => {
            if depth + 1 > MAX_EXT_DEPTH && items.iter().any(|i| i.is_table() || i.is_array()) {
                return Err(KernelError::PlanInvalid(
                    "ext array exceeds max depth 4".into(),
                ));
            }
            for item in items {
                match item {
                    toml::Value::Table(map) => {
                        for (ck, cv) in map {
                            *key_count += 1;
                            if *key_count > MAX_EXT_KEYS {
                                return Err(KernelError::PlanInvalid(
                                    "ext exceeds 32 keys cap".into(),
                                ));
                            }
                            validate_ext_key_and_value(ck, cv, depth + 1, key_count)?;
                        }
                    }
                    toml::Value::Array(_) => {
                        validate_ext_key_and_value(key, item, depth + 1, key_count)?;
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn sha256_bytes(bytes: &[u8]) -> Sha256Digest {
    let mut h = Sha256::new();
    h.update(bytes);
    let d = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    Sha256Digest(out)
}

fn parse_kind(s: &str) -> Result<PlanKind, KernelError> {
    match s {
        "epic" => Ok(PlanKind::Epic),
        "task" => Ok(PlanKind::Task),
        "bug" => Ok(PlanKind::Bug),
        "chore" => Ok(PlanKind::Chore),
        other => Err(KernelError::PlanInvalid(format!("unknown kind `{other}`"))),
    }
}

fn parse_status(s: &str) -> Result<PlanStatus, KernelError> {
    match s {
        "backlog" => Ok(PlanStatus::Backlog),
        "todo" => Ok(PlanStatus::Todo),
        "in_progress" => Ok(PlanStatus::InProgress),
        "in_review" => Ok(PlanStatus::InReview),
        "blocked" => Ok(PlanStatus::Blocked),
        "done" => Ok(PlanStatus::Done),
        "cancelled" => Ok(PlanStatus::Cancelled),
        other => Err(KernelError::PlanInvalid(format!(
            "unknown status `{other}`"
        ))),
    }
}

fn parse_priority(s: &str) -> Result<PlanPriority, KernelError> {
    match s {
        "p0" => Ok(PlanPriority::P0),
        "p1" => Ok(PlanPriority::P1),
        "p2" => Ok(PlanPriority::P2),
        "p3" => Ok(PlanPriority::P3),
        other => Err(KernelError::PlanInvalid(format!(
            "unknown priority `{other}`"
        ))),
    }
}

fn status_tag(s: PlanStatus) -> &'static str {
    match s {
        PlanStatus::Backlog => "[BKLG]",
        PlanStatus::Todo => "[TODO]",
        PlanStatus::InProgress => "[WIP]",
        PlanStatus::InReview => "[REV]",
        PlanStatus::Blocked => "[BLK]",
        PlanStatus::Done => "[DONE]",
        PlanStatus::Cancelled => "[CANC]",
    }
}

fn sanitize_mermaid_label(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    let mut in_ansi = false;
    for ch in raw.chars() {
        if ch == '\x1b' {
            in_ansi = true;
            continue;
        }
        if in_ansi {
            if ch.is_ascii_alphabetic() {
                in_ansi = false;
            }
            continue;
        }
        if matches!(
            ch,
            '"' | '`' | '<' | '>' | '#' | '&' | '\r' | '\n' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}'
        ) || ch.is_control()
        {
            cleaned.push(' ');
        } else {
            cleaned.push(ch);
        }
    }
    cleaned.trim().chars().take(64).collect()
}

fn escape_md_cell(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('`', "\\`")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace(['\r', '\n'], " ")
}

fn mermaid_node_id(key: &str) -> String {
    format!("n_{}", key.replace('-', "_"))
}

fn tarjan_nontrivial_sccs(
    nodes: &BTreeSet<PlanItemId>,
    edges: &[PlanEdge],
) -> BTreeSet<PlanItemId> {
    let mut adj: BTreeMap<PlanItemId, Vec<PlanItemId>> = BTreeMap::new();
    let mut cyclic = BTreeSet::new();
    for e in edges {
        if e.from == e.to {
            cyclic.insert(e.from);
        }
        adj.entry(e.from).or_default().push(e.to);
    }

    struct Tarjan<'a> {
        adj: &'a BTreeMap<PlanItemId, Vec<PlanItemId>>,
        index: usize,
        indices: BTreeMap<PlanItemId, usize>,
        lowlinks: BTreeMap<PlanItemId, usize>,
        on_stack: BTreeSet<PlanItemId>,
        stack: Vec<PlanItemId>,
        cyclic: &'a mut BTreeSet<PlanItemId>,
    }

    impl Tarjan<'_> {
        fn strongconnect(&mut self, v: PlanItemId) {
            self.indices.insert(v, self.index);
            self.lowlinks.insert(v, self.index);
            self.index += 1;
            self.stack.push(v);
            self.on_stack.insert(v);

            if let Some(neighbors) = self.adj.get(&v) {
                for &w in neighbors {
                    if !self.indices.contains_key(&w) {
                        self.strongconnect(w);
                        let lw = self.lowlinks.get(&w).copied().unwrap_or(0);
                        if let Some(lv) = self.lowlinks.get_mut(&v) {
                            *lv = (*lv).min(lw);
                        }
                    } else if self.on_stack.contains(&w) {
                        let iw = self.indices.get(&w).copied().unwrap_or(0);
                        if let Some(lv) = self.lowlinks.get_mut(&v) {
                            *lv = (*lv).min(iw);
                        }
                    }
                }
            }

            if self.lowlinks.get(&v) == self.indices.get(&v) {
                let mut scc = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack.remove(&w);
                    scc.push(w);
                    if w == v {
                        break;
                    }
                }
                if scc.len() >= 2 {
                    for id in scc {
                        self.cyclic.insert(id);
                    }
                }
            }
        }
    }

    let mut state = Tarjan {
        adj: &adj,
        index: 0,
        indices: BTreeMap::new(),
        lowlinks: BTreeMap::new(),
        on_stack: BTreeSet::new(),
        stack: Vec::new(),
        cyclic: &mut cyclic,
    };
    for &node in nodes {
        if !state.indices.contains_key(&node) {
            state.strongconnect(node);
        }
    }
    cyclic
}

const CANONICAL_PLAN_BLOCKS: &[&str] = &["summary", "dag", "kanban", "epics"];

/// Derives deterministic, deduplicated `PlanEdge`s (`from = blocker`, `to = dependent`).
/// Skips unresolved keys (so `validate_graph` emits `PLAN_UNRESOLVED_EDGE`) and avoids
/// false self-loops caused only by duplicate UUIDs across distinct keys.
pub fn build_plan_edges(items: &[PlanItemSummary]) -> Vec<PlanEdge> {
    let mut by_key: BTreeMap<&str, Vec<PlanItemId>> = BTreeMap::new();
    for item in items {
        let entry = by_key.entry(item.key.as_str()).or_default();
        if !entry.contains(&item.id) {
            entry.push(item.id);
        }
    }
    for ids in by_key.values_mut() {
        ids.sort();
    }

    let mut edges: BTreeSet<(PlanItemId, PlanItemId)> = BTreeSet::new();
    for item in items {
        for dep_key in &item.depends_on {
            let Some(dep_ids) = by_key.get(dep_key.as_str()) else {
                continue;
            };
            for &dep_id in dep_ids {
                if dep_key != &item.key && dep_id == item.id {
                    continue;
                }
                edges.insert((dep_id, item.id));
            }
        }
    }

    edges
        .into_iter()
        .map(|(from, to)| PlanEdge {
            from,
            to,
            cycle_conflict: false,
        })
        .collect()
}

fn render_readme_block_map(
    items: &[PlanItemSummary],
    edges: &[PlanEdge],
) -> BTreeMap<&'static str, String> {
    let sorted_items: BTreeMap<&str, &PlanItemSummary> =
        items.iter().map(|i| (i.key.as_str(), i)).collect();
    let id_to_key: BTreeMap<PlanItemId, &str> =
        items.iter().map(|i| (i.id, i.key.as_str())).collect();

    let mut blocks = BTreeMap::new();
    blocks.insert("summary", format!("Total items: {}\n", sorted_items.len()));

    const MERMAID_FOOTER_RESERVE: usize = 96;
    let mut dag = String::from("```mermaid\nflowchart TD\n");
    let mut included = BTreeSet::new();
    let mut truncated = false;
    for (key, item) in &sorted_items {
        if included.len() >= MAX_MERMAID_NODES {
            truncated = true;
            break;
        }
        let nid = mermaid_node_id(key);
        let label = sanitize_mermaid_label(&item.title);
        let line = format!("    {nid}[\"{} {label}\"]\n", status_tag(item.git_status));
        if dag.len() + line.len() + MERMAID_FOOTER_RESERVE > MAX_MERMAID_BYTES {
            truncated = true;
            break;
        }
        dag.push_str(&line);
        included.insert(item.id);
    }

    let mut sorted_edges: BTreeSet<(&str, &str)> = BTreeSet::new();
    for edge in edges {
        if included.contains(&edge.from)
            && included.contains(&edge.to)
            && let (Some(&fk), Some(&tk)) = (id_to_key.get(&edge.from), id_to_key.get(&edge.to))
        {
            sorted_edges.insert((fk, tk));
        }
    }
    for (fk, tk) in sorted_edges {
        let line = format!("    {} --> {}\n", mermaid_node_id(fk), mermaid_node_id(tk));
        if dag.len() + line.len() + MERMAID_FOOTER_RESERVE > MAX_MERMAID_BYTES {
            truncated = true;
            break;
        }
        dag.push_str(&line);
    }
    dag.push_str("```\n");
    if truncated {
        dag.push_str("Diagram truncated at 40 nodes or 32 KiB.\n");
    }
    blocks.insert("dag", dag);

    let mut kanban = String::from("| Key | Status | Title |\n| :--- | :--- | :--- |\n");
    for (key, item) in &sorted_items {
        kanban.push_str(&format!(
            "| `{key}` | `{}` | {} |\n",
            status_tag(item.git_status),
            escape_md_cell(&item.title)
        ));
    }
    blocks.insert("kanban", kanban);

    let mut epics: BTreeMap<&str, usize> = BTreeMap::new();
    for item in sorted_items.values() {
        if let Some(ep) = item.epic.as_deref() {
            *epics.entry(ep).or_insert(0) += 1;
        }
    }
    let mut epics_body = String::new();
    for (ep, count) in epics {
        epics_body.push_str(&format!("- `{}`: {count} item(s)\n", escape_md_cell(ep)));
    }
    blocks.insert("epics", epics_body);

    blocks
}

fn parse_fence_open(line: &str) -> Option<(u8, usize)> {
    if line.starts_with('\t') {
        return None;
    }
    let lead_spaces = line.bytes().take_while(|&b| b == b' ').count();
    if lead_spaces > 3 {
        return None;
    }
    let rest = &line.as_bytes()[lead_spaces..];
    let ch = *rest.first()?;
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let count = rest.iter().take_while(|&&b| b == ch).count();
    if count < 3 {
        return None;
    }
    // CommonMark forbids backticks in info strings for backtick fences.
    if ch == b'`' && rest[count..].contains(&b'`') {
        return None;
    }
    Some((ch, count))
}

fn is_fence_close(line: &str, ch: u8, open_len: usize) -> bool {
    if line.starts_with('\t') {
        return false;
    }
    let lead_spaces = line.bytes().take_while(|&b| b == b' ').count();
    if lead_spaces > 3 {
        return false;
    }
    let rest = &line.as_bytes()[lead_spaces..];
    let count = rest.iter().take_while(|&&b| b == ch).count();
    if count < open_len {
        return false;
    }
    rest[count..].iter().all(|&b| b == b' ' || b == b'\t')
}

fn parse_plan_marker<'a>(line: &'a str, kind: &str) -> Option<&'a str> {
    if line.starts_with('\t') {
        return None;
    }
    let lead_spaces = line.bytes().take_while(|&b| b == b' ').count();
    if lead_spaces > 3 {
        return None;
    }
    let trimmed = line.trim();
    let prefix = if kind == "start" {
        "<!-- srx:plan:start:"
    } else {
        "<!-- srx:plan:end:"
    };
    let rest = trimmed.strip_prefix(prefix)?;
    let id = rest.strip_suffix(" -->")?;
    if id.is_empty() || id.contains(char::is_whitespace) {
        return None;
    }
    Some(id)
}

/// Updates guarded `<!-- srx:plan:start:* -->` blocks in `plan/README.md`.
/// Keeps user prose, line endings, and fenced code examples unchanged.
pub fn sync_readme_guarded_blocks(
    existing: Option<&str>,
    items: &[PlanItemSummary],
    edges: &[PlanEdge],
) -> Result<String, KernelError> {
    let blocks = render_readme_block_map(items, edges);
    let Some(text) = existing else {
        let mut out = String::from("# Sharbh Plan\n\n");
        out.push_str(&default_readme_from_blocks(&blocks));
        if out.len() > MAX_PLAN_DOC_BYTES {
            return Err(KernelError::PlanInvalid(
                "plan/README.md exceeds 256 KiB cap".into(),
            ));
        }
        return Ok(out);
    };
    if text.len() > MAX_PLAN_DOC_BYTES {
        return Err(KernelError::PlanInvalid(
            "plan/README.md exceeds 256 KiB cap".into(),
        ));
    }

    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let had_trailing_nl = text.ends_with('\n');
    let mut fence: Option<(u8, usize)> = None;
    let mut open_block: Option<&'static str> = None;
    let mut seen: BTreeSet<&'static str> = BTreeSet::new();
    let mut out_lines: Vec<String> = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if open_block.is_none() {
            if let Some((fch, flen)) = fence {
                out_lines.push(line.to_owned());
                if is_fence_close(line, fch, flen) {
                    fence = None;
                }
                continue;
            }
            if let Some(open) = parse_fence_open(line) {
                fence = Some(open);
                out_lines.push(line.to_owned());
                continue;
            }
        }

        if let Some(start_id) = parse_plan_marker(line, "start") {
            let Some(&canon) = CANONICAL_PLAN_BLOCKS.iter().find(|&&c| c == start_id) else {
                return Err(KernelError::PlanInvalid(format!(
                    "unknown plan marker `{start_id}`; valid IDs: summary, dag, kanban, epics"
                )));
            };
            if open_block.is_some() {
                return Err(KernelError::PlanInvalid(format!(
                    "nested plan marker `{start_id}` inside open block"
                )));
            }
            if !seen.insert(canon) {
                return Err(KernelError::PlanInvalid(format!(
                    "duplicate plan marker `{start_id}`"
                )));
            }
            open_block = Some(canon);
            out_lines.push(line.to_owned());
            continue;
        }

        if let Some(end_id) = parse_plan_marker(line, "end") {
            let Some(active) = open_block.take() else {
                return Err(KernelError::PlanInvalid(format!(
                    "unmatched closing plan marker `{end_id}`"
                )));
            };
            if active != end_id {
                return Err(KernelError::PlanInvalid(format!(
                    "mismatched plan marker: expected `{active}`, found `{end_id}`"
                )));
            }
            if let Some(body) = blocks.get(active) {
                for body_line in body.lines() {
                    out_lines.push(body_line.to_owned());
                }
            }
            out_lines.push(line.to_owned());
            continue;
        }

        if open_block.is_none() {
            out_lines.push(line.to_owned());
        }
    }

    if let Some(unclosed) = open_block {
        return Err(KernelError::PlanInvalid(format!(
            "unclosed guarded plan block `{unclosed}`"
        )));
    }
    for &req in CANONICAL_PLAN_BLOCKS {
        if !seen.contains(req) {
            return Err(KernelError::PlanInvalid(format!(
                "missing guarded block `{req}` (expected <!-- srx:plan:start:{req} --> and <!-- srx:plan:end:{req} -->)"
            )));
        }
    }

    let mut out = out_lines.join(eol);
    if had_trailing_nl {
        out.push_str(eol);
    }
    if out.len() > MAX_PLAN_DOC_BYTES {
        return Err(KernelError::PlanInvalid(
            "plan/README.md exceeds 256 KiB cap".into(),
        ));
    }
    Ok(out)
}

fn default_readme_from_blocks(blocks: &BTreeMap<&'static str, String>) -> String {
    let mut out = String::new();
    for (idx, &id) in CANONICAL_PLAN_BLOCKS.iter().enumerate() {
        out.push_str(&format!("<!-- srx:plan:start:{id} -->\n"));
        if let Some(body) = blocks.get(id) {
            out.push_str(body);
        }
        out.push_str(&format!("<!-- srx:plan:end:{id} -->\n"));
        if idx + 1 < CANONICAL_PLAN_BLOCKS.len() {
            out.push('\n');
        }
    }
    out
}

impl PlanEngine for DefaultPlanEngine {
    fn parse_meta_slice(
        &self,
        expected_key: &str,
        bytes: &[u8],
    ) -> Result<PlanItemSummary, KernelError> {
        let (start, end, _) = find_meta_block(bytes)?;
        let toml_text = std::str::from_utf8(&bytes[start..end])
            .map_err(|e| KernelError::PlanInvalid(format!("non-utf8 metadata: {e}")))?;

        let meta: TomlPlanMeta = toml::from_str(toml_text)
            .map_err(|e| KernelError::PlanInvalid(format!("invalid toml metadata: {e}")))?;

        if meta.schema_version > PLAN_BINARY_MAX_SCHEMA {
            return Err(KernelError::PlanInvalid(format!(
                "unsupported schema_version {}",
                meta.schema_version
            )));
        }
        if !is_valid_plan_key(&meta.key) {
            return Err(KernelError::PlanInvalid(format!(
                "invalid or reserved key `{}`",
                meta.key
            )));
        }
        if meta.key != expected_key {
            return Err(KernelError::PlanInvalid(format!(
                "filename stem `{expected_key}` does not match key `{}`",
                meta.key
            )));
        }
        if meta.title.len() > MAX_TITLE_BYTES {
            return Err(KernelError::PlanInvalid("title exceeds 256 bytes".into()));
        }
        if meta.labels.len() > MAX_LABELS || meta.labels.iter().any(|l| l.len() > MAX_LABEL_BYTES) {
            return Err(KernelError::PlanInvalid("labels exceed size cap".into()));
        }
        if meta.depends_on.len() > MAX_DEPENDS_ON {
            return Err(KernelError::PlanInvalid("depends_on exceeds cap 64".into()));
        }
        if let Some(ref ep) = meta.epic
            && !is_valid_plan_key(ep)
        {
            return Err(KernelError::PlanInvalid(format!("invalid epic key `{ep}`")));
        }
        check_ext_limits(&meta.ext)?;

        let uuid = Uuid::parse_str(&meta.id)
            .map_err(|e| KernelError::PlanInvalid(format!("invalid uuid `{}`: {e}", meta.id)))?;

        Ok(PlanItemSummary {
            schema_version: meta.schema_version,
            id: PlanItemId(*uuid.as_bytes()),
            key: meta.key,
            kind: parse_kind(&meta.kind)?,
            title: meta.title,
            git_status: parse_status(&meta.status)?,
            priority: parse_priority(&meta.priority)?,
            epic: meta.epic,
            depends_on: meta.depends_on,
            labels: meta.labels,
            frontmatter_sha256: sha256_bytes(&bytes[start..end]),
            content_blake3: ContentDigest::compute(bytes),
        })
    }

    fn validate_graph(&self, items: &[PlanItemSummary], edges: &[PlanEdge]) -> Vec<PlanDiagnostic> {
        let mut diagnostics = Vec::new();
        let mut keys = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut by_id: BTreeMap<PlanItemId, &PlanItemSummary> = BTreeMap::new();

        for item in items {
            if !keys.insert(item.key.as_str()) {
                diagnostics.push(PlanDiagnostic {
                    key_or_path: item.key.clone(),
                    code: "PLAN_DUPLICATE_KEY".into(),
                    line: 1,
                    col: 1,
                    message: format!("Duplicate plan key `{}`.", item.key),
                });
            }
            if !ids.insert(item.id) {
                diagnostics.push(PlanDiagnostic {
                    key_or_path: item.key.clone(),
                    code: "PLAN_DUPLICATE_ID".into(),
                    line: 1,
                    col: 1,
                    message: format!("Duplicate plan id for `{}`.", item.key),
                });
            }
            by_id.insert(item.id, item);
        }

        for item in items {
            for dep_key in &item.depends_on {
                if !keys.contains(dep_key.as_str()) {
                    diagnostics.push(PlanDiagnostic {
                        key_or_path: item.key.clone(),
                        code: "PLAN_UNRESOLVED_EDGE".into(),
                        line: 1,
                        col: 1,
                        message: format!("Unresolved dependency `{dep_key}`."),
                    });
                }
            }
        }

        let cyclic_ids = tarjan_nontrivial_sccs(&ids, edges);
        for id in cyclic_ids {
            if let Some(item) = by_id.get(&id) {
                diagnostics.push(PlanDiagnostic {
                    key_or_path: item.key.clone(),
                    code: "PLAN_CYCLE".into(),
                    line: 1,
                    col: 1,
                    message: format!("Task `{}` participates in a dependency cycle.", item.key),
                });
            }
        }

        diagnostics.sort_by(|a, b| {
            a.key_or_path
                .cmp(&b.key_or_path)
                .then_with(|| a.code.cmp(&b.code))
                .then_with(|| a.message.cmp(&b.message))
        });
        diagnostics
    }

    fn render_readme_blocks(
        &self,
        items: &[PlanItemSummary],
        edges: &[PlanEdge],
    ) -> Result<String, KernelError> {
        let blocks = render_readme_block_map(items, edges);
        Ok(default_readme_from_blocks(&blocks))
    }

    fn apply_plan_op(
        &self,
        raw_doc: &[u8],
        expected_blake3: ContentDigest,
        op: &PlanOp,
    ) -> Result<Vec<u8>, KernelError> {
        let actual = ContentDigest::compute(raw_doc);
        if actual != expected_blake3 {
            return Err(KernelError::PlanInvalid(
                "stale expected_blake3 digest".into(),
            ));
        }
        let (start, end, is_crlf) = find_meta_block(raw_doc)?;
        let toml_text = std::str::from_utf8(&raw_doc[start..end])
            .map_err(|e| KernelError::PlanInvalid(format!("non-utf8 metadata: {e}")))?;
        let mut doc: toml_edit::DocumentMut = toml_text
            .parse()
            .map_err(|e| KernelError::PlanInvalid(format!("toml_edit parse failed: {e}")))?;

        match op {
            PlanOp::SetScalarField {
                field, value_json, ..
            } => {
                let key_name = match field {
                    PlanScalarField::Title => "title",
                    PlanScalarField::Status => "status",
                    PlanScalarField::Priority => "priority",
                    PlanScalarField::Epic => "epic",
                    PlanScalarField::Labels => "labels",
                };
                let val: serde_json::Value = serde_json::from_str(value_json)
                    .map_err(|e| KernelError::PlanInvalid(format!("invalid value_json: {e}")))?;
                match (field, val) {
                    (PlanScalarField::Labels, serde_json::Value::Array(arr)) => {
                        let mut edit_arr = toml_edit::Array::new();
                        for elem in arr {
                            let s = elem.as_str().ok_or_else(|| {
                                KernelError::PlanInvalid("labels must be strings".into())
                            })?;
                            edit_arr.push(s);
                        }
                        doc[key_name] = toml_edit::value(edit_arr);
                    }
                    (_, serde_json::Value::String(s)) => {
                        if *field == PlanScalarField::Status {
                            parse_status(&s)?;
                        } else if *field == PlanScalarField::Priority {
                            parse_priority(&s)?;
                        }
                        doc[key_name] = toml_edit::value(s);
                    }
                    _ => {
                        return Err(KernelError::PlanInvalid(
                            "value_json type does not match PlanScalarField".into(),
                        ));
                    }
                }
            }
            PlanOp::AddDep { blocker, .. } => {
                let blocker_str = Uuid::from_bytes(blocker.0).to_string();
                let mut arr = doc
                    .get("depends_on")
                    .and_then(toml_edit::Item::as_array)
                    .cloned()
                    .unwrap_or_default();
                if !arr.iter().any(|v| v.as_str() == Some(blocker_str.as_str())) {
                    arr.push(blocker_str);
                }
                doc["depends_on"] = toml_edit::value(arr);
            }
            PlanOp::RemoveDep { blocker, .. } => {
                let blocker_str = Uuid::from_bytes(blocker.0).to_string();
                if let Some(arr) = doc
                    .get_mut("depends_on")
                    .and_then(toml_edit::Item::as_array_mut)
                {
                    arr.retain(|v| v.as_str() != Some(blocker_str.as_str()));
                }
            }
            PlanOp::CreateTask { .. } | PlanOp::PatchBody { .. } => {
                return Err(KernelError::PlanInvalid(
                    "CreateTask and PatchBody require dedicated file handlers".into(),
                ));
            }
        }

        let mut patched = doc.to_string();
        if is_crlf {
            patched = patched.replace("\r\n", "\n").replace('\n', "\r\n");
        }
        let mut out = Vec::with_capacity(start + patched.len() + (raw_doc.len() - end));
        out.extend_from_slice(&raw_doc[..start]);
        out.extend_from_slice(patched.as_bytes());
        out.extend_from_slice(&raw_doc[end..]);
        Ok(out)
    }
}
