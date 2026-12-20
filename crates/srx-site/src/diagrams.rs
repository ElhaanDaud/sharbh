use crate::ingest::{SUBTRACK_DEFS, ToolRow};
use crate::markdown::html_escape;
use std::collections::BTreeMap;

/// Minimal inline geometric Sharbh crest (Trishula + Chandra crescent + swept blades).
/// Zero `<style>` tags, zero inline `style=`, zero nested `<svg>`.
pub fn render_hero_crest_svg() -> &'static str {
    r#"<svg class="hero-crest" viewBox="0 0 120 120" width="56" height="56" role="img" aria-label="Sharbh Trishula and Crescent crest">
  <rect class="crest-tile" x="8" y="8" width="104" height="104" rx="24" fill="none" stroke-width="1.5"/>
  <path class="crest-stroke crest-wing" d="M48 68 C34 58 24 46 18 34 C25 52 35 66 48 76" fill="none" stroke-width="2" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-wing" d="M72 68 C86 58 96 46 102 34 C95 52 85 66 72 76" fill="none" stroke-width="2" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M60 18 L60 98" fill="none" stroke-width="2.6" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M44 36 C44 50 51 54 60 54 C69 54 76 50 76 36" fill="none" stroke-width="2.4" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-moon" d="M45 64 C48 76 53 81 60 81 C67 81 72 76 75 64" fill="none" stroke-width="2.4" stroke-linecap="round" pathLength="100"/>
</svg>"#
}

/// Living inline-SVG IPC and blind-relay packet bus (`0 B JS`, CSS `stroke-dashoffset` flow).
pub fn render_ipc_topology_svg() -> &'static str {
    r#"<svg class="topo-svg" viewBox="0 0 920 380" width="920" height="380" role="img" aria-label="Sharbh live IPC and blind-relay packet topology">
  <!-- Background bus frame -->
  <rect class="topo-frame" x="6" y="6" width="908" height="368" rx="18" fill="none" stroke-width="1"/>
  <!-- Left column surface-to-srxd wires -->
  <path class="ipc-wire wire-cli" d="M180 56 C270 56, 290 190, 380 190" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold wire-cli" pathLength="100" d="M180 56 C270 56, 290 190, 380 190" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-tui" d="M180 124 C270 124, 290 190, 380 190" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold pkt-d2 wire-tui" pathLength="100" d="M180 124 C270 124, 290 190, 380 190" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-gui" d="M180 190 L380 190" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold pkt-d3 wire-gui" pathLength="100" d="M180 190 L380 190" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-tv" d="M180 258 C270 258, 290 190, 380 190" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-ok pkt-d4 wire-tv" pathLength="100" d="M180 258 C270 258, 290 190, 380 190" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-mob" d="M180 324 C270 324, 290 190, 380 190" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-info pkt-d5 wire-mob" pathLength="100" d="M180 324 C270 324, 290 190, 380 190" fill="none" stroke-width="2.6"/>
  <!-- Right column srxd -> Cedar/CAS & srx-relay -> app.sharbh.dev -->
  <path class="ipc-wire wire-core" d="M540 155 C600 155, 620 96, 680 96" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-ok pkt-d2 wire-core" pathLength="100" d="M540 155 C600 155, 620 96, 680 96" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-cas" d="M540 190 L680 190" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-gold pkt-d3 wire-cas" pathLength="100" d="M540 190 L680 190" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-web" d="M540 225 C600 225, 620 286, 680 286" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-info pkt-d4 wire-web" pathLength="100" d="M540 225 C600 225, 620 286, 680 286" fill="none" stroke-width="2.8"/>
  <!-- Left surface nodes -->
  <g class="topo-node topo-node-cli"><rect x="34" y="34" width="146" height="44" rx="10"/><text x="107" y="53" text-anchor="middle" class="topo-title">CLI (srx)</text><text x="107" y="69" text-anchor="middle" class="topo-sub">Local UDS / Pipe</text></g>
  <g class="topo-node topo-node-tui"><rect x="34" y="102" width="146" height="44" rx="10"/><text x="107" y="121" text-anchor="middle" class="topo-title">TUI (srx-tui)</text><text x="107" y="137" text-anchor="middle" class="topo-sub">PTY Session Mux</text></g>
  <g class="topo-node topo-node-gui"><rect x="34" y="168" width="146" height="44" rx="10"/><text x="107" y="187" text-anchor="middle" class="topo-title">Desktop GUI</text><text x="107" y="203" text-anchor="middle" class="topo-sub">GPU Editor + SHM</text></g>
  <g class="topo-node topo-node-tv"><rect x="34" y="236" width="146" height="44" rx="10"/><text x="107" y="255" text-anchor="middle" class="topo-title">TV Kiosk</text><text x="107" y="271" text-anchor="middle" class="topo-sub">Read-Only LAN</text></g>
  <g class="topo-node topo-node-mob"><rect x="34" y="302" width="146" height="44" rx="10"/><text x="107" y="321" text-anchor="middle" class="topo-title">Mobile / Tablet</text><text x="107" y="337" text-anchor="middle" class="topo-sub">iroh QUIC · QR</text></g>
  <!-- Central sovereign daemon -->
  <g class="topo-node topo-core"><rect x="380" y="132" width="160" height="116" rx="16"/><text x="460" y="166" text-anchor="middle" class="topo-core-title">srxd</text><text x="460" y="188" text-anchor="middle" class="topo-sub">Sovereign Daemon</text><text x="460" y="208" text-anchor="middle" class="topo-badge">38 MB RSS · Typed IPC</text><text x="460" y="226" text-anchor="middle" class="topo-badge">0 B Secrets in Env</text></g>
  <!-- Right boundary nodes -->
  <g class="topo-node topo-node-core"><rect x="680" y="66" width="206" height="60" rx="12"/><text x="783" y="92" text-anchor="middle" class="topo-title">Cedar Policy Gate</text><text x="783" y="110" text-anchor="middle" class="topo-sub">Fail-Closed · Tier 1–3 LSM</text></g>
  <g class="topo-node topo-node-cas"><rect x="680" y="160" width="206" height="60" rx="12"/><text x="783" y="186" text-anchor="middle" class="topo-title">CAS /undo Store</text><text x="783" y="204" text-anchor="middle" class="topo-sub">HolisticCheckpoint · Monotonic Audit</text></g>
  <g class="topo-node topo-node-web"><rect x="680" y="254" width="206" height="64" rx="12"/><text x="783" y="279" text-anchor="middle" class="topo-title">srx-relay → app.sharbh.dev</text><text x="783" y="297" text-anchor="middle" class="topo-sub">Blind E2EE Ciphertext · v0.3.0</text><text x="783" y="311" text-anchor="middle" class="topo-badge">COOP / COEP Isolated</text></g>
