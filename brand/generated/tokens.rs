// GENERATED FROM brand/tokens.toml — DO NOT EDIT BY HAND.
// Compile-checked as a no_std-friendly Rust library.

/// SHA-256 of LF-normalized `brand/tokens.toml`.
pub const TOKENS_SCHEMA_SHA256: &str = "c40409e68627bcbe80b3538fcf9aac2cc34e22ce202cef83fa4edd65dc5be8f1";

/// 8-bit sRGB color with alpha channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Terminal color projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Index16(u8),
    Index256(u8),
    TrueColor(Rgba8),
    Reset,
}

/// Terminal output capability axis (Axis 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputCapability {
    NoColor,
    Ansi16,
    Ansi256,
    TrueColor,
}

/// Built-in polarity theme identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Dark = 0,
    Light = 1,
    HcDark = 2,
    HcLight = 3,
    Parchment = 4,
    Twilight = 5,
    Oled = 6,
}

impl ThemeId {
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::HcDark => "hc-dark",
            Self::HcLight => "hc-light",
            Self::Parchment => "parchment",
            Self::Twilight => "twilight",
            Self::Oled => "oled",
        }
    }

    pub const fn is_high_contrast(self) -> bool {
        matches!(self, Self::HcDark | Self::HcLight)
    }

    pub const fn is_dark(self) -> bool {
        !matches!(self, Self::Light | Self::HcLight | Self::Parchment)
    }
}

/// Theme polarity paired with orthogonal CVD-safe modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeSelection {
    pub id: ThemeId,
    pub cvd_safe: bool,
}

/// User-themable chrome color wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChromeColor(pub Rgba8);

/// Canonical 10-variant Sharbh color token enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Sealed Safety Capsule chromatic style (private fields prevent user override).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafetyCapsuleStyle {
    bg: Rgba8,
    fg: Rgba8,
    border: Rgba8,
    outer_halo: Rgba8,
    outer_halo_px: u8,
    scrim_min_alpha: u8,
}

impl SafetyCapsuleStyle {
    const fn sealed(
        bg: Rgba8,
        fg: Rgba8,
        border: Rgba8,
        outer_halo: Rgba8,
        outer_halo_px: u8,
        scrim_min_alpha: u8,
    ) -> Self {
        Self {
            bg,
            fg,
            border,
            outer_halo,
            outer_halo_px,
            scrim_min_alpha,
        }
    }

    pub const fn bg(&self) -> Rgba8 { self.bg }
    pub const fn fg(&self) -> Rgba8 { self.fg }
    pub const fn border(&self) -> Rgba8 { self.border }
    pub const fn outer_halo(&self) -> Rgba8 { self.outer_halo }
    pub const fn outer_halo_px(&self) -> u8 { self.outer_halo_px }
    pub const fn scrim_min_alpha(&self) -> u8 { self.scrim_min_alpha }
}

/// All 12 sealed Safety Capsule style entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafetyCapsuleSet {
    pub cedar: SafetyCapsuleStyle,
    pub cedar_non_reversible: Rgba8,
    pub cedar_deny: Rgba8,
    pub cedar_allow: Rgba8,
    pub tainted: SafetyCapsuleStyle,
    pub tier1: SafetyCapsuleStyle,
    pub tier2: SafetyCapsuleStyle,
    pub tier3: SafetyCapsuleStyle,
    pub egress: SafetyCapsuleStyle,
    pub breaker: SafetyCapsuleStyle,
    pub punycode: SafetyCapsuleStyle,
    pub toolgate: SafetyCapsuleStyle,
    pub tv_readonly: SafetyCapsuleStyle,
    pub focus_ring_fg: Rgba8,
    pub focus_ring_border: Rgba8,
}

/// Theme chrome surfaces, text, borders, status, and Mermaid colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChromeTokens {
    pub bg_canvas: Rgba8,
    pub bg_recessed: Rgba8,
    pub bg_elevated: Rgba8,
    pub bg_overlay: Rgba8,
    pub bg_hover: Rgba8,
    pub bg_selection: Rgba8,
    pub fg_primary: Rgba8,
    pub fg_secondary: Rgba8,
    pub fg_muted: Rgba8,
    pub fg_inverse: Rgba8,
    pub fg_disabled: Rgba8,
    pub border_subtle: Rgba8,
    pub border_default: Rgba8,
    pub focus_ring: Rgba8,
    pub focus_ring_outer: Rgba8,
    pub accent_primary: Rgba8,
    pub accent_on_primary: Rgba8,
    pub status_pass: Rgba8,
    pub status_warn: Rgba8,
    pub status_fail: Rgba8,
    pub status_info: Rgba8,
    pub mermaid_bg: Rgba8,
    pub mermaid_fg: Rgba8,
    pub mermaid_edge: Rgba8,
    pub mermaid_accent: Rgba8,
}

/// Diff and hunk tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffTokens {
    pub add_bg: Rgba8,
    pub add_fg: Rgba8,
    pub add_word_bg: Rgba8,
    pub add_gutter: Rgba8,
    pub del_bg: Rgba8,
    pub del_fg: Rgba8,
    pub del_word_bg: Rgba8,
    pub del_gutter: Rgba8,
    pub change_bg: Rgba8,
    pub change_fg: Rgba8,
    pub change_word_bg: Rgba8,
    pub change_gutter: Rgba8,
    pub conflict_bg: Rgba8,
    pub conflict_fg: Rgba8,
    pub conflict_word_bg: Rgba8,
    pub conflict_gutter: Rgba8,
    pub hunk_bg: Rgba8,
    pub hunk_fg: Rgba8,
}

/// Terminal ANSI-16 and pre-computed ANSI-256 table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnsiTokens {
    pub palette16: [Rgba8; 16],
    pub palette256_indices: [u8; 16],
    pub terminal_bg: Rgba8,
    pub terminal_fg: Rgba8,
    pub cursor_bg: Rgba8,
    pub cursor_fg: Rgba8,
    pub selection_bg: Rgba8,
    pub role_pass: i8,
    pub role_warn: i8,
    pub role_fail: i8,
    pub role_info: i8,
    pub role_accent: i8,
    pub role_muted: i8,
    pub role_tainted: i8,
    pub role_diff_add: i8,
    pub role_diff_del: i8,
    pub role_diff_change: i8,
    pub role_hunk: i8,
    pub role_selection: i8,
}

impl AnsiTokens {
    pub const fn project_role(role_idx: i8, truecolor: Rgba8, idx256: u8, cap: OutputCapability) -> AnsiColor {
        match cap {
            OutputCapability::NoColor => AnsiColor::Reset,
            OutputCapability::Ansi16 => {
                if role_idx < 0 {
                    AnsiColor::Reset
                } else {
                    AnsiColor::Index16(role_idx as u8)
                }
            }
            OutputCapability::Ansi256 => AnsiColor::Index256(idx256),
            OutputCapability::TrueColor => AnsiColor::TrueColor(truecolor),
        }
    }
}

/// 20 canonical Tree-sitter syntax capture roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxTokens {
    pub keyword: Rgba8,
    pub keyword_control: Rgba8,
    pub function: Rgba8,
    pub function_builtin: Rgba8,
    pub type_name: Rgba8,
    pub type_builtin: Rgba8,
    pub string: Rgba8,
    pub string_escape: Rgba8,
    pub number: Rgba8,
    pub constant: Rgba8,
    pub comment: Rgba8,
    pub comment_doc: Rgba8,
    pub operator: Rgba8,
    pub punctuation: Rgba8,
    pub variable: Rgba8,
    pub variable_parameter: Rgba8,
    pub property: Rgba8,
    pub attribute: Rgba8,
    pub macro_call: Rgba8,
    pub tag: Rgba8,
}

impl SyntaxTokens {
    pub fn resolve_capture(&self, capture: &str) -> Rgba8 {
        match capture {
            "keyword" => self.keyword,
            "keyword.control" => self.keyword_control,
            "function" => self.function,
            "function.builtin" => self.function_builtin,
            "type" => self.type_name,
            "type.builtin" => self.type_builtin,
            "string" => self.string,
            "string.escape" => self.string_escape,
            "number" => self.number,
            "constant" => self.constant,
            "comment" => self.comment,
            "comment.doc" => self.comment_doc,
            "operator" => self.operator,
            "punctuation" => self.punctuation,
            "variable" => self.variable,
            "variable.parameter" => self.variable_parameter,
            "property" => self.property,
            "attribute" => self.attribute,
            "macro" => self.macro_call,
            "tag" => self.tag,
            other => {
                if let Some((prefix, _)) = other.split_once('.') {
                    self.resolve_capture(prefix)
                } else {
                    self.variable
                }
            }
        }
    }
}

/// Complete static theme specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeSpec {
    pub id: ThemeId,
    pub cvd_safe: bool,
    pub is_dark: bool,
    pub is_high_contrast: bool,
    pub chrome: &'static ChromeTokens,
    pub safety: &'static SafetyCapsuleSet,
    pub diff: &'static DiffTokens,
    pub ansi: &'static AnsiTokens,
    pub syntax: &'static SyntaxTokens,
}

/// Motion timing constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionSpec {
    pub reduced_motion_ms: u16,
    pub transition_fast_ms: u16,
    pub transition_normal_ms: u16,
    pub max_flash_hz: u8,
}

/// Static theme resolution request (3-axis precedence).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolveInput<'a> {
    pub org_mdm_locked: Option<&'a str>,
    pub os_high_contrast: bool,
    pub auto_hc: bool,
    pub cli_theme: Option<&'a str>,
    pub env_srx_theme: Option<&'a str>,
    pub user_global: Option<&'a str>,
    pub org_mdm_default: Option<&'a str>,
    pub os_prefers_dark: Option<bool>,
    pub explicit_cvd_safe: Option<bool>,
}

/// Resolved theme output including fallback and deprecation metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedTheme {
    pub spec: &'static ThemeSpec,
    pub selection: ThemeSelection,
    pub capsule_variant: ThemeId,
    pub deprecated_alias: bool,
    pub fallback_reason: Option<&'static str>,
}

