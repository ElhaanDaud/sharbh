//! Offline self-contained HTML contact sheet generator for the Sharbh Trinity icon system.

use crate::ir::{IconStyle, OpticalSize, render_svg};
use crate::trinity_vectors::{
    SHARBH_PUA_END, SHARBH_PUA_START, TRINITY_VECTORS, total_trinity_vector_bytes,
};
use std::fmt::Write as _;

/// Generates an offline HTML contact sheet for all `55` Trinity icons across
/// `16/20/24/48 px`, Outline/Filled styles, and Dark/Light/High-Contrast themes.
#[must_use]
pub fn render_icon_preview_html() -> String {
    let total_bytes = total_trinity_vector_bytes();
    let mut out = String::with_capacity(64 * 1024);
    let _ = writeln!(
        out,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Sharbh Icon System — Phase 1 Contact Sheet</title>
<style>
@font-face {{ font-family: 'Sharbh Symbols Nerd Font'; src: url('../fonts/SharbhSymbolsNerdFont-Regular.ttf') format('truetype'); font-weight: 400; font-style: normal; }}
* {{ box-sizing: border-box; }}
body {{ background: #0D1117; color: #F8FAFC; margin: 0; padding: 28px; font-family: system-ui, -apple-system, sans-serif; line-height: 1.45; }}
h1, h2 {{ margin: 0 0 10px; color: #FDE68A; }}
.meta {{ font-size: 13px; color: #94A3B8; margin-bottom: 18px; }}
section {{ background: #161D29; border: 1px solid #30363D; border-radius: 10px; padding: 18px; margin-bottom: 22px; }}
.themes {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; }}
.swatch {{ border-radius: 8px; padding: 14px; border: 1px solid #30363D; display: flex; flex-direction: column; gap: 10px; }}
.swatch-row {{ display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }}
.t-dark {{ background: #0D1117; color: #F8FAFC; }}
.t-light {{ background: #F8FAFC; color: #0F172A; }}
.t-hcd {{ background: #000000; color: #FFFFFF; border-color: #FFFFFF; }}
.t-hcl {{ background: #FFFFFF; color: #000000; border-color: #000000; }}
.grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 10px; }}
.card {{ background: #070A0F; border: 1px solid #30363D; border-radius: 8px; padding: 12px; display: flex; flex-direction: column; gap: 8px; }}
.card-head {{ display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }}
.card-id {{ font-weight: 600; font-size: 13px; color: #F8FAFC; }}
.card-meta {{ font-family: ui-monospace, monospace; font-size: 11px; color: #94A3B8; }}
.row {{ display: flex; align-items: center; gap: 12px; color: #38BDF8; flex-wrap: wrap; }}
.cell {{ display: flex; flex-direction: column; align-items: center; gap: 2px; }}
.cell-lbl {{ font-size: 10px; color: #94A3B8; font-family: ui-monospace, monospace; }}
.pua {{ font-family: 'Sharbh Symbols Nerd Font', sans-serif; font-size: 24px; line-height: 1; color: #FDE68A; min-width: 28px; text-align: center; }}
</style>
</head>
<body>
<h1>Sharbh Icon System — Phase 1 Contact Sheet</h1>
<p class="meta">Zero-dependency packed 0.25 px vector IR · {} Trinity icons · U+{:04X}..=U+{:04X} · {} total IR bytes · Outline + Filled + PUA font parity</p>
"#,
        TRINITY_VECTORS.len(),
        SHARBH_PUA_START,
        SHARBH_PUA_END,
        total_bytes
    );

    // 1. 4-theme surface strip showing key icons across optical sizes
    out.push_str(
        "<section>\n<h2>1. Surface Contrast Strip (Dark / Light / HC-Dark / HC-Light)</h2>\n<div class=\"themes\">\n",
    );
    let sample_ids = [
        "sharbh-mark",
        "sharbh-checkpoint",
        "agent-completed",
        "context-tainted",
        "task-todo",
        "shulni-lang",
        "prangri-gui",
    ];
    for (cls, label) in [
        ("t-dark", "Dark (#0D1117)"),
        ("t-light", "Light (#F8FAFC)"),
        ("t-hcd", "High Contrast Dark (#000000)"),
        ("t-hcl", "High Contrast Light (#FFFFFF)"),
    ] {
        let _ = writeln!(out, "<div class=\"swatch {cls}\"><strong>{label}</strong><div class=\"swatch-row\">");
        for sample_id in sample_ids {
            if let Some(&(_, _, bytes)) = TRINITY_VECTORS.iter().find(|&&(_, n, _)| n == sample_id) {
                out.push_str(&render_svg(bytes, OpticalSize::Size24, IconStyle::Outline));
            }
        }
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 2. Full 55-icon matrix
    out.push_str(
        "<section>\n<h2>2. All 55 Trinity Icons (16px / 20px / 24px / 48px TV · Filled · PUA)</h2>\n<div class=\"grid\">\n",
    );
    for &(cp, id, bytes) in TRINITY_VECTORS {
        let _ = writeln!(
            out,
            "<div class=\"card\"><div class=\"card-head\"><span class=\"card-id\">{id}</span><span class=\"card-meta\">U+{cp:04X} · {} B</span></div><div class=\"row\">",
            bytes.len()
        );
        for size in OpticalSize::ALL {
            let _ = write!(
                out,
                "<div class=\"cell\">{}<span class=\"cell-lbl\">{}</span></div>",
                render_svg(bytes, size, IconStyle::Outline),
                size.label()
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(bytes, OpticalSize::Size24, IconStyle::Filled)
        );
        let _ = write!(
            out,
            "<div class=\"cell\"><span class=\"pua\">&#x{cp:X};</span><span class=\"cell-lbl\">pua</span></div>"
        );
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n</body>\n</html>\n");
    out
}
