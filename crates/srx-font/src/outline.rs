//! TrueType quadratic Bezier contour engine and winding normalizer.

use std::f64::consts::PI;

/// Canonical design grid units per em.
pub const UPEM: i16 = 2048;
/// Typographic ascender in font units.
pub const ASCENDER: i16 = 1640;
/// Typographic descender in font units.
pub const DESCENDER: i16 = -408;
/// Line gap in font units.
pub const LINE_GAP: i16 = 0;
/// Capital letter height.
pub const CAP_HEIGHT: i16 = 1460;
/// Lowercase x-height.
pub const X_HEIGHT: i16 = 1080;
/// Strict monospace single-cell advance width.
pub const MONO_ADVANCE: u16 = 1200;
/// Normal-width Nerd Font icon advance width (1.5x mono cell).
pub const NORMAL_ICON_ADVANCE: u16 = 1800;
/// Horizontal shear tangent for -11 degree italic slant (`tan(11°)`).
pub const ITALIC_SLANT_TAN: f64 = 0.194_380_309_1;

/// Single TrueType contour point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i16,
    pub y: i16,
    pub on_curve: bool,
}

impl Point {
    #[must_use]
    pub const fn on(x: i16, y: i16) -> Self {
        Self {
            x,
            y,
            on_curve: true,
        }
    }

    #[must_use]
    pub const fn off(x: i16, y: i16) -> Self {
        Self {
            x,
            y,
            on_curve: false,
        }
    }
}

/// Closed quadratic Bezier contour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contour(pub Vec<Point>);

impl Contour {
    /// Computes twice the signed polygon area in Y-up coordinates.
    /// Negative area indicates clockwise winding (TrueType outer contour).
    /// Positive area indicates counter-clockwise winding (TrueType inner hole).
    #[must_use]
    pub fn signed_area_2x(&self) -> f64 {
        let n = self.0.len();
        if n < 3 {
            return 0.0;
        }
        let mut sum = 0.0_f64;
        for i in 0..n {
            let p0 = self.0[i];
            let p1 = self.0[(i + 1) % n];
            sum += f64::from(p0.x) * f64::from(p1.y) - f64::from(p1.x) * f64::from(p0.y);
        }
        sum
    }

    /// Reverses point order so winding matches outer (clockwise) or inner (counter-clockwise).
    pub fn ensure_winding(&mut self, clockwise: bool) {
        let area = self.signed_area_2x();
        let is_cw = area < 0.0;
        if area.abs() > f64::EPSILON && is_cw != clockwise {
            self.0.reverse();
        }
    }
}

/// Axis-aligned glyph bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BBox {
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
}

/// Complete vector glyph outline in TrueType quadratic coordinates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlyphOutline {
    pub contours: Vec<Contour>,
}

