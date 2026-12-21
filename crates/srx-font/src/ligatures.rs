//! Rust and Shulni (`.sn`) programming ligature outlines and OpenType `GSUB` rules.

use crate::latin::{FontStyle, FontWeight, GeneratedGlyph};
use crate::outline::{
    CAP_HEIGHT, DESCENDER, GlyphOutline, ITALIC_SLANT_TAN, MONO_ADVANCE, X_HEIGHT,
};

/// Ligature definition mapping an ASCII operator sequence to a continuous glyph.
#[derive(Debug, Clone)]
pub struct LigatureSpec {
    pub sequence: &'static str,
    pub glyph: GeneratedGlyph,
}

/// Builds all 19 canonical Rust and Shulni (`.sn`) coding ligatures.
/// Three-character sequences precede two-character prefixes for longest-match `GSUB` lookup.
#[must_use]
pub fn build_coding_ligatures(weight: FontWeight, style: FontStyle) -> Vec<LigatureSpec> {
    let s = weight.stroke() * 0.88;
    let cy = f64::from(X_HEIGHT) * 0.58;
    let cap = f64::from(CAP_HEIGHT);
    let desc = f64::from(DESCENDER);
    let cell = f64::from(MONO_ADVANCE);
    let italic_pivot = f64::from(X_HEIGHT) * 0.35;

    let mut out = Vec::with_capacity(19);
    let mut push = |seq: &'static str, name: &str, mut outline: GlyphOutline| {
        if style.is_italic() {
            outline.shear_italic(ITALIC_SLANT_TAN, italic_pivot);
        }
        let cells = seq.len() as u16;
        out.push(LigatureSpec {
            sequence: seq,
            glyph: GeneratedGlyph {
                name: name.to_owned(),
                codepoints: Vec::new(),
                advance: MONO_ADVANCE * cells,
                outline,
            },
        });
    };

    // --- 3-character sequences ---
    // === (strict triple bar)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        for dy in [-230.0, 0.0, 230.0] {
            o.add_stroke_segment(160.0, cy + dy, w - 160.0, cy + dy, s * 0.84);
        }
        push("===", "lig_triple_eq", o);
    }
    // <-> (bidirectional arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        o.add_stroke_segment(200.0, cy, w - 200.0, cy, s);
        o.add_stroke_polyline(
            &[(620.0, cy + 340.0), (200.0, cy), (620.0, cy - 340.0)],
            s,
            false,
        );
        o.add_stroke_polyline(
            &[
                (w - 620.0, cy + 340.0),
                (w - 200.0, cy),
                (w - 620.0, cy - 340.0),
            ],
            s,
            false,
        );
        push("<->", "lig_bidir_arrow", o);
    }
    // ..= (inclusive range)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        o.add_circle(480.0, 140.0, s * 0.66, true);
        o.add_circle(1220.0, 140.0, s * 0.66, true);
        o.add_stroke_segment(1820.0, cy + 160.0, w - 180.0, cy + 160.0, s * 0.9);
        o.add_stroke_segment(1820.0, cy - 160.0, w - 180.0, cy - 160.0, s * 0.9);
        push("..=", "lig_range_eq", o);
    }

    // --- 2-character sequences ---
    // -> (right thin arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(180.0, cy, w - 200.0, cy, s);
        o.add_stroke_polyline(
            &[
                (w - 680.0, cy + 360.0),
                (w - 200.0, cy),
                (w - 680.0, cy - 360.0),
            ],
            s,
            false,
        );
        push("->", "lig_arrow_right", o);
    }
    // => (fat arrow / match arm)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(180.0, cy + 160.0, w - 420.0, cy + 160.0, s * 0.9);
        o.add_stroke_segment(180.0, cy - 160.0, w - 420.0, cy - 160.0, s * 0.9);
        o.add_stroke_polyline(
            &[
                (w - 720.0, cy + 400.0),
                (w - 200.0, cy),
                (w - 720.0, cy - 400.0),
            ],
            s * 0.94,
            false,
        );
        push("=>", "lig_fat_arrow", o);
    }
    // <- (left thin arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(200.0, cy, w - 180.0, cy, s);
        o.add_stroke_polyline(
            &[(680.0, cy + 360.0), (200.0, cy), (680.0, cy - 360.0)],
            s,
            false,
        );
        push("<-", "lig_arrow_left", o);
    }
    // :: (path separator)
    {
        let mut o = GlyphOutline::empty();
        for x in [cell * 0.62, cell * 1.38] {
            o.add_circle(x, s * 0.72, s * 0.68, true);
            o.add_circle(x, f64::from(X_HEIGHT) * 0.84, s * 0.68, true);
        }
        push("::", "lig_path_sep", o);
    }
    // |> (Shulni forward pipe)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(420.0, desc * 0.55, 420.0, cap * 0.92, s * 0.92);
        o.add_polygon(
            &[(760.0, cy + 360.0), (w - 220.0, cy), (760.0, cy - 360.0)],
            true,
        );
        push("|>", "lig_pipe_fwd", o);
    }
    // <| (Shulni backward pipe)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(w - 420.0, desc * 0.55, w - 420.0, cap * 0.92, s * 0.92);
        o.add_polygon(
            &[
                (w - 760.0, cy + 360.0),
                (220.0, cy),
                (w - 760.0, cy - 360.0),
            ],
            true,
        );
        push("<|", "lig_pipe_bwd", o);
    }
    // != (not equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(220.0, cy + 170.0, w - 220.0, cy + 170.0, s * 0.92);
        o.add_stroke_segment(220.0, cy - 170.0, w - 220.0, cy - 170.0, s * 0.92);
        o.add_stroke_segment(cell * 0.62, cy - 420.0, cell * 1.38, cy + 420.0, s * 0.88);
        push("!=", "lig_not_eq", o);
    }
    // == (double equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_segment(200.0, cy + 170.0, w - 200.0, cy + 170.0, s * 0.92);
        o.add_stroke_segment(200.0, cy - 170.0, w - 200.0, cy - 170.0, s * 0.92);
        push("==", "lig_eq_eq", o);
    }
    // <= (less than or equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_polyline(
            &[
                (w - 280.0, cy + 400.0),
                (260.0, cy + 120.0),
                (w - 280.0, cy - 160.0),
            ],
            s * 0.92,
            false,
        );
        o.add_stroke_segment(260.0, cy - 360.0, w - 280.0, cy - 360.0, s * 0.92);
        push("<=", "lig_le", o);
    }
    // >= (greater than or equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_polyline(
            &[
                (280.0, cy + 400.0),
                (w - 260.0, cy + 120.0),
                (280.0, cy - 160.0),
            ],
            s * 0.92,
            false,
        );
        o.add_stroke_segment(280.0, cy - 360.0, w - 260.0, cy - 360.0, s * 0.92);
        push(">=", "lig_ge", o);
    }
    // .. (exclusive range)
    {
        let mut o = GlyphOutline::empty();
        o.add_circle(cell * 0.62, 140.0, s * 0.68, true);
        o.add_circle(cell * 1.38, 140.0, s * 0.68, true);
        push("..", "lig_range", o);
    }
    // && (logical and)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(520.0, 120.0, 1200.0, cap * 0.88, s * 0.92);
        o.add_stroke_segment(1200.0, cap * 0.88, 1880.0, 120.0, s * 0.92);
        push("&&", "lig_logic_and", o);
    }
    // || (logical or)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(cell * 0.72, desc * 0.75, cell * 0.72, cap * 1.02, s * 0.90);
        o.add_stroke_segment(cell * 1.28, desc * 0.75, cell * 1.28, cap * 1.02, s * 0.90);
        push("||", "lig_logic_or", o);
    }
    // // (line comment)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(360.0, desc * 0.55, 1100.0, cap * 0.98, s * 0.86);
        o.add_stroke_segment(1260.0, desc * 0.55, 2000.0, cap * 0.98, s * 0.86);
        push("//", "lig_slash_slash", o);
    }
    // /* (block comment open)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(280.0, desc * 0.55, 1080.0, cap * 0.98, s * 0.88);
        let cx = 1660.0;
        let r = 280.0;
        for k in 0..3 {
            let a = (k as f64) * std::f64::consts::PI / 3.0 + std::f64::consts::FRAC_PI_2;
            o.add_stroke_segment(
                cx - r * a.cos(),
                cy - r * a.sin(),
                cx + r * a.cos(),
                cy + r * a.sin(),
                s * 0.76,
            );
        }
        push("/*", "lig_comment_open", o);
    }
    // */ (block comment close)
    {
        let mut o = GlyphOutline::empty();
        let cx = 740.0;
        let r = 280.0;
        for k in 0..3 {
            let a = (k as f64) * std::f64::consts::PI / 3.0 + std::f64::consts::FRAC_PI_2;
            o.add_stroke_segment(
                cx - r * a.cos(),
                cy - r * a.sin(),
                cx + r * a.cos(),
                cy + r * a.sin(),
                s * 0.76,
            );
        }
        o.add_stroke_segment(1320.0, desc * 0.55, 2120.0, cap * 0.98, s * 0.88);
        push("*/", "lig_comment_close", o);
    }

    out
}
