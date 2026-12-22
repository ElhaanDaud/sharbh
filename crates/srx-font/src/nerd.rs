//! Clean-room MIT Nerd Font v3 and Sharbh Trinity (`U+E900..=U+E936`) PUA icon catalog.
//!
//! Every glyph is original first-party Sharbh geometric vector art on a 24x24 grid.
//! Zero code, outlines, or templates are copied from proprietary or copyleft icon sets.

use crate::latin::{FontWeight, GeneratedGlyph};
use crate::outline::{ASCENDER, DESCENDER, GlyphOutline, MONO_ADVANCE};
use crate::svg::{IconWidthMode, compile_svg_icon};

/// Start of the dedicated Sharbh Trinity Private Use Area block.
pub const SHARBH_PUA_START: u32 = 0xE900;
/// End (inclusive) of the dedicated Sharbh Trinity Private Use Area block (55 glyphs).
pub const SHARBH_PUA_END: u32 = 0xE936;

/// Canonical Sharbh Trinity PUA glyph definitions matching `crates/srx-icons` 1:1.
pub const SHARBH_PUA_SPECS: &[(u32, &str, &str)] = &[
    (
        0xE900,
        "sharbh-mark",
        r#"<path d="M12 2v20"/><path d="M6 5c0 4 2.5 7 6 7s6-3 6-7"/><path d="M3 10l5 4M21 10l-5 4"/><path d="M9 19h6"/><circle cx="12" cy="4" r="1.5"/>"#,
    ),
    (
        0xE901,
        "sharbh-mono",
        r#"<path d="M12 3v18"/><path d="M7 6c0 3.5 2 6 5 6s5-2.5 5-6"/><path d="M8.5 18h7"/>"#,
    ),
    (
        0xE902,
        "sharbh-trishula",
        r#"<path d="M12 3v18"/><path d="M7 5c0 4 2 6 5 6s5-2 5-6"/><path d="M9 17h6"/>"#,
    ),
    (
        0xE903,
        "sharbh-change-id",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v5M12 16v5"/>"#,
    ),
    (
        0xE904,
        "sharbh-checkpoint",
        r#"<rect x="4" y="5" width="16" height="14"/><path d="M4 10h16M9 14l2 2 4-4"/>"#,
    ),
    (
        0xE905,
        "sharbh-oracle",
        r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/><path d="M4 4l16 16"/>"#,
    ),
    (
        0xE906,
        "sharbh-egress-lattice",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M4 12h16M12 4v16"/>"#,
    ),
    (
        0xE907,
        "sharbh-ste-lint",
        r#"<path d="M6 4h9l3 3v13H6z"/><path d="M9 12h6M9 16l1.5 1.5L14 14"/>"#,
    ),
    (
        0xE908,
        "sharbh-lease",
        r#"<circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3M21 12v2"/>"#,
    ),
    (0xE909, "agent-idle", r#"<circle cx="12" cy="12" r="8"/>"#),
    (
        0xE90A,
        "agent-thinking",
        r#"<path d="M12 3l2.2 6.8L21 12l-6.8 2.2L12 21l-2.2-6.8L3 12l6.8-2.2z"/>"#,
    ),
    (
        0xE90B,
        "agent-running-tool",
        r#"<path d="M21 12a9 9 0 1 1-6.2-8.56"/>"#,
    ),
    (
        0xE90C,
        "agent-awaiting-approval",
        r#"<path d="M8 13V6a1.5 1.5 0 0 1 3 0v5m0-6a1.5 1.5 0 0 1 3 0v6m0-4a1.5 1.5 0 0 1 3 0v7a6 6 0 0 1-12 0v-3"/>"#,
    ),
    (
        0xE90D,
        "agent-blocked",
        r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8z"/><path d="M9 9l6 6M15 9l-6 6"/>"#,
    ),
    (
        0xE90E,
        "agent-completed",
        r#"<circle cx="12" cy="12" r="9"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xE90F,
        "agent-crashed",
        r#"<path d="M9 17v3h6v-3M6 12a6 6 0 1 1 12 0c0 2.5-1.5 4-3 5H9c-1.5-1-3-2.5-3-5z"/><circle cx="9.5" cy="11.5" r="1"/><circle cx="14.5" cy="11.5" r="1"/>"#,
    ),
    (
        0xE910,
        "autonomy-manual",
        r#"<circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/>"#,
    ),
    (
        0xE911,
        "autonomy-pair",
        r#"<circle cx="9" cy="8" r="3"/><path d="M3 19a6 6 0 0 1 12 0"/><circle cx="17" cy="9" r="2.5"/><path d="M16 14a5 5 0 0 1 5 5"/>"#,
    ),
    (
        0xE912,
        "autonomy-wave",
        r#"<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5M3 17l9 5 9-5"/>"#,
    ),
    (
        0xE913,
        "autonomy-dark-factory",
        r#"<path d="M3 20V10l6 4v-4l6 4V6h6v14z"/>"#,
    ),
    (
        0xE914,
        "sandbox-tier1",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-4.5"/>"#,
    ),
    (
        0xE915,
        "sandbox-tier2",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#,
    ),
    (
        0xE916,
        "sandbox-tier3",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M12 8v5M12 16h.01"/>"#,
    ),
    (
        0xE917,
        "egress-airgap",
        r#"<path d="M3 3l18 18"/><path d="M5 12a10 10 0 0 1 6-3M15.5 9.8a10 10 0 0 1 3.5 2.2M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19" r=".8"/>"#,
    ),
    (
        0xE918,
        "egress-lan",
        r#"<rect x="9" y="3" width="6" height="5"/><rect x="3" y="16" width="6" height="5"/><rect x="15" y="16" width="6" height="5"/><path d="M12 8v4M6 16v-4h12v4"/>"#,
    ),
    (
        0xE919,
        "egress-internet",
        r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>"#,
    ),
    (
        0xE91A,
        "context-tainted",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#,
    ),
    (0xE91B, "verify-pass", r#"<path d="M4 12l5 5 11-11"/>"#),
    (0xE91C, "verify-fail", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
    (
        0xE91D,
        "verify-unknown",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 0 1 5 .5c0 2-2.5 2.5-2.5 4M12 17h.01"/>"#,
    ),
    (
        0xE91E,
        "verify-timeout",
        r#"<circle cx="11" cy="12" r="8"/><path d="M11 8v4l3 2M20 8v5M20 16h.01"/>"#,
    ),
    (
        0xE91F,
        "verify-resource-exhausted",
        r#"<path d="M4 16a8 8 0 1 1 16 0"/><path d="M12 14l4-4"/>"#,
    ),
    (
        0xE920,
        "verify-cancelled",
        r#"<circle cx="12" cy="12" r="9"/><path d="M5.6 5.6l12.8 12.8"/>"#,
    ),
    (
        0xE921,
        "verify-skipped",
        r#"<circle cx="12" cy="12" r="9"/><path d="M8 12h8"/>"#,
    ),
    (0xE922, "verify-not-applicable", r#"<path d="M18 5L6 19"/>"#),
    (
        0xE923,
        "breaker-open",
        r#"<path d="M3 3l18 18"/><path d="M13 3l-4 7h4l-2 11 5-8h-3"/>"#,
    ),
    (
        0xE924,
        "non-reversible",
        r#"<path d="M12 3c2 4 6 6 6 11a6 6 0 0 1-12 0c0-3 2-5 3-7 0 2 1 3 2 3 0-3 1-5 1-7z"/>"#,
    ),
    (
        0xE925,
        "voice-off",
        r#"<path d="M3 3l18 18"/><rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#,
    ),
    (
        0xE926,
        "voice-vad-standby",
        r#"<path d="M6 10a6 6 0 0 1 12 0c0 5-4 6-4 9a2 2 0 0 1-4 0"/><path d="M10 10a2 2 0 0 1 4 0"/>"#,
    ),
    (
        0xE927,
        "voice-waking-model",
        r#"<path d="M21 12a9 9 0 1 1-6.2-8.56"/>"#,
    ),
    (
        0xE928,
        "voice-mic-live",
        r#"<rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#,
    ),
    (
        0xE929,
        "live-av-collab",
        r#"<rect x="3" y="6" width="13" height="12"/><path d="M16 10l5-3v10l-5-3z"/>"#,
    ),
    (
        0xE92A,
        "cluster-burst",
        r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16"/><path d="M12 12v8M9 15l3-3 3 3"/>"#,
    ),
    (
        0xE92B,
        "degraded-queued",
        r#"<path d="M3 3l18 18"/><path d="M7 18a4 4 0 0 1-.5-8 5.5 5.5 0 0 1 9-2.8"/>"#,
    ),
    (
        0xE92C,
        "local-full",
        r#"<rect x="3" y="13" width="18" height="7"/><path d="M5 13l2-8h10l2 8M7 16.5h.01M11 16.5h.01"/>"#,
    ),
    (
        0xE92D,
        "task-backlog",
        r#"<path d="M4 13l2-8h12l2 8v6H4z"/><path d="M4 13h5l1.5 2h3L15 13h5"/>"#,
    ),
    (0xE92E, "task-todo", r#"<circle cx="12" cy="12" r="9"/>"#),
    (
        0xE92F,
        "task-in-progress",
        r#"<path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>"#,
    ),
    (
        0xE930,
        "task-in-review",
        r#"<circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M6 8.5v7M13 6h3a2 2 0 0 1 2 2v7.5"/>"#,
    ),
    (
        0xE931,
        "task-blocked",
        r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8z"/><path d="M12 8v5M12 16h.01"/>"#,
    ),
    (
        0xE932,
        "task-done",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M8.5 12l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xE933,
        "task-cancelled",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M9 9l6 6M15 9l-6 6"/>"#,
    ),
    (
        0xE934,
        "reduced-motion-wait",
        r#"<path d="M6 3h12M6 21h12M7 3v4l5 5-5 5v4M17 3v4l-5 5 5 5v4"/>"#,
    ),
    (
        0xE935,
        "shulni-lang",
        r#"<path d="M14 3v18"/><path d="M14 11c3 0 5-2 5-6"/><path d="M11 10C8 8.8 5.8 6.8 4 4"/><path d="M11 13.8C8.5 13 6.8 11.7 5.5 10"/><path d="M11 17h6"/>"#,
    ),
    (
        0xE936,
        "prangri-gui",
        r#"<path d="M10 3v18"/><path d="M10 3L5 7v4c0 2 2 3 5 3"/><path d="M13 10C16 8.8 18.2 6.8 20 4"/><path d="M13 13.8C15.5 13 17.2 11.7 18.5 10"/><path d="M7 17h6"/>"#,
    ),
];

/// Builds all clean-room MIT Nerd Font v3 and Sharbh Trinity PUA glyphs.
#[must_use]
pub fn build_nerd_font_glyphs(weight: FontWeight, mode: IconWidthMode) -> Vec<GeneratedGlyph> {
    let mut glyphs = Vec::with_capacity(220);
    let stroke = weight.svg_stroke_px();

    // 1. Sharbh Trinity PUA block (U+E900..=U+E936, 55 glyphs)
    for &(cp, name, svg) in SHARBH_PUA_SPECS {
        glyphs.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance: mode.icon_advance(),
            outline: compile_svg_icon(svg, mode, stroke),
        });
    }

    // 2. Powerline & Powerline Extra symbols (edge-to-edge full line height)
    let pl_adv = match mode {
        IconWidthMode::Mono => MONO_ADVANCE,
        IconWidthMode::Normal => 1200,
    };
    for cp in [
        0xE0A0u32, 0xE0A1, 0xE0A2, 0xE0A3, 0xE0B0, 0xE0B1, 0xE0B2, 0xE0B3, 0xE0B4, 0xE0B5, 0xE0B6,
        0xE0B7, 0xE0B8, 0xE0B9, 0xE0BA, 0xE0BB, 0xE0BC, 0xE0BD, 0xE0BE, 0xE0BF, 0xE0C0, 0xE0C1,
        0xE0C2, 0xE0C3, 0xE0C4, 0xE0C5, 0xE0C6, 0xE0C7, 0xE0C8, 0xE0CA, 0xE0CC, 0xE0CD, 0xE0CE,
        0xE0CF, 0xE0D0, 0xE0D1, 0xE0D2, 0xE0D4, 0xE0D6, 0xE0D7,
    ] {
        let (adv, outline) = build_powerline_glyph(cp, pl_adv, mode, stroke);
        glyphs.push(GeneratedGlyph {
            name: format!("pl_{cp:04X}"),
            codepoints: vec![cp],
            advance: adv,
            outline,
        });
    }

    // 3. Nerd Font v3 compatibility icon ranges (Seti/Custom, Devicons, Codicons, FA, Octicons, MDI Astral)
    for &(cp, name, svg) in NERD_V3_COMPAT_SPECS {
        glyphs.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance: mode.icon_advance(),
            outline: compile_svg_icon(svg, mode, stroke),
        });
    }

    glyphs
}

fn build_powerline_glyph(
    cp: u32,
    pl_adv: u16,
    mode: IconWidthMode,
    stroke: f64,
) -> (u16, GlyphOutline) {
    let w = f64::from(pl_adv);
    let y0 = f64::from(DESCENDER);
    let y1 = f64::from(ASCENDER);
    let ym = (y0 + y1) * 0.5;
    let t = 96.0;
    let mut o = GlyphOutline::empty();

    match cp {
        // Branch, LN, Lock, CN
        0xE0A0 => {
            return (
                mode.icon_advance(),
                compile_svg_icon(
                    r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
                    mode,
                    stroke,
                ),
            );
        }
        0xE0A1 => {
            return (
                mode.icon_advance(),
                compile_svg_icon(r#"<path d="M4 6v12h6M13 18V6l7 12V6"/>"#, mode, stroke),
            );
        }
        0xE0A2 => {
            return (
                mode.icon_advance(),
                compile_svg_icon(
                    r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
                    mode,
                    stroke,
                ),
            );
        }
        0xE0A3 => {
            return (
                mode.icon_advance(),
                compile_svg_icon(r#"<path d="M11 6H5v12h6M13 18V6l7 12V6"/>"#, mode, stroke),
            );
        }
        // Solid right/left triangles
        0xE0B0 => o.add_polygon(&[(0.0, y0), (w, ym), (0.0, y1)], true),
        0xE0B1 => o.add_stroke_polyline(&[(0.0, y0), (w, ym), (0.0, y1)], t, false),
        0xE0B2 => o.add_polygon(&[(w, y0), (0.0, ym), (w, y1)], true),
        0xE0B3 => o.add_stroke_polyline(&[(w, y0), (0.0, ym), (w, y1)], t, false),
        // Right/left semicircles
        0xE0B4 => {
            let mut pts = vec![(0.0, y1), (0.0, y0)];
            for i in 0..=12 {
                let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (i as f64) / 12.0;
                pts.push((w * a.cos().max(0.0), ym + (y1 - ym) * a.sin()));
            }
            o.add_polygon(&pts, true);
        }
        0xE0B5 => o.add_stroke_arc(
            0.0,
            ym,
            w,
            y1 - ym,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2,
            t,
            16,
        ),
        0xE0B6 => {
            let mut pts = vec![(w, y0), (w, y1)];
            for i in 0..=12 {
                let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (i as f64) / 12.0;
                pts.push((w + w * a.cos().min(0.0), ym + (y1 - ym) * a.sin()));
            }
            o.add_polygon(&pts, true);
        }
        0xE0B7 => o.add_stroke_arc(
            w,
            ym,
            w,
            y1 - ym,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI * 1.5,
            t,
            16,
        ),
        // Diagonal triangles (lower/upper)
        0xE0B8 | 0xE0BE => o.add_polygon(&[(0.0, y0), (w, y0), (0.0, y1)], true),
        0xE0B9 | 0xE0BF => o.add_stroke_segment(0.0, y1, w, y0, t),
        0xE0BA | 0xE0BC => o.add_polygon(&[(0.0, y0), (w, y0), (w, y1)], true),
        0xE0BB | 0xE0BD => o.add_stroke_segment(0.0, y0, w, y1, t),
        // Flames / waves / pixelated dividers (clean geometric approximations)
        0xE0C0 | 0xE0C8 => {
            o.add_polygon(
                &[
                    (0.0, y0),
                    (w * 0.6, y0 + (y1 - y0) * 0.2),
                    (w * 0.35, ym),
                    (w, ym + (y1 - y0) * 0.15),
                    (w * 0.55, y1 * 0.85),
                    (0.0, y1),
                ],
                true,
            );
        }
        0xE0C1..=0xE0C3 => {
            o.add_polygon(&[(w, y0), (w * 0.35, ym), (w, y1)], true);
        }
        0xE0C4 | 0xE0C5 => {
            let step = (y1 - y0) / 6.0;
            for r in 0..6 {
                let ry = y0 + (r as f64) * step;
                let rw = if r % 2 == 0 { w } else { w * 0.55 };
                o.add_rect(0.0, ry, rw, ry + step * 0.9, true);
            }
        }
        0xE0C6 | 0xE0C7 => {
            let step = (y1 - y0) / 6.0;
            for r in 0..6 {
                let ry = y0 + (r as f64) * step;
                let lx = if r % 2 == 0 { 0.0 } else { w * 0.45 };
                o.add_rect(lx, ry, w, ry + step * 0.9, true);
            }
        }
        // Honeycomb / waveform / trapezoids / lego
        0xE0CC | 0xE0CD => {
            o.add_polygon(
                &[
                    (0.0, y0),
                    (w * 0.65, y0),
                    (w, y0 + (y1 - y0) * 0.25),
                    (w * 0.65, ym),
                    (w, y0 + (y1 - y0) * 0.75),
                    (w * 0.65, y1),
                    (0.0, y1),
                ],
                true,
            );
        }
        0xE0CE | 0xE0CF => {
            o.add_rect(0.0, y0, w, y1, true);
            o.add_rect(w * 0.25, y0 + 260.0, w * 0.75, y1 - 260.0, false);
        }
        0xE0D0 | 0xE0D1 => {
            o.add_rect(0.0, y0, w * 0.7, y1, true);
            o.add_rect(w * 0.7, y0 + 420.0, w, y1 - 420.0, true);
        }
        0xE0D2 | 0xE0D4 => o.add_polygon(&[(0.0, y0), (w * 0.7, y0), (w, y1), (0.0, y1)], true),
        0xE0D6 => o.add_polygon(&[(0.0, y0), (w, ym), (0.0, y1)], true),
        0xE0D7 => o.add_polygon(&[(w, y0), (0.0, ym), (w, y1)], true),
        _ => o.add_polygon(&[(0.0, y0), (w, ym), (0.0, y1)], true),
    }

    (pl_adv, o)
}

/// Core Nerd Font v3 PUA compatibility glyphs (original clean-room MIT vectors).
/// Spans Seti-UI, Devicons, Codicons, Font Awesome, Octicons, and Plane-15 Material Design Icons.
pub const NERD_V3_COMPAT_SPECS: &[(u32, &str, &str)] = &[
    // --- Seti-UI / Custom (U+E5FA..=U+E6B5) ---
    (0xE5FA, "custom_folder", r#"<path d="M3 7h7l2 2h9v10H3z"/>"#),
    (
        0xE5FB,
        "custom_folder_open",
        r#"<path d="M3 7h7l2 2h8v3H5l-2 7z"/><path d="M5 12h16l-2 7H3z"/>"#,
    ),
    (
        0xE5FE,
        "custom_folder_config",
        r#"<path d="M3 7h7l2 2h9v10H3z"/><circle cx="12" cy="14" r="2.2"/>"#,
    ),
    (
        0xE60B,
        "seti_default",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5"/>"#,
    ),
    (
        0xE615,
        "seti_config",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>"#,
    ),
    (
        0xE628,
        "seti_json",
        r#"<path d="M9 4C6 4 6 8 6 10s-2 2-2 2 2 0 2 2 0 6 3 6M15 4c3 0 3 4 3 6s2 2 2 2-2 0-2 2 0 6-3 6"/>"#,
    ),
    (
        0xE62B,
        "seti_rust",
        r#"<circle cx="12" cy="12" r="7"/><path d="M9 16V8h4a2.2 2.2 0 0 1 0 4.4H9M13 12.4l3 3.6"/>"#,
    ),
    (
        0xE68B,
        "seti_rust_alt",
        r#"<circle cx="12" cy="12" r="8"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/><circle cx="12" cy="12" r="3"/>"#,
    ),
    (
        0xE695,
        "seti_toml",
        r#"<path d="M8 5H5v14h3M16 5h3v14h-3M9 9h6M12 9v8"/>"#,
    ),
    (
        0xE6B2,
        "seti_lock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
    ),
    (0xE6B5, "seti_yaml", r#"<path d="M6 5l6 7 6-7M12 12v8"/>"#),
    // --- Devicons (U+E700..=U+E7C5) ---
    (
        0xE702,
        "dev_git",
        r#"<path d="M12 3l9 9-9 9-9-9z"/><circle cx="12" cy="9" r="1.5"/><circle cx="12" cy="15" r="1.5"/><path d="M12 10.5v3"/>"#,
    ),
    (
        0xE706,
        "dev_git_branch",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
    ),
    (
        0xE711,
        "dev_apple",
        r#"<path d="M12 7c3-1 6 1 6 6s-2.5 8-6 8-6-3-6-8 3-7 6-6z"/><path d="M12 7c0-2 1.5-4 4-4"/>"#,
    ),
    (
        0xE712,
        "dev_linux",
        r#"<circle cx="12" cy="8" r="4"/><path d="M6 20c0-5 2.5-8 6-8s6 3 6 8z"/>"#,
    ),
    (
        0xE718,
        "dev_nodejs",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>"#,
    ),
    (
        0xE725,
        "dev_git_alt",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="18" r="2.2"/><path d="M7 8.2v7.6M9 7h6v9"/>"#,
    ),
    (
        0xE73C,
        "dev_python",
        r#"<path d="M8 8V5h8v6H8v8h8v-3"/><circle cx="10" cy="7.5" r=".8"/><circle cx="14" cy="16.5" r=".8"/>"#,
    ),
    (
        0xE795,
        "dev_terminal",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 10l3 2.5L7 15M12 15h5"/>"#,
    ),
    (
        0xE7A8,
        "dev_rust",
        r#"<circle cx="12" cy="12" r="7"/><path d="M9 16V8h4a2.2 2.2 0 0 1 0 4.4H9M13 12.4l3 3.6"/>"#,
    ),
    (
        0xE7B0,
        "dev_docker",
        r#"<rect x="4" y="12" width="16" height="6"/><rect x="7" y="8" width="3" height="4"/><rect x="11" y="8" width="3" height="4"/><rect x="15" y="8" width="3" height="4"/>"#,
    ),
    (
        0xE7C4,
        "dev_database",
        r#"<path d="M5 7c0-2 3-3 7-3s7 1 7 3-3 3-7 3-7-1-7-3z"/><path d="M5 7v10c0 2 3 3 7 3s7-1 7-3V7"/><path d="M5 12c0 2 3 3 7 3s7-1 7-3"/>"#,
    ),
    (
        0xE7C5,
        "dev_markdown",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M6 15V9l2.5 3L11 9v6M16 9v6M14 13l2 2 2-2"/>"#,
    ),
    // --- Codicons (U+EA60..=U+EB9F) ---
    (0xEA60, "cod_add", r#"<path d="M12 5v14M5 12h14"/>"#),
    (
        0xEA68,
        "cod_git_branch",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
    ),
    (
        0xEA71,
        "cod_terminal",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 10l3 2.5L7 15M12 15h5"/>"#,
    ),
    (0xEA74, "cod_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (0xEA76, "cod_close", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
    (
        0xEA7B,
        "cod_file",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5"/>"#,
    ),
    (0xEA83, "cod_folder", r#"<path d="M3 7h7l2 2h9v10H3z"/>"#),
    (
        0xEA85,
        "cod_terminal_alt",
        r#"<path d="M5 8l5 4-5 4M12 16h7"/>"#,
    ),
    (
        0xEA87,
        "cod_error",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/>"#,
    ),
    (
        0xEA8A,
        "cod_warning",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#,
    ),
    (
        0xEA93,
        "cod_gear",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3"/>"#,
    ),
    (0xEAA4, "cod_debug", r#"<path d="M7 5l12 7-12 7z"/>"#),
    (
        0xEAD8,
        "cod_shield",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#,
    ),
    (
        0xEB22,
        "cod_diff",
        r#"<path d="M7 4v8M3 8h8M13 16h8M5 20h14"/>"#,
    ),
    (
        0xEB51,
        "cod_search",
        r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"#,
    ),
    (
        0xEB9F,
        "cod_sparkle",
        r#"<path d="M12 3l2 6.5L21 12l-7 2.5L12 21l-2-6.5L3 12l7-2.5z"/>"#,
    ),
    // --- Font Awesome (U+F000..=U+F2E0) ---
    (
        0xF002,
        "fa_search",
        r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"#,
    ),
    (0xF00C, "fa_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (0xF00D, "fa_times", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
    (
        0xF013,
        "fa_cog",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1"/>"#,
    ),
    (
        0xF015,
        "fa_home",
        r#"<path d="M3 11l9-7 9 7"/><path d="M6 10v10h12V10"/>"#,
    ),
    (
        0xF017,
        "fa_clock",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
    ),
    (
        0xF023,
        "fa_lock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
    ),
    (
        0xF058,
        "fa_check_circle",
        r#"<circle cx="12" cy="12" r="9"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xF05A,
        "fa_info_circle",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7h.01"/>"#,
    ),
    (
        0xF06A,
        "fa_exclamation_circle",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v6M12 17h.01"/>"#,
    ),
    (
        0xF071,
        "fa_warning",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#,
    ),
    (0xF07B, "fa_folder", r#"<path d="M3 7h7l2 2h9v10H3z"/>"#),
    (
        0xF07C,
        "fa_folder_open",
        r#"<path d="M3 7h7l2 2h8v3H5l-2 7z"/><path d="M5 12h16l-2 7H3z"/>"#,
    ),
    (
        0xF09B,
        "fa_github",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 19v-3c-2 .5-3-1-3-1M15 19v-3c0-1-.5-2-1-2 2-.3 4-1 4-4 0-1-.5-2-1-2.5.1-.5.4-1.5-.1-2.5-1 0-2 .5-3 1.2a8 8 0 0 0-4 0C8 5.5 7 5 6 5c-.5 1-.2 2-.1 2.5-.5.5-1 1.5-1 2.5 0 3 2 3.7 4 4"/>"#,
    ),
    (
        0xF0C2,
        "fa_cloud",
        r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16H7z"/>"#,
    ),
    (
        0xF0E7,
        "fa_bolt",
        r#"<path d="M13 3l-6 9h5l-2 9 7-10h-5z"/>"#,
    ),
    (
        0xF11C,
        "fa_keyboard",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M6 10h1M10 10h1M14 10h1M18 10h1M7 14h10"/>"#,
    ),
    (0xF120, "fa_terminal", r#"<path d="M5 8l5 4-5 4M12 16h7"/>"#),
    (
        0xF121,
        "fa_code",
        r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5M13 5l-2 14"/>"#,
    ),
    (
        0xF126,
        "fa_code_branch",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
    ),
    (
        0xF130,
        "fa_microphone",
        r#"<rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#,
    ),
    (
        0xF131,
        "fa_microphone_slash",
        r#"<path d="M3 3l18 18"/><rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#,
    ),
    (
        0xF132,
        "fa_shield",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#,
    ),
    (
        0xF15B,
        "fa_file",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5"/>"#,
    ),
    (
        0xF179,
        "fa_apple",
        r#"<path d="M12 7c3-1 6 1 6 6s-2.5 8-6 8-6-3-6-8 3-7 6-6z"/><path d="M12 7c0-2 1.5-4 4-4"/>"#,
    ),
    (
        0xF17A,
        "fa_windows",
        r#"<path d="M4 6l7-1v6H4zM13 5l7-1v7h-7zM4 13h7v6l-7-1zM13 13h7v7l-7-1z"/>"#,
    ),
    (
        0xF17C,
        "fa_linux",
        r#"<circle cx="12" cy="8" r="4"/><path d="M6 20c0-5 2.5-8 6-8s6 3 6 8z"/>"#,
    ),
    (
        0xF1D3,
        "fa_git",
        r#"<path d="M12 3l9 9-9 9-9-9z"/><circle cx="12" cy="12" r="2"/>"#,
    ),
    (
        0xF233,
        "fa_server",
        r#"<rect x="3" y="4" width="18" height="6"/><rect x="3" y="14" width="18" height="6"/><path d="M7 7h.01M7 17h.01"/>"#,
    ),
    // --- Octicons (U+F400..=U+F532) ---
    (
        0xF401,
        "oct_alert",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#,
    ),
    (
        0xF407,
        "oct_git_merge",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="18" r="2.2"/><path d="M7 8.2v7.6M7 10c0 5 10 1 10 5.8"/>"#,
    ),
    (
        0xF408,
        "oct_git_pull_request",
        r#"<circle cx="6" cy="6" r="2.2"/><circle cx="6" cy="18" r="2.2"/><circle cx="18" cy="18" r="2.2"/><path d="M6 8.2v7.6M13 6h3a2 2 0 0 1 2 2v7.8"/>"#,
    ),
    (
        0xF417,
        "oct_git_commit",
        r#"<circle cx="12" cy="12" r="3.5"/><path d="M3 12h5.5M15.5 12H21"/>"#,
    ),
    (
        0xF418,
        "oct_git_branch",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
    ),
    (
        0xF422,
        "oct_search",
        r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"#,
    ),
    (0xF42E, "oct_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (
        0xF456,
        "oct_shield",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#,
    ),
    (
        0xF489,
        "oct_terminal",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 10l3 2.5L7 15M12 15h5"/>"#,
    ),
    (
        0xF49C,
        "oct_verified",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-4.5"/>"#,
    ),
    (
        0xF4A5,
        "oct_file",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5"/>"#,
    ),
    (
        0xF4A7,
        "oct_repo",
        r#"<path d="M5 4h14v16H7a2 2 0 0 1-2-2z"/><path d="M5 16h14M9 8h6"/>"#,
    ),
    (0xF4B7, "oct_x", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
    (
        0xF4C5,
        "oct_cpu",
        r#"<rect x="7" y="7" width="10" height="10"/><path d="M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4"/>"#,
    ),
    (
        0xF532,
        "oct_lock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
    ),
    // --- Material Design Icons (Plane 15 Astral PUA, cmap Format 12) ---
    (
        0xF0026,
        "md_alert",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#,
    ),
    (
        0xF0159,
        "md_close_circle",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/>"#,
    ),
    (
        0xF018D,
        "md_console",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 10l3 2.5L7 15M12 15h5"/>"#,
    ),
    (
        0xF01B2,
        "md_database",
        r#"<path d="M5 7c0-2 3-3 7-3s7 1 7 3-3 3-7 3-7-1-7-3z"/><path d="M5 7v10c0 2 3 3 7 3s7-1 7-3V7"/>"#,
    ),
    (
        0xF01DA,
        "md_docker",
        r#"<rect x="4" y="12" width="16" height="6"/><rect x="7" y="8" width="3" height="4"/><rect x="11" y="8" width="3" height="4"/>"#,
    ),
    (
        0xF0214,
        "md_file",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M14 3v5h5"/>"#,
    ),
    (0xF024B, "md_folder", r#"<path d="M3 7h7l2 2h9v10H3z"/>"#),
    (
        0xF02A2,
        "md_git",
        r#"<path d="M12 3l9 9-9 9-9-9z"/><circle cx="12" cy="12" r="2"/>"#,
    ),
    (
        0xF02DC,
        "md_home",
        r#"<path d="M3 11l9-7 9 7"/><path d="M6 10v10h12V10"/>"#,
    ),
    (
        0xF0320,
        "md_language_python",
        r#"<path d="M8 8V5h8v6H8v8h8v-3"/>"#,
    ),
    (
        0xF033E,
        "md_lock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
    ),
    (
        0xF0349,
        "md_magnify",
        r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"#,
    ),
    (
        0xF0354,
        "md_markdown",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M6 15V9l2.5 3L11 9v6M16 9v6"/>"#,
    ),
    (
        0xF036C,
        "md_microphone",
        r#"<rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#,
    ),
    (
        0xF036D,
        "md_microphone_off",
        r#"<path d="M3 3l18 18"/><rect x="9" y="3" width="6" height="10"/><path d="M6 11a6 6 0 0 0 12 0"/>"#,
    ),
    (
        0xF0399,
        "md_network",
        r#"<rect x="9" y="3" width="6" height="5"/><rect x="3" y="16" width="6" height="5"/><rect x="15" y="16" width="6" height="5"/><path d="M12 8v4M6 16v-4h12v4"/>"#,
    ),
    (
        0xF048B,
        "md_server",
        r#"<rect x="3" y="4" width="18" height="6"/><rect x="3" y="14" width="18" height="6"/>"#,
    ),
    (
        0xF0493,
        "md_cog",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3"/>"#,
    ),
    (
        0xF0498,
        "md_shield",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#,
    ),
    (
        0xF0565,
        "md_shield_check",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-4.5"/>"#,
    ),
    (
        0xF05E0,
        "md_check_circle",
        r#"<circle cx="12" cy="12" r="9"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xF062C,
        "md_source_branch",
        r#"<circle cx="7" cy="6" r="2.2"/><circle cx="7" cy="18" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 8.2v7.6M7 15c0-4 10-2 10-4.8"/>"#,
    ),
    (
        0xF062D,
        "md_source_commit",
        r#"<circle cx="12" cy="12" r="3.5"/><path d="M3 12h5.5M15.5 12H21"/>"#,
    ),
    (
        0xF062E,
        "md_source_pull",
        r#"<circle cx="6" cy="6" r="2.2"/><circle cx="6" cy="18" r="2.2"/><circle cx="18" cy="18" r="2.2"/><path d="M6 8.2v7.6M13 6h3a2 2 0 0 1 2 2v7.8"/>"#,
    ),
    (
        0xF06A9,
        "md_robot",
        r#"<rect x="5" y="7" width="14" height="12"/><path d="M12 3v4"/><circle cx="9.5" cy="12.5" r="1.2"/><circle cx="14.5" cy="12.5" r="1.2"/><path d="M9 16h6"/>"#,
    ),
    (
        0xF0770,
        "md_folder_open",
        r#"<path d="M3 7h7l2 2h8v3H5l-2 7z"/><path d="M5 12h16l-2 7H3z"/>"#,
    ),
    (
        0xF0954,
        "md_clock_outline",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
    ),
    (
        0xF09A8,
        "md_memory",
        r#"<rect x="7" y="7" width="10" height="10"/><path d="M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4"/>"#,
    ),
    (
        0xF0A38,
        "md_cloud_outline",
        r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16H7z"/>"#,
    ),
    (
        0xF0A3E,
        "md_shield_alert",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M12 8v5M12 16h.01"/>"#,
    ),
    (
        0xF0F1C,
        "md_wifi_off",
        r#"<path d="M3 3l18 18"/><path d="M5 12a10 10 0 0 1 6-3M15.5 9.8a10 10 0 0 1 3.5 2.2M8.5 16a5 5 0 0 1 7 0"/>"#,
    ),
    (
        0xF10FE,
        "md_check_all",
        r#"<path d="M2 12l4 4 8-8M9 16l3 3 10-10"/>"#,
    ),
    (
        0xF11A9,
        "md_web",
        r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>"#,
    ),
    (
        0xF1617,
        "md_language_rust",
        r#"<circle cx="12" cy="12" r="7"/><path d="M9 16V8h4a2.2 2.2 0 0 1 0 4.4H9M13 12.4l3 3.6"/>"#,
    ),
    // --- Pomicons (U+E000..=U+E00A, 11 glyphs) ---
    (
        0xE000,
        "pom_clean_code",
        r#"<circle cx="12" cy="12" r="8"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xE001,
        "pom_pomodoro_done",
        r#"<circle cx="12" cy="13" r="7"/><path d="M12 6V3M9 4l3 2 3-2"/>"#,
    ),
    (
        0xE002,
        "pom_pomodoro_estimated",
        r#"<circle cx="12" cy="13" r="7"/><path d="M12 9v4l3 2M12 6V3"/>"#,
    ),
    (
        0xE003,
        "pom_pomodoro_ticking",
        r#"<circle cx="12" cy="13" r="7"/><path d="M12 13l4-3M12 6V3M9 4l3 2 3-2"/>"#,
    ),
    (
        0xE004,
        "pom_pomodoro_squashed",
        r#"<circle cx="12" cy="13" r="7"/><path d="M9 10l6 6M15 10l-6 6"/>"#,
    ),
    (0xE005, "pom_short_pause", r#"<path d="M8 6v12M16 6v12"/>"#),
    (
        0xE006,
        "pom_long_pause",
        r#"<rect x="5" y="6" width="5" height="12"/><rect x="14" y="6" width="5" height="12"/>"#,
    ),
    (
        0xE007,
        "pom_away",
        r#"<path d="M18 14A7 7 0 1 1 10 4a5.5 5.5 0 0 0 8 10z"/>"#,
    ),
    (
        0xE008,
        "pom_pair_programming",
        r#"<circle cx="8" cy="9" r="3"/><circle cx="16" cy="9" r="3"/><path d="M3 19a5 5 0 0 1 10 0M11 19a5 5 0 0 1 10 0"/>"#,
    ),
    (
        0xE009,
        "pom_internal_interruption",
        r#"<path d="M12 3l10 18H2z"/><path d="M12 10v4M12 17h.01"/>"#,
    ),
    (
        0xE00A,
        "pom_external_interruption",
        r#"<path d="M13 3L5 14h6l-1 7 9-11h-6z"/>"#,
    ),
    // --- IEC Power Symbols (U+23FB..=U+23FE, U+2B58, 5 glyphs) ---
    (
        0x23FB,
        "iec_power",
        r#"<path d="M12 3v8"/><path d="M7.5 6.5a7.5 7.5 0 1 0 9 0"/>"#,
    ),
    (
        0x23FC,
        "iec_power_on_off",
        r#"<path d="M12 3v18"/><path d="M7.5 6.5a7.5 7.5 0 1 0 9 0"/>"#,
    ),
    (0x23FD, "iec_power_on", r#"<path d="M12 4v16"/>"#),
    (
        0x23FE,
        "iec_sleep_mode",
        r#"<path d="M17 15A7 7 0 1 1 9 5a5.5 5.5 0 0 0 8 10z"/>"#,
    ),
    (
        0x2B58,
        "iec_power_off",
        r#"<circle cx="12" cy="12" r="8"/>"#,
    ),
    // --- Weather Icons (U+E300..=U+E31A, 24 glyphs) ---
    (
        0xE300,
        "weather_day_cloudy_gusts",
        r#"<path d="M6 16h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 16z"/><path d="M4 20h14"/>"#,
    ),
    (
        0xE301,
        "weather_day_cloudy_windy",
        r#"<path d="M6 15h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 15z"/><path d="M5 19h10M8 22h8"/>"#,
    ),
    (
        0xE302,
        "weather_day_cloudy",
        r#"<path d="M6 17h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 17z"/>"#,
    ),
    (
        0xE303,
        "weather_day_fog",
        r#"<path d="M4 12h16M6 16h12M4 20h16"/>"#,
    ),
    (
        0xE304,
        "weather_day_hail",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><circle cx="8" cy="18" r="1"/><circle cx="12" cy="20" r="1"/><circle cx="16" cy="18" r="1"/>"#,
    ),
    (
        0xE305,
        "weather_day_lightning",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M13 14l-3 5h4l-2 4"/>"#,
    ),
    (
        0xE306,
        "weather_day_rain_mix",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M8 17l-1 4M16 17l-1 4"/><circle cx="12" cy="19" r="1"/>"#,
    ),
    (
        0xE307,
        "weather_day_rain_wind",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M9 17l-2 4M13 17l-2 4M17 17l-2 4"/>"#,
    ),
    (
        0xE308,
        "weather_day_rain",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M8 17v4M12 17v4M16 17v4"/>"#,
    ),
    (
        0xE309,
        "weather_day_showers",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M9 18v3M15 18v3"/>"#,
    ),
    (
        0xE30A,
        "weather_day_snow",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M12 16v6M9 19h6"/>"#,
    ),
    (
        0xE30B,
        "weather_day_sprinkle",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M10 18v2M14 19v2"/>"#,
    ),
    (
        0xE30C,
        "weather_day_sunny_overcast",
        r#"<circle cx="9" cy="8" r="3"/><path d="M7 18h11a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 7 18z"/>"#,
    ),
    (
        0xE30D,
        "weather_day_sunny",
        r#"<circle cx="12" cy="12" r="4.5"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1"/>"#,
    ),
    (
        0xE30E,
        "weather_day_storm_showers",
        r#"<path d="M6 14h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 14z"/><path d="M12 14l-2 4h3l-1 3"/>"#,
    ),
    (
        0xE310,
        "weather_solar_eclipse",
        r#"<circle cx="12" cy="12" r="6"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2"/>"#,
    ),
    (
        0xE311,
        "weather_hot",
        r#"<path d="M10 14V5a2 2 0 1 1 4 0v9a4 4 0 1 1-4 0z"/>"#,
    ),
    (
        0xE312,
        "weather_day_cloudy_high",
        r#"<path d="M5 17h14a3.5 3.5 0 0 0 0-7 4.5 4.5 0 0 0-8.5-1A3.5 3.5 0 0 0 5 17z"/>"#,
    ),
    (
        0xE313,
        "weather_day_light_wind",
        r#"<path d="M3 10h12a2 2 0 1 0-2-2M3 15h15a2 2 0 1 1-2 2"/>"#,
    ),
    (
        0xE314,
        "weather_fog",
        r#"<path d="M3 8h18M5 12h14M3 16h18M6 20h12"/>"#,
    ),
    (
        0xE315,
        "weather_hail",
        r#"<circle cx="7" cy="10" r="1.5"/><circle cx="12" cy="14" r="1.5"/><circle cx="17" cy="10" r="1.5"/><circle cx="10" cy="19" r="1.5"/>"#,
    ),
    (
        0xE316,
        "weather_rain",
        r#"<path d="M6 12h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 12z"/><path d="M7 15v5M12 15v5M17 15v5"/>"#,
    ),
    (
        0xE319,
        "weather_rain_wind",
        r#"<path d="M6 12h12a4 4 0 0 0 0-8 5 5 0 0 0-9.5-1.5A3.5 3.5 0 0 0 6 12z"/><path d="M8 15l-2 5M13 15l-2 5M18 15l-2 5"/>"#,
    ),
    (
        0xE31A,
        "weather_snowflake",
        r#"<path d="M12 2v20M2 12h20M4.9 4.9l14.2 14.2M19.1 4.9L4.9 19.1"/>"#,
    ),
    // --- Font Logos (U+F300..=U+F31B, 21 glyphs) ---
    (
        0xF300,
        "fl_alpine",
        r#"<path d="M3 18l6-11 4 7 3-4 5 8z"/>"#,
    ),
    (
        0xF301,
        "fl_aosc",
        r#"<circle cx="12" cy="12" r="8"/><path d="M8 16l4-8 4 8"/>"#,
    ),
    (
        0xF302,
        "fl_apple",
        r#"<path d="M12 7c3-1 6 1 6 6s-2.5 8-6 8-6-3-6-8 3-7 6-6z"/><path d="M12 7c0-2 1.5-4 4-4"/>"#,
    ),
    (
        0xF303,
        "fl_archlinux",
        r#"<path d="M12 3l8 17c-2.5-1.5-5-2.5-8-2.5S6.5 18.5 4 20z"/><path d="M12 13v4"/>"#,
    ),
    (
        0xF304,
        "fl_centos",
        r#"<path d="M12 3l9 9-9 9-9-9z"/><path d="M12 3v18M3 12h18"/>"#,
    ),
    (
        0xF305,
        "fl_coreos",
        r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/>"#,
    ),
    (
        0xF306,
        "fl_debian",
        r#"<path d="M15 9a3 3 0 1 0-6 2c0 3 4 4 4 7"/><circle cx="12" cy="12" r="9"/>"#,
    ),
    (
        0xF307,
        "fl_devuan",
        r#"<path d="M4 7c6-2 14-1 14 5s-8 7-14 5"/>"#,
    ),
    (
        0xF308,
        "fl_docker",
        r#"<rect x="3" y="12" width="18" height="6"/><rect x="6" y="8" width="3" height="4"/><rect x="10" y="8" width="3" height="4"/><rect x="14" y="8" width="3" height="4"/>"#,
    ),
    (
        0xF309,
        "fl_elementary",
        r#"<circle cx="12" cy="12" r="8"/><path d="M7 14c2-6 8-6 10-1"/>"#,
    ),
    (
        0xF30A,
        "fl_fedora",
        r#"<circle cx="12" cy="12" r="8"/><path d="M12 16V9a2.5 2.5 0 0 1 5 0M9 12h6"/>"#,
    ),
    (
        0xF30C,
        "fl_freebsd",
        r#"<circle cx="12" cy="13" r="6"/><path d="M6 8l-2-4 4 2M18 8l2-4-4 2"/>"#,
    ),
    (
        0xF30D,
        "fl_gentoo",
        r#"<path d="M4 17l15-5L5 5c3 4 3 8-1 12z"/>"#,
    ),
    (
        0xF30E,
        "fl_linuxmint",
        r#"<rect x="3" y="4" width="18" height="16"/><path d="M7 16V9l3 3 3-3v7M17 16V9"/>"#,
    ),
    (
        0xF310,
        "fl_manjaro",
        r#"<rect x="4" y="4" width="6" height="16"/><rect x="12" y="10" width="3" height="10"/><rect x="17" y="4" width="3" height="16"/><rect x="12" y="4" width="8" height="4"/>"#,
    ),
    (
        0xF313,
        "fl_nixos",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M7 12h10M12 7v10"/>"#,
    ),
    (
        0xF314,
        "fl_opensuse",
        r#"<circle cx="12" cy="12" r="8"/><circle cx="14" cy="10" r="1.5"/><path d="M8 15c2 2 6 2 8-1"/>"#,
    ),
    (
        0xF315,
        "fl_raspberry_pi",
        r#"<circle cx="12" cy="14" r="6"/><path d="M12 8L8 4M12 8l4-4"/>"#,
    ),
    (
        0xF316,
        "fl_redhat",
        r#"<path d="M4 14h16M7 14l2-6h6l2 6"/>"#,
    ),
    (
        0xF31A,
        "fl_tux",
        r#"<circle cx="12" cy="7" r="3.5"/><path d="M6 20c0-5 2.5-9 6-9s6 4 6 9z"/>"#,
    ),
    (
        0xF31B,
        "fl_ubuntu",
        r#"<circle cx="12" cy="12" r="6.5"/><circle cx="12" cy="4" r="1.5"/><circle cx="5" cy="16" r="1.5"/><circle cx="19" cy="16" r="1.5"/>"#,
    ),
    // --- Expanded Seti-UI / Custom (19 extra glyphs) ---
    (
        0xE600,
        "seti_c",
        r#"<circle cx="12" cy="12" r="8"/><path d="M15 9a4 4 0 1 0 0 6"/>"#,
    ),
    (
        0xE601,
        "seti_cpp",
        r#"<path d="M9 9a4 4 0 1 0 0 6M14 12h4M16 10v4M19 12h3"/>"#,
    ),
    (
        0xE602,
        "seti_css",
        r#"<path d="M5 4h14l-1.5 14L12 20l-5.5-2z"/>"#,
    ),
    (
        0xE604,
        "seti_html",
        r#"<path d="M5 4h14l-1.5 14L12 20l-5.5-2z"/><path d="M9 9l6 0-1 6-2 1-2-1"/>"#,
    ),
    (
        0xE605,
        "seti_js",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M10 10v5a1.5 1.5 0 0 1-3 0M17 11a2 2 0 0 0-3 0c0 2 3 1.5 3 3.5a2 2 0 0 1-3 1"/>"#,
    ),
    (
        0xE606,
        "seti_python",
        r#"<path d="M8 8V5h8v6H8v8h8v-3"/><circle cx="10" cy="7.5" r=".8"/><circle cx="14" cy="16.5" r=".8"/>"#,
    ),
    (
        0xE607,
        "seti_go",
        r#"<circle cx="9" cy="12" r="4"/><circle cx="16" cy="12" r="3.5"/>"#,
    ),
    (
        0xE609,
        "seti_markdown",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M6 15V9l2.5 3L11 9v6M16 9v6M14 13l2 2 2-2"/>"#,
    ),
    (
        0xE60A,
        "seti_shell",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 10l3 2.5L7 15M12 15h5"/>"#,
    ),
    (
        0xE60D,
        "seti_git",
        r#"<path d="M12 3l9 9-9 9-9-9z"/><circle cx="12" cy="12" r="2"/>"#,
    ),
    (
        0xE60E,
        "seti_image",
        r#"<rect x="3" y="4" width="18" height="16"/><path d="M3 16l5-5 4 4 3-3 6 6"/><circle cx="8" cy="9" r="1.5"/>"#,
    ),
    (
        0xE610,
        "seti_audio",
        r#"<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>"#,
    ),
    (
        0xE611,
        "seti_video",
        r#"<rect x="3" y="6" width="13" height="12"/><path d="M16 10l5-3v10l-5-3z"/>"#,
    ),
    (
        0xE612,
        "seti_pdf",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M9 13h6M9 17h4"/>"#,
    ),
    (
        0xE613,
        "seti_db",
        r#"<path d="M5 7c0-2 3-3 7-3s7 1 7 3-3 3-7 3-7-1-7-3z"/><path d="M5 7v10c0 2 3 3 7 3s7-1 7-3V7"/>"#,
    ),
    (
        0xE614,
        "seti_clock",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
    ),
    (
        0xE618,
        "seti_typescript",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M6 10h6M9 10v6M17 11a2 2 0 0 0-3 0c0 2 3 1.5 3 3.5a2 2 0 0 1-3 1"/>"#,
    ),
    (0xE620, "seti_zig", r#"<path d="M4 7h10l-6 10h12"/>"#),
    (
        0xE621,
        "seti_wasm",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M7 11l1.5 6 1.5-4 1.5 4 1.5-6"/>"#,
    ),
    // --- Expanded Devicons (18 extra glyphs) ---
    (
        0xE703,
        "dev_github",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 19v-3M15 19v-3M8 13c0-3 2-5 4-5s4 2 4 5"/>"#,
    ),
    (
        0xE70C,
        "dev_javascript",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M10 9v6a2 2 0 0 1-3 0"/>"#,
    ),
    (
        0xE70E,
        "dev_code",
        r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>"#,
    ),
    (
        0xE70F,
        "dev_windows",
        r#"<path d="M4 6l7-1v6H4zM13 5l7-1v7h-7zM4 13h7v6l-7-1zM13 13h7v7l-7-1z"/>"#,
    ),
    (
        0xE714,
        "dev_css3",
        r#"<path d="M5 4h14l-1.5 14L12 20l-5.5-2z"/>"#,
    ),
    (
        0xE716,
        "dev_html5",
        r#"<path d="M5 4h14l-1.5 14L12 20l-5.5-2z"/><path d="M8 8h8"/>"#,
    ),
    (
        0xE724,
        "dev_go",
        r#"<circle cx="9" cy="12" r="4"/><circle cx="16" cy="12" r="3.5"/>"#,
    ),
    (
        0xE727,
        "dev_vim",
        r#"<path d="M4 5l8 14L20 5"/><path d="M4 5h5M15 5h5"/>"#,
    ),
    (
        0xE728,
        "dev_git_commit",
        r#"<circle cx="12" cy="12" r="3.5"/><path d="M3 12h5.5M15.5 12H21"/>"#,
    ),
    (
        0xE729,
        "dev_git_compare",
        r#"<circle cx="6" cy="6" r="2"/><circle cx="18" cy="18" r="2"/><path d="M6 8v8a2 2 0 0 0 2 2h8M18 16V8a2 2 0 0 0-2-2H8"/>"#,
    ),
    (
        0xE72A,
        "dev_git_merge",
        r#"<circle cx="7" cy="6" r="2"/><circle cx="7" cy="18" r="2"/><circle cx="17" cy="18" r="2"/><path d="M7 8v8M7 10c0 5 10 1 10 6"/>"#,
    ),
    (
        0xE72B,
        "dev_git_pull",
        r#"<circle cx="6" cy="6" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="18" cy="18" r="2"/><path d="M6 8v8M13 6h3a2 2 0 0 1 2 2v8"/>"#,
    ),
    (
        0xE738,
        "dev_java",
        r#"<path d="M6 12h10v4a4 4 0 0 1-8 0zM16 12h2a2 2 0 0 1 0 4h-2M10 4v4M14 4v4"/>"#,
    ),
    (
        0xE73D,
        "dev_php",
        r#"<ellipse cx="12" cy="12" rx="9" ry="5.5"/><path d="M8 12h8"/>"#,
    ),
    (
        0xE74E,
        "dev_npm",
        r#"<rect x="3" y="7" width="18" height="10"/><path d="M8 7v10M13 10v7"/>"#,
    ),
    (
        0xE76E,
        "dev_postgres",
        r#"<path d="M6 6h12v10a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4z"/><path d="M6 10h12"/>"#,
    ),
    (
        0xE777,
        "dev_haskell",
        r#"<path d="M4 6l4 6-4 6M10 6l4 6-4 6M15 11h5M16 15h4"/>"#,
    ),
    (
        0xE77F,
        "dev_dotnet",
        r#"<circle cx="5" cy="16" r="1.5"/><path d="M10 17V7l7 10V7"/>"#,
    ),
    // --- Expanded Codicons (24 extra glyphs) ---
    (
        0xEA61,
        "cod_lightbulb",
        r#"<circle cx="12" cy="10" r="5"/><path d="M9 18h6M10 21h4"/>"#,
    ),
    (
        0xEA62,
        "cod_repo",
        r#"<path d="M5 4h14v16H7a2 2 0 0 1-2-2z"/><path d="M5 16h14M9 8h6"/>"#,
    ),
    (
        0xEA63,
        "cod_repo_forked",
        r#"<circle cx="6" cy="6" r="2"/><circle cx="18" cy="6" r="2"/><circle cx="12" cy="18" r="2"/><path d="M6 8v3h12V8M12 11v5"/>"#,
    ),
    (
        0xEA64,
        "cod_git_pull_request",
        r#"<circle cx="6" cy="6" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="18" cy="18" r="2"/><path d="M6 8v8M13 6h3a2 2 0 0 1 2 2v8"/>"#,
    ),
    (
        0xEA67,
        "cod_tag",
        r#"<path d="M4 4h7l9 9-7 7-9-9z"/><circle cx="8.5" cy="8.5" r="1"/>"#,
    ),
    (
        0xEA69,
        "cod_person",
        r#"<circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/>"#,
    ),
    (0xEA6B, "cod_comment", r#"<path d="M4 5h16v11H9l-5 4z"/>"#),
    (
        0xEA6D,
        "cod_search_stop",
        r#"<circle cx="11" cy="11" r="6"/><path d="M16 16l4 4M9 9l4 4M13 9l-4 4"/>"#,
    ),
    (
        0xEA70,
        "cod_settings",
        r#"<path d="M4 7h16M4 12h16M4 17h16"/><circle cx="8" cy="7" r="1.5"/><circle cx="16" cy="12" r="1.5"/><circle cx="10" cy="17" r="1.5"/>"#,
    ),
    (
        0xEA72,
        "cod_info",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7h.01"/>"#,
    ),
    (0xEA73, "cod_edit", r#"<path d="M4 20h4L19 9l-4-4L4 16z"/>"#),
    (
        0xEA75,
        "cod_lock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#,
    ),
    (
        0xEA77,
        "cod_trash",
        r#"<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>"#,
    ),
    (
        0xEA78,
        "cod_refresh",
        r#"<path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v5h-5"/>"#,
    ),
    (
        0xEA79,
        "cod_history",
        r#"<circle cx="12" cy="12" r="8"/><path d="M12 8v4l3 2M4 4v4h4"/>"#,
    ),
    (
        0xEA7A,
        "cod_eye",
        r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/>"#,
    ),
    (
        0xEA7C,
        "cod_file_code",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M10 13l-2 2 2 2M14 13l2 2-2 2"/>"#,
    ),
    (
        0xEA7D,
        "cod_folder_opened",
        r#"<path d="M3 7h7l2 2h8v3H5l-2 7z"/><path d="M5 12h16l-2 7H3z"/>"#,
    ),
    (
        0xEA7E,
        "cod_bell",
        r#"<path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4z"/><path d="M10 21h4"/>"#,
    ),
    (
        0xEA7F,
        "cod_bookmark",
        r#"<path d="M6 4h12v16l-6-4-6 4z"/>"#,
    ),
    (
        0xEA80,
        "cod_clock",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
    ),
    (
        0xEA81,
        "cod_cloud",
        r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16H7z"/>"#,
    ),
    (
        0xEB23,
        "cod_diff_added",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M12 8v8M8 12h8"/>"#,
    ),
    (
        0xEC1E,
        "cod_verified_filled",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-4.5"/>"#,
    ),
    // --- Expanded Font Awesome (26 extra glyphs) ---
    (
        0xF004,
        "fa_heart",
        r#"<path d="M12 20s-7-4.5-7-10a4 4 0 0 1 7-2.5A4 4 0 0 1 19 10c0 5.5-7 10-7 10z"/>"#,
    ),
    (
        0xF005,
        "fa_star",
        r#"<path d="M12 3l2.6 5.5 6 .8-4.3 4.2 1 6-5.3-2.9-5.3 2.9 1-6L3.4 9.3l6-.8z"/>"#,
    ),
    (
        0xF007,
        "fa_user",
        r#"<circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/>"#,
    ),
    (
        0xF019,
        "fa_download",
        r#"<path d="M12 4v12M7 11l5 5 5-5M4 20h16"/>"#,
    ),
    (
        0xF021,
        "fa_refresh",
        r#"<path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v5h-5"/>"#,
    ),
    (
        0xF02B,
        "fa_tag",
        r#"<path d="M4 4h7l9 9-7 7-9-9z"/><circle cx="8.5" cy="8.5" r="1"/>"#,
    ),
    (
        0xF02D,
        "fa_book",
        r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 0-3 3V4z"/><path d="M5 17h14"/>"#,
    ),
    (0xF044, "fa_edit", r#"<path d="M4 20h4L19 9l-4-4L4 16z"/>"#),
    (0xF04B, "fa_play", r#"<path d="M7 5l12 7-12 7z"/>"#),
    (0xF04C, "fa_pause", r#"<path d="M8 5v14M16 5v14"/>"#),
    (
        0xF04D,
        "fa_stop",
        r#"<rect x="6" y="6" width="12" height="12"/>"#,
    ),
    (0xF067, "fa_plus", r#"<path d="M12 5v14M5 12h14"/>"#),
    (0xF068, "fa_minus", r#"<path d="M5 12h14"/>"#),
    (
        0xF06E,
        "fa_eye",
        r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/>"#,
    ),
    (
        0xF070,
        "fa_eye_slash",
        r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><path d="M4 4l16 16"/>"#,
    ),
    (
        0xF084,
        "fa_key",
        r#"<circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3M21 12v2"/>"#,
    ),
    (
        0xF093,
        "fa_upload",
        r#"<path d="M12 16V4M7 9l5-5 5 5M4 20h16"/>"#,
    ),
    (
        0xF09C,
        "fa_unlock",
        r#"<rect x="5" y="11" width="14" height="9"/><path d="M8 11V7a4 4 0 0 1 7.5-2"/>"#,
    ),
    (
        0xF0AD,
        "fa_wrench",
        r#"<path d="M15 4a5 5 0 0 0-4.6 7L4 17.4 6.6 20l6.4-6.4A5 5 0 0 0 20 9l-3 3-3-3z"/>"#,
    ),
    (
        0xF0C0,
        "fa_users",
        r#"<circle cx="9" cy="8" r="3"/><path d="M3 19a6 6 0 0 1 12 0"/><circle cx="17" cy="9" r="2.5"/><path d="M16 14a5 5 0 0 1 5 5"/>"#,
    ),
    (
        0xF0C1,
        "fa_link",
        r#"<path d="M10 14l4-4M8 17l-2 2a3 3 0 0 1-4-4l3-3M16 7l2-2a3 3 0 0 1 4 4l-3 3"/>"#,
    ),
    (
        0xF0E8,
        "fa_sitemap",
        r#"<rect x="9" y="3" width="6" height="5"/><rect x="3" y="16" width="6" height="5"/><rect x="15" y="16" width="6" height="5"/><path d="M12 8v4M6 16v-4h12v4"/>"#,
    ),
    (
        0xF109,
        "fa_laptop",
        r#"<rect x="4" y="5" width="16" height="11"/><path d="M2 19h20"/>"#,
    ),
    (
        0xF188,
        "fa_bug",
        r#"<ellipse cx="12" cy="13" rx="5" ry="6"/><path d="M9 5l1.5 2M15 5l-1.5 2M3 12h4M17 12h4M4 17l3-2M20 17l-3-2"/>"#,
    ),
    (
        0xF1EB,
        "fa_wifi",
        r#"<path d="M2 9a15 15 0 0 1 20 0M5 13a10 10 0 0 1 14 0M8.5 16.5a5 5 0 0 1 7 0"/><circle cx="12" cy="19.5" r=".8"/>"#,
    ),
    (
        0xF2DB,
        "fa_microchip",
        r#"<rect x="7" y="7" width="10" height="10"/><path d="M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4"/>"#,
    ),
    // --- Expanded Octicons (15 extra glyphs) ---
    (
        0xF406,
        "oct_bug",
        r#"<ellipse cx="12" cy="13" rx="5" ry="6"/><path d="M4 12h3M17 12h3"/>"#,
    ),
    (
        0xF412,
        "oct_cloud",
        r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16H7z"/>"#,
    ),
    (
        0xF415,
        "oct_file_code",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M10 13l-2 2 2 2M14 13l2 2-2 2"/>"#,
    ),
    (
        0xF41C,
        "oct_gear",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3"/>"#,
    ),
    (
        0xF420,
        "oct_issue_opened",
        r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="1.5"/>"#,
    ),
    (
        0xF427,
        "oct_link",
        r#"<path d="M10 14l4-4M8 17l-2 2a3 3 0 0 1-4-4l3-3M16 7l2-2a3 3 0 0 1 4 4l-3 3"/>"#,
    ),
    (
        0xF42C,
        "oct_package",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>"#,
    ),
    (
        0xF431,
        "oct_tag",
        r#"<path d="M4 4h7l9 9-7 7-9-9z"/><circle cx="8.5" cy="8.5" r="1"/>"#,
    ),
    (
        0xF435,
        "oct_clock",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
    ),
    (
        0xF440,
        "oct_diff",
        r#"<path d="M7 4v8M3 8h8M13 16h8M5 20h14"/>"#,
    ),
    (
        0xF449,
        "oct_star",
        r#"<path d="M12 3l2.6 5.5 6 .8-4.3 4.2 1 6-5.3-2.9-5.3 2.9 1-6L3.4 9.3l6-.8z"/>"#,
    ),
    (
        0xF467,
        "oct_diff_added",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M12 8v8M8 12h8"/>"#,
    ),
    (
        0xF468,
        "oct_diff_removed",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M8 12h8"/>"#,
    ),
    (
        0xF48A,
        "oct_trash",
        r#"<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>"#,
    ),
    (
        0xF527,
        "oct_workflow",
        r#"<rect x="3" y="4" width="7" height="6"/><rect x="14" y="14" width="7" height="6"/><path d="M6.5 10v7H14"/>"#,
    ),
    // --- Expanded Material Design Icons Plane 15 (21 extra glyphs, 55 total) ---
    (
        0xF0079,
        "md_bell",
        r#"<path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4z"/><path d="M10 21h4"/>"#,
    ),
    (
        0xF0083,
        "md_book_open",
        r#"<path d="M12 6c-3-2-6-2-9 0v13c3-2 6-2 9 0 3-2 6-2 9 0V6c-3-2-6-2-9 0z"/><path d="M12 6v13"/>"#,
    ),
    (
        0xF009A,
        "md_bug",
        r#"<ellipse cx="12" cy="13" rx="5" ry="6"/><path d="M4 12h3M17 12h3"/>"#,
    ),
    (0xF0156, "md_close", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
    (
        0xF0174,
        "md_code_tags",
        r#"<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>"#,
    ),
    (
        0xF01DB,
        "md_docker_alt",
        r#"<rect x="4" y="12" width="16" height="6"/><rect x="7" y="8" width="3" height="4"/>"#,
    ),
    (
        0xF01E0,
        "md_download",
        r#"<path d="M12 4v12M7 11l5 5 5-5M4 20h16"/>"#,
    ),
    (
        0xF0208,
        "md_eye",
        r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/>"#,
    ),
    (
        0xF029C,
        "md_fire",
        r#"<path d="M12 3c2 4 6 6 6 11a6 6 0 0 1-12 0c0-3 2-5 3-7 0 2 1 3 2 3 0-3 1-5 1-7z"/>"#,
    ),
    (
        0xF02A4,
        "md_github",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 19v-3M15 19v-3"/>"#,
    ),
    (
        0xF0306,
        "md_key",
        r#"<circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3"/>"#,
    ),
    (
        0xF030C,
        "md_keyboard",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M7 11h10M8 15h8"/>"#,
    ),
    (
        0xF031D,
        "md_language_go",
        r#"<circle cx="9" cy="12" r="4"/><circle cx="16" cy="12" r="3.5"/>"#,
    ),
    (
        0xF031E,
        "md_language_javascript",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M10 10v5a1.5 1.5 0 0 1-3 0"/>"#,
    ),
    (
        0xF0327,
        "md_language_typescript",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M6 10h6M9 10v6"/>"#,
    ),
    (
        0xF0337,
        "md_link",
        r#"<path d="M10 14l4-4M8 17l-2 2a3 3 0 0 1-4-4l3-3"/>"#,
    ),
    (
        0xF0379,
        "md_monitor",
        r#"<rect x="3" y="4" width="18" height="12"/><path d="M8 20h8M12 16v4"/>"#,
    ),
    (
        0xF03D6,
        "md_package_variant",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>"#,
    ),
    (
        0xF0450,
        "md_refresh",
        r#"<path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v5h-5"/>"#,
    ),
    (
        0xF04CE,
        "md_star",
        r#"<path d="M12 3l2.6 5.5 6 .8-4.3 4.2 1 6-5.3-2.9-5.3 2.9 1-6L3.4 9.3l6-.8z"/>"#,
    ),
    (
        0xF0552,
        "md_upload",
        r#"<path d="M12 16V4M7 9l5-5 5 5M4 20h16"/>"#,
    ),
    // --- Stage 4 expansion: 120 disjoint Nerd Font v3 icons (396 -> 516 total PUA) ---
    // 20 Seti-UI / Custom (0xE603..=0xE629)
    (
        0xE603,
        "seti_c_sharp",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M13 10h-2v4h2M15 9.5v5M17 9.5v5"/>"#,
    ),
    (
        0xE608,
        "seti_css_alt",
        r#"<path d="M5 4h14l-1.5 13L12 20l-5.5-3z"/><path d="M8 9h8l-1 4H9l-.5 2 3.5 1 3.5-1"/>"#,
    ),
    (
        0xE60C,
        "seti_html_alt",
        r#"<path d="M5 4h14l-1.5 13L12 20l-5.5-3z"/><path d="M9 9h6M9 12h6M9 15h4"/>"#,
    ),
    (
        0xE60F,
        "seti_lock_file",
        r#"<rect x="6" y="11" width="12" height="9"/><path d="M9 11V8a3 3 0 0 1 6 0v3"/>"#,
    ),
    (
        0xE616,
        "seti_audio",
        r#"<path d="M9 17V6l9-2v11"/><circle cx="7" cy="17" r="2"/><circle cx="16" cy="15" r="2"/>"#,
    ),
    (
        0xE617,
        "seti_video",
        r#"<rect x="3" y="6" width="13" height="12"/><path d="M16 10l5-3v10l-5-3z"/>"#,
    ),
    (
        0xE619,
        "seti_image",
        r#"<rect x="3" y="5" width="18" height="14"/><circle cx="9" cy="10" r="1.5"/><path d="M4 17l5-5 4 4 3-3 4 4"/>"#,
    ),
    (
        0xE61A,
        "seti_pdf",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M9 13h6M9 16h4"/>"#,
    ),
    (
        0xE61B,
        "seti_zip",
        r#"<rect x="6" y="3" width="12" height="18"/><line x1="12" y1="3" x2="12" y2="15"/><rect x="10" y="15" width="4" height="3"/>"#,
    ),
    (
        0xE61C,
        "seti_csv",
        r#"<rect x="4" y="5" width="16" height="14"/><line x1="4" y1="10" x2="20" y2="10"/><line x1="10" y1="5" x2="10" y2="19"/>"#,
    ),
    (
        0xE61D,
        "seti_sql",
        r#"<circle cx="12" cy="7" r="4"/><path d="M8 7v10M16 7v10M8 12h8M8 17h8"/>"#,
    ),
    (
        0xE61E,
        "seti_xml",
        r#"<path d="M9 7l-5 5 5 5M15 7l5 5-5 5M13 5l-2 14"/>"#,
    ),
    (
        0xE61F,
        "seti_yaml_alt",
        r#"<path d="M6 6l6 7 6-7M12 13v6M8 19h8"/>"#,
    ),
    (0xE622, "seti_font", r#"<path d="M5 19L12 5l7 14M8 14h8"/>"#),
    (
        0xE623,
        "seti_license",
        r#"<circle cx="12" cy="9" r="5"/><path d="M9 13l-1 8 4-2 4 2-1-8"/>"#,
    ),
    (
        0xE624,
        "seti_makefile",
        r#"<path d="M5 19l8-8M11 6l3-2 6 6-2 3-7-7z"/>"#,
    ),
    (
        0xE625,
        "seti_docker_ignore",
        r#"<rect x="4" y="9" width="16" height="8"/><line x1="4" y1="4" x2="20" y2="20"/>"#,
    ),
    (
        0xE626,
        "seti_env",
        r#"<rect x="4" y="6" width="16" height="12"/><path d="M8 11h8M8 14h5"/>"#,
    ),
    (
        0xE627,
        "seti_nix",
        r#"<path d="M12 3l9 5v8l-9 5-9-5V8z"/><line x1="12" y1="3" x2="12" y2="21"/>"#,
    ),
    (
        0xE629,
        "seti_wasm",
        r#"<path d="M4 5h16v14H4z"/><path d="M7 10l1.5 6 1.5-4 1.5 4 1.5-6M15 16l2-6 2 6"/>"#,
    ),
    // 20 Devicons (0xE704..=0xE720)
    (
        0xE704,
        "dev_bower",
        r#"<circle cx="12" cy="12" r="8"/><path d="M8 13l4-4 4 4M9 16h6"/>"#,
    ),
    (
        0xE705,
        "dev_chrome",
        r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3.5"/><line x1="12" y1="8.5" x2="20" y2="8.5"/>"#,
    ),
    (
        0xE707,
        "dev_coffeescript",
        r#"<path d="M5 9h11v6a4 4 0 0 1-4 4H9a4 4 0 0 1-4-4z"/><path d="M16 11h2a2 2 0 0 1 0 4h-2"/>"#,
    ),
    (
        0xE708,
        "dev_compass",
        r#"<circle cx="12" cy="12" r="9"/><path d="M10 10l6-2-2 6-6 2z"/>"#,
    ),
    (
        0xE709,
        "dev_css3",
        r#"<path d="M5 4h14l-1.5 13L12 20l-5.5-3z"/><path d="M8 8h8M8 12h7"/>"#,
    ),
    (
        0xE70A,
        "dev_database",
        r#"<path d="M5 7h14v10H5z"/><line x1="5" y1="12" x2="19" y2="12"/><line x1="5" y1="7" x2="19" y2="7"/>"#,
    ),
    (
        0xE70B,
        "dev_dropbox",
        r#"<path d="M12 4l6 4-6 4-6-4zM6 12l6 4 6-4M8 17l4 3 4-3"/>"#,
    ),
    (
        0xE70D,
        "dev_envato",
        r#"<path d="M16 4c-6 0-10 5-10 10a6 6 0 0 0 10 4c2-3 2-9 0-14z"/>"#,
    ),
    (
        0xE710,
        "dev_firefox",
        r#"<circle cx="12" cy="12" r="8"/><path d="M12 4a5 5 0 0 1 5 5c0 3-3 5-5 5"/>"#,
    ),
    (
        0xE713,
        "dev_github_alt",
        r#"<circle cx="12" cy="12" r="9"/><path d="M9 17v-3h6v3M9 10h.5M14.5 10h.5"/>"#,
    ),
    (
        0xE715,
        "dev_grunt",
        r#"<path d="M6 9l6-5 6 5-2 9H8z"/><path d="M9 13h6M10 16h4"/>"#,
    ),
    (
        0xE717,
        "dev_heroku",
        r#"<rect x="5" y="4" width="14" height="16"/><path d="M9 16V8M15 16v-5l-6 2"/>"#,
    ),
    (
        0xE719,
        "dev_illustrator",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M8 16l2.5-8 2.5 8M9 13.5h3M16 10v6"/>"#,
    ),
    (
        0xE71A,
        "dev_intellij",
        r#"<rect x="4" y="4" width="16" height="16"/><path d="M8 8v6M12 14h2a2 2 0 0 0 2-2V8M8 17h5"/>"#,
    ),
    (
        0xE71B,
        "dev_ionic",
        r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/><circle cx="18" cy="6" r="1.5"/>"#,
    ),
    (
        0xE71C,
        "dev_java_alt",
        r#"<path d="M7 15h8M6 18h10M11 5c-2 2 2 4 0 6M14 6c-2 2 2 3 0 5"/>"#,
    ),
    (
        0xE71D,
        "dev_jquery",
        r#"<path d="M6 9c0 5 4 9 9 9M9 6c0 4 3 7 7 7M13 4c0 3 2 5 5 5"/>"#,
    ),
    (
        0xE71E,
        "dev_nodejs",
        r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M9 15V9l6 6V9"/>"#,
    ),
    (
        0xE71F,
        "dev_laravel",
        r#"<path d="M5 6l5 3v6l-5-3zM10 15l5-3 4 2.5-5 3zM15 6l4 2.5v6"/>"#,
    ),
    (
        0xE720,
        "dev_markdown",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M6 15V9l3 3 3-3v6M17 9v6M15 13l2 2 2-2"/>"#,
    ),
    // 25 Codicons (0xEA65..=0xEA99)
    (
        0xEA65,
        "cod_archive",
        r#"<rect x="3" y="5" width="18" height="4"/><path d="M5 9v10h14V9M10 13h4"/>"#,
    ),
    (
        0xEA66,
        "cod_arrow_both",
        r#"<path d="M4 12h16M8 8l-4 4 4 4M16 8l4 4-4 4"/>"#,
    ),
    (
        0xEA6A,
        "cod_arrow_left",
        r#"<path d="M20 12H4M10 6l-6 6 6 6"/>"#,
    ),
    (
        0xEA6C,
        "cod_arrow_right",
        r#"<path d="M4 12h16M14 6l6 6-6 6"/>"#,
    ),
    (
        0xEA6E,
        "cod_arrow_up",
        r#"<path d="M12 20V4M6 10l6-6 6 6"/>"#,
    ),
    (
        0xEA6F,
        "cod_arrow_down",
        r#"<path d="M12 4v16M6 14l6 6 6-6"/>"#,
    ),
    (
        0xEA82,
        "cod_bell",
        r#"<path d="M6 16h12l-1.5-3V9a4.5 4.5 0 0 0-9 0v4zM10 19h4"/>"#,
    ),
    (
        0xEA84,
        "cod_bookmark",
        r#"<path d="M6 4h12v16l-6-4-6 4z"/>"#,
    ),
    (
        0xEA86,
        "cod_bug",
        r#"<rect x="8" y="8" width="8" height="10"/><path d="M9 8V6a3 3 0 0 1 6 0v2M4 11h4M16 11h4M4 15h4M16 15h4"/>"#,
    ),
    (
        0xEA88,
        "cod_calendar",
        r#"<rect x="4" y="6" width="16" height="14"/><line x1="4" y1="10" x2="20" y2="10"/><line x1="8" y1="4" x2="8" y2="7"/><line x1="16" y1="4" x2="16" y2="7"/>"#,
    ),
    (0xEA89, "cod_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (0xEA8B, "cod_chevron_down", r#"<path d="M6 9l6 6 6-6"/>"#),
    (0xEA8C, "cod_chevron_left", r#"<path d="M15 6l-6 6 6 6"/>"#),
    (0xEA8D, "cod_chevron_right", r#"<path d="M9 6l6 6-6 6"/>"#),
    (0xEA8E, "cod_chevron_up", r#"<path d="M6 15l6-6 6 6"/>"#),
    (
        0xEA8F,
        "cod_chrome_close",
        r#"<line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/>"#,
    ),
    (
        0xEA90,
        "cod_chrome_maximize",
        r#"<rect x="5" y="5" width="14" height="14"/>"#,
    ),
    (
        0xEA91,
        "cod_chrome_minimize",
        r#"<line x1="5" y1="16" x2="19" y2="16"/>"#,
    ),
    (
        0xEA92,
        "cod_chrome_restore",
        r#"<rect x="5" y="8" width="11" height="11"/><path d="M8 8V5h11v11h-3"/>"#,
    ),
    (
        0xEA94,
        "cod_circle_filled",
        r#"<circle cx="12" cy="12" r="5"/>"#,
    ),
    (
        0xEA95,
        "cod_circle_outline",
        r#"<circle cx="12" cy="12" r="7"/>"#,
    ),
    (
        0xEA96,
        "cod_clock",
        r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/>"#,
    ),
    (
        0xEA97,
        "cod_cloud_download",
        r#"<path d="M7 16a4 4 0 0 1 0-8 5 5 0 0 1 9.5 1.5A3 3 0 0 1 17 16"/><path d="M12 11v8M9 16l3 3 3-3"/>"#,
    ),
    (
        0xEA98,
        "cod_cloud_upload",
        r#"<path d="M7 16a4 4 0 0 1 0-8 5 5 0 0 1 9.5 1.5A3 3 0 0 1 17 16"/><path d="M12 19v-8M9 14l3-3 3 3"/>"#,
    ),
    (
        0xEA99,
        "cod_code",
        r#"<path d="M9 8l-5 4 5 4M15 8l5 4-5 4"/>"#,
    ),
    // 25 Font Awesome (0xF01C..=0xF1E6)
    (
        0xF01C,
        "fa_inbox",
        r#"<path d="M4 13l3-7h10l3 7v6H4z"/><path d="M4 13h5l1.5 2h3L15 13h5"/>"#,
    ),
    (
        0xF02E,
        "fa_bookmark",
        r#"<path d="M7 4h10v16l-5-3.5L7 20z"/>"#,
    ),
    (
        0xF02F,
        "fa_print",
        r#"<path d="M7 8V4h10v4M6 16H4V9h16v7h-2"/><rect x="7" y="13" width="10" height="7"/>"#,
    ),
    (
        0xF030,
        "fa_camera",
        r#"<path d="M4 8h4l2-2h4l2 2h4v11H4z"/><circle cx="12" cy="13.5" r="3.5"/>"#,
    ),
    (
        0xF03A,
        "fa_list",
        r#"<line x1="8" y1="7" x2="20" y2="7"/><line x1="8" y1="12" x2="20" y2="12"/><line x1="8" y1="17" x2="20" y2="17"/><circle cx="5" cy="7" r="1"/><circle cx="5" cy="12" r="1"/><circle cx="5" cy="17" r="1"/>"#,
    ),
    (
        0xF03E,
        "fa_picture",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M4 16l5-5 4 4 3-3 4 4"/>"#,
    ),
    (
        0xF073,
        "fa_calendar",
        r#"<rect x="4" y="6" width="16" height="14"/><line x1="4" y1="11" x2="20" y2="11"/><line x1="9" y1="4" x2="9" y2="7"/><line x1="15" y1="4" x2="15" y2="7"/>"#,
    ),
    (
        0xF075,
        "fa_comment",
        r#"<path d="M4 6h16v10H10l-4 4v-4H4z"/>"#,
    ),
    (
        0xF080,
        "fa_bar_chart",
        r#"<line x1="4" y1="20" x2="20" y2="20"/><rect x="6" y="12" width="3" height="8"/><rect x="11" y="7" width="3" height="13"/><rect x="16" y="10" width="3" height="10"/>"#,
    ),
    (
        0xF085,
        "fa_cogs",
        r#"<circle cx="9" cy="13" r="4"/><circle cx="16" cy="8" r="3"/>"#,
    ),
    (
        0xF09D,
        "fa_credit_card",
        r#"<rect x="3" y="6" width="18" height="12"/><line x1="3" y1="10" x2="21" y2="10"/><line x1="6" y1="15" x2="10" y2="15"/>"#,
    ),
    (
        0xF09E,
        "fa_rss",
        r#"<circle cx="6" cy="18" r="1.5"/><path d="M5 12a7 7 0 0 1 7 7M5 6a13 13 0 0 1 13 13"/>"#,
    ),
    (
        0xF0A0,
        "fa_hdd",
        r#"<rect x="4" y="6" width="16" height="12"/><line x1="4" y1="13" x2="20" y2="13"/><circle cx="16" cy="16" r="1"/>"#,
    ),
    (
        0xF0A2,
        "fa_bell_o",
        r#"<path d="M6 16h12l-1.5-3V9a4.5 4.5 0 0 0-9 0v4zM10 19h4"/>"#,
    ),
    (
        0xF0AC,
        "fa_globe",
        r#"<circle cx="12" cy="12" r="9"/><line x1="3" y1="12" x2="21" y2="12"/><path d="M12 3a12 12 0 0 1 0 18M12 3a12 12 0 0 0 0 18"/>"#,
    ),
    (
        0xF0B1,
        "fa_briefcase",
        r#"<rect x="4" y="8" width="16" height="11"/><path d="M9 8V5h6v3M4 13h16"/>"#,
    ),
    (
        0xF0C3,
        "fa_flask",
        r#"<path d="M9 4h6M10 4v6l-5 9h14l-5-9V4"/>"#,
    ),
    (
        0xF0C5,
        "fa_copy",
        r#"<rect x="8" y="7" width="11" height="13"/><path d="M16 7V4H5v13h3"/>"#,
    ),
    (
        0xF0C7,
        "fa_save",
        r#"<path d="M5 4h11l3 3v13H5z"/><rect x="8" y="4" width="6" height="5"/><rect x="8" y="13" width="8" height="7"/>"#,
    ),
    (
        0xF0E0,
        "fa_envelope",
        r#"<rect x="3" y="6" width="18" height="12"/><path d="M3 7l9 6 9-6"/>"#,
    ),
    (
        0xF0EA,
        "fa_clipboard",
        r#"<rect x="5" y="5" width="14" height="16"/><rect x="9" y="3" width="6" height="3"/>"#,
    ),
    (
        0xF0EB,
        "fa_lightbulb",
        r#"<circle cx="12" cy="10" r="5"/><path d="M9 17h6M10 20h4"/>"#,
    ),
    (
        0xF11B,
        "fa_gamepad",
        r#"<rect x="3" y="8" width="18" height="9"/><line x1="8" y1="10.5" x2="8" y2="14.5"/><line x1="6" y1="12.5" x2="10" y2="12.5"/><circle cx="16" cy="12" r="1"/><circle cx="18" cy="14" r="1"/>"#,
    ),
    (
        0xF1C0,
        "fa_database",
        r#"<circle cx="12" cy="6" r="4"/><path d="M6 6v12a6 3 0 0 0 12 0V6M6 12a6 3 0 0 0 12 0"/>"#,
    ),
    (
        0xF1E6,
        "fa_plug",
        r#"<path d="M9 4v5M15 4v5M7 9h10v3a5 5 0 0 1-10 0zM12 17v4"/>"#,
    ),
    // 15 Octicons (0xF402..=0xF414)
    (
        0xF402,
        "oct_arrow_left",
        r#"<path d="M19 12H5M11 6l-6 6 6 6"/>"#,
    ),
    (
        0xF403,
        "oct_arrow_right",
        r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#,
    ),
    (
        0xF404,
        "oct_arrow_up",
        r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#,
    ),
    (
        0xF405,
        "oct_arrow_down",
        r#"<path d="M12 5v14M6 13l6 6 6-6"/>"#,
    ),
    (
        0xF409,
        "oct_bell",
        r#"<path d="M6 16h12l-1.5-3V9a4.5 4.5 0 0 0-9 0v4zM10 19h4"/>"#,
    ),
    (
        0xF40A,
        "oct_book",
        r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H5z"/><line x1="8" y1="8" x2="15" y2="8"/>"#,
    ),
    (
        0xF40B,
        "oct_bookmark",
        r#"<path d="M7 4h10v16l-5-3.5L7 20z"/>"#,
    ),
    (
        0xF40C,
        "oct_briefcase",
        r#"<rect x="4" y="8" width="16" height="11"/><path d="M9 8V5h6v3"/>"#,
    ),
    (
        0xF40D,
        "oct_broadcast",
        r#"<circle cx="12" cy="12" r="2"/><path d="M8 8a6 6 0 0 0 0 8M16 8a6 6 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14"/>"#,
    ),
    (
        0xF40E,
        "oct_bug",
        r#"<rect x="8" y="8" width="8" height="10"/><path d="M9 8V6a3 3 0 0 1 6 0v2M4 12h4M16 12h4"/>"#,
    ),
    (
        0xF40F,
        "oct_calendar",
        r#"<rect x="4" y="6" width="16" height="14"/><line x1="4" y1="10" x2="20" y2="10"/>"#,
    ),
    (0xF410, "oct_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (
        0xF411,
        "oct_checklist",
        r#"<path d="M4 8l2 2 3-3M4 15l2 2 3-3M12 8h8M12 15h8"/>"#,
    ),
    (0xF413, "oct_chevron_down", r#"<path d="M6 9l6 6 6-6"/>"#),
    (0xF414, "oct_chevron_left", r#"<path d="M15 6l-6 6 6 6"/>"#),
    // 15 Plane-15 Material Design Icons (0xF006A..=0xF1062)
    (
        0xF006A,
        "md_bell",
        r#"<path d="M6 16h12l-1.5-3V9a4.5 4.5 0 0 0-9 0v4zM10 19h4"/>"#,
    ),
    (
        0xF00B2,
        "md_book",
        r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H5z"/><line x1="5" y1="16" x2="19" y2="16"/>"#,
    ),
    (0xF012A, "md_check", r#"<path d="M4 12l5 5 11-11"/>"#),
    (
        0xF018B,
        "md_code_tags",
        r#"<path d="M9 8l-5 4 5 4M15 8l5 4-5 4"/>"#,
    ),
    (
        0xF01BC,
        "md_console",
        r#"<rect x="3" y="5" width="18" height="14"/><path d="M7 9l3 3-3 3M12 15h5"/>"#,
    ),
    (
        0xF0219,
        "md_file_code",
        r#"<path d="M6 3h9l4 4v14H6z"/><path d="M10 12l-2 2 2 2M14 12l2 2-2 2"/>"#,
    ),
    (
        0xF0256,
        "md_folder_open",
        r#"<path d="M3 8h7l2 2h9v9H3z"/>"#,
    ),
    (
        0xF02A5,
        "md_git",
        r#"<circle cx="7" cy="6" r="2"/><circle cx="7" cy="18" r="2"/><circle cx="17" cy="9" r="2"/><path d="M7 8v8M9 6h5a3 3 0 0 1 3 3"/>"#,
    ),
    (
        0xF031B,
        "md_language_c",
        r#"<path d="M16 7a6 6 0 1 0 0 10"/>"#,
    ),
    (
        0xF031C,
        "md_language_cpp",
        r#"<path d="M12 7a5 5 0 1 0 0 10M15 12h3M16.5 10.5v3M19.5 12h2M20.5 10.5v3"/>"#,
    ),
    (
        0xF0321,
        "md_language_python",
        r#"<rect x="6" y="4" width="9" height="8"/><rect x="9" y="12" width="9" height="8"/>"#,
    ),
    (
        0xF035B,
        "md_magnify",
        r#"<circle cx="11" cy="11" r="6"/><line x1="15.5" y1="15.5" x2="20" y2="20"/>"#,
    ),
    (
        0xF048D,
        "md_shield_check",
        r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-5"/>"#,
    ),
    (
        0xF06A8,
        "md_rocket",
        r#"<path d="M12 3c4 3 5 8 4 13l-4 3-4-3c-1-5 0-10 4-13z"/><circle cx="12" cy="10" r="1.5"/>"#,
    ),
    (
        0xF1062,
        "md_sparkles",
        r#"<path d="M12 3l2 6 6 2-6 2-2 6-2-6-6-2 6-2z"/>"#,
    ),
];