/// Headless, zero-I/O 3-axis theme resolver.
pub struct ThemeResolver;

impl ThemeResolver {
    pub fn parse_slug(raw: &str) -> (Option<ThemeId>, bool, bool) {
        match raw {
            "dark" => (Some(ThemeId::Dark), false, false),
            "light" => (Some(ThemeId::Light), false, false),
            "hc-dark" => (Some(ThemeId::HcDark), false, false),
            "hc-light" => (Some(ThemeId::HcLight), false, false),
            "parchment" => (Some(ThemeId::Parchment), false, false),
            "twilight" => (Some(ThemeId::Twilight), false, false),
            "oled" => (Some(ThemeId::Oled), false, false),
            "high-contrast-dark" => (Some(ThemeId::HcDark), true, false),
            "high-contrast-light" => (Some(ThemeId::HcLight), true, false),
            "cvd-safe" => (None, false, true),
            "system" => (None, false, false),
            _ => (None, false, false),
        }
    }

    pub fn resolve(input: ResolveInput<'_>) -> ResolvedTheme {
        let os_default = if input.os_prefers_dark.unwrap_or(true) {
            ThemeId::Dark
        } else {
            ThemeId::Light
        };

        let mut deprecated_alias = false;
        let mut fallback_reason: Option<&'static str> = None;
        let mut cvd_from_preset = false;

        let chosen_id = if let Some(raw) = input.org_mdm_locked {
            Self::select_from_str(raw, os_default, &mut deprecated_alias, &mut cvd_from_preset, &mut fallback_reason)
        } else if input.os_high_contrast && input.auto_hc {
            if os_default.is_dark() {
                ThemeId::HcDark
            } else {
                ThemeId::HcLight
            }
        } else if let Some(raw) = input.cli_theme {
            Self::select_from_str(raw, os_default, &mut deprecated_alias, &mut cvd_from_preset, &mut fallback_reason)
        } else if let Some(raw) = input.env_srx_theme {
            Self::select_from_str(raw, os_default, &mut deprecated_alias, &mut cvd_from_preset, &mut fallback_reason)
        } else if let Some(raw) = input.user_global {
            Self::select_from_str(raw, os_default, &mut deprecated_alias, &mut cvd_from_preset, &mut fallback_reason)
        } else if let Some(raw) = input.org_mdm_default {
            Self::select_from_str(raw, os_default, &mut deprecated_alias, &mut cvd_from_preset, &mut fallback_reason)
        } else {
            os_default
        };

        // Explicit cvd_safe wins over cvd-safe preset alias.
        let cvd_safe = input.explicit_cvd_safe.unwrap_or(cvd_from_preset);
        let capsule_variant = match (chosen_id.is_dark(), chosen_id.is_high_contrast()) {
            (true, true) => ThemeId::HcDark,
            (true, false) => ThemeId::Dark,
            (false, true) => ThemeId::HcLight,
            (false, false) => ThemeId::Light,
        };

        let spec = THEMES[chosen_id.index()][usize::from(cvd_safe)];
        ResolvedTheme {
            spec,
            selection: ThemeSelection { id: chosen_id, cvd_safe },
            capsule_variant,
            deprecated_alias,
            fallback_reason,
        }
    }

    fn select_from_str(
        raw: &str,
        os_default: ThemeId,
        deprecated: &mut bool,
        cvd_from_preset: &mut bool,
        fallback_reason: &mut Option<&'static str>,
    ) -> ThemeId {
        if raw == "system" {
            return os_default;
        }
        let (id, is_dep, is_cvd) = Self::parse_slug(raw);
        if is_dep {
            *deprecated = true;
        }
        if is_cvd {
            *cvd_from_preset = true;
            return os_default;
        }
        match id {
            Some(found) => found,
            None => {
                *fallback_reason = Some("unknown_theme_slug");
                os_default
            }
        }
    }
}
pub const MOTION: MotionSpec = MotionSpec { reduced_motion_ms: 0, transition_fast_ms: 120, transition_normal_ms: 200, max_flash_hz: 3 };

static CHROME_DARK: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(13, 17, 23),
    bg_recessed: Rgba8::rgb(7, 10, 15),
    bg_elevated: Rgba8::rgb(22, 29, 41),
    bg_overlay: Rgba8::rgb(30, 41, 59),
    bg_hover: Rgba8::rgba(51, 65, 85, 89),
    bg_selection: Rgba8::rgba(30, 58, 95, 115),
    fg_primary: Rgba8::rgb(248, 250, 252),
    fg_secondary: Rgba8::rgb(203, 213, 225),
    fg_muted: Rgba8::rgb(148, 163, 184),
    fg_inverse: Rgba8::rgb(13, 17, 23),
    fg_disabled: Rgba8::rgb(126, 140, 158),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(126, 140, 158),
    focus_ring: Rgba8::rgb(253, 230, 138),
    focus_ring_outer: Rgba8::rgb(13, 17, 23),
    accent_primary: Rgba8::rgb(234, 88, 12),
    accent_on_primary: Rgba8::rgb(13, 17, 23),
    status_pass: Rgba8::rgb(74, 222, 128),
    status_warn: Rgba8::rgb(245, 158, 11),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(56, 189, 248),
    mermaid_bg: Rgba8::rgb(22, 29, 41),
    mermaid_fg: Rgba8::rgb(248, 250, 252),
    mermaid_edge: Rgba8::rgb(148, 163, 184),
    mermaid_accent: Rgba8::rgb(56, 189, 248),
};

static CHROME_DARK_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(13, 17, 23),
    bg_recessed: Rgba8::rgb(7, 10, 15),
    bg_elevated: Rgba8::rgb(22, 29, 41),
    bg_overlay: Rgba8::rgb(30, 41, 59),
    bg_hover: Rgba8::rgba(51, 65, 85, 89),
    bg_selection: Rgba8::rgba(30, 58, 95, 115),
    fg_primary: Rgba8::rgb(248, 250, 252),
    fg_secondary: Rgba8::rgb(203, 213, 225),
    fg_muted: Rgba8::rgb(148, 163, 184),
    fg_inverse: Rgba8::rgb(13, 17, 23),
    fg_disabled: Rgba8::rgb(126, 140, 158),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(126, 140, 158),
    focus_ring: Rgba8::rgb(253, 230, 138),
    focus_ring_outer: Rgba8::rgb(13, 17, 23),
    accent_primary: Rgba8::rgb(234, 88, 12),
    accent_on_primary: Rgba8::rgb(13, 17, 23),
    status_pass: Rgba8::rgb(56, 189, 248),
    status_warn: Rgba8::rgb(253, 230, 138),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(196, 181, 253),
    mermaid_bg: Rgba8::rgb(22, 29, 41),
    mermaid_fg: Rgba8::rgb(248, 250, 252),
    mermaid_edge: Rgba8::rgb(148, 163, 184),
    mermaid_accent: Rgba8::rgb(56, 189, 248),
};

static SAFETY_DARK: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 250, 252), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    cedar_non_reversible: Rgba8::rgb(253, 230, 138),
    cedar_deny: Rgba8::rgb(248, 113, 113),
    cedar_allow: Rgba8::rgb(56, 189, 248),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(56, 189, 248), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 250, 252), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 250, 252), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 113, 113), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 250, 252), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(7, 10, 15), Rgba8::rgb(248, 250, 252), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    focus_ring_fg: Rgba8::rgb(253, 230, 138),
    focus_ring_border: Rgba8::rgb(255, 255, 255),
};