</svg>"#
}

/// Theme-aware proportional verdict distribution stacked bar (`vbar-*` CSS classes).
pub fn render_verdict_bar_svg(sup: usize, fnd: usize, int: usize, dis: usize) -> String {
    let total = (sup + fnd + int + dis).max(1) as f64;
    let w_sup = ((sup as f64 / total) * 1000.0).round() as u32;
    let w_fnd = ((fnd as f64 / total) * 1000.0).round() as u32;
    let w_int = ((int as f64 / total) * 1000.0).round() as u32;
    let x_fnd = w_sup;
    let x_int = x_fnd + w_fnd;
    let x_dis = x_int + w_int;
    let w_dis = 1000u32.saturating_sub(x_dis);
    format!(
        "<svg class=\"verdict-bar-svg\" viewBox=\"0 0 1000 22\" preserveAspectRatio=\"none\" role=\"img\" aria-label=\"Tool verdict distribution\">\
<rect class=\"vbar-sup\" x=\"0\" y=\"0\" width=\"{w_sup}\" height=\"22\"/>\
<rect class=\"vbar-fnd\" x=\"{x_fnd}\" y=\"0\" width=\"{w_fnd}\" height=\"22\"/>\
<rect class=\"vbar-int\" x=\"{x_int}\" y=\"0\" width=\"{w_int}\" height=\"22\"/>\
<rect class=\"vbar-dis\" x=\"{x_dis}\" y=\"0\" width=\"{w_dis}\" height=\"22\"/>\
</svg>"
    )
}

