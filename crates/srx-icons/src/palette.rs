//! Canonical color tokens and WCAG 2.1 contrast helpers (`brand/ICONOGRAPHY.md` Section 2).

use serde::{Deserialize, Serialize};

/// Canonical sRGB triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Creates an sRGB color value.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Supported iconography color theme variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ThemeVariant {
    #[default]
    Dark,
    Light,
    HighContrastDark,
    HighContrastLight,
}

/// Canonical Sharbh semantic color tokens (`specs/surfaces.md` Section 2.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorToken {
    ObsidianSlate,
    DeepVoid,
    ForgedRust,
    MoltenAmber,
    LuminousGold,
    CrimsonFury,
    StormCobalt,
    EmeraldSeal,
    SilverCrescent,
    MutedAsh,
}

impl ColorToken {
    /// All ten canonical tokens in specification order.
    pub const ALL: &'static [ColorToken] = &[
        Self::ObsidianSlate,
        Self::DeepVoid,
        Self::ForgedRust,
        Self::MoltenAmber,
        Self::LuminousGold,
        Self::CrimsonFury,
        Self::StormCobalt,
        Self::EmeraldSeal,
        Self::SilverCrescent,
        Self::MutedAsh,
    ];

    /// Foreground semantic tokens checked for WCAG contrast against canvas backgrounds.
    pub const FOREGROUND_TOKENS: &'static [ColorToken] = &[
        Self::ForgedRust,
        Self::MoltenAmber,
        Self::LuminousGold,
        Self::CrimsonFury,
        Self::StormCobalt,
        Self::EmeraldSeal,
        Self::SilverCrescent,
        Self::MutedAsh,
    ];

    /// Kebab-case token identifier matching `brand/ICONOGRAPHY.md`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ObsidianSlate => "obsidian-slate",
            Self::DeepVoid => "deep-void",
            Self::ForgedRust => "forged-rust",
            Self::MoltenAmber => "molten-amber",
            Self::LuminousGold => "luminous-gold",
            Self::CrimsonFury => "crimson-fury",
            Self::StormCobalt => "storm-cobalt",
            Self::EmeraldSeal => "emerald-seal",
            Self::SilverCrescent => "silver-crescent",
            Self::MutedAsh => "muted-ash",
        }
    }

    /// Canonical `#RRGGBB` hex string for the requested theme variant.
    pub const fn hex(self, variant: ThemeVariant) -> &'static str {
        match (self, variant) {
            // Dark palette (`brand/ICONOGRAPHY.md` Section 2)
            (Self::ObsidianSlate, ThemeVariant::Dark) => "#0D1117",
            (Self::DeepVoid, ThemeVariant::Dark) => "#070A0F",
            (Self::ForgedRust, ThemeVariant::Dark) => "#EA580C",
            (Self::MoltenAmber, ThemeVariant::Dark) => "#F59E0B",
            (Self::LuminousGold, ThemeVariant::Dark) => "#FDE68A",
            (Self::CrimsonFury, ThemeVariant::Dark) => "#F87171",
            (Self::StormCobalt, ThemeVariant::Dark) => "#38BDF8",
            (Self::EmeraldSeal, ThemeVariant::Dark) => "#16A34A",
            (Self::SilverCrescent, ThemeVariant::Dark) => "#F8FAFC",
            (Self::MutedAsh, ThemeVariant::Dark) => "#94A3B8",

            // Light palette (`brand/ICONOGRAPHY.md` Section 2)
            (Self::ObsidianSlate, ThemeVariant::Light) => "#FFFFFF",
            (Self::DeepVoid, ThemeVariant::Light) => "#F6F8FA",
            (Self::ForgedRust, ThemeVariant::Light) => "#C2410C",
            (Self::MoltenAmber, ThemeVariant::Light) => "#B45309",
            (Self::LuminousGold, ThemeVariant::Light) => "#92400E",
            (Self::CrimsonFury, ThemeVariant::Light) => "#B91C1C",
            (Self::StormCobalt, ThemeVariant::Light) => "#0369A1",
            (Self::EmeraldSeal, ThemeVariant::Light) => "#15803D",
            (Self::SilverCrescent, ThemeVariant::Light) => "#0F172A",
            (Self::MutedAsh, ThemeVariant::Light) => "#475569",

            // High-contrast dark palette (WCAG AAA >= 7:1 on #000000 and #0A0A0A)
            (Self::ObsidianSlate, ThemeVariant::HighContrastDark) => "#000000",
            (Self::DeepVoid, ThemeVariant::HighContrastDark) => "#0A0A0A",
            (Self::ForgedRust, ThemeVariant::HighContrastDark) => "#FF9248",
            (Self::MoltenAmber, ThemeVariant::HighContrastDark) => "#FCD34D",
            (Self::LuminousGold, ThemeVariant::HighContrastDark) => "#FEF08A",
            (Self::CrimsonFury, ThemeVariant::HighContrastDark) => "#FFA8A8",
            (Self::StormCobalt, ThemeVariant::HighContrastDark) => "#7DD3FC",
            (Self::EmeraldSeal, ThemeVariant::HighContrastDark) => "#4ADE80",
            (Self::SilverCrescent, ThemeVariant::HighContrastDark) => "#FFFFFF",
            (Self::MutedAsh, ThemeVariant::HighContrastDark) => "#CBD5E1",

            // High-contrast light palette (WCAG AAA >= 7:1 on #FFFFFF and #F2F2F2)
            (Self::ObsidianSlate, ThemeVariant::HighContrastLight) => "#FFFFFF",
            (Self::DeepVoid, ThemeVariant::HighContrastLight) => "#F2F2F2",
            (Self::ForgedRust, ThemeVariant::HighContrastLight) => "#7C2D12",
            (Self::MoltenAmber, ThemeVariant::HighContrastLight) => "#78350F",
            (Self::LuminousGold, ThemeVariant::HighContrastLight) => "#451A03",
            (Self::CrimsonFury, ThemeVariant::HighContrastLight) => "#7F1D1D",
            (Self::StormCobalt, ThemeVariant::HighContrastLight) => "#0C4A6E",
            (Self::EmeraldSeal, ThemeVariant::HighContrastLight) => "#14532D",
            (Self::SilverCrescent, ThemeVariant::HighContrastLight) => "#000000",
            (Self::MutedAsh, ThemeVariant::HighContrastLight) => "#334155",
        }
    }

    /// sRGB color bytes for the requested theme variant.
    pub const fn rgb(self, variant: ThemeVariant) -> Rgb {
        match (self, variant) {
            (Self::ObsidianSlate, ThemeVariant::Dark) => Rgb::new(0x0D, 0x11, 0x17),
            (Self::DeepVoid, ThemeVariant::Dark) => Rgb::new(0x07, 0x0A, 0x0F),
            (Self::ForgedRust, ThemeVariant::Dark) => Rgb::new(0xEA, 0x58, 0x0C),
            (Self::MoltenAmber, ThemeVariant::Dark) => Rgb::new(0xF5, 0x9E, 0x0B),
            (Self::LuminousGold, ThemeVariant::Dark) => Rgb::new(0xFD, 0xE6, 0x8A),
            (Self::CrimsonFury, ThemeVariant::Dark) => Rgb::new(0xF8, 0x71, 0x71),
            (Self::StormCobalt, ThemeVariant::Dark) => Rgb::new(0x38, 0xBD, 0xF8),
            (Self::EmeraldSeal, ThemeVariant::Dark) => Rgb::new(0x16, 0xA3, 0x4A),
            (Self::SilverCrescent, ThemeVariant::Dark) => Rgb::new(0xF8, 0xFA, 0xFC),
            (Self::MutedAsh, ThemeVariant::Dark) => Rgb::new(0x94, 0xA3, 0xB8),

            (Self::ObsidianSlate, ThemeVariant::Light) => Rgb::new(0xFF, 0xFF, 0xFF),
            (Self::DeepVoid, ThemeVariant::Light) => Rgb::new(0xF6, 0xF8, 0xFA),
            (Self::ForgedRust, ThemeVariant::Light) => Rgb::new(0xC2, 0x41, 0x0C),
            (Self::MoltenAmber, ThemeVariant::Light) => Rgb::new(0xB4, 0x53, 0x09),
            (Self::LuminousGold, ThemeVariant::Light) => Rgb::new(0x92, 0x40, 0x0E),
            (Self::CrimsonFury, ThemeVariant::Light) => Rgb::new(0xB9, 0x1C, 0x1C),
            (Self::StormCobalt, ThemeVariant::Light) => Rgb::new(0x03, 0x69, 0xA1),
            (Self::EmeraldSeal, ThemeVariant::Light) => Rgb::new(0x15, 0x80, 0x3D),
            (Self::SilverCrescent, ThemeVariant::Light) => Rgb::new(0x0F, 0x17, 0x2A),
            (Self::MutedAsh, ThemeVariant::Light) => Rgb::new(0x47, 0x55, 0x69),

            (Self::ObsidianSlate, ThemeVariant::HighContrastDark) => Rgb::new(0x00, 0x00, 0x00),
            (Self::DeepVoid, ThemeVariant::HighContrastDark) => Rgb::new(0x0A, 0x0A, 0x0A),
            (Self::ForgedRust, ThemeVariant::HighContrastDark) => Rgb::new(0xFF, 0x92, 0x48),
            (Self::MoltenAmber, ThemeVariant::HighContrastDark) => Rgb::new(0xFC, 0xD3, 0x4D),
            (Self::LuminousGold, ThemeVariant::HighContrastDark) => Rgb::new(0xFE, 0xF0, 0x8A),
            (Self::CrimsonFury, ThemeVariant::HighContrastDark) => Rgb::new(0xFF, 0xA8, 0xA8),
            (Self::StormCobalt, ThemeVariant::HighContrastDark) => Rgb::new(0x7D, 0xD3, 0xFC),
            (Self::EmeraldSeal, ThemeVariant::HighContrastDark) => Rgb::new(0x4A, 0xDE, 0x80),
            (Self::SilverCrescent, ThemeVariant::HighContrastDark) => Rgb::new(0xFF, 0xFF, 0xFF),
            (Self::MutedAsh, ThemeVariant::HighContrastDark) => Rgb::new(0xCB, 0xD5, 0xE1),

            (Self::ObsidianSlate, ThemeVariant::HighContrastLight) => Rgb::new(0xFF, 0xFF, 0xFF),
            (Self::DeepVoid, ThemeVariant::HighContrastLight) => Rgb::new(0xF2, 0xF2, 0xF2),
            (Self::ForgedRust, ThemeVariant::HighContrastLight) => Rgb::new(0x7C, 0x2D, 0x12),
            (Self::MoltenAmber, ThemeVariant::HighContrastLight) => Rgb::new(0x78, 0x35, 0x0F),
            (Self::LuminousGold, ThemeVariant::HighContrastLight) => Rgb::new(0x45, 0x1A, 0x03),
            (Self::CrimsonFury, ThemeVariant::HighContrastLight) => Rgb::new(0x7F, 0x1D, 0x1D),
            (Self::StormCobalt, ThemeVariant::HighContrastLight) => Rgb::new(0x0C, 0x4A, 0x6E),
            (Self::EmeraldSeal, ThemeVariant::HighContrastLight) => Rgb::new(0x14, 0x53, 0x2D),
            (Self::SilverCrescent, ThemeVariant::HighContrastLight) => Rgb::new(0x00, 0x00, 0x00),
            (Self::MutedAsh, ThemeVariant::HighContrastLight) => Rgb::new(0x33, 0x41, 0x55),
        }
    }
}