static DIFF_DARK: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(20, 83, 45, 41),
    add_fg: Rgba8::rgb(134, 239, 172),
    add_word_bg: Rgba8::rgba(22, 101, 52, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(127, 29, 29, 41),
    del_fg: Rgba8::rgb(252, 165, 165),
    del_word_bg: Rgba8::rgba(153, 27, 27, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(120, 53, 15, 41),
    change_fg: Rgba8::rgb(253, 230, 138),
    change_word_bg: Rgba8::rgba(146, 64, 14, 71),
    change_gutter: Rgba8::rgb(245, 158, 11),
    conflict_bg: Rgba8::rgba(88, 28, 135, 51),
    conflict_fg: Rgba8::rgb(221, 214, 254),
    conflict_word_bg: Rgba8::rgba(107, 33, 168, 77),
    conflict_gutter: Rgba8::rgb(196, 181, 253),
    hunk_bg: Rgba8::rgba(30, 58, 95, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static DIFF_DARK_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(20, 83, 45, 41),
    add_fg: Rgba8::rgb(56, 189, 248),
    add_word_bg: Rgba8::rgba(22, 101, 52, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(127, 29, 29, 41),
    del_fg: Rgba8::rgb(248, 113, 113),
    del_word_bg: Rgba8::rgba(153, 27, 27, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(120, 53, 15, 41),
    change_fg: Rgba8::rgb(253, 230, 138),
    change_word_bg: Rgba8::rgba(146, 64, 14, 71),
    change_gutter: Rgba8::rgb(245, 158, 11),
    conflict_bg: Rgba8::rgba(88, 28, 135, 51),
    conflict_fg: Rgba8::rgb(221, 214, 254),
    conflict_word_bg: Rgba8::rgba(107, 33, 168, 77),
    conflict_gutter: Rgba8::rgb(196, 181, 253),
    hunk_bg: Rgba8::rgba(30, 58, 95, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static ANSI_DARK: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(13, 17, 23),
        Rgba8::rgb(248, 113, 113),
        Rgba8::rgb(74, 222, 128),
        Rgba8::rgb(253, 230, 138),
        Rgba8::rgb(96, 165, 250),
        Rgba8::rgb(196, 181, 253),
        Rgba8::rgb(56, 189, 248),
        Rgba8::rgb(226, 232, 240),
        Rgba8::rgb(148, 163, 184),
        Rgba8::rgb(252, 165, 165),
        Rgba8::rgb(134, 239, 172),
        Rgba8::rgb(254, 240, 138),
        Rgba8::rgb(147, 197, 253),
        Rgba8::rgb(221, 214, 254),
        Rgba8::rgb(125, 211, 252),
        Rgba8::rgb(248, 250, 252),
    ],
    palette256_indices: [233, 203, 78, 222, 75, 183, 75, 254, 247, 217, 121, 228, 117, 189, 117, 231],
    terminal_bg: Rgba8::rgb(13, 17, 23),
    terminal_fg: Rgba8::rgb(248, 250, 252),
    cursor_bg: Rgba8::rgb(253, 230, 138),
    cursor_fg: Rgba8::rgb(13, 17, 23),
    selection_bg: Rgba8::rgb(30, 58, 95),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_DARK: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(249, 168, 212),
    keyword_control: Rgba8::rgb(244, 114, 182),
    function: Rgba8::rgb(125, 211, 252),
    function_builtin: Rgba8::rgb(56, 189, 248),
    type_name: Rgba8::rgb(253, 230, 138),
    type_builtin: Rgba8::rgb(252, 211, 77),
    string: Rgba8::rgb(134, 239, 172),
    string_escape: Rgba8::rgb(110, 231, 183),
    number: Rgba8::rgb(253, 186, 116),
    constant: Rgba8::rgb(196, 181, 253),
    comment: Rgba8::rgb(148, 163, 184),
    comment_doc: Rgba8::rgb(203, 213, 225),
    operator: Rgba8::rgb(226, 232, 240),
    punctuation: Rgba8::rgb(203, 213, 225),
    variable: Rgba8::rgb(248, 250, 252),
    variable_parameter: Rgba8::rgb(254, 215, 170),
    property: Rgba8::rgb(147, 197, 253),
    attribute: Rgba8::rgb(253, 230, 138),
    macro_call: Rgba8::rgb(251, 146, 60),
    tag: Rgba8::rgb(252, 165, 165),
};

static THEME_DARK_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Dark,
    cvd_safe: false,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_DARK,
    safety: &SAFETY_DARK,
    diff: &DIFF_DARK,
    ansi: &ANSI_DARK,
    syntax: &SYNTAX_DARK,
};

static THEME_DARK_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::Dark,
    cvd_safe: true,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_DARK_CVD,
    safety: &SAFETY_DARK,
    diff: &DIFF_DARK_CVD,
    ansi: &ANSI_DARK,
    syntax: &SYNTAX_DARK,
};

static CHROME_LIGHT: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(255, 255, 255),
    bg_recessed: Rgba8::rgb(246, 248, 250),
    bg_elevated: Rgba8::rgb(238, 242, 246),
    bg_overlay: Rgba8::rgb(226, 232, 240),
    bg_hover: Rgba8::rgba(203, 213, 225, 102),
    bg_selection: Rgba8::rgba(191, 219, 254, 115),
    fg_primary: Rgba8::rgb(15, 23, 42),
    fg_secondary: Rgba8::rgb(51, 65, 85),
    fg_muted: Rgba8::rgb(71, 85, 105),
    fg_inverse: Rgba8::rgb(255, 255, 255),
    fg_disabled: Rgba8::rgb(100, 116, 139),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(71, 85, 105),
    focus_ring: Rgba8::rgb(3, 105, 161),
    focus_ring_outer: Rgba8::rgb(255, 255, 255),
    accent_primary: Rgba8::rgb(194, 65, 12),
    accent_on_primary: Rgba8::rgb(255, 255, 255),
    status_pass: Rgba8::rgb(22, 101, 52),
    status_warn: Rgba8::rgb(146, 64, 14),
    status_fail: Rgba8::rgb(185, 28, 28),
    status_info: Rgba8::rgb(3, 105, 161),
    mermaid_bg: Rgba8::rgb(246, 248, 250),
    mermaid_fg: Rgba8::rgb(15, 23, 42),
    mermaid_edge: Rgba8::rgb(71, 85, 105),
    mermaid_accent: Rgba8::rgb(3, 105, 161),
};

static CHROME_LIGHT_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(255, 255, 255),
    bg_recessed: Rgba8::rgb(246, 248, 250),
    bg_elevated: Rgba8::rgb(238, 242, 246),
    bg_overlay: Rgba8::rgb(226, 232, 240),
    bg_hover: Rgba8::rgba(203, 213, 225, 102),
    bg_selection: Rgba8::rgba(191, 219, 254, 115),
    fg_primary: Rgba8::rgb(15, 23, 42),
    fg_secondary: Rgba8::rgb(51, 65, 85),
    fg_muted: Rgba8::rgb(71, 85, 105),
    fg_inverse: Rgba8::rgb(255, 255, 255),
    fg_disabled: Rgba8::rgb(100, 116, 139),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(71, 85, 105),
    focus_ring: Rgba8::rgb(3, 105, 161),
    focus_ring_outer: Rgba8::rgb(255, 255, 255),
    accent_primary: Rgba8::rgb(194, 65, 12),
    accent_on_primary: Rgba8::rgb(255, 255, 255),
    status_pass: Rgba8::rgb(3, 105, 161),
    status_warn: Rgba8::rgb(146, 64, 14),
    status_fail: Rgba8::rgb(185, 28, 28),
    status_info: Rgba8::rgb(109, 40, 217),
    mermaid_bg: Rgba8::rgb(246, 248, 250),
    mermaid_fg: Rgba8::rgb(15, 23, 42),
    mermaid_edge: Rgba8::rgb(71, 85, 105),
    mermaid_accent: Rgba8::rgb(3, 105, 161),
};

static SAFETY_LIGHT: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(15, 23, 42), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    cedar_non_reversible: Rgba8::rgb(146, 64, 14),
    cedar_deny: Rgba8::rgb(185, 28, 28),
    cedar_allow: Rgba8::rgb(3, 105, 161),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(146, 64, 14), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(3, 105, 161), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(15, 23, 42), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(146, 64, 14), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(15, 23, 42), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(185, 28, 28), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(146, 64, 14), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(15, 23, 42), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(15, 23, 42), Rgba8::rgb(3, 105, 161), Rgba8::rgb(15, 23, 42), 2, 140),
    focus_ring_fg: Rgba8::rgb(3, 105, 161),
    focus_ring_border: Rgba8::rgb(15, 23, 42),
};

static DIFF_LIGHT: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(220, 252, 231, 41),
    add_fg: Rgba8::rgb(20, 83, 45),
    add_word_bg: Rgba8::rgba(187, 247, 208, 71),
    add_gutter: Rgba8::rgb(21, 128, 61),
    del_bg: Rgba8::rgba(254, 226, 226, 41),
    del_fg: Rgba8::rgb(127, 29, 29),
    del_word_bg: Rgba8::rgba(254, 202, 202, 71),
    del_gutter: Rgba8::rgb(185, 28, 28),
    change_bg: Rgba8::rgba(254, 243, 199, 41),
    change_fg: Rgba8::rgb(120, 53, 15),
    change_word_bg: Rgba8::rgba(253, 230, 138, 71),
    change_gutter: Rgba8::rgb(146, 64, 14),
    conflict_bg: Rgba8::rgba(243, 232, 255, 51),
    conflict_fg: Rgba8::rgb(88, 28, 135),
    conflict_word_bg: Rgba8::rgba(233, 213, 255, 77),
    conflict_gutter: Rgba8::rgb(109, 40, 217),
    hunk_bg: Rgba8::rgba(224, 242, 254, 41),
    hunk_fg: Rgba8::rgb(7, 89, 133),
};

static DIFF_LIGHT_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(220, 252, 231, 41),
    add_fg: Rgba8::rgb(7, 89, 133),
    add_word_bg: Rgba8::rgba(187, 247, 208, 71),
    add_gutter: Rgba8::rgb(21, 128, 61),
    del_bg: Rgba8::rgba(254, 226, 226, 41),
    del_fg: Rgba8::rgb(127, 29, 29),
    del_word_bg: Rgba8::rgba(254, 202, 202, 71),
    del_gutter: Rgba8::rgb(185, 28, 28),
    change_bg: Rgba8::rgba(254, 243, 199, 41),
    change_fg: Rgba8::rgb(120, 53, 15),
    change_word_bg: Rgba8::rgba(253, 230, 138, 71),
    change_gutter: Rgba8::rgb(146, 64, 14),
    conflict_bg: Rgba8::rgba(243, 232, 255, 51),
    conflict_fg: Rgba8::rgb(88, 28, 135),
    conflict_word_bg: Rgba8::rgba(233, 213, 255, 77),
    conflict_gutter: Rgba8::rgb(109, 40, 217),
    hunk_bg: Rgba8::rgba(224, 242, 254, 41),
    hunk_fg: Rgba8::rgb(7, 89, 133),
};

static ANSI_LIGHT: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(15, 23, 42),
        Rgba8::rgb(185, 28, 28),
        Rgba8::rgb(21, 128, 61),
        Rgba8::rgb(146, 64, 14),
        Rgba8::rgb(3, 105, 161),
        Rgba8::rgb(109, 40, 217),
        Rgba8::rgb(14, 116, 144),
        Rgba8::rgb(51, 65, 85),
        Rgba8::rgb(71, 85, 105),
        Rgba8::rgb(153, 27, 27),
        Rgba8::rgb(22, 101, 52),
        Rgba8::rgb(120, 53, 15),
        Rgba8::rgb(7, 89, 133),
        Rgba8::rgb(91, 33, 182),
        Rgba8::rgb(21, 94, 117),
        Rgba8::rgb(30, 41, 59),
    ],
    palette256_indices: [234, 124, 29, 94, 25, 56, 30, 238, 240, 124, 22, 88, 24, 55, 24, 235],
    terminal_bg: Rgba8::rgb(255, 255, 255),
    terminal_fg: Rgba8::rgb(15, 23, 42),
    cursor_bg: Rgba8::rgb(15, 23, 42),
    cursor_fg: Rgba8::rgb(255, 255, 255),
    selection_bg: Rgba8::rgb(219, 234, 254),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_LIGHT: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(157, 23, 77),
    keyword_control: Rgba8::rgb(131, 24, 67),
    function: Rgba8::rgb(3, 105, 161),
    function_builtin: Rgba8::rgb(7, 89, 133),
    type_name: Rgba8::rgb(146, 64, 14),
    type_builtin: Rgba8::rgb(120, 53, 15),
    string: Rgba8::rgb(21, 128, 61),
    string_escape: Rgba8::rgb(22, 101, 52),
    number: Rgba8::rgb(194, 65, 12),
    constant: Rgba8::rgb(109, 40, 217),
    comment: Rgba8::rgb(71, 85, 105),
    comment_doc: Rgba8::rgb(51, 65, 85),
    operator: Rgba8::rgb(15, 23, 42),
    punctuation: Rgba8::rgb(51, 65, 85),
    variable: Rgba8::rgb(15, 23, 42),
    variable_parameter: Rgba8::rgb(154, 52, 18),
    property: Rgba8::rgb(29, 78, 216),
    attribute: Rgba8::rgb(146, 64, 14),
    macro_call: Rgba8::rgb(180, 83, 9),
    tag: Rgba8::rgb(185, 28, 28),
};

