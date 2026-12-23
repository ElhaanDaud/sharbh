//! Generated static theme tables, 3-axis headless `ThemeResolver`, and ANSI
//! projection helpers (`brand/tokens.toml`, `brand/DESIGN.md`).
//!
//! Zero heap allocation for theme switching, zero filesystem I/O, and `wasm32`-clean.

use crate::palette::ColorToken;

mod generated {
    #![allow(dead_code, clippy::redundant_static_lifetimes)]
    include!("../../../brand/generated/tokens.rs");
}

pub use generated::{
    ANSI, AnsiColor, AnsiTokens, CHROME, ChromeColor, ChromeTokens, DIFF, DiffTokens, FAMILY_COUNT,
    MOTION, MotionSpec, OutputCapability, ResolveInput, ResolvedTheme, Rgba8, SAFETY_CAPSULE_COUNT,
    SAFETY_CAPSULES, SPECS, STATIC_TABLE_BYTES, SYNTAX, SafetyCapsuleSet, SafetyCapsuleStyle,
    SafetyCapsuleVariant, SyntaxTokens, THEME_COUNT, THEMES, TOKENS_SCHEMA_SHA256, ThemeFamily,
    ThemeId, ThemePolarity, ThemeResolver, ThemeSelection, ThemeSource, ThemeSpec, spec_for,
};

/// Projects one canonical 10-variant `ColorToken` onto the active `ThemeSpec`.
pub const fn resolve_color_token(token: ColorToken, spec: &ThemeSpec) -> Rgba8 {
    let chrome = spec.chrome();
    match token {
        ColorToken::ObsidianSlate => chrome.bg_canvas,
        ColorToken::DeepVoid => chrome.bg_recessed,
        ColorToken::ForgedRust => chrome.accent_primary,
        ColorToken::MoltenAmber => chrome.status_warn,
        ColorToken::LuminousGold => chrome.focus_ring,
        ColorToken::CrimsonFury => chrome.status_fail,
        ColorToken::StormCobalt => chrome.status_info,
        ColorToken::EmeraldSeal => chrome.status_pass,
        ColorToken::SilverCrescent => chrome.fg_primary,
        ColorToken::MutedAsh => chrome.fg_muted,
    }
}

/// Resolves terminal output capability (Axis 3: `NO_COLOR`/`TERM=dumb` > `TrueColor` > `ANSI-256` > `ANSI-16`).
pub fn detect_output_capability(
    no_color: bool,
    term: Option<&str>,
    colorterm: Option<&str>,
) -> OutputCapability {
    if no_color || term.is_some_and(|t| t.trim().eq_ignore_ascii_case("dumb")) {
        return OutputCapability::NoColor;
    }
    if let Some(ct) = colorterm {
        let lower = ct.to_ascii_lowercase();
        if lower.contains("truecolor") || lower.contains("24bit") {
            return OutputCapability::TrueColor;
        }
    }
    if let Some(t) = term
        && t.to_ascii_lowercase().contains("256color")
    {
        return OutputCapability::Ansi256;
    }
    OutputCapability::Ansi16
}

/// Formats one foreground ANSI SGR sequence, or empty string for `AnsiColor::Reset`.
pub fn format_ansi_fg(color: AnsiColor) -> String {
    match color {
        AnsiColor::Reset => String::new(),
        AnsiColor::Index16(n) => {
            if n < 8 {
                format!("\x1b[{}m", 30 + n)
            } else if n < 16 {
                format!("\x1b[{}m", 90 + (n - 8))
            } else {
                String::new()
            }
        }
        AnsiColor::Index256(n) => format!("\x1b[38;5;{n}m"),
        AnsiColor::TrueColor(c) => format!("\x1b[38;2;{};{};{}m", c.r, c.g, c.b),
    }
}

/// Strips ANSI CSI/OSC/DCS/ESC escape sequences, control characters, and Unicode Bidi controls.
fn sanitize_capsule_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' || next == '\u{009C}' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    for next in chars.by_ref() {
                        if !('\x20'..='\x2F').contains(&next) {
                            break;
                        }
                    }
                }
                None => {}
            },
            '\u{009B}' => {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            '\u{0090}' | '\u{0098}' | '\u{009D}' | '\u{009E}' | '\u{009F}' => {
                while let Some(next) = chars.next() {
                    if next == '\x07' || next == '\u{009C}' {
                        break;
                    }
                    if next == '\x1b' && chars.peek() == Some(&'\\') {
                        let _ = chars.next();
                        break;
                    }
                }
            }
            _ => {
                if !ch.is_control() && !crate::repo_icon::is_bidi_control(ch) {
                    out.push(ch);
                }
            }
        }
    }
    out
}

/// Formats a terminal Safety Capsule line with bracketed marker and glyph silhouette (`INV-SURF-13`).
///
/// Emits zero `\x1b[` SGR sequences under `OutputCapability::NoColor`.
pub fn format_safety_capsule_line(
    marker: &str,
    glyph: &str,
    message: &str,
    fg: AnsiColor,
    cap: OutputCapability,
) -> String {
    let marker = sanitize_capsule_text(marker);
    let glyph = sanitize_capsule_text(glyph);
    let message = sanitize_capsule_text(message);
    if cap == OutputCapability::NoColor {
        return format!("[{marker}] {glyph} {message}");
    }
    let sgr = format_ansi_fg(fg);
    if sgr.is_empty() {
        format!("\x1b[1m[{marker}] {glyph}\x1b[0m {message}")
    } else {
        format!("\x1b[1m{sgr}[{marker}] {glyph}\x1b[0m {message}")
    }
}

/// Converts a generated `Rgba8` color into an opaque [`crate::palette::Rgb`] triplet.
pub const fn rgba8_to_rgb(c: Rgba8) -> crate::palette::Rgb {
    crate::palette::Rgb::new(c.r, c.g, c.b)
}

/// Exact combined static `.rodata` size in bytes of the materialized 22-theme tables.
pub const fn static_table_bytes() -> usize {
    STATIC_TABLE_BYTES
}