fn srgb_channel_to_linear(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG 2.1 relative luminance in `[0.0, 1.0]`.
pub fn relative_luminance(color: Rgb) -> f64 {
    0.2126 * srgb_channel_to_linear(color.r)
        + 0.7152 * srgb_channel_to_linear(color.g)
        + 0.0722 * srgb_channel_to_linear(color.b)
}

/// WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Returns `true` when `fg` against `bg` meets WCAG AA normal-text contrast (`>= 4.5:1`).
pub fn meets_wcag_aa(fg: Rgb, bg: Rgb) -> bool {
    contrast_ratio(fg, bg) >= 4.5
}

/// Returns `true` when `fg` against `bg` meets WCAG AAA contrast (`>= 7.0:1`).
pub fn meets_wcag_aaa(fg: Rgb, bg: Rgb) -> bool {
    contrast_ratio(fg, bg) >= 7.0
}

/// Minimum APCA-W3 `|Lc|` threshold for UI chrome and muted labels.
pub const APCA_LC_UI_MIN: f64 = 45.0;

/// Minimum APCA-W3 `|Lc|` threshold for fluent body text.
pub const APCA_LC_BODY_MIN: f64 = 60.0;

/// Minimum APCA-W3 `|Lc|` threshold for code and primary UI text.
pub const APCA_LC_CODE_MIN: f64 = 75.0;

/// Minimum APCA-W3 `|Lc|` threshold for high-contrast primary text.
pub const APCA_LC_HC_MIN: f64 = 90.0;

const APCA_MAIN_TRC: f64 = 2.4;
const APCA_S_RCO: f64 = 0.2126729;
const APCA_S_GCO: f64 = 0.7151522;
const APCA_S_BCO: f64 = 0.0721750;
const APCA_BLK_THRS: f64 = 0.022;
const APCA_BLK_CLMP: f64 = 1.414;
const APCA_DELTA_Y_MIN: f64 = 0.0005;
const APCA_NORM_BG: f64 = 0.56;
const APCA_NORM_TXT: f64 = 0.57;
const APCA_REV_BG: f64 = 0.65;
const APCA_REV_TXT: f64 = 0.62;
const APCA_SCALE_BOW: f64 = 1.14;
const APCA_SCALE_WOB: f64 = 1.14;
const APCA_LO_BOW_OFFSET: f64 = 0.027;
const APCA_LO_WOB_OFFSET: f64 = 0.027;
const APCA_LO_CLIP: f64 = 0.1;

fn apca_luminance(color: Rgb) -> f64 {
    let y = APCA_S_RCO * (f64::from(color.r) / 255.0).powf(APCA_MAIN_TRC)
        + APCA_S_GCO * (f64::from(color.g) / 255.0).powf(APCA_MAIN_TRC)
        + APCA_S_BCO * (f64::from(color.b) / 255.0).powf(APCA_MAIN_TRC);
    if y > APCA_BLK_THRS {
        y
    } else {
        y + (APCA_BLK_THRS - y).powf(APCA_BLK_CLMP)
    }
}

/// Computes signed W3C APCA-W3 (0.0.98G-4g) lightness contrast `Lc` in `[-108.0, 106.0]`.
///
/// Positive values indicate dark text on a light background.
/// Negative values indicate light text on a dark background.
pub fn apca_lc(text: Rgb, bg: Rgb) -> f64 {
    let y_txt = apca_luminance(text);
    let y_bg = apca_luminance(bg);
    if (y_bg - y_txt).abs() < APCA_DELTA_Y_MIN {
        return 0.0;
    }
    if y_bg > y_txt {
        let sapc = (y_bg.powf(APCA_NORM_BG) - y_txt.powf(APCA_NORM_TXT)) * APCA_SCALE_BOW;
        if sapc < APCA_LO_CLIP {
            0.0
        } else {
            (sapc - APCA_LO_BOW_OFFSET) * 100.0
        }
    } else {
        let sapc = (y_bg.powf(APCA_REV_BG) - y_txt.powf(APCA_REV_TXT)) * APCA_SCALE_WOB;
        if sapc > -APCA_LO_CLIP {
            0.0
        } else {
            (sapc + APCA_LO_WOB_OFFSET) * 100.0
        }
    }
}

/// Computes absolute W3C APCA-W3 (0.0.98G-4g) lightness contrast `|Lc|`.
pub fn apca_lc_abs(text: Rgb, bg: Rgb) -> f64 {
    apca_lc(text, bg).abs()
}

/// Returns `true` when `text` against `bg` meets APCA UI contrast (`|Lc| >= 45.0`).
pub fn meets_apca_ui(text: Rgb, bg: Rgb) -> bool {
    apca_lc_abs(text, bg) >= APCA_LC_UI_MIN
}

/// Returns `true` when `text` against `bg` meets APCA body-text contrast (`|Lc| >= 60.0`).
pub fn meets_apca_body(text: Rgb, bg: Rgb) -> bool {
    apca_lc_abs(text, bg) >= APCA_LC_BODY_MIN
}

/// Returns `true` when `text` against `bg` meets APCA code-text contrast (`|Lc| >= 75.0`).
pub fn meets_apca_code(text: Rgb, bg: Rgb) -> bool {
    apca_lc_abs(text, bg) >= APCA_LC_CODE_MIN
}

/// Returns `true` when `text` against `bg` meets APCA high-contrast text (`|Lc| >= 90.0`).
pub fn meets_apca_hc(text: Rgb, bg: Rgb) -> bool {
    apca_lc_abs(text, bg) >= APCA_LC_HC_MIN
}