static THEME_LIGHT_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Light,
    cvd_safe: false,
    is_dark: false,
    is_high_contrast: false,
    chrome: &CHROME_LIGHT,
    safety: &SAFETY_LIGHT,
    diff: &DIFF_LIGHT,
    ansi: &ANSI_LIGHT,
    syntax: &SYNTAX_LIGHT,
};

static THEME_LIGHT_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::Light,
    cvd_safe: true,
    is_dark: false,
    is_high_contrast: false,
    chrome: &CHROME_LIGHT_CVD,
    safety: &SAFETY_LIGHT,
    diff: &DIFF_LIGHT_CVD,
    ansi: &ANSI_LIGHT,
    syntax: &SYNTAX_LIGHT,
};

static CHROME_HC_DARK: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(0, 0, 0),
    bg_recessed: Rgba8::rgb(5, 7, 10),
    bg_elevated: Rgba8::rgb(13, 17, 23),
    bg_overlay: Rgba8::rgb(22, 29, 41),
    bg_hover: Rgba8::rgba(51, 65, 85, 77),
    bg_selection: Rgba8::rgba(30, 58, 95, 102),
    fg_primary: Rgba8::rgb(255, 255, 255),
    fg_secondary: Rgba8::rgb(226, 232, 240),
    fg_muted: Rgba8::rgb(203, 213, 225),
    fg_inverse: Rgba8::rgb(0, 0, 0),
    fg_disabled: Rgba8::rgb(148, 163, 184),
    border_subtle: Rgba8::rgb(148, 163, 184),
    border_default: Rgba8::rgb(203, 213, 225),
    focus_ring: Rgba8::rgb(254, 240, 138),
    focus_ring_outer: Rgba8::rgb(0, 0, 0),
    accent_primary: Rgba8::rgb(251, 146, 60),
    accent_on_primary: Rgba8::rgb(0, 0, 0),
    status_pass: Rgba8::rgb(134, 239, 172),
    status_warn: Rgba8::rgb(254, 240, 138),
    status_fail: Rgba8::rgb(252, 165, 165),
    status_info: Rgba8::rgb(125, 211, 252),
    mermaid_bg: Rgba8::rgb(13, 17, 23),
    mermaid_fg: Rgba8::rgb(255, 255, 255),
    mermaid_edge: Rgba8::rgb(203, 213, 225),
    mermaid_accent: Rgba8::rgb(125, 211, 252),
};

static CHROME_HC_DARK_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(0, 0, 0),
    bg_recessed: Rgba8::rgb(5, 7, 10),
    bg_elevated: Rgba8::rgb(13, 17, 23),
    bg_overlay: Rgba8::rgb(22, 29, 41),
    bg_hover: Rgba8::rgba(51, 65, 85, 77),
    bg_selection: Rgba8::rgba(30, 58, 95, 102),
    fg_primary: Rgba8::rgb(255, 255, 255),
    fg_secondary: Rgba8::rgb(226, 232, 240),
    fg_muted: Rgba8::rgb(203, 213, 225),
    fg_inverse: Rgba8::rgb(0, 0, 0),
    fg_disabled: Rgba8::rgb(148, 163, 184),
    border_subtle: Rgba8::rgb(148, 163, 184),
    border_default: Rgba8::rgb(203, 213, 225),
    focus_ring: Rgba8::rgb(254, 240, 138),
    focus_ring_outer: Rgba8::rgb(0, 0, 0),
    accent_primary: Rgba8::rgb(251, 146, 60),
    accent_on_primary: Rgba8::rgb(0, 0, 0),
    status_pass: Rgba8::rgb(56, 189, 248),
    status_warn: Rgba8::rgb(254, 240, 138),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(221, 214, 254),
    mermaid_bg: Rgba8::rgb(13, 17, 23),
    mermaid_fg: Rgba8::rgb(255, 255, 255),
    mermaid_edge: Rgba8::rgb(203, 213, 225),
    mermaid_accent: Rgba8::rgb(125, 211, 252),
};

static SAFETY_HC_DARK: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(255, 255, 255), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    cedar_non_reversible: Rgba8::rgb(254, 240, 138),
    cedar_deny: Rgba8::rgb(248, 113, 113),
    cedar_allow: Rgba8::rgb(56, 189, 248),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(254, 240, 138), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(56, 189, 248), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(255, 255, 255), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(254, 240, 138), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(255, 255, 255), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(248, 113, 113), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(254, 240, 138), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(255, 255, 255), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(255, 255, 255), Rgba8::rgb(254, 240, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    focus_ring_fg: Rgba8::rgb(254, 240, 138),
    focus_ring_border: Rgba8::rgb(255, 255, 255),
};

static DIFF_HC_DARK: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(5, 46, 22, 41),
    add_fg: Rgba8::rgb(187, 247, 208),
    add_word_bg: Rgba8::rgba(20, 83, 45, 71),
    add_gutter: Rgba8::rgb(134, 239, 172),
    del_bg: Rgba8::rgba(69, 10, 10, 41),
    del_fg: Rgba8::rgb(254, 202, 202),
    del_word_bg: Rgba8::rgba(127, 29, 29, 71),
    del_gutter: Rgba8::rgb(252, 165, 165),
    change_bg: Rgba8::rgba(69, 26, 3, 41),
    change_fg: Rgba8::rgb(254, 240, 138),
    change_word_bg: Rgba8::rgba(120, 53, 15, 71),
    change_gutter: Rgba8::rgb(253, 224, 71),
    conflict_bg: Rgba8::rgba(46, 16, 101, 51),
    conflict_fg: Rgba8::rgb(237, 233, 254),
    conflict_word_bg: Rgba8::rgba(76, 29, 149, 77),
    conflict_gutter: Rgba8::rgb(221, 214, 254),
    hunk_bg: Rgba8::rgba(8, 47, 73, 41),
    hunk_fg: Rgba8::rgb(186, 230, 253),
};

static DIFF_HC_DARK_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(5, 46, 22, 41),
    add_fg: Rgba8::rgb(125, 211, 252),
    add_word_bg: Rgba8::rgba(20, 83, 45, 71),
    add_gutter: Rgba8::rgb(134, 239, 172),
    del_bg: Rgba8::rgba(69, 10, 10, 41),
    del_fg: Rgba8::rgb(248, 113, 113),
    del_word_bg: Rgba8::rgba(127, 29, 29, 71),
    del_gutter: Rgba8::rgb(252, 165, 165),
    change_bg: Rgba8::rgba(69, 26, 3, 41),
    change_fg: Rgba8::rgb(254, 240, 138),
    change_word_bg: Rgba8::rgba(120, 53, 15, 71),
    change_gutter: Rgba8::rgb(253, 224, 71),
    conflict_bg: Rgba8::rgba(46, 16, 101, 51),
    conflict_fg: Rgba8::rgb(237, 233, 254),
    conflict_word_bg: Rgba8::rgba(76, 29, 149, 77),
    conflict_gutter: Rgba8::rgb(221, 214, 254),
    hunk_bg: Rgba8::rgba(8, 47, 73, 41),
    hunk_fg: Rgba8::rgb(186, 230, 253),
};

static ANSI_HC_DARK: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(0, 0, 0),
        Rgba8::rgb(252, 165, 165),
        Rgba8::rgb(134, 239, 172),
        Rgba8::rgb(254, 240, 138),
        Rgba8::rgb(147, 197, 253),
        Rgba8::rgb(221, 214, 254),
        Rgba8::rgb(125, 211, 252),
        Rgba8::rgb(248, 250, 252),
        Rgba8::rgb(203, 213, 225),
        Rgba8::rgb(254, 202, 202),
        Rgba8::rgb(187, 247, 208),
        Rgba8::rgb(254, 249, 195),
        Rgba8::rgb(191, 219, 254),
        Rgba8::rgb(237, 233, 254),
        Rgba8::rgb(186, 230, 253),
        Rgba8::rgb(255, 255, 255),
    ],
    palette256_indices: [16, 217, 121, 228, 117, 189, 117, 231, 188, 224, 158, 230, 153, 255, 153, 231],
    terminal_bg: Rgba8::rgb(0, 0, 0),
    terminal_fg: Rgba8::rgb(255, 255, 255),
    cursor_bg: Rgba8::rgb(254, 240, 138),
    cursor_fg: Rgba8::rgb(0, 0, 0),
    selection_bg: Rgba8::rgb(30, 58, 95),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_HC_DARK: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(251, 207, 232),
    keyword_control: Rgba8::rgb(249, 168, 212),
    function: Rgba8::rgb(186, 230, 253),
    function_builtin: Rgba8::rgb(125, 211, 252),
    type_name: Rgba8::rgb(254, 240, 138),
    type_builtin: Rgba8::rgb(253, 224, 71),
    string: Rgba8::rgb(187, 247, 208),
    string_escape: Rgba8::rgb(134, 239, 172),
    number: Rgba8::rgb(254, 215, 170),
    constant: Rgba8::rgb(221, 214, 254),
    comment: Rgba8::rgb(203, 213, 225),
    comment_doc: Rgba8::rgb(226, 232, 240),
    operator: Rgba8::rgb(255, 255, 255),
    punctuation: Rgba8::rgb(226, 232, 240),
    variable: Rgba8::rgb(255, 255, 255),
    variable_parameter: Rgba8::rgb(255, 237, 213),
    property: Rgba8::rgb(191, 219, 254),
    attribute: Rgba8::rgb(254, 240, 138),
    macro_call: Rgba8::rgb(253, 186, 116),
    tag: Rgba8::rgb(254, 202, 202),
};