/// Clickable 20-subtrack × 4-verdict stacked heatmap SVG generated from live `ToolRow` data.
pub fn render_subtrack_heatmap_svg(
    tools: &[ToolRow],
    prefix: &str,
    href: &dyn Fn(&str) -> String,
) -> String {
    let mut counts: BTreeMap<&str, (usize, usize, usize, usize)> = BTreeMap::new();
    for (id, _) in SUBTRACK_DEFS {
        counts.insert(*id, (0, 0, 0, 0));
    }
    for t in tools {
        let entry = counts.entry(t.subtrack_id).or_insert((0, 0, 0, 0));
        match t.verdict_code {
            "sup" => entry.0 += 1,
            "fnd" => entry.1 += 1,
            "int" => entry.2 += 1,
            _ => entry.3 += 1,
        }
    }
    let max_row = counts
        .values()
        .map(|(a, b, c, d)| a + b + c + d)
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let bar_x = 250.0f64;
    let bar_max_w = 515.0f64;
    let row_h = 22usize;
    let height = SUBTRACK_DEFS.len() * row_h + 24;

    let mut out = format!(
        "<svg class=\"heatmap-svg\" viewBox=\"0 0 840 {height}\" width=\"840\" height=\"{height}\" role=\"img\" aria-label=\"20-subtrack tool verdict heatmap\">\n"
    );
    for (idx, (id, label)) in SUBTRACK_DEFS.iter().enumerate() {
        let (sup, fnd, int, dis) = counts.get(id).copied().unwrap_or((0, 0, 0, 0));
        let sum = sup + fnd + int + dis;
        let y = 10 + idx * row_h;
        let w_sup = ((sup as f64 / max_row) * bar_max_w).round() as u32;
        let w_fnd = ((fnd as f64 / max_row) * bar_max_w).round() as u32;
        let w_int = ((int as f64 / max_row) * bar_max_w).round() as u32;
        let w_dis = ((dis as f64 / max_row) * bar_max_w).round() as u32;
        let x1 = bar_x as u32;
        let x2 = x1 + w_sup;
        let x3 = x2 + w_fnd;
        let x4 = x3 + w_int;
        let track_url = href(&format!("{prefix}/track/{id}/"));
        let title_attr = format!(
            "{label}: {sum} tools ({sup} Supersede, {fnd} Foundation, {int} Interop, {dis} Disqualified)"
        );
        out.push_str(&format!(
            "<a href=\"{}\"><g class=\"hm-row\"><title>{}</title>\
<rect class=\"hm-bg\" x=\"4\" y=\"{y}\" width=\"832\" height=\"18\" rx=\"4\"/>\
<text class=\"hm-label\" x=\"12\" y=\"{}\">{}</text>\
<rect class=\"vbar-sup\" x=\"{x1}\" y=\"{}\" width=\"{w_sup}\" height=\"12\" rx=\"2\"/>\
<rect class=\"vbar-fnd\" x=\"{x2}\" y=\"{}\" width=\"{w_fnd}\" height=\"12\"/>\
<rect class=\"vbar-int\" x=\"{x3}\" y=\"{}\" width=\"{w_int}\" height=\"12\"/>\
<rect class=\"vbar-dis\" x=\"{x4}\" y=\"{}\" width=\"{w_dis}\" height=\"12\" rx=\"2\"/>\
<text class=\"hm-count\" x=\"824\" y=\"{}\" text-anchor=\"end\">{sum}</text>\
</g></a>\n",
            html_escape(&track_url),
            html_escape(&title_attr),
            y + 13,
            html_escape(label),
            y + 3,
            y + 3,
            y + 3,
            y + 3,
            y + 13
        ));
    }
    out.push_str("</svg>\n");
    out
}

