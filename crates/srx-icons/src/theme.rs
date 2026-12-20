//! Generated static theme tables, 3-axis headless `ThemeResolver`, and ANSI
//! projection helpers (`brand/tokens.toml`, `brand/DESIGN.md`).
//!
//! Zero heap allocation for theme switching, zero filesystem I/O, and `wasm32`-clean.

use crate::palette::ColorToken;
use core::mem::size_of;

mod generated {
    #![allow(dead_code, clippy::redundant_static_lifetimes)]
    include!("../../../brand/generated/tokens.rs");
}

pub use generated::{
    AnsiColor, AnsiTokens, ChromeColor, ChromeTokens, DiffTokens, MOTION, MotionSpec,
    OutputCapability, ResolveInput, ResolvedTheme, Rgba8, SafetyCapsuleSet, SafetyCapsuleStyle,
    SyntaxTokens, THEMES, TOKENS_SCHEMA_SHA256, ThemeId, ThemeResolver, ThemeSelection, ThemeSpec,
};

/// Projects one canonical 10-variant `ColorToken` onto the active `ThemeSpec`.
pub const fn resolve_color_token(token: ColorToken, spec: &ThemeSpec) -> Rgba8 {
    match token {
        ColorToken::ObsidianSlate => spec.chrome.bg_canvas,
        ColorToken::DeepVoid => spec.chrome.bg_recessed,
        ColorToken::ForgedRust => spec.chrome.accent_primary,
        ColorToken::MoltenAmber => spec.chrome.status_warn,
        ColorToken::LuminousGold => spec.chrome.focus_ring,
        ColorToken::CrimsonFury => spec.chrome.status_fail,
        ColorToken::StormCobalt => spec.chrome.status_info,
        ColorToken::EmeraldSeal => spec.chrome.status_pass,
        ColorToken::SilverCrescent => spec.chrome.fg_primary,
        ColorToken::MutedAsh => spec.chrome.fg_muted,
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

/// Strips ANSI CSI/ESC escape sequences and control characters from untrusted capsule text.
fn sanitize_capsule_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                let _ = chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            continue;
        }
        if !ch.is_control() {
            out.push(ch);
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

/// Exact combined static size in bytes of the materialized `THEMES[7][2]` tables.
pub const fn static_table_bytes() -> usize {
    // 7 base + 7 CVD ChromeTokens, 7 shared SafetyCapsuleSet, 7 base + 7 CVD DiffTokens,
    // 7 shared AnsiTokens, 7 shared SyntaxTokens, 14 ThemeSpec, plus THEMES pointer table.
    14 * size_of::<ChromeTokens>()
        + 7 * size_of::<SafetyCapsuleSet>()
        + 14 * size_of::<DiffTokens>()
        + 7 * size_of::<AnsiTokens>()
        + 7 * size_of::<SyntaxTokens>()
        + 14 * size_of::<ThemeSpec>()
        + size_of::<[[&'static ThemeSpec; 2]; 7]>()
}