static THEME_HC_DARK_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::HcDark,
    cvd_safe: false,
    is_dark: true,
    is_high_contrast: true,
    chrome: &CHROME_HC_DARK,
    safety: &SAFETY_HC_DARK,
    diff: &DIFF_HC_DARK,
    ansi: &ANSI_HC_DARK,
    syntax: &SYNTAX_HC_DARK,
};

static THEME_HC_DARK_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::HcDark,
    cvd_safe: true,
    is_dark: true,
    is_high_contrast: true,
    chrome: &CHROME_HC_DARK_CVD,
    safety: &SAFETY_HC_DARK,
    diff: &DIFF_HC_DARK_CVD,
    ansi: &ANSI_HC_DARK,
    syntax: &SYNTAX_HC_DARK,
};

static CHROME_HC_LIGHT: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(255, 255, 255),
    bg_recessed: Rgba8::rgb(246, 248, 250),
    bg_elevated: Rgba8::rgb(238, 242, 246),
    bg_overlay: Rgba8::rgb(226, 232, 240),
    bg_hover: Rgba8::rgba(203, 213, 225, 64),
    bg_selection: Rgba8::rgba(191, 219, 254, 77),
    fg_primary: Rgba8::rgb(0, 0, 0),
    fg_secondary: Rgba8::rgb(15, 23, 42),
    fg_muted: Rgba8::rgb(30, 41, 59),
    fg_inverse: Rgba8::rgb(255, 255, 255),
    fg_disabled: Rgba8::rgb(71, 85, 105),
    border_subtle: Rgba8::rgb(71, 85, 105),
    border_default: Rgba8::rgb(30, 41, 59),
    focus_ring: Rgba8::rgb(12, 74, 110),
    focus_ring_outer: Rgba8::rgb(255, 255, 255),
    accent_primary: Rgba8::rgb(124, 45, 18),
    accent_on_primary: Rgba8::rgb(255, 255, 255),
    status_pass: Rgba8::rgb(20, 83, 45),
    status_warn: Rgba8::rgb(113, 63, 18),
    status_fail: Rgba8::rgb(127, 29, 29),
    status_info: Rgba8::rgb(12, 74, 110),
    mermaid_bg: Rgba8::rgb(246, 248, 250),
    mermaid_fg: Rgba8::rgb(0, 0, 0),
    mermaid_edge: Rgba8::rgb(30, 41, 59),
    mermaid_accent: Rgba8::rgb(12, 74, 110),
};

static CHROME_HC_LIGHT_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(255, 255, 255),
    bg_recessed: Rgba8::rgb(246, 248, 250),
    bg_elevated: Rgba8::rgb(238, 242, 246),
    bg_overlay: Rgba8::rgb(226, 232, 240),
    bg_hover: Rgba8::rgba(203, 213, 225, 64),
    bg_selection: Rgba8::rgba(191, 219, 254, 77),
    fg_primary: Rgba8::rgb(0, 0, 0),
    fg_secondary: Rgba8::rgb(15, 23, 42),
    fg_muted: Rgba8::rgb(30, 41, 59),
    fg_inverse: Rgba8::rgb(255, 255, 255),
    fg_disabled: Rgba8::rgb(71, 85, 105),
    border_subtle: Rgba8::rgb(71, 85, 105),
    border_default: Rgba8::rgb(30, 41, 59),
    focus_ring: Rgba8::rgb(12, 74, 110),
    focus_ring_outer: Rgba8::rgb(255, 255, 255),
    accent_primary: Rgba8::rgb(124, 45, 18),
    accent_on_primary: Rgba8::rgb(255, 255, 255),
    status_pass: Rgba8::rgb(7, 89, 133),
    status_warn: Rgba8::rgb(113, 63, 18),
    status_fail: Rgba8::rgb(127, 29, 29),
    status_info: Rgba8::rgb(76, 29, 149),
    mermaid_bg: Rgba8::rgb(246, 248, 250),
    mermaid_fg: Rgba8::rgb(0, 0, 0),
    mermaid_edge: Rgba8::rgb(30, 41, 59),
    mermaid_accent: Rgba8::rgb(12, 74, 110),
};

static SAFETY_HC_LIGHT: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(0, 0, 0), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    cedar_non_reversible: Rgba8::rgb(113, 63, 18),
    cedar_deny: Rgba8::rgb(127, 29, 29),
    cedar_allow: Rgba8::rgb(7, 89, 133),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(113, 63, 18), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(7, 89, 133), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(0, 0, 0), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(113, 63, 18), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(0, 0, 0), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(127, 29, 29), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(113, 63, 18), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(0, 0, 0), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(255, 255, 255), Rgba8::rgb(0, 0, 0), Rgba8::rgb(12, 74, 110), Rgba8::rgb(0, 0, 0), 2, 140),
    focus_ring_fg: Rgba8::rgb(12, 74, 110),
    focus_ring_border: Rgba8::rgb(0, 0, 0),
};

static DIFF_HC_LIGHT: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(236, 253, 245, 41),
    add_fg: Rgba8::rgb(5, 46, 22),
    add_word_bg: Rgba8::rgba(209, 250, 229, 71),
    add_gutter: Rgba8::rgb(20, 83, 45),
    del_bg: Rgba8::rgba(254, 242, 242, 41),
    del_fg: Rgba8::rgb(69, 10, 10),
    del_word_bg: Rgba8::rgba(254, 226, 226, 71),
    del_gutter: Rgba8::rgb(127, 29, 29),
    change_bg: Rgba8::rgba(255, 251, 235, 41),
    change_fg: Rgba8::rgb(69, 26, 3),
    change_word_bg: Rgba8::rgba(254, 243, 199, 71),
    change_gutter: Rgba8::rgb(113, 63, 18),
    conflict_bg: Rgba8::rgba(250, 245, 255, 51),
    conflict_fg: Rgba8::rgb(46, 16, 101),
    conflict_word_bg: Rgba8::rgba(243, 232, 255, 77),
    conflict_gutter: Rgba8::rgb(76, 29, 149),
    hunk_bg: Rgba8::rgba(240, 249, 255, 41),
    hunk_fg: Rgba8::rgb(12, 74, 110),
};

static DIFF_HC_LIGHT_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(236, 253, 245, 41),
    add_fg: Rgba8::rgb(12, 74, 110),
    add_word_bg: Rgba8::rgba(209, 250, 229, 71),
    add_gutter: Rgba8::rgb(20, 83, 45),
    del_bg: Rgba8::rgba(254, 242, 242, 41),
    del_fg: Rgba8::rgb(69, 10, 10),
    del_word_bg: Rgba8::rgba(254, 226, 226, 71),
    del_gutter: Rgba8::rgb(127, 29, 29),
    change_bg: Rgba8::rgba(255, 251, 235, 41),
    change_fg: Rgba8::rgb(69, 26, 3),
    change_word_bg: Rgba8::rgba(254, 243, 199, 71),
    change_gutter: Rgba8::rgb(113, 63, 18),
    conflict_bg: Rgba8::rgba(250, 245, 255, 51),
    conflict_fg: Rgba8::rgb(46, 16, 101),
    conflict_word_bg: Rgba8::rgba(243, 232, 255, 77),
    conflict_gutter: Rgba8::rgb(76, 29, 149),
    hunk_bg: Rgba8::rgba(240, 249, 255, 41),
    hunk_fg: Rgba8::rgb(12, 74, 110),
};

static ANSI_HC_LIGHT: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(0, 0, 0),
        Rgba8::rgb(127, 29, 29),
        Rgba8::rgb(20, 83, 45),
        Rgba8::rgb(113, 63, 18),
        Rgba8::rgb(12, 74, 110),
        Rgba8::rgb(76, 29, 149),
        Rgba8::rgb(21, 94, 117),
        Rgba8::rgb(30, 41, 59),
        Rgba8::rgb(51, 65, 85),
        Rgba8::rgb(153, 27, 27),
        Rgba8::rgb(22, 101, 52),
        Rgba8::rgb(120, 53, 15),
        Rgba8::rgb(7, 89, 133),
        Rgba8::rgb(91, 33, 182),
        Rgba8::rgb(22, 78, 99),
        Rgba8::rgb(15, 23, 42),
    ],
    palette256_indices: [16, 88, 22, 239, 24, 54, 24, 235, 238, 124, 22, 88, 24, 55, 23, 234],
    terminal_bg: Rgba8::rgb(255, 255, 255),
    terminal_fg: Rgba8::rgb(0, 0, 0),
    cursor_bg: Rgba8::rgb(0, 0, 0),
    cursor_fg: Rgba8::rgb(255, 255, 255),
    selection_bg: Rgba8::rgb(219, 234, 254),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_HC_LIGHT: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(112, 26, 117),
    keyword_control: Rgba8::rgb(88, 28, 135),
    function: Rgba8::rgb(7, 89, 133),
    function_builtin: Rgba8::rgb(12, 74, 110),
    type_name: Rgba8::rgb(113, 63, 18),
    type_builtin: Rgba8::rgb(69, 26, 3),
    string: Rgba8::rgb(20, 83, 45),
    string_escape: Rgba8::rgb(5, 46, 22),
    number: Rgba8::rgb(124, 45, 18),
    constant: Rgba8::rgb(76, 29, 149),
    comment: Rgba8::rgb(51, 65, 85),
    comment_doc: Rgba8::rgb(30, 41, 59),
    operator: Rgba8::rgb(0, 0, 0),
    punctuation: Rgba8::rgb(15, 23, 42),
    variable: Rgba8::rgb(0, 0, 0),
    variable_parameter: Rgba8::rgb(124, 45, 18),
    property: Rgba8::rgb(30, 58, 138),
    attribute: Rgba8::rgb(113, 63, 18),
    macro_call: Rgba8::rgb(120, 53, 15),
    tag: Rgba8::rgb(127, 29, 29),
};

