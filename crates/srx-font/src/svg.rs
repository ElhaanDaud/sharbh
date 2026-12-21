//! Minimal pure-Rust SVG-to-TrueType outline compiler for 24x24 Lucide/Sharbh vector paths.

use crate::outline::{ASCENDER, DESCENDER, GlyphOutline, MONO_ADVANCE, NORMAL_ICON_ADVANCE};
use std::f64::consts::PI;

/// Icon cell width mode separating Normal (1.5x) and Mono (strict 1-cell) Nerd Fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconWidthMode {
    Normal,
    Mono,
}

impl IconWidthMode {
    #[must_use]
    pub const fn icon_advance(self) -> u16 {
        match self {
            Self::Normal => NORMAL_ICON_ADVANCE,
            Self::Mono => MONO_ADVANCE,
        }
    }
}

/// Compiles a 24x24 SVG snippet (`<path d="...">`, `<circle>`, `<rect>`, `<line>`) into a
/// centered TrueType glyph outline scaled for `mode` and `stroke_px`.
#[must_use]
pub fn compile_svg_icon(svg: &str, mode: IconWidthMode, stroke_px: f64) -> GlyphOutline {
    let mut outline = GlyphOutline::empty();
    let advance = f64::from(mode.icon_advance());
    let total_h = f64::from(ASCENDER) - f64::from(DESCENDER);
    let icon_size = match mode {
        IconWidthMode::Mono => (advance * 0.90).min(total_h * 0.72),
        IconWidthMode::Normal => (advance * 0.88).min(total_h * 0.82),
    };
    let scale = icon_size / 24.0;
    let x_off = (advance - icon_size) * 0.5;
    let y_center = (f64::from(ASCENDER) + f64::from(DESCENDER)) * 0.5;
    let y_top = y_center + icon_size * 0.5;
    let stroke_w = stroke_px * scale;

    let map = |x: f64, y: f64| (x_off + x * scale, y_top - y * scale);

    let mut pos = 0usize;
    let bytes = svg.as_bytes();
    while pos < bytes.len() {
        let Some(lt_rel) = svg[pos..].find('<') else {
            break;
        };
        let lt = pos + lt_rel;
        let Some(gt_rel) = svg[lt..].find('>') else {
            break;
        };
        let gt = lt + gt_rel;
        let tag = svg[lt + 1..gt].trim();
        pos = gt + 1;

        if let Some(rest) = tag.strip_prefix("path")
            && rest.starts_with(char::is_whitespace)
            && let Some(d) = extract_attr(rest, "d")
        {
            compile_path_d(&d, stroke_w, &map, &mut outline);
        } else if let Some(rest) = tag.strip_prefix("circle")
            && rest.starts_with(char::is_whitespace)
        {
            let cx = extract_f64(rest, "cx").unwrap_or(12.0);
            let cy = extract_f64(rest, "cy").unwrap_or(12.0);
            let r = extract_f64(rest, "r").unwrap_or(0.0);
            let (mcx, mcy) = map(cx, cy);
            let mr = r * scale;
            if mr > stroke_w * 0.6 {
                outline.add_ring(mcx, mcy, mr + stroke_w * 0.5, mr - stroke_w * 0.5);
            } else {
                outline.add_circle(mcx, mcy, mr.max(stroke_w * 0.55), true);
            }
        } else if let Some(rest) = tag.strip_prefix("rect")
            && rest.starts_with(char::is_whitespace)
        {
            let x = extract_f64(rest, "x").unwrap_or(0.0);
            let y = extract_f64(rest, "y").unwrap_or(0.0);
            let w = extract_f64(rest, "width").unwrap_or(0.0);
            let h = extract_f64(rest, "height").unwrap_or(0.0);
            let (x0, y1) = map(x, y);
            let (x1, y0) = map(x + w, y + h);
            let pts = [(x0, y0), (x0, y1), (x1, y1), (x1, y0)];
            outline.add_stroke_polyline(&pts, stroke_w, true);
        } else if let Some(rest) = tag.strip_prefix("line")
            && rest.starts_with(char::is_whitespace)
        {
            let x1 = extract_f64(rest, "x1").unwrap_or(0.0);
            let y1 = extract_f64(rest, "y1").unwrap_or(0.0);
            let x2 = extract_f64(rest, "x2").unwrap_or(0.0);
            let y2 = extract_f64(rest, "y2").unwrap_or(0.0);
            let (mx1, my1) = map(x1, y1);
            let (mx2, my2) = map(x2, y2);
            outline.add_stroke_segment(mx1, my1, mx2, my2, stroke_w);
        }
    }

    outline
}