/// Pure-Rust compiler for simple `flowchart TD` / `flowchart LR` Mermaid blocks.
/// Returns `None` for unsupported graph shapes so `markdown.rs` falls back cleanly.
pub fn render_mermaid_flowchart_svg(src: &str) -> Option<String> {
    let mut lines = src
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("%%"));
    let header = lines.next()?;
    let is_lr = if header.starts_with("flowchart LR") || header.starts_with("graph LR") {
        true
    } else if header.starts_with("flowchart TD") || header.starts_with("graph TD") {
        false
    } else {
        return None;
    };

    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();

    for line in lines {
        if line.starts_with("subgraph ")
            || line == "end"
            || line.starts_with("classDef ")
            || line.starts_with("style ")
            || line.starts_with("linkStyle ")
        {
            return None;
        }
        let sep = if line.contains("-->") {
            "-->"
        } else if line.contains("---") {
            "---"
        } else {
            continue;
        };
        let mut parts = line.split(sep).map(str::trim);
        let first = parts.next()?;
        let mut prev_idx = upsert_node(&mut nodes, first)?;
        for part in parts {
            let cleaned = strip_edge_label(part);
            let next_idx = upsert_node(&mut nodes, cleaned)?;
            edges.push((prev_idx, next_idx));
            prev_idx = next_idx;
        }
    }

    if nodes.is_empty() || nodes.len() > 16 || edges.is_empty() {
        return None;
    }

    let n = nodes.len();
    let (node_w, node_h, gap) = if is_lr { (148, 44, 34) } else { (260, 42, 26) };
    let (svg_w, svg_h) = if is_lr {
        let cols = n.min(5);
        let rows = n.div_ceil(cols);
        (cols * (node_w + gap) + 40, rows * (node_h + 44) + 32)
    } else {
        (360, n * (node_h + gap) + 28)
    };

    let mut coords: Vec<(usize, usize)> = Vec::with_capacity(n);
    for idx in 0..n {
        if is_lr {
            let cols = n.min(5);
            let c = idx % cols;
            let r = idx / cols;
            coords.push((20 + c * (node_w + gap), 20 + r * (node_h + 44)));
        } else {
            coords.push(((svg_w - node_w) / 2, 16 + idx * (node_h + gap)));
        }
    }

    let mut out = format!(
        "<svg class=\"mmd-svg\" viewBox=\"0 0 {svg_w} {svg_h}\" width=\"{svg_w}\" height=\"{svg_h}\" role=\"img\" aria-label=\"Flowchart diagram\">\n"
    );
    for (a, b) in &edges {
        let (ax, ay) = coords[*a];
        let (bx, by) = coords[*b];
        let (x1, y1, x2, y2) = if is_lr {
            if ay == by {
                (ax + node_w, ay + node_h / 2, bx, by + node_h / 2)
            } else {
                (ax + node_w / 2, ay + node_h, bx + node_w / 2, by)
            }
        } else {
            (ax + node_w / 2, ay + node_h, bx + node_w / 2, by)
        };
        out.push_str(&format!(
            "<line class=\"mmd-edge\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke-width=\"1.6\"/>\n"
        ));
    }
    for (idx, (_id, label)) in nodes.iter().enumerate() {
        let (x, y) = coords[idx];
        let display = truncate_label(label, if is_lr { 20 } else { 36 });
        out.push_str(&format!(
            "<g class=\"mmd-node\"><rect x=\"{x}\" y=\"{y}\" width=\"{node_w}\" height=\"{node_h}\" rx=\"9\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>\n",
            x + node_w / 2,
            y + node_h / 2 + 4,
            html_escape(&display)
        ));
    }
    out.push_str("</svg>\n");
    Some(out)
}

fn strip_edge_label(raw: &str) -> &str {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('|')
        && let Some(end) = rest.find('|')
    {
        return rest[end + 1..].trim();
    }
    s
}

fn upsert_node(nodes: &mut Vec<(String, String)>, raw: &str) -> Option<usize> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (id, label) = if let Some((a, b)) = s.split_once('[') {
        let lbl = b.trim_end_matches(']').trim().trim_matches('"');
        (a.trim().to_owned(), lbl.to_owned())
    } else if let Some((a, b)) = s.split_once('(') {
        let lbl = b.trim_end_matches(')').trim().trim_matches('"');
        (a.trim().to_owned(), lbl.to_owned())
    } else {
        (s.to_owned(), s.to_owned())
    };
    if id.is_empty() {
        return None;
    }
    if let Some(pos) = nodes.iter().position(|(k, _)| k == &id) {
        if nodes[pos].1 == id && label != id {
            nodes[pos].1 = label;
        }
        return Some(pos);
    }
    let idx = nodes.len();
    nodes.push((id, label));
    Some(idx)
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_owned();
    }
    let p: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{p}…")
}