static THEME_HC_LIGHT_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::HcLight,
    cvd_safe: false,
    is_dark: false,
    is_high_contrast: true,
    chrome: &CHROME_HC_LIGHT,
    safety: &SAFETY_HC_LIGHT,
    diff: &DIFF_HC_LIGHT,
    ansi: &ANSI_HC_LIGHT,
    syntax: &SYNTAX_HC_LIGHT,
};

static THEME_HC_LIGHT_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::HcLight,
    cvd_safe: true,
    is_dark: false,
    is_high_contrast: true,
    chrome: &CHROME_HC_LIGHT_CVD,
    safety: &SAFETY_HC_LIGHT,
    diff: &DIFF_HC_LIGHT_CVD,
    ansi: &ANSI_HC_LIGHT,
    syntax: &SYNTAX_HC_LIGHT,
};

static CHROME_PARCHMENT: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(247, 241, 227),
    bg_recessed: Rgba8::rgb(239, 231, 211),
    bg_elevated: Rgba8::rgb(234, 224, 200),
    bg_overlay: Rgba8::rgb(224, 211, 181),
    bg_hover: Rgba8::rgba(212, 191, 160, 89),
    bg_selection: Rgba8::rgba(199, 169, 127, 89),
    fg_primary: Rgba8::rgb(43, 36, 28),
    fg_secondary: Rgba8::rgb(59, 51, 42),
    fg_muted: Rgba8::rgb(92, 79, 62),
    fg_inverse: Rgba8::rgb(247, 241, 227),
    fg_disabled: Rgba8::rgb(112, 96, 76),
    border_subtle: Rgba8::rgb(112, 96, 76),
    border_default: Rgba8::rgb(92, 79, 62),
    focus_ring: Rgba8::rgb(7, 89, 133),
    focus_ring_outer: Rgba8::rgb(247, 241, 227),
    accent_primary: Rgba8::rgb(154, 52, 18),
    accent_on_primary: Rgba8::rgb(247, 241, 227),
    status_pass: Rgba8::rgb(22, 101, 52),
    status_warn: Rgba8::rgb(146, 64, 14),
    status_fail: Rgba8::rgb(153, 27, 27),
    status_info: Rgba8::rgb(3, 105, 161),
    mermaid_bg: Rgba8::rgb(239, 231, 211),
    mermaid_fg: Rgba8::rgb(43, 36, 28),
    mermaid_edge: Rgba8::rgb(92, 79, 62),
    mermaid_accent: Rgba8::rgb(7, 89, 133),
};

static CHROME_PARCHMENT_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(247, 241, 227),
    bg_recessed: Rgba8::rgb(239, 231, 211),
    bg_elevated: Rgba8::rgb(234, 224, 200),
    bg_overlay: Rgba8::rgb(224, 211, 181),
    bg_hover: Rgba8::rgba(212, 191, 160, 89),
    bg_selection: Rgba8::rgba(199, 169, 127, 89),
    fg_primary: Rgba8::rgb(43, 36, 28),
    fg_secondary: Rgba8::rgb(59, 51, 42),
    fg_muted: Rgba8::rgb(92, 79, 62),
    fg_inverse: Rgba8::rgb(247, 241, 227),
    fg_disabled: Rgba8::rgb(112, 96, 76),
    border_subtle: Rgba8::rgb(112, 96, 76),
    border_default: Rgba8::rgb(92, 79, 62),
    focus_ring: Rgba8::rgb(7, 89, 133),
    focus_ring_outer: Rgba8::rgb(247, 241, 227),
    accent_primary: Rgba8::rgb(154, 52, 18),
    accent_on_primary: Rgba8::rgb(247, 241, 227),
    status_pass: Rgba8::rgb(3, 105, 161),
    status_warn: Rgba8::rgb(146, 64, 14),
    status_fail: Rgba8::rgb(153, 27, 27),
    status_info: Rgba8::rgb(91, 33, 182),
    mermaid_bg: Rgba8::rgb(239, 231, 211),
    mermaid_fg: Rgba8::rgb(43, 36, 28),
    mermaid_edge: Rgba8::rgb(92, 79, 62),
    mermaid_accent: Rgba8::rgb(7, 89, 133),
};

static SAFETY_PARCHMENT: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(43, 36, 28), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    cedar_non_reversible: Rgba8::rgb(120, 53, 15),
    cedar_deny: Rgba8::rgb(153, 27, 27),
    cedar_allow: Rgba8::rgb(3, 105, 161),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(120, 53, 15), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(3, 105, 161), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(43, 36, 28), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(120, 53, 15), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(43, 36, 28), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(153, 27, 27), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(120, 53, 15), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(43, 36, 28), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(247, 241, 227), Rgba8::rgb(43, 36, 28), Rgba8::rgb(7, 89, 133), Rgba8::rgb(43, 36, 28), 2, 140),
    focus_ring_fg: Rgba8::rgb(7, 89, 133),
    focus_ring_border: Rgba8::rgb(43, 36, 28),
};

static DIFF_PARCHMENT: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(220, 252, 231, 41),
    add_fg: Rgba8::rgb(20, 83, 45),
    add_word_bg: Rgba8::rgba(187, 247, 208, 71),
    add_gutter: Rgba8::rgb(22, 101, 52),
    del_bg: Rgba8::rgba(254, 226, 226, 41),
    del_fg: Rgba8::rgb(127, 29, 29),
    del_word_bg: Rgba8::rgba(254, 202, 202, 71),
    del_gutter: Rgba8::rgb(153, 27, 27),
    change_bg: Rgba8::rgba(254, 243, 199, 41),
    change_fg: Rgba8::rgb(120, 53, 15),
    change_word_bg: Rgba8::rgba(253, 230, 138, 71),
    change_gutter: Rgba8::rgb(146, 64, 14),
    conflict_bg: Rgba8::rgba(243, 232, 255, 51),
    conflict_fg: Rgba8::rgb(76, 29, 149),
    conflict_word_bg: Rgba8::rgba(233, 213, 255, 77),
    conflict_gutter: Rgba8::rgb(91, 33, 182),
    hunk_bg: Rgba8::rgba(224, 242, 254, 41),
    hunk_fg: Rgba8::rgb(7, 89, 133),
};

static DIFF_PARCHMENT_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(220, 252, 231, 41),
    add_fg: Rgba8::rgb(7, 89, 133),
    add_word_bg: Rgba8::rgba(187, 247, 208, 71),
    add_gutter: Rgba8::rgb(22, 101, 52),
    del_bg: Rgba8::rgba(254, 226, 226, 41),
    del_fg: Rgba8::rgb(127, 29, 29),
    del_word_bg: Rgba8::rgba(254, 202, 202, 71),
    del_gutter: Rgba8::rgb(153, 27, 27),
    change_bg: Rgba8::rgba(254, 243, 199, 41),
    change_fg: Rgba8::rgb(120, 53, 15),
    change_word_bg: Rgba8::rgba(253, 230, 138, 71),
    change_gutter: Rgba8::rgb(146, 64, 14),
    conflict_bg: Rgba8::rgba(243, 232, 255, 51),
    conflict_fg: Rgba8::rgb(76, 29, 149),
    conflict_word_bg: Rgba8::rgba(233, 213, 255, 77),
    conflict_gutter: Rgba8::rgb(91, 33, 182),
    hunk_bg: Rgba8::rgba(224, 242, 254, 41),
    hunk_fg: Rgba8::rgb(7, 89, 133),
};

static ANSI_PARCHMENT: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(43, 36, 28),
        Rgba8::rgb(153, 27, 27),
        Rgba8::rgb(22, 101, 52),
        Rgba8::rgb(120, 53, 15),
        Rgba8::rgb(7, 89, 133),
        Rgba8::rgb(91, 33, 182),
        Rgba8::rgb(14, 116, 144),
        Rgba8::rgb(59, 51, 42),
        Rgba8::rgb(92, 79, 62),
        Rgba8::rgb(127, 29, 29),
        Rgba8::rgb(20, 83, 45),
        Rgba8::rgb(113, 63, 18),
        Rgba8::rgb(12, 74, 110),
        Rgba8::rgb(76, 29, 149),
        Rgba8::rgb(21, 94, 117),
        Rgba8::rgb(30, 25, 20),
    ],
    palette256_indices: [235, 124, 22, 88, 24, 55, 30, 236, 239, 88, 22, 239, 24, 54, 24, 234],
    terminal_bg: Rgba8::rgb(247, 241, 227),
    terminal_fg: Rgba8::rgb(43, 36, 28),
    cursor_bg: Rgba8::rgb(43, 36, 28),
    cursor_fg: Rgba8::rgb(247, 241, 227),
    selection_bg: Rgba8::rgb(230, 213, 184),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_PARCHMENT: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(131, 24, 67),
    keyword_control: Rgba8::rgb(112, 26, 117),
    function: Rgba8::rgb(3, 105, 161),
    function_builtin: Rgba8::rgb(7, 89, 133),
    type_name: Rgba8::rgb(120, 53, 15),
    type_builtin: Rgba8::rgb(113, 63, 18),
    string: Rgba8::rgb(22, 101, 52),
    string_escape: Rgba8::rgb(20, 83, 45),
    number: Rgba8::rgb(154, 52, 18),
    constant: Rgba8::rgb(91, 33, 182),
    comment: Rgba8::rgb(92, 79, 62),
    comment_doc: Rgba8::rgb(59, 51, 42),
    operator: Rgba8::rgb(43, 36, 28),
    punctuation: Rgba8::rgb(59, 51, 42),
    variable: Rgba8::rgb(43, 36, 28),
    variable_parameter: Rgba8::rgb(124, 45, 18),
    property: Rgba8::rgb(30, 58, 138),
    attribute: Rgba8::rgb(120, 53, 15),
    macro_call: Rgba8::rgb(146, 64, 14),
    tag: Rgba8::rgb(153, 27, 27),
};

static THEME_PARCHMENT_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Parchment,
    cvd_safe: false,
    is_dark: false,
    is_high_contrast: false,
    chrome: &CHROME_PARCHMENT,
    safety: &SAFETY_PARCHMENT,
    diff: &DIFF_PARCHMENT,
    ansi: &ANSI_PARCHMENT,
    syntax: &SYNTAX_PARCHMENT,
};

