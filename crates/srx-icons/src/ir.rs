//! Zero-dependency pure-Rust quarter-pixel (`0.25 px`) packed vector bytecode IR.
//!
//! Shared directly via `#[path]` by both `srx-icons` and `srx-font` so the font
//! compiler keeps zero external crates in `crates/srx-font/Cargo.lock`.

use std::fmt::Write as _;

/// Bias added to quarter-pixel signed coordinates so `u8` covers `-4.0..=59.75`.
pub const COORD_BIAS: i16 = 16;

/// End of bytecode stream (optional trailing sentinel).
pub const OP_END: u8 = 0x00;
/// Switch paint mode to solid stroke.
pub const OP_STYLE_STROKE: u8 = 0x01;
/// Switch paint mode to dashed stroke: `[dash_len, gap_len]`.
pub const OP_STYLE_STROKE_DASHED: u8 = 0x02;
/// Switch paint mode to clockwise filled contour.
pub const OP_STYLE_FILL_CW: u8 = 0x03;
/// Switch paint mode to counter-clockwise filled contour.
pub const OP_STYLE_FILL_CCW: u8 = 0x04;

/// Start a new subpath: `[x, y]`.
pub const OP_MOVE_TO: u8 = 0x10;
/// Line segment from current point: `[x, y]`.
pub const OP_LINE_TO: u8 = 0x11;
/// Quadratic Bezier segment: `[cx, cy, x, y]`.
pub const OP_QUAD_TO: u8 = 0x12;
/// Cubic Bezier segment: `[c1x, c1y, c2x, c2y, x, y]`.
pub const OP_CUBIC_TO: u8 = 0x13;
/// Endpoint SVG elliptical arc (x-axis rotation `0`): `[rx_len, ry_len, flags, x, y]`.
pub const OP_ARC_TO: u8 = 0x14;
/// Close current subpath back to its `MoveTo` origin.
pub const OP_CLOSE: u8 = 0x1F;

/// Circle primitive: `[cx, cy, r_len]`.
pub const OP_CIRCLE: u8 = 0x20;
/// Rounded rectangle primitive: `[x, y, w_len, h_len, rx_len]`.
pub const OP_ROUNDED_RECT: u8 = 0x21;
/// Solid round dot primitive (replaces `h.01` stroke hacks): `[cx, cy]`.
pub const OP_DOT: u8 = 0x22;

/// `OP_ARC_TO` flag for `large-arc-flag = 1`.
pub const ARC_LARGE: u8 = 0x01;
/// `OP_ARC_TO` flag for `sweep-flag = 1`.
pub const ARC_SWEEP: u8 = 0x02;
/// `OP_ARC_TO` flag for both `large-arc-flag = 1` and `sweep-flag = 1`.
pub const ARC_LARGE_SWEEP: u8 = 0x03;

/// Encodes an integer coordinate on the `24x24` grid at `0.25 px` resolution.
#[must_use]
pub const fn q(whole: i16) -> u8 {
    let raw = whole * 4 + COORD_BIAS;
    if raw < 0 {
        0
    } else if raw > 255 {
        255
    } else {
        raw as u8
    }
}

/// Encodes `whole + quarters/4.0` on the `24x24` grid at `0.25 px` resolution.
///
/// For negative coordinates pass explicit signed quarters (for example `q4(-1, -2)` = `-1.5`).
#[must_use]
pub const fn q4(whole: i16, quarters: i16) -> u8 {
    let raw = whole * 4 + quarters + COORD_BIAS;
    if raw < 0 {
        0
    } else if raw > 255 {
        255
    } else {
        raw as u8
    }
}

/// Encodes a non-negative length or radius (`0.0..=63.75`) at `0.25 px` resolution.
#[must_use]
pub const fn ql(whole: u16, quarters: u16) -> u8 {
    let raw = whole * 4 + quarters;
    if raw > 255 { 255 } else { raw as u8 }
}

/// Decodes a biased quarter-pixel coordinate byte into `f32` viewBox units.
#[must_use]
pub fn decode_coord(v: u8) -> f32 {
    (f32::from(v) - f32::from(COORD_BIAS)) * 0.25
}