impl GlyphOutline {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            contours: Vec::new(),
        }
    }

    /// Computes tight bounding box across all contour points.
    #[must_use]
    pub fn bbox(&self) -> BBox {
        let mut x_min = i16::MAX;
        let mut y_min = i16::MAX;
        let mut x_max = i16::MIN;
        let mut y_max = i16::MIN;
        let mut any = false;
        for contour in &self.contours {
            for p in &contour.0 {
                any = true;
                x_min = x_min.min(p.x);
                y_min = y_min.min(p.y);
                x_max = x_max.max(p.x);
                y_max = y_max.max(p.y);
            }
        }
        if !any {
            BBox {
                x_min: 0,
                y_min: 0,
                x_max: 0,
                y_max: 0,
            }
        } else {
            BBox {
                x_min,
                y_min,
                x_max,
                y_max,
            }
        }
    }

    pub fn push_contour(&mut self, mut contour: Contour, clockwise: bool) {
        if contour.0.len() >= 3 {
            contour.ensure_winding(clockwise);
            self.contours.push(contour);
        }
    }

    pub fn merge(&mut self, mut other: Self) {
        self.contours.append(&mut other.contours);
    }

    /// Applies horizontal oblique shear for italic styles around `pivot_y`.
    pub fn shear_italic(&mut self, slant_tan: f64, pivot_y: f64) {
        for contour in &mut self.contours {
            for p in &mut contour.0 {
                let x = f64::from(p.x) + (f64::from(p.y) - pivot_y) * slant_tan;
                p.x = round_i16(x);
            }
        }
    }

    /// Applies affine scale and translation, clamping to `i16`.
    pub fn scale_and_translate(&mut self, sx: f64, sy: f64, dx: f64, dy: f64) {
        for contour in &mut self.contours {
            for p in &mut contour.0 {
                p.x = round_i16(f64::from(p.x) * sx + dx);
                p.y = round_i16(f64::from(p.y) * sy + dy);
            }
        }
    }

    /// Uniformly scales coordinates to fit a target `UPEM`.
    #[must_use]
    pub fn scaled_to_upem(&self, target_upem: u16) -> Self {
        let ratio = f64::from(target_upem) / f64::from(UPEM);
        let mut out = self.clone();
        out.scale_and_translate(ratio, ratio, 0.0, 0.0);
        out
    }

    /// Centers outline horizontally inside `target_advance` without distorting aspect ratio.
    pub fn center_in_advance(&mut self, target_advance: u16) {
        let b = self.bbox();
        if b.x_max <= b.x_min {
            return;
        }
        let current_center = (f64::from(b.x_min) + f64::from(b.x_max)) * 0.5;
        let dx = f64::from(target_advance) * 0.5 - current_center;
        self.scale_and_translate(1.0, 1.0, dx, 0.0);
    }

    /// Fits outline cleanly inside a box `(x0..x1, y0..y1)` preserving aspect ratio.
    pub fn fit_in_box(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        let b = self.bbox();
        let w = f64::from(b.x_max) - f64::from(b.x_min);
        let h = f64::from(b.y_max) - f64::from(b.y_min);
        if w <= 1.0 && h <= 1.0 {
            return;
        }
        let tw = x1 - x0;
        let th = y1 - y0;
        let sx = if w > 1.0 { tw / w } else { th / h };
        let sy = if h > 1.0 { th / h } else { tw / w };
        let s = sx.min(sy);
        let cx = (f64::from(b.x_min) + f64::from(b.x_max)) * 0.5;
        let cy = (f64::from(b.y_min) + f64::from(b.y_max)) * 0.5;
        let tcx = (x0 + x1) * 0.5;
        let tcy = (y0 + y1) * 0.5;
        self.scale_and_translate(s, s, tcx - cx * s, tcy - cy * s);
    }

    /// Adds a filled axis-aligned rectangle contour.
    pub fn add_rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, clockwise: bool) {
        let (lx, rx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (by, ty) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        if (rx - lx).abs() < 1.0 || (ty - by).abs() < 1.0 {
            return;
        }
        let pts = vec![
            Point::on(round_i16(lx), round_i16(by)),
            Point::on(round_i16(lx), round_i16(ty)),
            Point::on(round_i16(rx), round_i16(ty)),
            Point::on(round_i16(rx), round_i16(by)),
        ];
        self.push_contour(Contour(pts), clockwise);
    }

    /// Adds a filled rounded rectangle using quadratic Bezier corner arcs.
    pub fn add_rounded_rect(
        &mut self,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        r: f64,
        clockwise: bool,
    ) {
        let (lx, rx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (by, ty) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let rad = r.max(0.0).min((rx - lx) * 0.5).min((ty - by) * 0.5);
        if rad < 2.0 {
            self.add_rect(lx, by, rx, ty, clockwise);
            return;
        }
        let pts = vec![
            Point::on(round_i16(lx + rad), round_i16(by)),
            Point::off(round_i16(lx), round_i16(by)),
            Point::on(round_i16(lx), round_i16(by + rad)),
            Point::on(round_i16(lx), round_i16(ty - rad)),
            Point::off(round_i16(lx), round_i16(ty)),
            Point::on(round_i16(lx + rad), round_i16(ty)),
            Point::on(round_i16(rx - rad), round_i16(ty)),
            Point::off(round_i16(rx), round_i16(ty)),
            Point::on(round_i16(rx), round_i16(ty - rad)),
            Point::on(round_i16(rx), round_i16(by + rad)),
            Point::off(round_i16(rx), round_i16(by)),
            Point::on(round_i16(rx - rad), round_i16(by)),
        ];
        self.push_contour(Contour(pts), clockwise);
    }

    /// Adds a smooth 8-segment quadratic Bezier ellipse contour.
    pub fn add_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, clockwise: bool) {
        if rx < 1.0 || ry < 1.0 {
            return;
        }
        const SEGMENTS: usize = 8;
        let step = 2.0 * PI / (SEGMENTS as f64);
        let tan_half = crate::math::tan(step * 0.5);
        let mut pts = Vec::with_capacity(SEGMENTS * 2);
        for i in 0..SEGMENTS {
            let a0 = (i as f64) * step;
            let am = a0 + step * 0.5;
            // Start point on curve (reversed angle traversal gives clockwise)
            let ang = -a0;
            let x = cx + rx * crate::math::cos(ang);
            let y = cy + ry * crate::math::sin(ang);
            pts.push(Point::on(round_i16(x), round_i16(y)));
            let ctrl_ang = -am;
            let scale = 1.0 / crate::math::cos(step * 0.5);
            let _ = tan_half;
            let cx_p = cx + rx * scale * crate::math::cos(ctrl_ang);
            let cy_p = cy + ry * scale * crate::math::sin(ctrl_ang);
            pts.push(Point::off(round_i16(cx_p), round_i16(cy_p)));
        }
        self.push_contour(Contour(pts), clockwise);
    }

    /// Adds a circle contour.
    pub fn add_circle(&mut self, cx: f64, cy: f64, r: f64, clockwise: bool) {
        self.add_ellipse(cx, cy, r, r, clockwise);
    }

    /// Adds an annular ring (outer clockwise circle + inner counter-clockwise hole).
    pub fn add_ring(&mut self, cx: f64, cy: f64, outer_r: f64, inner_r: f64) {
        self.add_circle(cx, cy, outer_r, true);
        if inner_r >= 1.0 {
            self.add_circle(cx, cy, inner_r, false);
        }
    }

    /// Adds a filled polygon contour from `(x, y)` vertices.
    pub fn add_polygon(&mut self, vertices: &[(f64, f64)], clockwise: bool) {
        if vertices.len() < 3 {
            return;
        }
        let pts = vertices
            .iter()
            .map(|&(x, y)| Point::on(round_i16(x), round_i16(y)))
            .collect();
        self.push_contour(Contour(pts), clockwise);
    }

    /// Expands a single thick segment from `p0` to `p1` into a filled quadrilateral.
    pub fn add_stroke_segment(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, width: f64) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        let hw = width * 0.5;
        if len < 1.0 {
            self.add_circle(x0, y0, hw.max(1.0), true);
            return;
        }
        let nx = -dy / len * hw;
        let ny = dx / len * hw;
        let verts = [
            (x0 + nx, y0 + ny),
            (x1 + nx, y1 + ny),
            (x1 - nx, y1 - ny),
            (x0 - nx, y0 - ny),
        ];
        self.add_polygon(&verts, true);
    }

    /// Expands an open or closed polyline into clean joined stroke segments with round caps/joins.
    pub fn add_stroke_polyline(&mut self, pts: &[(f64, f64)], width: f64, closed: bool) {
        if pts.is_empty() {
            return;
        }
        let hw = width * 0.5;
        if pts.len() == 1 {
            self.add_circle(pts[0].0, pts[0].1, hw.max(1.0), true);
            return;
        }
        for pair in pts.windows(2) {
            self.add_stroke_segment(pair[0].0, pair[0].1, pair[1].0, pair[1].1, width);
        }
        if closed && let (Some(&last), Some(&first)) = (pts.last(), pts.first()) {
            let d = ((last.0 - first.0).powi(2) + (last.1 - first.1).powi(2)).sqrt();
            if d > 1.0 {
                self.add_stroke_segment(last.0, last.1, first.0, first.1, width);
            }
        }
        // Small join/cap disks smooth sharp corners and round line caps.
        let cap_r = hw * 0.99;
        if cap_r >= 4.0 {
            for &(x, y) in pts {
                self.add_circle(x, y, cap_r, true);
            }
        }
    }

    /// Adds a stroked arc centered at `(cx, cy)` with angles in radians.
    #[allow(clippy::too_many_arguments)]
    pub fn add_stroke_arc(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        start_rad: f64,
        end_rad: f64,
        width: f64,
        segments: usize,
    ) {
        let segs = segments.max(4);
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let t = (i as f64) / (segs as f64);
            let a = start_rad + (end_rad - start_rad) * t;
            pts.push((cx + rx * crate::math::cos(a), cy + ry * crate::math::sin(a)));
        }
        self.add_stroke_polyline(&pts, width, false);
    }

    /// Adds a hollow stroked rectangle frame (outer CW + inner CCW).
    pub fn add_stroke_rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, width: f64) {
        let (lx, rx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (by, ty) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let hw = width * 0.5;
        self.add_rect(lx - hw, by - hw, rx + hw, ty + hw, true);
        if (rx - lx) > width + 2.0 && (ty - by) > width + 2.0 {
            self.add_rect(lx + hw, by + hw, rx - hw, ty - hw, false);
        }
    }
}

/// Rounds `f64` half away from zero and clamps to `i16`.
#[must_use]
pub fn round_i16(v: f64) -> i16 {
    let r = if v >= 0.0 {
        (v + 0.5).floor()
    } else {
        (v - 0.5).ceil()
    };
    let clamped = r.clamp(f64::from(i16::MIN), f64::from(i16::MAX));
    clamped as i16
}