static THEME_PARCHMENT_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::Parchment,
    cvd_safe: true,
    is_dark: false,
    is_high_contrast: false,
    chrome: &CHROME_PARCHMENT_CVD,
    safety: &SAFETY_PARCHMENT,
    diff: &DIFF_PARCHMENT_CVD,
    ansi: &ANSI_PARCHMENT,
    syntax: &SYNTAX_PARCHMENT,
};

static CHROME_TWILIGHT: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(26, 27, 46),
    bg_recessed: Rgba8::rgb(19, 20, 36),
    bg_elevated: Rgba8::rgb(31, 34, 53),
    bg_overlay: Rgba8::rgb(42, 45, 66),
    bg_hover: Rgba8::rgba(59, 63, 92, 89),
    bg_selection: Rgba8::rgba(49, 46, 129, 115),
    fg_primary: Rgba8::rgb(241, 245, 249),
    fg_secondary: Rgba8::rgb(203, 213, 225),
    fg_muted: Rgba8::rgb(165, 180, 252),
    fg_inverse: Rgba8::rgb(26, 27, 46),
    fg_disabled: Rgba8::rgb(138, 148, 166),
    border_subtle: Rgba8::rgb(138, 148, 166),
    border_default: Rgba8::rgb(165, 180, 252),
    focus_ring: Rgba8::rgb(253, 230, 138),
    focus_ring_outer: Rgba8::rgb(26, 27, 46),
    accent_primary: Rgba8::rgb(251, 146, 60),
    accent_on_primary: Rgba8::rgb(26, 27, 46),
    status_pass: Rgba8::rgb(74, 222, 128),
    status_warn: Rgba8::rgb(253, 230, 138),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(86, 204, 242),
    mermaid_bg: Rgba8::rgb(31, 34, 53),
    mermaid_fg: Rgba8::rgb(241, 245, 249),
    mermaid_edge: Rgba8::rgb(165, 180, 252),
    mermaid_accent: Rgba8::rgb(86, 204, 242),
};

static CHROME_TWILIGHT_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(26, 27, 46),
    bg_recessed: Rgba8::rgb(19, 20, 36),
    bg_elevated: Rgba8::rgb(31, 34, 53),
    bg_overlay: Rgba8::rgb(42, 45, 66),
    bg_hover: Rgba8::rgba(59, 63, 92, 89),
    bg_selection: Rgba8::rgba(49, 46, 129, 115),
    fg_primary: Rgba8::rgb(241, 245, 249),
    fg_secondary: Rgba8::rgb(203, 213, 225),
    fg_muted: Rgba8::rgb(165, 180, 252),
    fg_inverse: Rgba8::rgb(26, 27, 46),
    fg_disabled: Rgba8::rgb(138, 148, 166),
    border_subtle: Rgba8::rgb(138, 148, 166),
    border_default: Rgba8::rgb(165, 180, 252),
    focus_ring: Rgba8::rgb(253, 230, 138),
    focus_ring_outer: Rgba8::rgb(26, 27, 46),
    accent_primary: Rgba8::rgb(251, 146, 60),
    accent_on_primary: Rgba8::rgb(26, 27, 46),
    status_pass: Rgba8::rgb(86, 204, 242),
    status_warn: Rgba8::rgb(253, 230, 138),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(196, 181, 253),
    mermaid_bg: Rgba8::rgb(31, 34, 53),
    mermaid_fg: Rgba8::rgb(241, 245, 249),
    mermaid_edge: Rgba8::rgb(165, 180, 252),
    mermaid_accent: Rgba8::rgb(86, 204, 242),
};

static SAFETY_TWILIGHT: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(241, 245, 249), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    cedar_non_reversible: Rgba8::rgb(253, 230, 138),
    cedar_deny: Rgba8::rgb(248, 113, 113),
    cedar_allow: Rgba8::rgb(86, 204, 242),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(86, 204, 242), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(241, 245, 249), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(241, 245, 249), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(248, 113, 113), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(253, 230, 138), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(241, 245, 249), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(19, 20, 36), Rgba8::rgb(241, 245, 249), Rgba8::rgb(253, 230, 138), Rgba8::rgb(255, 255, 255), 2, 140),
    focus_ring_fg: Rgba8::rgb(253, 230, 138),
    focus_ring_border: Rgba8::rgb(255, 255, 255),
};