/// Decodes an unsigned quarter-pixel length or radius byte into `f32` viewBox units.
#[must_use]
pub fn decode_len(v: u8) -> f32 {
    f32::from(v) * 0.25
}

/// Optical sizing tier defining output pixel size and compensating viewBox stroke width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OpticalSize {
    /// `16x16` dense UI chrome (`1.25 px` on screen).
    Size16,
    /// `20x20` toolbar controls (`1.375 px` on screen).
    Size20,
    /// `24x24` canonical baseline (`1.50 px` on screen).
    #[default]
    Size24,
    /// `48x48` living-room TV / hero cards (`2.50 dp` on screen).
    Size48Tv,
}

impl OpticalSize {
    /// All four optical tiers in ascending size order.
    pub const ALL: [Self; 4] = [Self::Size16, Self::Size20, Self::Size24, Self::Size48Tv];

    /// Rendered square edge size in pixels (or `dp` for TV).
    #[must_use]
    pub const fn px(self) -> u16 {
        match self {
            Self::Size16 => 16,
            Self::Size20 => 20,
            Self::Size24 => 24,
            Self::Size48Tv => 48,
        }
    }

    /// Compensating `stroke-width` in `24x24` viewBox coordinates.
    #[must_use]
    pub const fn viewbox_stroke_width(self) -> f32 {
        match self {
            Self::Size16 => 1.875,
            Self::Size20 => 1.65,
            Self::Size24 => 1.5,
            Self::Size48Tv => 1.25,
        }
    }

    /// Short human label for previews and CLI output.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Size16 => "16px",
            Self::Size20 => "20px",
            Self::Size24 => "24px",
            Self::Size48Tv => "48px TV",
        }
    }
}

/// Icon visual presentation style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconStyle {
    /// Standard monochrome line-art stroke.
    #[default]
    Outline,
    /// Active/selected variant adding a subtle `currentColor` tint inside closed shapes.
    Filled,
}

/// Active paint mode inside a vector bytecode stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaintMode {
    Stroke,
    StrokeDashed { dash_q: u8, gap_q: u8 },
    FillCw,
    FillCcw,
}

/// Decoded vector instruction from a packed `&[u8]` stream.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VectorCmd {
    StyleStroke,
    StyleStrokeDashed {
        dash_q: u8,
        gap_q: u8,
    },
    StyleFillCw,
    StyleFillCcw,
    MoveTo {
        x: f32,
        y: f32,
    },
    LineTo {
        x: f32,
        y: f32,
    },
    QuadTo {
        cx: f32,
        cy: f32,
        x: f32,
        y: f32,
    },
    CubicTo {
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
        x: f32,
        y: f32,
    },
    ArcTo {
        rx: f32,
        ry: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    },
    Close,
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    RoundedRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rx: f32,
    },
    Dot {
        cx: f32,
        cy: f32,
    },
}

/// Validation or decoding error returned for malformed vector bytecode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IrError {
    UnknownOpcode(u8),
    Truncated { op: u8 },
    EmptyIcon,
    OutOfBounds { coord: f32 },
    InvalidRadius,
    InvalidArcFlags(u8),
    PathCommandWithoutMove,
}

impl std::fmt::Display for IrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::UnknownOpcode(op) => write!(f, "unknown vector IR opcode 0x{op:02X}"),
            Self::Truncated { op } => write!(f, "truncated vector IR payload for opcode 0x{op:02X}"),
            Self::EmptyIcon => write!(f, "vector IR stream contains no drawable primitives"),
            Self::OutOfBounds { coord } => write!(f, "vector IR coordinate {coord} out of bounds"),
            Self::InvalidRadius => write!(f, "vector IR radius, width, or height must be positive"),
            Self::InvalidArcFlags(fl) => write!(f, "invalid vector IR arc flags 0x{fl:02X}"),
            Self::PathCommandWithoutMove => {
                write!(f, "vector IR path command appears before MoveTo")
            }
        }
    }
}

impl std::error::Error for IrError {}

