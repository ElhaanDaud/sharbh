//! Clean-room pure-Rust `Register A` SVG-subset rasterizer (`1280x720` RGBA canvas).

use crate::error::PitchError;
use crate::png::encode_rgba_png;
use std::collections::BTreeMap;

pub const HERO_WIDTH: u32 = 1280;
pub const HERO_HEIGHT: u32 = 720;

#[derive(Debug, Clone)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct RectStyle {
    pub rx: f32,
    pub fill: Option<[u8; 4]>,
    pub stroke: Option<[u8; 4]>,
    pub stroke_w: f32,
}

impl Canvas {
    #[must_use]
    pub fn new(width: u32, height: u32, bg: [u8; 4]) -> Self {
        let count = (width as usize) * (height as usize);
        let mut rgba = Vec::with_capacity(count * 4);
        for _ in 0..count {
            rgba.extend_from_slice(&bg);
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    pub fn blend_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let alpha = color[3] as f32 / 255.0;
        let inv = 1.0 - alpha;
        self.rgba[idx] = (color[0] as f32 * alpha + self.rgba[idx] as f32 * inv).round() as u8;
        self.rgba[idx + 1] =
            (color[1] as f32 * alpha + self.rgba[idx + 1] as f32 * inv).round() as u8;
        self.rgba[idx + 2] =
            (color[2] as f32 * alpha + self.rgba[idx + 2] as f32 * inv).round() as u8;
        self.rgba[idx + 3] = 255;
    }

    pub fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, style: RectStyle) {
        let r = style.rx.max(0.0).min(w * 0.5).min(h * 0.5);
        let pad = style.stroke_w.ceil() as i32 + 1;
        let x0 = (x.floor() as i32 - pad).max(0);
        let y0 = (y.floor() as i32 - pad).max(0);
        let x1 = ((x + w).ceil() as i32 + pad).min(self.width as i32);
        let y1 = ((y + h).ceil() as i32 + pad).min(self.height as i32);
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let hw = w * 0.5 - r;
        let hh = h * 0.5 - r;

        for py in y0..y1 {
            for px in x0..x1 {
                let dx = ((px as f32 + 0.5) - cx).abs() - hw;
                let dy = ((py as f32 + 0.5) - cy).abs() - hh;
                let ox = dx.max(0.0);
                let oy = dy.max(0.0);
                let dist = (ox * ox + oy * oy).sqrt() + dx.max(dy).min(0.0) - r;
                if let Some(fc) = style.fill
                    && dist <= 0.0
                {
                    self.blend_pixel(px, py, fc);
                }
                if let Some(sc) = style.stroke
                    && style.stroke_w > 0.0
                    && dist.abs() <= style.stroke_w * 0.5
                {
                    self.blend_pixel(px, py, sc);
                }
            }
        }
    }