static DIFF_TWILIGHT: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(20, 83, 45, 41),
    add_fg: Rgba8::rgb(134, 239, 172),
    add_word_bg: Rgba8::rgba(22, 101, 52, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(127, 29, 29, 41),
    del_fg: Rgba8::rgb(252, 165, 165),
    del_word_bg: Rgba8::rgba(153, 27, 27, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(120, 53, 15, 41),
    change_fg: Rgba8::rgb(253, 230, 138),
    change_word_bg: Rgba8::rgba(146, 64, 14, 71),
    change_gutter: Rgba8::rgb(245, 158, 11),
    conflict_bg: Rgba8::rgba(76, 29, 149, 51),
    conflict_fg: Rgba8::rgb(221, 214, 254),
    conflict_word_bg: Rgba8::rgba(91, 33, 182, 77),
    conflict_gutter: Rgba8::rgb(196, 181, 253),
    hunk_bg: Rgba8::rgba(30, 58, 95, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static DIFF_TWILIGHT_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(20, 83, 45, 41),
    add_fg: Rgba8::rgb(86, 204, 242),
    add_word_bg: Rgba8::rgba(22, 101, 52, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(127, 29, 29, 41),
    del_fg: Rgba8::rgb(248, 113, 113),
    del_word_bg: Rgba8::rgba(153, 27, 27, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(120, 53, 15, 41),
    change_fg: Rgba8::rgb(253, 230, 138),
    change_word_bg: Rgba8::rgba(146, 64, 14, 71),
    change_gutter: Rgba8::rgb(245, 158, 11),
    conflict_bg: Rgba8::rgba(76, 29, 149, 51),
    conflict_fg: Rgba8::rgb(221, 214, 254),
    conflict_word_bg: Rgba8::rgba(91, 33, 182, 77),
    conflict_gutter: Rgba8::rgb(196, 181, 253),
    hunk_bg: Rgba8::rgba(30, 58, 95, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static ANSI_TWILIGHT: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(26, 27, 46),
        Rgba8::rgb(248, 113, 113),
        Rgba8::rgb(74, 222, 128),
        Rgba8::rgb(253, 230, 138),
        Rgba8::rgb(96, 165, 250),
        Rgba8::rgb(196, 181, 253),
        Rgba8::rgb(86, 204, 242),
        Rgba8::rgb(226, 232, 240),
        Rgba8::rgb(165, 180, 252),
        Rgba8::rgb(252, 165, 165),
        Rgba8::rgb(134, 239, 172),
        Rgba8::rgb(254, 240, 138),
        Rgba8::rgb(147, 197, 253),
        Rgba8::rgb(221, 214, 254),
        Rgba8::rgb(125, 211, 252),
        Rgba8::rgb(241, 245, 249),
    ],
    palette256_indices: [234, 203, 78, 222, 75, 183, 81, 254, 147, 217, 121, 228, 117, 189, 117, 255],
    terminal_bg: Rgba8::rgb(26, 27, 46),
    terminal_fg: Rgba8::rgb(241, 245, 249),
    cursor_bg: Rgba8::rgb(253, 230, 138),
    cursor_fg: Rgba8::rgb(26, 27, 46),
    selection_bg: Rgba8::rgb(49, 46, 129),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_TWILIGHT: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(249, 168, 212),
    keyword_control: Rgba8::rgb(244, 114, 182),
    function: Rgba8::rgb(125, 211, 252),
    function_builtin: Rgba8::rgb(86, 204, 242),
    type_name: Rgba8::rgb(253, 230, 138),
    type_builtin: Rgba8::rgb(252, 211, 77),
    string: Rgba8::rgb(134, 239, 172),
    string_escape: Rgba8::rgb(110, 231, 183),
    number: Rgba8::rgb(253, 186, 116),
    constant: Rgba8::rgb(196, 181, 253),
    comment: Rgba8::rgb(165, 180, 252),
    comment_doc: Rgba8::rgb(199, 210, 254),
    operator: Rgba8::rgb(226, 232, 240),
    punctuation: Rgba8::rgb(203, 213, 225),
    variable: Rgba8::rgb(241, 245, 249),
    variable_parameter: Rgba8::rgb(254, 215, 170),
    property: Rgba8::rgb(147, 197, 253),
    attribute: Rgba8::rgb(253, 230, 138),
    macro_call: Rgba8::rgb(251, 146, 60),
    tag: Rgba8::rgb(252, 165, 165),
};

static THEME_TWILIGHT_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Twilight,
    cvd_safe: false,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_TWILIGHT,
    safety: &SAFETY_TWILIGHT,
    diff: &DIFF_TWILIGHT,
    ansi: &ANSI_TWILIGHT,
    syntax: &SYNTAX_TWILIGHT,
};

static THEME_TWILIGHT_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::Twilight,
    cvd_safe: true,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_TWILIGHT_CVD,
    safety: &SAFETY_TWILIGHT,
    diff: &DIFF_TWILIGHT_CVD,
    ansi: &ANSI_TWILIGHT,
    syntax: &SYNTAX_TWILIGHT,
};

static CHROME_OLED: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(0, 0, 0),
    bg_recessed: Rgba8::rgb(10, 10, 10),
    bg_elevated: Rgba8::rgb(20, 20, 20),
    bg_overlay: Rgba8::rgb(28, 28, 28),
    bg_hover: Rgba8::rgba(38, 38, 38, 115),
    bg_selection: Rgba8::rgba(30, 41, 59, 128),
    fg_primary: Rgba8::rgb(203, 213, 225),
    fg_secondary: Rgba8::rgb(156, 163, 175),
    fg_muted: Rgba8::rgb(148, 163, 184),
    fg_inverse: Rgba8::rgb(0, 0, 0),
    fg_disabled: Rgba8::rgb(100, 116, 139),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(126, 140, 158),
    focus_ring: Rgba8::rgb(234, 179, 8),
    focus_ring_outer: Rgba8::rgb(0, 0, 0),
    accent_primary: Rgba8::rgb(234, 88, 12),
    accent_on_primary: Rgba8::rgb(0, 0, 0),
    status_pass: Rgba8::rgb(74, 222, 128),
    status_warn: Rgba8::rgb(234, 179, 8),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(56, 189, 248),
    mermaid_bg: Rgba8::rgb(20, 20, 20),
    mermaid_fg: Rgba8::rgb(203, 213, 225),
    mermaid_edge: Rgba8::rgb(148, 163, 184),
    mermaid_accent: Rgba8::rgb(56, 189, 248),
};

static CHROME_OLED_CVD: ChromeTokens = ChromeTokens {
    bg_canvas: Rgba8::rgb(0, 0, 0),
    bg_recessed: Rgba8::rgb(10, 10, 10),
    bg_elevated: Rgba8::rgb(20, 20, 20),
    bg_overlay: Rgba8::rgb(28, 28, 28),
    bg_hover: Rgba8::rgba(38, 38, 38, 115),
    bg_selection: Rgba8::rgba(30, 41, 59, 128),
    fg_primary: Rgba8::rgb(203, 213, 225),
    fg_secondary: Rgba8::rgb(156, 163, 175),
    fg_muted: Rgba8::rgb(148, 163, 184),
    fg_inverse: Rgba8::rgb(0, 0, 0),
    fg_disabled: Rgba8::rgb(100, 116, 139),
    border_subtle: Rgba8::rgb(100, 116, 139),
    border_default: Rgba8::rgb(126, 140, 158),
    focus_ring: Rgba8::rgb(234, 179, 8),
    focus_ring_outer: Rgba8::rgb(0, 0, 0),
    accent_primary: Rgba8::rgb(234, 88, 12),
    accent_on_primary: Rgba8::rgb(0, 0, 0),
    status_pass: Rgba8::rgb(56, 189, 248),
    status_warn: Rgba8::rgb(234, 179, 8),
    status_fail: Rgba8::rgb(248, 113, 113),
    status_info: Rgba8::rgb(196, 181, 253),
    mermaid_bg: Rgba8::rgb(20, 20, 20),
    mermaid_fg: Rgba8::rgb(203, 213, 225),
    mermaid_edge: Rgba8::rgb(148, 163, 184),
    mermaid_accent: Rgba8::rgb(56, 189, 248),
};

static SAFETY_OLED: SafetyCapsuleSet = SafetyCapsuleSet {
    cedar: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(203, 213, 225), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    cedar_non_reversible: Rgba8::rgb(234, 179, 8),
    cedar_deny: Rgba8::rgb(248, 113, 113),
    cedar_allow: Rgba8::rgb(56, 189, 248),
    tainted: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(234, 179, 8), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    tier1: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(56, 189, 248), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    tier2: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(203, 213, 225), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    tier3: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(234, 179, 8), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    egress: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(203, 213, 225), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    breaker: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(248, 113, 113), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    punycode: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(234, 179, 8), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    toolgate: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(203, 213, 225), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    tv_readonly: SafetyCapsuleStyle::sealed(Rgba8::rgb(0, 0, 0), Rgba8::rgb(203, 213, 225), Rgba8::rgb(234, 179, 8), Rgba8::rgb(203, 213, 225), 2, 140),
    focus_ring_fg: Rgba8::rgb(234, 179, 8),
    focus_ring_border: Rgba8::rgb(203, 213, 225),
};

static DIFF_OLED: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(5, 46, 22, 41),
    add_fg: Rgba8::rgb(134, 239, 172),
    add_word_bg: Rgba8::rgba(20, 83, 45, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(69, 10, 10, 41),
    del_fg: Rgba8::rgb(252, 165, 165),
    del_word_bg: Rgba8::rgba(127, 29, 29, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(69, 26, 3, 41),
    change_fg: Rgba8::rgb(250, 204, 21),
    change_word_bg: Rgba8::rgba(120, 53, 15, 71),
    change_gutter: Rgba8::rgb(234, 179, 8),
    conflict_bg: Rgba8::rgba(46, 16, 101, 51),
    conflict_fg: Rgba8::rgb(196, 181, 253),
    conflict_word_bg: Rgba8::rgba(76, 29, 149, 77),
    conflict_gutter: Rgba8::rgb(167, 139, 250),
    hunk_bg: Rgba8::rgba(8, 47, 73, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static DIFF_OLED_CVD: DiffTokens = DiffTokens {
    add_bg: Rgba8::rgba(5, 46, 22, 41),
    add_fg: Rgba8::rgb(56, 189, 248),
    add_word_bg: Rgba8::rgba(20, 83, 45, 71),
    add_gutter: Rgba8::rgb(74, 222, 128),
    del_bg: Rgba8::rgba(69, 10, 10, 41),
    del_fg: Rgba8::rgb(248, 113, 113),
    del_word_bg: Rgba8::rgba(127, 29, 29, 71),
    del_gutter: Rgba8::rgb(248, 113, 113),
    change_bg: Rgba8::rgba(69, 26, 3, 41),
    change_fg: Rgba8::rgb(250, 204, 21),
    change_word_bg: Rgba8::rgba(120, 53, 15, 71),
    change_gutter: Rgba8::rgb(234, 179, 8),
    conflict_bg: Rgba8::rgba(46, 16, 101, 51),
    conflict_fg: Rgba8::rgb(196, 181, 253),
    conflict_word_bg: Rgba8::rgba(76, 29, 149, 77),
    conflict_gutter: Rgba8::rgb(167, 139, 250),
    hunk_bg: Rgba8::rgba(8, 47, 73, 41),
    hunk_fg: Rgba8::rgb(125, 211, 252),
};

static ANSI_OLED: AnsiTokens = AnsiTokens {
    palette16: [
        Rgba8::rgb(0, 0, 0),
        Rgba8::rgb(248, 113, 113),
        Rgba8::rgb(74, 222, 128),
        Rgba8::rgb(234, 179, 8),
        Rgba8::rgb(96, 165, 250),
        Rgba8::rgb(167, 139, 250),
        Rgba8::rgb(56, 189, 248),
        Rgba8::rgb(203, 213, 225),
        Rgba8::rgb(148, 163, 184),
        Rgba8::rgb(252, 165, 165),
        Rgba8::rgb(134, 239, 172),
        Rgba8::rgb(250, 204, 21),
        Rgba8::rgb(147, 197, 253),
        Rgba8::rgb(196, 181, 253),
        Rgba8::rgb(125, 211, 252),
        Rgba8::rgb(212, 216, 223),
    ],
    palette256_indices: [16, 203, 78, 178, 75, 141, 75, 188, 247, 217, 121, 220, 117, 183, 117, 188],
    terminal_bg: Rgba8::rgb(0, 0, 0),
    terminal_fg: Rgba8::rgb(203, 213, 225),
    cursor_bg: Rgba8::rgb(234, 179, 8),
    cursor_fg: Rgba8::rgb(0, 0, 0),
    selection_bg: Rgba8::rgb(30, 41, 59),
    role_pass: 2,
    role_warn: 3,
    role_fail: 1,
    role_info: 4,
    role_accent: 3,
    role_muted: 8,
    role_tainted: 1,
    role_diff_add: 2,
    role_diff_del: 1,
    role_diff_change: 3,
    role_hunk: 6,
    role_selection: -1,
};

static SYNTAX_OLED: SyntaxTokens = SyntaxTokens {
    keyword: Rgba8::rgb(244, 114, 182),
    keyword_control: Rgba8::rgb(236, 72, 153),
    function: Rgba8::rgb(56, 189, 248),
    function_builtin: Rgba8::rgb(14, 165, 233),
    type_name: Rgba8::rgb(234, 179, 8),
    type_builtin: Rgba8::rgb(202, 138, 4),
    string: Rgba8::rgb(74, 222, 128),
    string_escape: Rgba8::rgb(34, 197, 94),
    number: Rgba8::rgb(251, 146, 60),
    constant: Rgba8::rgb(167, 139, 250),
    comment: Rgba8::rgb(148, 163, 184),
    comment_doc: Rgba8::rgb(203, 213, 225),
    operator: Rgba8::rgb(212, 216, 223),
    punctuation: Rgba8::rgb(156, 163, 175),
    variable: Rgba8::rgb(203, 213, 225),
    variable_parameter: Rgba8::rgb(253, 186, 116),
    property: Rgba8::rgb(96, 165, 250),
    attribute: Rgba8::rgb(234, 179, 8),
    macro_call: Rgba8::rgb(249, 115, 22),
    tag: Rgba8::rgb(248, 113, 113),
};

static THEME_OLED_BASE: ThemeSpec = ThemeSpec {
    id: ThemeId::Oled,
    cvd_safe: false,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_OLED,
    safety: &SAFETY_OLED,
    diff: &DIFF_OLED,
    ansi: &ANSI_OLED,
    syntax: &SYNTAX_OLED,
};

static THEME_OLED_CVD: ThemeSpec = ThemeSpec {
    id: ThemeId::Oled,
    cvd_safe: true,
    is_dark: true,
    is_high_contrast: false,
    chrome: &CHROME_OLED_CVD,
    safety: &SAFETY_OLED,
    diff: &DIFF_OLED_CVD,
    ansi: &ANSI_OLED,
    syntax: &SYNTAX_OLED,
};

/// Materialized `[polarity][cvd_safe]` static theme table.
pub static THEMES: [[&'static ThemeSpec; 2]; 7] = [
    [&THEME_DARK_BASE, &THEME_DARK_CVD],
    [&THEME_LIGHT_BASE, &THEME_LIGHT_CVD],
    [&THEME_HC_DARK_BASE, &THEME_HC_DARK_CVD],
    [&THEME_HC_LIGHT_BASE, &THEME_HC_LIGHT_CVD],
    [&THEME_PARCHMENT_BASE, &THEME_PARCHMENT_CVD],
    [&THEME_TWILIGHT_BASE, &THEME_TWILIGHT_CVD],
    [&THEME_OLED_BASE, &THEME_OLED_CVD],
];
