//! Offline self-contained HTML contact sheet generator for the Sharbh icon system.

use crate::file_icons::{FILE_ICON_SPECS, total_file_vector_bytes};
use crate::ir::{IconStyle, OpticalSize, render_svg};
use crate::nerd_vectors::{NERD_V3_COMPAT_VECTORS, unique_nerd_vector_bytes};
use crate::trinity_vectors::{
    SHARBH_PUA_END, SHARBH_PUA_START, TRINITY_VECTORS, total_trinity_vector_bytes,
};
use crate::ui_icons::{UI_ICON_SPECS, total_ui_vector_bytes};
use std::fmt::Write as _;

/// Generates an offline HTML contact sheet for all `55` Trinity icons, `150` ADE UI Chrome
/// icons, `100` File/Folder icons, and a summary of the `421` unified Nerd v3 compatibility glyphs.
#[must_use]
pub fn render_icon_preview_html() -> String {
    let trinity_bytes = total_trinity_vector_bytes();
    let ui_bytes = total_ui_vector_bytes();
    let file_bytes = total_file_vector_bytes();
    let nerd_unique_bytes = unique_nerd_vector_bytes();
    let total_entries = TRINITY_VECTORS.len()
        + UI_ICON_SPECS.len()
        + FILE_ICON_SPECS.len()
        + NERD_V3_COMPAT_VECTORS.len();
    let mut out = String::with_capacity(384 * 1024);
    let _ = writeln!(
        out,
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Sharbh Icon System — Phase 3 Contact Sheet</title>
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
<h1>Sharbh Icon System — Phase 3 Contact Sheet</h1>
<p class="meta">Zero-dependency packed 0.25 px vector IR · {} total entries · {} Trinity ({} B, U+{:04X}..=U+{:04X}) · {} UI Chrome ({} B) · {} File/Folder ({} B) · {} Nerd v3 ({} unique B)</p>
"#,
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
        "<section>\n<h2>2. Sharbh Trinity Core (55 icons · U+E900..=U+E936)</h2>\n<div class=\"grid\">\n",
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
    out.push_str("</div>\n</section>\n");

    // 3. 150 ADE UI Chrome icons
    out.push_str(
        "<section>\n<h2>3. ADE UI Chrome Icons (150 icons · Outline / Filled / OpticalSize)</h2>\n<div class=\"grid\">\n",
    );
    for spec in UI_ICON_SPECS {
        let pua_meta = match spec.pua_codepoint {
            Some(cp) => format!("U+{cp:04X} · "),
            None => String::new(),
        };
        let _ = writeln!(
            out,
            "<div class=\"card\"><div class=\"card-head\"><span class=\"card-id\">{}</span><span class=\"card-meta\">{pua_meta}{} B</span></div><div class=\"row\">",
            spec.id,
            spec.vector.len()
        );
        for size in OpticalSize::ALL {
            let _ = write!(
                out,
                "<div class=\"cell\">{}<span class=\"cell-lbl\">{}</span></div>",
                render_svg(spec.vector, size, IconStyle::Outline),
                size.label()
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(spec.vector, OpticalSize::Size24, IconStyle::Filled)
        );
        if let Some(cp) = spec.pua_codepoint {
            let _ = write!(
                out,
                "<div class=\"cell\"><span class=\"pua\">&#x{cp:X};</span><span class=\"cell-lbl\">pua</span></div>"
            );
        }
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 4. 100 Clean-room File & Folder icons
    out.push_str(
        "<section>\n<h2>4. File and Folder Icons (100 icons · Non-Alarm SyntaxTokens Tinting)</h2>\n<div class=\"grid\">\n",
    );
    for spec in FILE_ICON_SPECS {
        let _ = writeln!(
            out,
            "<div class=\"card\"><div class=\"card-head\"><span class=\"card-id\">{}</span><span class=\"card-meta\">{:?} · {} B</span></div><div class=\"row\">",
            spec.id,
            spec.tint,
            spec.vector.len()
        );
        for size in OpticalSize::ALL {
            let _ = write!(
                out,
                "<div class=\"cell\">{}<span class=\"cell-lbl\">{}</span></div>",
                render_svg(spec.vector, size, IconStyle::Outline),
                size.label()
            );
        }
        let _ = write!(
            out,
            "<div class=\"cell\">{}<span class=\"cell-lbl\">fill</span></div>",
            render_svg(spec.vector, OpticalSize::Size24, IconStyle::Filled)
        );
        out.push_str("</div></div>\n");
    }
    out.push_str("</div>\n</section>\n");

    // 5. Unified Nerd v3 summary
    let _ = writeln!(
        out,
        "<section>\n<h2>5. Unified Nerd Font v3 Compatibility Pool</h2>\n<p class=\"meta\">All {} clean-room Nerd v3 glyphs are compiled directly from shared deduplicated IR (<code>{}</code> unique bytes across Seti-UI, Devicons, Octicons, Font Awesome, Codicons, Weather, Pomicons, Font Logos, and Material Design ranges). Zero SVG string parsing remains in <code>srx-font/src/nerd.rs</code>.</p>\n</section>\n</body>\n</html>\n",
        NERD_V3_COMPAT_VECTORS.len(),
        nerd_unique_bytes
    );
    out
}