    pub fn fill_circle(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        fill: Option<[u8; 4]>,
        stroke: Option<[u8; 4]>,
        stroke_w: f32,
    ) {
        let pad = (r + stroke_w).ceil() as i32 + 1;
        let x0 = (cx.floor() as i32 - pad).max(0);
        let y0 = (cy.floor() as i32 - pad).max(0);
        let x1 = (cx.ceil() as i32 + pad).min(self.width as i32);
        let y1 = (cy.ceil() as i32 + pad).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px as f32 + 0.5) - cx;
                let dy = (py as f32 + 0.5) - cy;
                let dist = (dx * dx + dy * dy).sqrt() - r;
                if let Some(fc) = fill
                    && dist <= 0.0
                {
                    self.blend_pixel(px, py, fc);
                }
                if let Some(sc) = stroke
                    && stroke_w > 0.0
                    && dist.abs() <= stroke_w * 0.5
                {
                    self.blend_pixel(px, py, sc);
                }
            }
        }
    }

    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: [u8; 4], width: f32) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        let r = (width * 0.5).max(0.5);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let px = x1 + dx * t;
            let py = y1 + dy * t;
            let ir = r.ceil() as i32;
            for oy in -ir..=ir {
                for ox in -ir..=ir {
                    if ((ox * ox + oy * oy) as f32) <= r * r + 0.25 {
                        self.blend_pixel(px.round() as i32 + ox, py.round() as i32 + oy, color);
                    }
                }
            }
        }
    }

    pub fn fill_polygon(&mut self, pts: &[(f32, f32)], fill: [u8; 4]) {
        if pts.len() < 3 {
            return;
        }
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for &(_, y) in pts {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let y0 = (min_y.floor() as i32).max(0);
        let y1 = (max_y.ceil() as i32).min(self.height as i32 - 1);
        for y in y0..=y1 {
            let fy = y as f32 + 0.5;
            let mut xs = Vec::new();
            for i in 0..pts.len() {
                let (ax, ay) = pts[i];
                let (bx, by) = pts[(i + 1) % pts.len()];
                if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                    let t = (fy - ay) / (by - ay);
                    xs.push(ax + t * (bx - ax));
                }
            }
            xs.sort_by(f32::total_cmp);
            let mut k = 0;
            while k + 1 < xs.len() {
                let x_start = (xs[k].floor() as i32).max(0);
                let x_end = (xs[k + 1].ceil() as i32).min(self.width as i32 - 1);
                for x in x_start..=x_end {
                    self.blend_pixel(x, y, fill);
                }
                k += 2;
            }
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: [u8; 4],
        anchor: &str,
    ) {
        let scale = (size / 8.0).max(1.0).round() as i32;
        let char_w = 6 * scale;
        let total_w = (text.chars().count() as i32) * char_w;
        let start_x = match anchor {
            "middle" => x.round() as i32 - total_w / 2,
            "end" => x.round() as i32 - total_w,
            _ => x.round() as i32,
        };
        let start_y = y.round() as i32 - 6 * scale;
        for (idx, ch) in text.chars().enumerate() {
            let glyph = glyph_5x7(ch);
            let gx = start_x + (idx as i32) * char_w;
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 == 1 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                self.blend_pixel(
                                    gx + col * scale + sx,
                                    start_y + (row as i32) * scale + sy,
                                    color,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Rasterizes a sanitized `Register A` pitch SVG into a `1280x720` RGBA buffer.
pub fn rasterize_svg(svg: &str) -> Result<Canvas, PitchError> {
    let mut canvas = Canvas::new(HERO_WIDTH, HERO_HEIGHT, [0x0D, 0x11, 0x17, 0xFF]);
    let mut pos = 0usize;
    let bytes = svg.as_bytes();
    while let Some(rel) = svg[pos..].find('<') {
        let start = pos + rel;
        let Some(end_rel) = svg[start..].find('>') else {
            break;
        };
        let end = start + end_rel;
        let inner = svg[start + 1..end].trim();
        pos = end + 1;
        if inner.starts_with('?') || inner.starts_with('!') || inner.starts_with('/') {
            continue;
        }
        let self_closing = inner.ends_with('/');
        let tag_body = inner.trim_end_matches('/').trim();
        let (tag_name, attr_str) = match tag_body.find(|c: char| c.is_whitespace()) {
            Some(sp) => (&tag_body[..sp], &tag_body[sp + 1..]),
            None => (tag_body, ""),
        };
        let attrs = parse_attrs(attr_str);
        match tag_name {
            "rect" => {
                let x = parse_f32(&attrs, "x", 0.0);
                let y = parse_f32(&attrs, "y", 0.0);
                let w = parse_f32(&attrs, "width", 0.0);
                let h = parse_f32(&attrs, "height", 0.0);
                let rx = parse_f32(&attrs, "rx", 0.0);
                let fill = attrs.get("fill").and_then(|v| parse_color(v));
                let stroke = attrs.get("stroke").and_then(|v| parse_color(v));
                let sw = parse_f32(&attrs, "stroke-width", 1.0);
                canvas.fill_rounded_rect(
                    x,
                    y,
                    w,
                    h,
                    RectStyle {
                        rx,
                        fill,
                        stroke,
                        stroke_w: sw,
                    },
                );
            }
            "circle" => {
                let cx = parse_f32(&attrs, "cx", 0.0);
                let cy = parse_f32(&attrs, "cy", 0.0);
                let r = parse_f32(&attrs, "r", 0.0);
                let fill = attrs.get("fill").and_then(|v| parse_color(v));
                let stroke = attrs.get("stroke").and_then(|v| parse_color(v));
                let sw = parse_f32(&attrs, "stroke-width", 1.0);
                canvas.fill_circle(cx, cy, r, fill, stroke, sw);
            }
            "line" => {
                let x1 = parse_f32(&attrs, "x1", 0.0);
                let y1 = parse_f32(&attrs, "y1", 0.0);
                let x2 = parse_f32(&attrs, "x2", 0.0);
                let y2 = parse_f32(&attrs, "y2", 0.0);
                let stroke = attrs
                    .get("stroke")
                    .and_then(|v| parse_color(v))
                    .unwrap_or([0x94, 0xA3, 0xB8, 0xFF]);
                let sw = parse_f32(&attrs, "stroke-width", 2.0);
                canvas.draw_line(x1, y1, x2, y2, stroke, sw);
            }
            "polygon" => {
                if let Some(points_raw) = attrs.get("points") {
                    let pts = parse_points(points_raw);
                    if let Some(fill) = attrs.get("fill").and_then(|v| parse_color(v)) {
                        canvas.fill_polygon(&pts, fill);
                    }
                }
            }
            "text" if !self_closing => {
                let close_tag = "</text>";
                if let Some(close_rel) = svg[pos..].find(close_tag) {
                    let text_raw = &svg[pos..pos + close_rel];
                    let text = decode_xml_entities(text_raw).trim().to_owned();
                    pos += close_rel + close_tag.len();
                    let x = parse_f32(&attrs, "x", 0.0);
                    let y = parse_f32(&attrs, "y", 0.0);
                    let size = parse_f32(&attrs, "font-size", 18.0);
                    let fill = attrs
                        .get("fill")
                        .and_then(|v| parse_color(v))
                        .unwrap_or([0xF8, 0xFA, 0xFC, 0xFF]);
                    let anchor = attrs
                        .get("text-anchor")
                        .map(String::as_str)
                        .unwrap_or("start");
                    canvas.draw_text(&text, x, y, size, fill, anchor);
                }
            }
            _ => {}
        }
        if pos >= bytes.len() {
            break;
        }
    }
    Ok(canvas)
}

pub fn render_svg_to_png(svg: &str) -> Result<Vec<u8>, PitchError> {
    let canvas = rasterize_svg(svg)?;
    encode_rgba_png(canvas.width, canvas.height, &canvas.rgba)
}

fn parse_attrs(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let k_start = i;
        while i < bytes.len() && bytes[i] != b'=' && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let key = raw[k_start..i].trim().to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let quote = bytes[i];
        if quote != b'"' && quote != b'\'' {
            continue;
        }
        i += 1;
        let v_start = i;
        while i < bytes.len() && bytes[i] != quote {
            i += 1;
        }
        let val = raw[v_start..i].to_owned();
        if i < bytes.len() {
            i += 1;
        }
        if !key.is_empty() {
            map.insert(key, val);
        }
    }
    map
}

fn parse_f32(attrs: &BTreeMap<String, String>, key: &str, default: f32) -> f32 {
    attrs
        .get(key)
        .and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok())
        .unwrap_or(default)
}

fn parse_color(raw: &str) -> Option<[u8; 4]> {
    let s = raw.trim();
    if s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("transparent") {
        return None;
    }
    let hex = s.strip_prefix('#')?;
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some([r, g, b, 255])
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some([r, g, b, 255])
        }
        _ => None,
    }
}

fn parse_points(raw: &str) -> Vec<(f32, f32)> {
    let mut pts = Vec::new();
    for pair in raw.split_whitespace() {
        if let Some((xs, ys)) = pair.split_once(',')
            && let (Ok(x), Ok(y)) = (xs.parse::<f32>(), ys.parse::<f32>())
        {
            pts.push((x, y));
        }
    }
    pts
}

fn decode_xml_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#183;", ".")
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
        ],
        '.' | '·' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
        ',' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000,
        ],
        ':' => [
            0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000,
        ],
        '-' | '—' | '–' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '%' => [
            0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
        '<' => [
            0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010,
        ],
        '>' => [
            0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000,
        ],
        '(' => [
            0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
        ],
        ')' => [
            0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        ' ' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
        _ => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
    }
}
