//! Offline self-contained HTML contact sheet generator for the Sharbh icon system.

use crate::file_icons::{FILE_ICON_SPECS, total_file_vector_bytes};
use crate::ir::{IconStyle, OpticalSize, render_svg};
use crate::nerd_vectors::{NERD_V3_COMPAT_VECTORS, unique_nerd_vector_bytes};
use crate::trinity_vectors::{
    SHARBH_PUA_END, SHARBH_PUA_START, TRINITY_VECTORS, total_trinity_vector_bytes,
};
use crate::ui_icons::{UI_ICON_SPECS, total_ui_vector_bytes};
use std::fmt::Write as _;

/// Generates an interactive offline HTML contact sheet for all `55` Trinity icons,
/// `158` ADE UI Chrome icons, `100` File/Folder icons, and a summary of the `421` unified
/// Nerd v3 compatibility glyphs.
#[must_use]
pub fn render_icon_preview_html() -> String {
    let trinity_bytes = total_trinity_vector_bytes();
    let ui_bytes = total_ui_vector_bytes();
    let file_bytes = total_file_vector_bytes();
    let nerd_unique_bytes = unique_nerd_vector_bytes();
    let semantic_total = TRINITY_VECTORS.len() + UI_ICON_SPECS.len() + FILE_ICON_SPECS.len();
    let total_entries = semantic_total + NERD_V3_COMPAT_VECTORS.len();
    let mut out = String::with_capacity(420 * 1024);

    out.push_str(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Sharbh Clean-Room Apache-2.0 Icon System — Contact Sheet</title>
<style>
@font-face { font-family: 'Sharbh Symbols Nerd Font'; src: url('../fonts/SharbhSymbolsNerdFont-Regular.ttf') format('truetype'); font-weight: 400; font-style: normal; }
:root { --bg: #0D1117; --surface: #161D29; --card: #070A0F; --fg: #F8FAFC; --muted: #94A3B8; --border: #30363D; --accent: #FDE68A; --glyph: #38BDF8; --pua: #FDE68A; --btn-active-bg: #EA580C; --btn-active-fg: #FFFFFF; }
html[data-theme="light"] { --bg: #FFFFFF; --surface: #F6F8FA; --card: #FFFFFF; --fg: #0F172A; --muted: #475569; --border: #D0D7DE; --accent: #C2410C; --glyph: #0369A1; --pua: #92400E; --btn-active-bg: #C2410C; --btn-active-fg: #FFFFFF; }
* { box-sizing: border-box; }
body { background: var(--bg); color: var(--fg); margin: 0; padding: 28px; font-family: system-ui, -apple-system, sans-serif; line-height: 1.45; }
h1, h2 { margin: 0 0 10px; color: var(--accent); }
.meta { font-size: 13px; color: var(--muted); margin: 0 0 14px; }
.toolbar { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; background: var(--surface); border: 1px solid var(--border); border-radius: 10px; padding: 12px 14px; margin-bottom: 22px; }
.toolbar input, .toolbar select, .toolbar button { background: var(--card); color: var(--fg); border: 1px solid var(--border); border-radius: 6px; padding: 7px 10px; font-size: 13px; font-family: inherit; cursor: pointer; }
.toolbar input { flex: 1 1 260px; min-width: 200px; cursor: text; }
.toolbar .tab.active { background: var(--btn-active-bg); color: var(--btn-active-fg); border-color: var(--btn-active-bg); font-weight: 600; }
.toolbar .count { margin-left: auto; font-family: ui-monospace, monospace; font-size: 12px; color: var(--muted); }
section { background: var(--surface); border: 1px solid var(--border); border-radius: 10px; padding: 18px; margin-bottom: 22px; }
.hidden { display: none !important; }
.themes { display: grid; grid-template-columns: repeat(auto-fit, minmax(185px, 1fr)); gap: 12px; }
.swatch { border-radius: 8px; padding: 14px; border: 1px solid #30363D; display: flex; flex-direction: column; gap: 10px; }
.swatch-row { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
.t-dark { background: #0D1117; color: #F8FAFC; }
.t-light { background: #F8FAFC; color: #0F172A; }
.t-hcd { background: #000000; color: #FFFFFF; border-color: #FFFFFF; }
.t-hcl { background: #FFFFFF; color: #000000; border-color: #000000; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 10px; }
.card { background: var(--card); border: 1px solid var(--border); border-radius: 8px; padding: 12px; display: flex; flex-direction: column; gap: 8px; }
.card-head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
.card-id { font-weight: 600; font-size: 13px; color: var(--fg); }
.card-meta { font-family: ui-monospace, monospace; font-size: 11px; color: var(--muted); }
.row { display: flex; align-items: center; gap: 12px; color: var(--glyph); flex-wrap: wrap; }
.cell { display: flex; flex-direction: column; align-items: center; gap: 2px; }
.cell-lbl { font-size: 10px; color: var(--muted); font-family: ui-monospace, monospace; }
.pua { font-family: 'Sharbh Symbols Nerd Font', sans-serif; font-size: 24px; line-height: 1; color: var(--pua); min-width: 28px; text-align: center; }
</style>
</head>
<body>
<h1>Sharbh Clean-Room Apache-2.0 Icon System — Contact Sheet</h1>
"#,
    );

    let _ = writeln!(
        out,
        "<p class=\"meta\">Apache-2.0 · Zero-dependency packed 0.25 px vector IR · {} total entries · {} Trinity ({} B, U+{:04X}..=U+{:04X}) · {} UI Chrome ({} B) · {} File/Folder ({} B) · {} Nerd v3 ({} unique B)</p>",
        total_entries,
        TRINITY_VECTORS.len(),
        trinity_bytes,
        SHARBH_PUA_START,
        SHARBH_PUA_END,
        UI_ICON_SPECS.len(),
        ui_bytes,
        FILE_ICON_SPECS.len(),
        file_bytes,
        NERD_V3_COMPAT_VECTORS.len(),
        nerd_unique_bytes
    );

    let _ = writeln!(
        out,
        r#"<div class="toolbar">
<input id="q" type="search" placeholder="Filter {semantic_total} semantic icons by ID, PUA, or tint..." aria-label="Filter icons">
<button class="tab active" type="button" data-cat="all">All ({semantic_total})</button>
<button class="tab" type="button" data-cat="trinity">Trinity ({})</button>
<button class="tab" type="button" data-cat="ui">UI ({})</button>
<button class="tab" type="button" data-cat="file">File ({})</button>
<select id="sz" aria-label="Optical size">
<option value="all" selected>All sizes</option>
<option value="16px">16px</option>
<option value="20px">20px</option>
<option value="24px">24px</option>
<option value="48px TV">48px TV</option>
<option value="fill">fill</option>
</select>
<button id="th" type="button">Light Theme</button>
<span id="cnt" class="count">Showing {semantic_total} / {semantic_total} semantic icons</span>
</div>"#,
        TRINITY_VECTORS.len(),
        UI_ICON_SPECS.len(),
        FILE_ICON_SPECS.len()
    );

    // 1. 4-theme surface strip showing key Trinity + UI Chrome icons
    out.push_str(
        "<section>\n<h2>1. Surface Contrast Strip (Dark / Light / HC-Dark / HC-Light)</h2>\n<div class=\"themes\">\n",
    );
    let sample_trinity = [
        "sharbh-mark",
        "sharbh-checkpoint",
        "agent-completed",
        "context-tainted",
        "task-todo",
        "shulni-lang",
        "prangri-gui",
    ];
    let sample_ui = [
        "git-branch",
        "terminal",
        "search",
        "lock",
        "bug",
        "settings",
    ];
    for (cls, label) in [
        ("t-dark", "Dark (#0D1117)"),
        ("t-light", "Light (#F8FAFC)"),
        ("t-hcd", "High Contrast Dark (#000000)"),
        ("t-hcl", "High Contrast Light (#FFFFFF)"),
    ] {
        let _ = writeln!(
            out,
            "<div class=\"swatch {cls}\"><strong>{label}</strong><div class=\"swatch-row\">"
        );
        for sample_id in sample_trinity {
            if let Some(&(_, _, bytes)) = TRINITY_VECTORS.iter().find(|&&(_, n, _)| n == sample_id)
            {
                out.push_str(&render_svg(bytes, OpticalSize::Size24, IconStyle::Outline));
            }
        }
        for sample_id in sample_ui {
            if let Some(spec) = UI_ICON_SPECS.iter().find(|s| s.id == sample_id) {
                out.push_str(&render_svg(
                    spec.vector,
                    OpticalSize::Size24,
                    IconStyle::Outline,
                ));
            }
        }
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 2. Frozen 55 Trinity icons
    out.push_str(
        "<section data-sec=\"trinity\">\n<h2>2. Sharbh Trinity Core (55 icons · U+E900..=U+E936)</h2>\n<div class=\"grid\">\n",
    );
    for &(cp, id, bytes) in TRINITY_VECTORS {
        let q = format!("{} u+{cp:04x} trinity", id.to_ascii_lowercase());
        let _ = writeln!(
            out,
            "<div class=\"card\" data-set=\"trinity\" data-q=\"{q}\"><div class=\"card-head\"><span class=\"card-id\">{id}</span><span class=\"card-meta\">U+{cp:04X} · {} B</span></div><div class=\"row\">",
            bytes.len()
        );
        for size in OpticalSize::ALL {
            let lbl = size.label();
            let _ = write!(
                out,
                "<div class=\"cell\" data-sz=\"{lbl}\">{}<span class=\"cell-lbl\">{lbl}</span></div>",
                render_svg(bytes, size, IconStyle::Outline),
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\" data-sz=\"fill\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(bytes, OpticalSize::Size24, IconStyle::Filled)
        );
        let _ = write!(
            out,
            "<div class=\"cell\" data-sz=\"pua\"><span class=\"pua\">&#x{cp:X};</span><span class=\"cell-lbl\">pua</span></div>"
        );
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 3. 158 ADE UI Chrome icons
    out.push_str(
        "<section data-sec=\"ui\">\n<h2>3. ADE UI Chrome Icons (158 icons · Outline / Filled / OpticalSize)</h2>\n<div class=\"grid\">\n",
    );
    for spec in UI_ICON_SPECS {
        let pua_meta = match spec.pua_codepoint {
            Some(cp) => format!("U+{cp:04X} · "),
            None => String::new(),
        };
        let pua_q = match spec.pua_codepoint {
            Some(cp) => format!(" u+{cp:04x}"),
            None => String::new(),
        };
        let q = format!("{} ui{pua_q}", spec.id.to_ascii_lowercase());
        let _ = writeln!(
            out,
            "<div class=\"card\" data-set=\"ui\" data-q=\"{q}\"><div class=\"card-head\"><span class=\"card-id\">{}</span><span class=\"card-meta\">{pua_meta}{} B</span></div><div class=\"row\">",
            spec.id,
            spec.vector.len()
        );
        for size in OpticalSize::ALL {
            let lbl = size.label();
            let _ = write!(
                out,
                "<div class=\"cell\" data-sz=\"{lbl}\">{}<span class=\"cell-lbl\">{lbl}</span></div>",
                render_svg(spec.vector, size, IconStyle::Outline),
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\" data-sz=\"fill\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(spec.vector, OpticalSize::Size24, IconStyle::Filled)
        );
        if let Some(cp) = spec.pua_codepoint {
            let _ = write!(
                out,
                "<div class=\"cell\" data-sz=\"pua\"><span class=\"pua\">&#x{cp:X};</span><span class=\"cell-lbl\">pua</span></div>"
            );
        }
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 4. 100 Clean-room File & Folder icons
    out.push_str(
        "<section data-sec=\"file\">\n<h2>4. File and Folder Icons (100 icons · Non-Alarm SyntaxTokens Tinting)</h2>\n<div class=\"grid\">\n",
    );
    for spec in FILE_ICON_SPECS {
        let tint_dbg = format!("{:?}", spec.tint);
        let q = format!(
            "{} {} file",
            spec.id.to_ascii_lowercase(),
            tint_dbg.to_ascii_lowercase()
        );
        let _ = writeln!(
            out,
            "<div class=\"card\" data-set=\"file\" data-q=\"{q}\"><div class=\"card-head\"><span class=\"card-id\">{}</span><span class=\"card-meta\">{tint_dbg} · {} B</span></div><div class=\"row\">",
            spec.id,
            spec.vector.len()
        );
        for size in OpticalSize::ALL {
            let lbl = size.label();
            let _ = write!(
                out,
                "<div class=\"cell\" data-sz=\"{lbl}\">{}<span class=\"cell-lbl\">{lbl}</span></div>",
                render_svg(spec.vector, size, IconStyle::Outline),
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\" data-sz=\"fill\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(spec.vector, OpticalSize::Size24, IconStyle::Filled)
        );
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 5. Unified Nerd v3 summary
    let _ = writeln!(
        out,
        "<section>\n<h2>5. Unified Nerd Font v3 Compatibility Pool</h2>\n<p class=\"meta\">All {} clean-room Apache-2.0 Nerd v3 glyphs are compiled directly from shared deduplicated IR (<code>{}</code> unique bytes across Seti-UI, Devicons, Octicons, Font Awesome, Codicons, Weather, Pomicons, Font Logos, and Material Design ranges). Zero SVG string parsing remains in <code>srx-font/src/nerd.rs</code>.</p>\n</section>",
        NERD_V3_COMPAT_VECTORS.len(),
        nerd_unique_bytes
    );

    out.push_str(
        r#"<script>
(() => {
  const q = document.getElementById('q');
  const sz = document.getElementById('sz');
  const th = document.getElementById('th');
  const cnt = document.getElementById('cnt');
  const tabs = Array.from(document.querySelectorAll('.tab'));
  const cards = Array.from(document.querySelectorAll('.card[data-set]'));
  const secs = Array.from(document.querySelectorAll('section[data-sec]'));
  const cells = Array.from(document.querySelectorAll('.cell[data-sz]'));
  let cat = 'all';
  const total = cards.length;
  function applyFilters() {
    const term = q.value.trim().toLowerCase();
    let shown = 0;
    const perSec = {};
    for (const c of cards) {
      const s = c.dataset.set;
      const ok = (cat === 'all' || s === cat) && (term === '' || c.dataset.q.includes(term));
      c.classList.toggle('hidden', !ok);
      if (ok) { shown += 1; perSec[s] = (perSec[s] || 0) + 1; }
    }
    for (const sec of secs) {
      sec.classList.toggle('hidden', !(perSec[sec.dataset.sec] > 0));
    }
    cnt.textContent = `Showing ${shown} / ${total} semantic icons`;
  }
  function applySize() {
    const v = sz.value;
    for (const cell of cells) {
      cell.classList.toggle('hidden', v !== 'all' && cell.dataset.sz !== v);
    }
  }
  q.addEventListener('input', applyFilters);
  for (const t of tabs) {
    t.addEventListener('click', () => {
      cat = t.dataset.cat;
      for (const b of tabs) { b.classList.toggle('active', b === t); }
      applyFilters();
    });
  }
  sz.addEventListener('change', applySize);
  th.addEventListener('click', () => {
    const r = document.documentElement;
    const next = r.dataset.theme === 'dark' ? 'light' : 'dark';
    r.dataset.theme = next;
    th.textContent = next === 'dark' ? 'Light Theme' : 'Dark Theme';
  });
})();
</script>
</body>
</html>
"#,
    );
    out
}