/// Zero-allocation iterator decoding packed vector bytecode instructions.
#[derive(Debug, Clone)]
pub struct VectorIter<'a> {
    bytes: &'a [u8],
    pos: usize,
    done: bool,
}

impl<'a> VectorIter<'a> {
    /// Creates an iterator starting at byte `0`.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            pos: 0,
            done: false,
        }
    }

    fn take(&mut self, op: u8) -> Result<u8, IrError> {
        let Some(&b) = self.bytes.get(self.pos) else {
            self.done = true;
            return Err(IrError::Truncated { op });
        };
        self.pos += 1;
        Ok(b)
    }
}

impl Iterator for VectorIter<'_> {
    type Item = Result<VectorCmd, IrError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let &op = self.bytes.get(self.pos)?;
        self.pos += 1;
        let cmd = match op {
            OP_END => {
                self.done = true;
                return None;
            }
            OP_STYLE_STROKE => Ok(VectorCmd::StyleStroke),
            OP_STYLE_STROKE_DASHED => match (self.take(op), self.take(op)) {
                (Ok(dash_q), Ok(gap_q)) => Ok(VectorCmd::StyleStrokeDashed { dash_q, gap_q }),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            OP_STYLE_FILL_CW => Ok(VectorCmd::StyleFillCw),
            OP_STYLE_FILL_CCW => Ok(VectorCmd::StyleFillCcw),
            OP_MOVE_TO => match (self.take(op), self.take(op)) {
                (Ok(x), Ok(y)) => Ok(VectorCmd::MoveTo {
                    x: decode_coord(x),
                    y: decode_coord(y),
                }),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            OP_LINE_TO => match (self.take(op), self.take(op)) {
                (Ok(x), Ok(y)) => Ok(VectorCmd::LineTo {
                    x: decode_coord(x),
                    y: decode_coord(y),
                }),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            OP_QUAD_TO => {
                let (a, b, c, d) = (self.take(op), self.take(op), self.take(op), self.take(op));
                match (a, b, c, d) {
                    (Ok(cx), Ok(cy), Ok(x), Ok(y)) => Ok(VectorCmd::QuadTo {
                        cx: decode_coord(cx),
                        cy: decode_coord(cy),
                        x: decode_coord(x),
                        y: decode_coord(y),
                    }),
                    (Err(e), _, _, _)
                    | (_, Err(e), _, _)
                    | (_, _, Err(e), _)
                    | (_, _, _, Err(e)) => Err(e),
                }
            }
            OP_CUBIC_TO => {
                let res = (
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                );
                match res {
                    (Ok(c1x), Ok(c1y), Ok(c2x), Ok(c2y), Ok(x), Ok(y)) => Ok(VectorCmd::CubicTo {
                        c1x: decode_coord(c1x),
                        c1y: decode_coord(c1y),
                        c2x: decode_coord(c2x),
                        c2y: decode_coord(c2y),
                        x: decode_coord(x),
                        y: decode_coord(y),
                    }),
                    (Err(e), _, _, _, _, _)
                    | (_, Err(e), _, _, _, _)
                    | (_, _, Err(e), _, _, _)
                    | (_, _, _, Err(e), _, _)
                    | (_, _, _, _, Err(e), _)
                    | (_, _, _, _, _, Err(e)) => Err(e),
                }
            }
            OP_ARC_TO => {
                let res = (
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                );
                match res {
                    (Ok(rx), Ok(ry), Ok(flags), Ok(x), Ok(y)) => {
                        if (flags & !ARC_LARGE_SWEEP) != 0 {
                            self.done = true;
                            Err(IrError::InvalidArcFlags(flags))
                        } else {
                            Ok(VectorCmd::ArcTo {
                                rx: decode_len(rx),
                                ry: decode_len(ry),
                                large_arc: (flags & ARC_LARGE) != 0,
                                sweep: (flags & ARC_SWEEP) != 0,
                                x: decode_coord(x),
                                y: decode_coord(y),
                            })
                        }
                    }
                    (Err(e), _, _, _, _)
                    | (_, Err(e), _, _, _)
                    | (_, _, Err(e), _, _)
                    | (_, _, _, Err(e), _)
                    | (_, _, _, _, Err(e)) => Err(e),
                }
            }
            OP_CLOSE => Ok(VectorCmd::Close),
            OP_CIRCLE => match (self.take(op), self.take(op), self.take(op)) {
                (Ok(cx), Ok(cy), Ok(r)) => Ok(VectorCmd::Circle {
                    cx: decode_coord(cx),
                    cy: decode_coord(cy),
                    r: decode_len(r),
                }),
                (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Err(e),
            },
            OP_ROUNDED_RECT => {
                let res = (
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                    self.take(op),
                );
                match res {
                    (Ok(x), Ok(y), Ok(w), Ok(h), Ok(rx)) => Ok(VectorCmd::RoundedRect {
                        x: decode_coord(x),
                        y: decode_coord(y),
                        w: decode_len(w),
                        h: decode_len(h),
                        rx: decode_len(rx),
                    }),
                    (Err(e), _, _, _, _)
                    | (_, Err(e), _, _, _)
                    | (_, _, Err(e), _, _)
                    | (_, _, _, Err(e), _)
                    | (_, _, _, _, Err(e)) => Err(e),
                }
            }
            OP_DOT => match (self.take(op), self.take(op)) {
                (Ok(cx), Ok(cy)) => Ok(VectorCmd::Dot {
                    cx: decode_coord(cx),
                    cy: decode_coord(cy),
                }),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            other => {
                self.done = true;
                Err(IrError::UnknownOpcode(other))
            }
        };
        Some(cmd)
    }
}

fn check_endpoint(v: f32) -> Result<(), IrError> {
    if !v.is_finite() || !(0.0..=24.0).contains(&v) {
        return Err(IrError::OutOfBounds { coord: v });
    }
    Ok(())
}

fn check_ctrl(v: f32) -> Result<(), IrError> {
    if !v.is_finite() || !(-4.0..=28.0).contains(&v) {
        return Err(IrError::OutOfBounds { coord: v });
    }
    Ok(())
}

/// Validates a packed vector bytecode stream and returns its decoded command count.
pub fn validate_bytecode(bytecode: &[u8]) -> Result<usize, IrError> {
    let mut count = 0usize;
    let mut drawables = 0usize;
    let mut has_move = false;

    for item in VectorIter::new(bytecode) {
        let cmd = item?;
        count += 1;
        match cmd {
            VectorCmd::StyleStroke
            | VectorCmd::StyleFillCw
            | VectorCmd::StyleFillCcw => {}
            VectorCmd::StyleStrokeDashed { dash_q, gap_q } => {
                if dash_q == 0 || gap_q == 0 {
                    return Err(IrError::InvalidRadius);
                }
            }
            VectorCmd::MoveTo { x, y } => {
                check_endpoint(x)?;
                check_endpoint(y)?;
                has_move = true;
            }
            VectorCmd::LineTo { x, y } => {
                if !has_move {
                    return Err(IrError::PathCommandWithoutMove);
                }
                check_endpoint(x)?;
                check_endpoint(y)?;
                drawables += 1;
            }
            VectorCmd::QuadTo { cx, cy, x, y } => {
                if !has_move {
                    return Err(IrError::PathCommandWithoutMove);
                }
                check_ctrl(cx)?;
                check_ctrl(cy)?;
                check_endpoint(x)?;
                check_endpoint(y)?;
                drawables += 1;
            }
            VectorCmd::CubicTo {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => {
                if !has_move {
                    return Err(IrError::PathCommandWithoutMove);
                }
                check_ctrl(c1x)?;
                check_ctrl(c1y)?;
                check_ctrl(c2x)?;
                check_ctrl(c2y)?;
                check_endpoint(x)?;
                check_endpoint(y)?;
                drawables += 1;
            }
            VectorCmd::ArcTo { rx, ry, x, y, .. } => {
                if !has_move {
                    return Err(IrError::PathCommandWithoutMove);
                }
                if !rx.is_finite() || !ry.is_finite() || rx <= 0.0 || ry <= 0.0 {
                    return Err(IrError::InvalidRadius);
                }
                check_endpoint(x)?;
                check_endpoint(y)?;
                drawables += 1;
            }
            VectorCmd::Close => {
                if !has_move {
                    return Err(IrError::PathCommandWithoutMove);
                }
            }
            VectorCmd::Circle { cx, cy, r } => {
                check_endpoint(cx)?;
                check_endpoint(cy)?;
                if !r.is_finite() || r <= 0.0 {
                    return Err(IrError::InvalidRadius);
                }
                drawables += 1;
            }
            VectorCmd::RoundedRect { x, y, w, h, rx } => {
                check_endpoint(x)?;
                check_endpoint(y)?;
                check_endpoint(x + w)?;
                check_endpoint(y + h)?;
                if !w.is_finite() || !h.is_finite() || !rx.is_finite() || w <= 0.0 || h <= 0.0 {
                    return Err(IrError::InvalidRadius);
                }
                drawables += 1;
            }
            VectorCmd::Dot { cx, cy } => {
                check_endpoint(cx)?;
                check_endpoint(cy)?;
                drawables += 1;
            }
        }
    }

    if drawables == 0 {
        return Err(IrError::EmptyIcon);
    }
    Ok(count)
}

fn fmt_num(out: &mut String, v: f32) {
    let scaled = (v * 1000.0).round();
    if scaled == 0.0 {
        out.push('0');
        return;
    }
    let abs = scaled.abs();
    let i_part = (abs / 1000.0).floor() as i64;
    let f_part = (abs - (i_part as f32) * 1000.0).round() as i64;
    if scaled < 0.0 {
        out.push('-');
    }
    let _ = write!(out, "{i_part}");
    if f_part != 0 {
        let mut frac = f_part;
        let mut width = 3usize;
        while frac % 10 == 0 && width > 1 {
            frac /= 10;
            width -= 1;
        }
        out.push('.');
        match width {
            3 => {
                let _ = write!(out, "{frac:03}");
            }
            2 => {
                let _ = write!(out, "{frac:02}");
            }
            _ => {
                let _ = write!(out, "{frac}");
            }
        }
    }
}

fn push_paint_attrs(out: &mut String, paint: PaintMode, style: IconStyle, closed: bool) {
    match paint {
        PaintMode::Stroke => {
            if matches!(style, IconStyle::Filled) && closed {
                out.push_str(r#" fill="currentColor" fill-opacity="0.22""#);
            }
        }
        PaintMode::StrokeDashed { dash_q, gap_q } => {
            out.push_str(r#" stroke-dasharray=""#);
            fmt_num(out, decode_len(dash_q));
            out.push(' ');
            fmt_num(out, decode_len(gap_q));
            out.push('"');
            if matches!(style, IconStyle::Filled) && closed {
                out.push_str(r#" fill="currentColor" fill-opacity="0.22""#);
            }
        }
        PaintMode::FillCw => {
            out.push_str(r#" fill="currentColor" stroke="none""#);
        }
        PaintMode::FillCcw => {
            out.push_str(r#" fill="currentColor" fill-rule="evenodd" stroke="none""#);
        }
    }
}

fn flush_path(
    out: &mut String,
    path_buf: &mut String,
    paint: PaintMode,
    style: IconStyle,
    has_close: &mut bool,
) {
    if path_buf.is_empty() {
        return;
    }
    out.push_str(r#"<path d=""#);
    out.push_str(path_buf);
    out.push('"');
    push_paint_attrs(out, paint, style, *has_close);
    out.push_str("/>");
    path_buf.clear();
    *has_close = false;
}

/// Renders packed vector IR bytecode into a deterministic, self-contained SVG string.
#[must_use]
pub fn render_svg(bytecode: &[u8], size: OpticalSize, style: IconStyle) -> String {
    let mut out = String::with_capacity(bytecode.len() * 6 + 180);
    let px = size.px();
    let sw = size.viewbox_stroke_width();
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{px}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width=""#
    );
    fmt_num(&mut out, sw);
    out.push_str(r#"" stroke-linecap="round" stroke-linejoin="round">"#);

    let mut paint = PaintMode::Stroke;
    let mut path_buf = String::new();
    let mut path_closed = false;

    for item in VectorIter::new(bytecode) {
        let Ok(cmd) = item else {
            break;
        };
        match cmd {
            VectorCmd::StyleStroke => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                paint = PaintMode::Stroke;
            }
            VectorCmd::StyleStrokeDashed { dash_q, gap_q } => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                paint = PaintMode::StrokeDashed { dash_q, gap_q };
            }
            VectorCmd::StyleFillCw => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                paint = PaintMode::FillCw;
            }
            VectorCmd::StyleFillCcw => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                paint = PaintMode::FillCcw;
            }
            VectorCmd::MoveTo { x, y } => {
                path_buf.push('M');
                fmt_num(&mut path_buf, x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, y);
            }
            VectorCmd::LineTo { x, y } => {
                path_buf.push('L');
                fmt_num(&mut path_buf, x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, y);
            }
            VectorCmd::QuadTo { cx, cy, x, y } => {
                path_buf.push('Q');
                fmt_num(&mut path_buf, cx);
                path_buf.push(' ');
                fmt_num(&mut path_buf, cy);
                path_buf.push(' ');
                fmt_num(&mut path_buf, x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, y);
            }
            VectorCmd::CubicTo {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => {
                path_buf.push('C');
                fmt_num(&mut path_buf, c1x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, c1y);
                path_buf.push(' ');
                fmt_num(&mut path_buf, c2x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, c2y);
                path_buf.push(' ');
                fmt_num(&mut path_buf, x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, y);
            }
            VectorCmd::ArcTo {
                rx,
                ry,
                large_arc,
                sweep,
                x,
                y,
            } => {
                path_buf.push('A');
                fmt_num(&mut path_buf, rx);
                path_buf.push(' ');
                fmt_num(&mut path_buf, ry);
                path_buf.push_str(" 0 ");
                path_buf.push(if large_arc { '1' } else { '0' });
                path_buf.push(' ');
                path_buf.push(if sweep { '1' } else { '0' });
                path_buf.push(' ');
                fmt_num(&mut path_buf, x);
                path_buf.push(' ');
                fmt_num(&mut path_buf, y);
            }
            VectorCmd::Close => {
                path_buf.push('Z');
                path_closed = true;
            }
            VectorCmd::Circle { cx, cy, r } => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                out.push_str(r#"<circle cx=""#);
                fmt_num(&mut out, cx);
                out.push_str(r#"" cy=""#);
                fmt_num(&mut out, cy);
                out.push_str(r#"" r=""#);
                fmt_num(&mut out, r);
                out.push('"');
                push_paint_attrs(&mut out, paint, style, true);
                out.push_str("/>");
            }
            VectorCmd::RoundedRect { x, y, w, h, rx } => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                out.push_str(r#"<rect x=""#);
                fmt_num(&mut out, x);
                out.push_str(r#"" y=""#);
                fmt_num(&mut out, y);
                out.push_str(r#"" width=""#);
                fmt_num(&mut out, w);
                out.push_str(r#"" height=""#);
                fmt_num(&mut out, h);
                out.push('"');
                if rx > 0.0 {
                    out.push_str(r#" rx=""#);
                    fmt_num(&mut out, rx);
                    out.push('"');
                }
                push_paint_attrs(&mut out, paint, style, true);
                out.push_str("/>");
            }
            VectorCmd::Dot { cx, cy } => {
                flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
                out.push_str(r#"<circle cx=""#);
                fmt_num(&mut out, cx);
                out.push_str(r#"" cy=""#);
                fmt_num(&mut out, cy);
                out.push_str(r#"" r=""#);
                fmt_num(&mut out, sw * 0.5);
                out.push_str(r#"" fill="currentColor" stroke="none"/>"#);
            }
        }
    }

    flush_path(&mut out, &mut path_buf, paint, style, &mut path_closed);
    out.push_str("</svg>");
    out
}