fn extract_attr(attrs: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let idx = attrs.find(&needle)?;
    let start = idx + needle.len();
    let end = attrs[start..].find('"')?;
    Some(attrs[start..start + end].to_owned())
}

fn extract_f64(attrs: &str, name: &str) -> Option<f64> {
    extract_attr(attrs, name)?.trim().parse::<f64>().ok()
}

fn compile_path_d(
    d: &str,
    stroke_w: f64,
    map: &dyn Fn(f64, f64) -> (f64, f64),
    outline: &mut GlyphOutline,
) {
    let tokens = tokenize_path(d);
    let mut i = 0usize;
    let mut cmd = b'M';
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    let mut sx = 0.0_f64;
    let mut sy = 0.0_f64;
    let mut cur: Vec<(f64, f64)> = Vec::new();

    let flush = |pts: &mut Vec<(f64, f64)>, closed: bool, out: &mut GlyphOutline| {
        if pts.is_empty() {
            return;
        }
        let mapped: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| map(x, y)).collect();
        out.add_stroke_polyline(&mapped, stroke_w, closed);
        pts.clear();
    };

    while i < tokens.len() {
        match &tokens[i] {
            PathTok::Cmd(c) => {
                cmd = *c;
                i += 1;
                if matches!(cmd, b'Z' | b'z') {
                    flush(&mut cur, true, outline);
                    cx = sx;
                    cy = sy;
                }
            }
            PathTok::Num(_) => match cmd {
                b'M' | b'm' => {
                    let Some(x) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    flush(&mut cur, false, outline);
                    if cmd == b'm' {
                        cx += x;
                        cy += y;
                        cmd = b'l';
                    } else {
                        cx = x;
                        cy = y;
                        cmd = b'L';
                    }
                    sx = cx;
                    sy = cy;
                    cur.push((cx, cy));
                }
                b'L' | b'l' => {
                    let Some(x) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    if cmd == b'l' {
                        cx += x;
                        cy += y;
                    } else {
                        cx = x;
                        cy = y;
                    }
                    cur.push((cx, cy));
                }
                b'H' | b'h' => {
                    let Some(x) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    cx = if cmd == b'h' { cx + x } else { x };
                    cur.push((cx, cy));
                }
                b'V' | b'v' => {
                    let Some(y) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    cy = if cmd == b'v' { cy + y } else { y };
                    cur.push((cx, cy));
                }
                b'Q' | b'q' => {
                    let Some(x1) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y1) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(x2) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y2) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let (ax1, ay1, ax2, ay2) = if cmd == b'q' {
                        (cx + x1, cy + y1, cx + x2, cy + y2)
                    } else {
                        (x1, y1, x2, y2)
                    };
                    sample_quad(cx, cy, ax1, ay1, ax2, ay2, 8, &mut cur);
                    cx = ax2;
                    cy = ay2;
                }
                b'C' | b'c' => {
                    let Some(x1) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y1) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(x2) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y2) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(x3) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(y3) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let (ax1, ay1, ax2, ay2, ax3, ay3) = if cmd == b'c' {
                        (cx + x1, cy + y1, cx + x2, cy + y2, cx + x3, cy + y3)
                    } else {
                        (x1, y1, x2, y2, x3, y3)
                    };
                    sample_cubic(cx, cy, ax1, ay1, ax2, ay2, ax3, ay3, 10, &mut cur);
                    cx = ax3;
                    cy = ay3;
                }
                b'A' | b'a' => {
                    let Some(rx) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(ry) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(rot) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(large) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(sweep) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(ex) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let Some(ey) = take_num(&tokens, &mut i) else {
                        break;
                    };
                    let (aex, aey) = if cmd == b'a' {
                        (cx + ex, cy + ey)
                    } else {
                        (ex, ey)
                    };
                    sample_arc(
                        cx,
                        cy,
                        rx.abs(),
                        ry.abs(),
                        rot,
                        large > 0.5,
                        sweep > 0.5,
                        aex,
                        aey,
                        &mut cur,
                    );
                    cx = aex;
                    cy = aey;
                }
                _ => {
                    i += 1;
                }
            },
        }
    }
    flush(&mut cur, false, outline);
}