/// Reactive inline SVG for Cedar Policy Gatekeeper Console.
pub fn render_cedar_shield_svg() -> &'static str {
    r#"<svg class="cedar-shield-svg" viewBox="0 0 380 108" width="380" height="108" role="img" aria-label="Cedar Policy Gatekeeper shield state">
  <rect class="cs-box" x="10" y="30" width="96" height="48" rx="10"/>
  <text x="58" y="51" text-anchor="middle" class="topo-title">srx-agent</text>
  <text x="58" y="67" text-anchor="middle" class="topo-sub">Tool Request</text>
  <line class="cs-beam" pathLength="100" x1="106" y1="54" x2="162" y2="54" stroke-width="2.5"/>
  <path class="cs-shield" d="M190 16 L222 28 V54 C222 72 208 86 190 93 C172 86 158 72 158 54 V28 Z"/>
  <text x="190" y="58" text-anchor="middle" class="topo-title">GATE</text>
  <line class="cs-out" pathLength="100" x1="222" y1="54" x2="274" y2="54" stroke-width="2.5"/>
  <rect class="cs-box" x="274" y="30" width="96" height="48" rx="10"/>
  <text x="322" y="51" text-anchor="middle" class="topo-title">Host / Net</text>
  <text x="322" y="67" text-anchor="middle" class="topo-sub">Fail-Closed</text>
  <line class="cs-audit" pathLength="100" x1="190" y1="93" x2="190" y2="106" stroke-width="2"/>
</svg>"#
}

/// Reactive inline SVG concentric rings for Trishula 3-Axis Containment Deck.
pub fn render_trishula_rings_svg() -> &'static str {
    r#"<svg class="trishula-svg" viewBox="0 0 260 260" width="260" height="260" role="img" aria-label="Trishula concentric containment rings">
  <circle class="tr-egress" cx="130" cy="130" r="108" fill="none" stroke-width="4" pathLength="100"/>
  <circle class="tr-sandbox" cx="130" cy="130" r="76" fill="none" stroke-width="4" pathLength="100"/>
  <circle class="tr-autonomy" cx="130" cy="130" r="42" fill="none" stroke-width="3.5" pathLength="100"/>
  <circle class="tr-core" cx="130" cy="130" r="14"/>
  <text x="130" y="16" text-anchor="middle" class="topo-badge">EGRESS</text>
  <text x="130" y="48" text-anchor="middle" class="topo-badge">SANDBOX</text>
  <text x="130" y="135" text-anchor="middle" class="tr-core-lbl">AGENT</text>
</svg>"#
}

/// Reactive inline SVG commit DAG for CAS Time-Travel `/undo` Console.
pub fn render_cas_dag_svg() -> &'static str {
    r#"<svg class="dag-svg" viewBox="0 0 640 130" width="640" height="130" role="img" aria-label="CAS HolisticCheckpoint DAG timeline">
  <line class="dag-edge" x1="70" y1="54" x2="190" y2="54" stroke-width="2.5"/>
  <line class="dag-edge" x1="190" y1="54" x2="320" y2="54" stroke-width="2.5"/>
  <line class="dag-edge dag-edge-undo" x1="320" y1="54" x2="450" y2="54" stroke-width="2.5"/>
  <path class="dag-edge dag-edge-branch" d="M190 54 C240 54, 250 102, 320 102 L560 102" fill="none" stroke-width="2.2"/>
  <g class="dag-node dag-c0"><circle cx="70" cy="54" r="15"/><text x="70" y="59" text-anchor="middle">C0</text><text x="70" y="84" text-anchor="middle" class="topo-sub">Human</text></g>
  <g class="dag-node dag-c1"><circle cx="190" cy="54" r="15"/><text x="190" y="59" text-anchor="middle">C1</text><text x="190" y="84" text-anchor="middle" class="topo-sub">Clean</text></g>
  <g class="dag-node dag-c2"><circle cx="320" cy="54" r="15"/><text x="320" y="59" text-anchor="middle">C2</text><text x="320" y="84" text-anchor="middle" class="topo-sub">Rogue</text></g>
  <g class="dag-node dag-c3"><circle cx="450" cy="54" r="15"/><text x="450" y="59" text-anchor="middle">C3</text><text x="450" y="84" text-anchor="middle" class="topo-sub">/undo</text></g>
  <g class="dag-node dag-b1"><circle cx="560" cy="102" r="15"/><text x="560" y="107" text-anchor="middle">B1</text><text x="560" y="126" text-anchor="middle" class="topo-sub">Branch</text></g>
</svg>"#
}