#[derive(Debug, Clone)]
enum PathTok {
    Cmd(u8),
    Num(f64),
}

fn take_num(tokens: &[PathTok], i: &mut usize) -> Option<f64> {
    if let Some(PathTok::Num(v)) = tokens.get(*i) {
        *i += 1;
        Some(*v)
    } else {
        None
    }
}

fn tokenize_path(d: &str) -> Vec<PathTok> {
    let mut out = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push(PathTok::Cmd(b));
            i += 1;
            continue;
        }
        let start = i;
        if b == b'-' || b == b'+' {
            i += 1;
        }
        let mut seen_dot = false;
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_digit() {
                i += 1;
            } else if c == b'.' && !seen_dot {
                seen_dot = true;
                i += 1;
            } else {
                break;
            }
        }
        if i > start
            && let Ok(val) = d[start..i].parse::<f64>()
        {
            out.push(PathTok::Num(val));
        } else {
            i += 1;
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn sample_quad(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    steps: usize,
    out: &mut Vec<(f64, f64)>,
) {
    for s in 1..=steps {
        let t = (s as f64) / (steps as f64);
        let mt = 1.0 - t;
        let x = mt * mt * x0 + 2.0 * mt * t * x1 + t * t * x2;
        let y = mt * mt * y0 + 2.0 * mt * t * y1 + t * t * y2;
        out.push((x, y));
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_cubic(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    x3: f64,
    y3: f64,
    steps: usize,
    out: &mut Vec<(f64, f64)>,
) {
    for s in 1..=steps {
        let t = (s as f64) / (steps as f64);
        let mt = 1.0 - t;
        let x = mt * mt * mt * x0 + 3.0 * mt * mt * t * x1 + 3.0 * mt * t * t * x2 + t * t * t * x3;
        let y = mt * mt * mt * y0 + 3.0 * mt * mt * t * y1 + 3.0 * mt * t * t * y2 + t * t * t * y3;
        out.push((x, y));
    }
}

/// Converts SVG endpoint arc parametrization to polyline points (W3C SVG 1.1 F.6.5).
#[allow(clippy::too_many_arguments)]
fn sample_arc(
    x1: f64,
    y1: f64,
    mut rx: f64,
    mut ry: f64,
    x_rot_deg: f64,
    large_arc: bool,
    sweep: bool,
    x2: f64,
    y2: f64,
    out: &mut Vec<(f64, f64)>,
) {
    if (x2 - x1).abs() < 1e-6 && (y2 - y1).abs() < 1e-6 {
        return;
    }
    if rx < 1e-6 || ry < 1e-6 {
        out.push((x2, y2));
        return;
    }
    let phi = x_rot_deg * PI / 180.0;
    let cos_p = phi.cos();
    let sin_p = phi.sin();
    let dx2 = (x1 - x2) * 0.5;
    let dy2 = (y1 - y2) * 0.5;
    let x1p = cos_p * dx2 + sin_p * dy2;
    let y1p = -sin_p * dx2 + cos_p * dy2;

    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }

    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-9);
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);
    let cx = cos_p * cxp - sin_p * cyp + (x1 + x2) * 0.5;
    let cy = sin_p * cxp + cos_p * cyp + (y1 + y2) * 0.5;

    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| -> f64 {
        let dot = ux * vx + uy * vy;
        let det = ux * vy - uy * vx;
        det.atan2(dot)
    };
    let vx1 = (x1p - cxp) / rx;
    let vy1 = (y1p - cyp) / ry;
    let vx2 = (-x1p - cxp) / rx;
    let vy2 = (-y1p - cyp) / ry;
    let theta1 = angle(1.0, 0.0, vx1, vy1);
    let mut dtheta = angle(vx1, vy1, vx2, vy2);
    if !sweep && dtheta > 0.0 {
        dtheta -= 2.0 * PI;
    } else if sweep && dtheta < 0.0 {
        dtheta += 2.0 * PI;
    }
    let steps = ((dtheta.abs() / (PI / 12.0)).ceil() as usize).clamp(4, 24);
    for s in 1..=steps {
        let t = (s as f64) / (steps as f64);
        let a = theta1 + dtheta * t;
        let ex = rx * a.cos();
        let ey = ry * a.sin();
        let px = cos_p * ex - sin_p * ey + cx;
        let py = sin_p * ex + cos_p * ey + cy;
        out.push((px, py));
    }
}
