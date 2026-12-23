//! Embedded SVG marks, semantic glyph specs, and terminal fallback modes (`brand/ICONOGRAPHY.md`).

use crate::palette::ColorToken;
use serde::{Deserialize, Serialize};

/// Terminal icon rendering mode (`specs/surfaces.md` Section 2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum IconMode {
    #[default]
    BmpUnicode,
    AsciiOnly,
    NerdFontOptIn,
}

impl IconMode {
    /// Resolves icon fallback mode from CLI flag and environment variables.
    ///
    /// Forces `AsciiOnly` when `--ascii-icons`, `NO_COLOR`, or `TERM=dumb` is active.
    pub fn resolve(
        ascii_flag: bool,
        term: Option<&str>,
        no_color: bool,
        nerd_font_opt_in: bool,
    ) -> Self {
        if ascii_flag || no_color || term.is_some_and(|t| t.trim().eq_ignore_ascii_case("dumb")) {
            Self::AsciiOnly
        } else if nerd_font_opt_in {
            Self::NerdFontOptIn
        } else {
            Self::BmpUnicode
        }
    }
}

/// Semantic icon group from `brand/ICONOGRAPHY.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GlyphGroup {
    BrandMark,
    CustomDomain,
    AgentLifecycle,
    ControlAxis,
    VerificationStatus,
    SafetyVoiceCollab,
    PlanTaskStatus,
    MotionFallback,
}

use crate::ir::{IconStyle, OpticalSize, render_svg};
pub use crate::trinity_vectors::{SHARBH_PUA_END, SHARBH_PUA_START, TRINITY_VECTORS};

/// Canonical immutable glyph specification (`specs/surfaces.md` Section 2.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphSpec {
    pub id: &'static str,
    pub vector: &'static [u8],
    pub svg_bytes: &'static [u8],
    pub tui_unicode: &'static str,
    pub tui_ascii: &'static str,
    pub tui_nerd_font: &'static str,
    pub color: ColorToken,
    pub a11y_label: &'static str,
    pub license_tag: &'static str,
}

impl GlyphSpec {
    /// Renders this glyph's packed vector IR as an SVG string at the requested optical size and style.
    #[must_use]
    pub fn render_svg(&self, size: OpticalSize, style: IconStyle) -> String {
        render_svg(self.vector, size, style)
    }
}

pub(crate) struct GlyphEntry {
    pub group: GlyphGroup,
    pub alias: Option<&'static str>,
    pub spec: GlyphSpec,
}

#[cfg(feature = "svg-assets")]
const BRAND_MARK_SVG: &[u8] = include_bytes!("../../../brand/assets/mark.svg");
#[cfg(not(feature = "svg-assets"))]
const BRAND_MARK_SVG: &[u8] = b"";

#[cfg(feature = "svg-assets")]
const BRAND_MONO_SVG: &[u8] = include_bytes!("../../../brand/assets/mono.svg");
#[cfg(not(feature = "svg-assets"))]
const BRAND_MONO_SVG: &[u8] = b"";

#[cfg(feature = "svg-assets")]
macro_rules! srx_svg {
    ($body:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}

#[cfg(not(feature = "svg-assets"))]
macro_rules! srx_svg {
    ($body:expr) => {
        b"".as_slice()
    };
}

/// Complete static catalog of Sharbh semantic glyphs (`55` entries).
pub(crate) const GLYPH_ENTRIES: &[GlyphEntry] = &[
    // 1. Brand marks (2)
    GlyphEntry {
        group: GlyphGroup::BrandMark,
        alias: Some("mark"),
        spec: GlyphSpec {
            id: "sharbh-mark",
            vector: TRINITY_VECTORS[0].2,
            svg_bytes: BRAND_MARK_SVG,
            tui_unicode: "Ψ",
            tui_ascii: "SR",
            tui_nerd_font: "\u{E900}",
            color: ColorToken::ForgedRust,
            a11y_label: "Sharbh mark",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::BrandMark,
        alias: Some("mono"),
        spec: GlyphSpec {
            id: "sharbh-mono",
            vector: TRINITY_VECTORS[1].2,
            svg_bytes: BRAND_MONO_SVG,
            tui_unicode: "ψ",
            tui_ascii: "sr",
            tui_nerd_font: "\u{E901}",
            color: ColorToken::SilverCrescent,
            a11y_label: "Sharbh tray mark",
            license_tag: "Apache-2.0",
        },
    },
    // 2. Custom first-party domain glyphs (7)
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-trishula",
            vector: TRINITY_VECTORS[2].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3v18"/><path d="M7 5c0 4 2 6 5 6s5-2 5-6"/><path d="M9 17h6"/>"#
            ),
            tui_unicode: "ψ",
            tui_ascii: "DAEMON",
            tui_nerd_font: "\u{E902}",
            color: ColorToken::ForgedRust,
            a11y_label: "Kernel daemon",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-change-id",
            vector: TRINITY_VECTORS[3].2,
            svg_bytes: srx_svg!(r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v5M12 16v5"/>"#),
            tui_unicode: "⊙",
            tui_ascii: "CHG",
            tui_nerd_font: "\u{E903}",
            color: ColorToken::StormCobalt,
            a11y_label: "Change identifier",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-checkpoint",
            vector: TRINITY_VECTORS[4].2,
            svg_bytes: srx_svg!(
                r#"<rect x="4" y="5" width="16" height="14" rx="2"/><path d="M4 10h16M9 14l2 2 4-4"/>"#
            ),
            tui_unicode: "◫",
            tui_ascii: "CHK",
            tui_nerd_font: "\u{E904}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Holistic checkpoint",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-oracle",
            vector: TRINITY_VECTORS[5].2,
            svg_bytes: srx_svg!(
                r#"<path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="2.5"/><path d="M4 4l16 16"/>"#
            ),
            tui_unicode: "◉",
            tui_ascii: "ORC",
            tui_nerd_font: "\u{E905}",
            color: ColorToken::LuminousGold,
            a11y_label: "Blind oracle barrier",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-egress-lattice",
            vector: TRINITY_VECTORS[6].2,
            svg_bytes: srx_svg!(
                r#"<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M4 12h16M12 4v16"/>"#
            ),
            tui_unicode: "⊞",
            tui_ascii: "EGL",
            tui_nerd_font: "\u{E906}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Egress lattice posture",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-ste-lint",
            vector: TRINITY_VECTORS[7].2,
            svg_bytes: srx_svg!(
                r#"<path d="M6 4h9l3 3v13H6z"/><path d="M9 12h6M9 16l1.5 1.5L14 14"/>"#
            ),
            tui_unicode: "§",
            tui_ascii: "STE",
            tui_nerd_font: "\u{E907}",
            color: ColorToken::StormCobalt,
            a11y_label: "Technical English lint",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: None,
        spec: GlyphSpec {
            id: "sharbh-lease",
            vector: TRINITY_VECTORS[8].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3M21 12v2"/>"#
            ),
            tui_unicode: "⚷",
            tui_ascii: "LSE",
            tui_nerd_font: "\u{E908}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Resource lease slot",
            license_tag: "Apache-2.0",
        },
    },
    // 3. OSC 7501 agent lifecycle states (7) — strictly disjoint from PlanTaskStatus
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("circle"),
        spec: GlyphSpec {
            id: "agent-idle",
            vector: TRINITY_VECTORS[9].2,
            svg_bytes: srx_svg!(r#"<circle cx="12" cy="12" r="8"/>"#),
            tui_unicode: "○",
            tui_ascii: "o",
            tui_nerd_font: "\u{E909}",
            color: ColorToken::MutedAsh,
            a11y_label: "Agent idle",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("sparkles"),
        spec: GlyphSpec {
            id: "agent-thinking",
            vector: TRINITY_VECTORS[10].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3l2.2 6.8L21 12l-6.8 2.2L12 21l-2.2-6.8L3 12l6.8-2.2z"/>"#
            ),
            tui_unicode: "◐",
            tui_ascii: "~",
            tui_nerd_font: "\u{E90A}",
            color: ColorToken::StormCobalt,
            a11y_label: "Agent thinks",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("loader-circle"),
        spec: GlyphSpec {
            id: "agent-running-tool",
            vector: TRINITY_VECTORS[11].2,
            svg_bytes: srx_svg!(r#"<path d="M21 12a9 9 0 1 1-6.2-8.56"/>"#),
            tui_unicode: "⟳",
            tui_ascii: "*",
            tui_nerd_font: "\u{E90B}",
            color: ColorToken::StormCobalt,
            a11y_label: "Tool active",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("hand"),
        spec: GlyphSpec {
            id: "agent-awaiting-approval",
            vector: TRINITY_VECTORS[12].2,
            svg_bytes: srx_svg!(
                r#"<path d="M8 13V6a1.5 1.5 0 0 1 3 0v5m0-6a1.5 1.5 0 0 1 3 0v6m0-4a1.5 1.5 0 0 1 3 0v7a6 6 0 0 1-12 0v-3"/>"#
            ),
            tui_unicode: "◈",
            tui_ascii: "?",
            tui_nerd_font: "\u{E90C}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Approval needed",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("octagon-x"),
        spec: GlyphSpec {
            id: "agent-blocked",
            vector: TRINITY_VECTORS[13].2,
            svg_bytes: srx_svg!(
                r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8z"/><path d="M9 9l6 6M15 9l-6 6"/>"#
            ),
            tui_unicode: "✖",
            tui_ascii: "!",
            tui_nerd_font: "\u{E90D}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Agent blocked",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("check-circle-2"),
        spec: GlyphSpec {
            id: "agent-completed",
            vector: TRINITY_VECTORS[14].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="12" cy="12" r="9"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>"#
            ),
            tui_unicode: "●",
            tui_ascii: "+",
            tui_nerd_font: "\u{E90E}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Task complete",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::AgentLifecycle,
        alias: Some("skull"),
        spec: GlyphSpec {
            id: "agent-crashed",
            vector: TRINITY_VECTORS[15].2,
            svg_bytes: srx_svg!(
                r#"<path d="M9 17v3h6v-3M6 12a6 6 0 1 1 12 0c0 2.5-1.5 4-3 5H9c-1.5-1-3-2.5-3-5z"/><circle cx="9.5" cy="11.5" r="1"/><circle cx="14.5" cy="11.5" r="1"/>"#
            ),
            tui_unicode: "◆",
            tui_ascii: "X",
            tui_nerd_font: "\u{E90F}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Worker crash",
            license_tag: "Apache-2.0",
        },
    },
    // 4. Three orthogonal control axes (11)
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("user"),
        spec: GlyphSpec {
            id: "autonomy-manual",
            vector: TRINITY_VECTORS[16].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="12" cy="8" r="4"/><path d="M5 20a7 7 0 0 1 14 0"/>"#
            ),
            tui_unicode: "M",
            tui_ascii: "M",
            tui_nerd_font: "\u{E910}",
            color: ColorToken::SilverCrescent,
            a11y_label: "Autonomy manual",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("users"),
        spec: GlyphSpec {
            id: "autonomy-pair",
            vector: TRINITY_VECTORS[17].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="9" cy="8" r="3"/><path d="M3 19a6 6 0 0 1 12 0"/><circle cx="17" cy="9" r="2.5"/><path d="M16 14a5 5 0 0 1 5 5"/>"#
            ),
            tui_unicode: "P",
            tui_ascii: "P",
            tui_nerd_font: "\u{E911}",
            color: ColorToken::StormCobalt,
            a11y_label: "Autonomy pair",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("layers"),
        spec: GlyphSpec {
            id: "autonomy-wave",
            vector: TRINITY_VECTORS[18].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5M3 17l9 5 9-5"/>"#
            ),
            tui_unicode: "W",
            tui_ascii: "W",
            tui_nerd_font: "\u{E912}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Autonomy wave",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("factory"),
        spec: GlyphSpec {
            id: "autonomy-dark-factory",
            vector: TRINITY_VECTORS[19].2,
            svg_bytes: srx_svg!(r#"<path d="M3 20V10l6 4v-4l6 4V6h6v14z"/>"#),
            tui_unicode: "D",
            tui_ascii: "D",
            tui_nerd_font: "\u{E913}",
            color: ColorToken::ForgedRust,
            a11y_label: "Autonomy dark factory",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("shield-check"),
        spec: GlyphSpec {
            id: "sandbox-tier1",
            vector: TRINITY_VECTORS[20].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-4.5"/>"#
            ),
            tui_unicode: "1",
            tui_ascii: "S1",
            tui_nerd_font: "\u{E914}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Sandbox tier 1 microVM",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("shield"),
        spec: GlyphSpec {
            id: "sandbox-tier2",
            vector: TRINITY_VECTORS[21].2,
            svg_bytes: srx_svg!(r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/>"#),
            tui_unicode: "2",
            tui_ascii: "S2",
            tui_nerd_font: "\u{E915}",
            color: ColorToken::StormCobalt,
            a11y_label: "Sandbox tier 2 OS",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("shield-alert"),
        spec: GlyphSpec {
            id: "sandbox-tier3",
            vector: TRINITY_VECTORS[22].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M12 8v5M12 16h.01"/>"#
            ),
            tui_unicode: "3",
            tui_ascii: "S3",
            tui_nerd_font: "\u{E916}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Sandbox tier 3 worktree",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("wifi-off"),
        spec: GlyphSpec {
            id: "egress-airgap",
            vector: TRINITY_VECTORS[23].2,
            svg_bytes: srx_svg!(
                r#"<path d="M3 3l18 18"/><path d="M5 12a10 10 0 0 1 6-3M15.5 9.8a10 10 0 0 1 3.5 2.2M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19" r=".8"/>"#
            ),
            tui_unicode: "⊘",
            tui_ascii: "AG",
            tui_nerd_font: "\u{E917}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Egress airgap local",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("network"),
        spec: GlyphSpec {
            id: "egress-lan",
            vector: TRINITY_VECTORS[24].2,
            svg_bytes: srx_svg!(
                r#"<rect x="9" y="3" width="6" height="5" rx="1"/><rect x="3" y="16" width="6" height="5" rx="1"/><rect x="15" y="16" width="6" height="5" rx="1"/><path d="M12 8v4M6 16v-4h12v4"/>"#
            ),
            tui_unicode: "◇",
            tui_ascii: "LN",
            tui_nerd_font: "\u{E918}",
            color: ColorToken::StormCobalt,
            a11y_label: "Egress LAN mesh",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("globe"),
        spec: GlyphSpec {
            id: "egress-internet",
            vector: TRINITY_VECTORS[25].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>"#
            ),
            tui_unicode: "◎",
            tui_ascii: "IN",
            tui_nerd_font: "\u{E919}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Egress internet relay",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::ControlAxis,
        alias: Some("alert-triangle"),
        spec: GlyphSpec {
            id: "context-tainted",
            vector: TRINITY_VECTORS[26].2,
            svg_bytes: srx_svg!(r#"<path d="M12 3l10 18H2z"/><path d="M12 9v5M12 17h.01"/>"#),
            tui_unicode: "⚠",
            tui_ascii: "TN",
            tui_nerd_font: "\u{E91A}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Context tainted",
            license_tag: "Apache-2.0",
        },
    },
    // 5. Eight VerificationEnvelope statuses (8)
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("check"),
        spec: GlyphSpec {
            id: "verify-pass",
            vector: TRINITY_VECTORS[27].2,
            svg_bytes: srx_svg!(r#"<path d="M4 12l5 5 11-11"/>"#),
            tui_unicode: "✓",
            tui_ascii: "OK",
            tui_nerd_font: "\u{E91B}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Check pass",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("x"),
        spec: GlyphSpec {
            id: "verify-fail",
            vector: TRINITY_VECTORS[28].2,
            svg_bytes: srx_svg!(r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
            tui_unicode: "✗",
            tui_ascii: "FL",
            tui_nerd_font: "\u{E91C}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Check fail",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("help-circle"),
        spec: GlyphSpec {
            id: "verify-unknown",
            vector: TRINITY_VECTORS[29].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 0 1 5 .5c0 2-2.5 2.5-2.5 4M12 17h.01"/>"#
            ),
            tui_unicode: "?",
            tui_ascii: "UN",
            tui_nerd_font: "\u{E91D}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Check unknown",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("clock-alert"),
        spec: GlyphSpec {
            id: "verify-timeout",
            vector: TRINITY_VECTORS[30].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="11" cy="12" r="8"/><path d="M11 8v4l3 2M20 8v5M20 16h.01"/>"#
            ),
            tui_unicode: "◷",
            tui_ascii: "TO",
            tui_nerd_font: "\u{E91E}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Check timeout",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("gauge"),
        spec: GlyphSpec {
            id: "verify-resource-exhausted",
            vector: TRINITY_VECTORS[31].2,
            svg_bytes: srx_svg!(r#"<path d="M4 16a8 8 0 1 1 16 0"/><path d="M12 14l4-4"/>"#),
            tui_unicode: "⊞",
            tui_ascii: "RE",
            tui_nerd_font: "\u{E91F}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Resource limit hit",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("ban"),
        spec: GlyphSpec {
            id: "verify-cancelled",
            vector: TRINITY_VECTORS[32].2,
            svg_bytes: srx_svg!(r#"<circle cx="12" cy="12" r="9"/><path d="M5.6 5.6l12.8 12.8"/>"#),
            tui_unicode: "⊗",
            tui_ascii: "CN",
            tui_nerd_font: "\u{E920}",
            color: ColorToken::MutedAsh,
            a11y_label: "Check cancel",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("minus-circle"),
        spec: GlyphSpec {
            id: "verify-skipped",
            vector: TRINITY_VECTORS[33].2,
            svg_bytes: srx_svg!(r#"<circle cx="12" cy="12" r="9"/><path d="M8 12h8"/>"#),
            tui_unicode: "–",
            tui_ascii: "SK",
            tui_nerd_font: "\u{E921}",
            color: ColorToken::MutedAsh,
            a11y_label: "Check skip",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::VerificationStatus,
        alias: Some("slash"),
        spec: GlyphSpec {
            id: "verify-not-applicable",
            vector: TRINITY_VECTORS[34].2,
            svg_bytes: srx_svg!(r#"<path d="M18 5L6 19"/>"#),
            tui_unicode: "·",
            tui_ascii: "NA",
            tui_nerd_font: "\u{E922}",
            color: ColorToken::MutedAsh,
            a11y_label: "Not applicable",
            license_tag: "Apache-2.0",
        },
    },
    // 6. Safety, voice, collaboration, and cluster badges (10)
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("zap-off"),
        spec: GlyphSpec {
            id: "breaker-open",
            vector: TRINITY_VECTORS[35].2,
            svg_bytes: srx_svg!(r#"<path d="M3 3l18 18"/><path d="M13 3l-4 7h4l-2 11 5-8h-3"/>"#),
            tui_unicode: "⚡",
            tui_ascii: "CB",
            tui_nerd_font: "\u{E923}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Breaker open",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("flame"),
        spec: GlyphSpec {
            id: "non-reversible",
            vector: TRINITY_VECTORS[36].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3c2 4 6 6 6 11a6 6 0 0 1-12 0c0-3 2-5 3-7 0 2 1 3 2 3 0-3 1-5 1-7z"/>"#
            ),
            tui_unicode: "▲",
            tui_ascii: "NR",
            tui_nerd_font: "\u{E924}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Action irreversible",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("mic-off"),
        spec: GlyphSpec {
            id: "voice-off",
            vector: TRINITY_VECTORS[37].2,
            svg_bytes: srx_svg!(
                r#"<path d="M3 3l18 18"/><rect x="9" y="3" width="6" height="10" rx="3"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#
            ),
            tui_unicode: "◌",
            tui_ascii: "OFF",
            tui_nerd_font: "\u{E925}",
            color: ColorToken::MutedAsh,
            a11y_label: "Voice off",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("ear"),
        spec: GlyphSpec {
            id: "voice-vad-standby",
            vector: TRINITY_VECTORS[38].2,
            svg_bytes: srx_svg!(
                r#"<path d="M6 10a6 6 0 0 1 12 0c0 5-4 6-4 9a2 2 0 0 1-4 0"/><path d="M10 10a2 2 0 0 1 4 0"/>"#
            ),
            tui_unicode: "◎",
            tui_ascii: "VAD",
            tui_nerd_font: "\u{E926}",
            color: ColorToken::StormCobalt,
            a11y_label: "Voice listening standby",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: None,
        spec: GlyphSpec {
            id: "voice-waking-model",
            vector: TRINITY_VECTORS[39].2,
            svg_bytes: srx_svg!(r#"<path d="M21 12a9 9 0 1 1-6.2-8.56"/>"#),
            tui_unicode: "⟳",
            tui_ascii: "WK",
            tui_nerd_font: "\u{E927}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Voice loading model",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("mic"),
        spec: GlyphSpec {
            id: "voice-mic-live",
            vector: TRINITY_VECTORS[40].2,
            svg_bytes: srx_svg!(
                r#"<rect x="9" y="3" width="6" height="10" rx="3"/><path d="M6 11a6 6 0 0 0 12 0M12 17v4"/>"#
            ),
            tui_unicode: "◉",
            tui_ascii: "MIC",
            tui_nerd_font: "\u{E928}",
            color: ColorToken::ForgedRust,
            a11y_label: "Microphone live",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("video"),
        spec: GlyphSpec {
            id: "live-av-collab",
            vector: TRINITY_VECTORS[41].2,
            svg_bytes: srx_svg!(
                r#"<rect x="3" y="6" width="13" height="12" rx="2"/><path d="M16 10l5-3v10l-5-3z"/>"#
            ),
            tui_unicode: "▶",
            tui_ascii: "AV",
            tui_nerd_font: "\u{E929}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Call active",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("cloud-upload"),
        spec: GlyphSpec {
            id: "cluster-burst",
            vector: TRINITY_VECTORS[42].2,
            svg_bytes: srx_svg!(
                r#"<path d="M7 18a4 4 0 0 1-.5-8A5.5 5.5 0 0 1 17 8.5 3.5 3.5 0 0 1 17.5 16"/><path d="M12 12v8M9 15l3-3 3 3"/>"#
            ),
            tui_unicode: "↑",
            tui_ascii: "CL",
            tui_nerd_font: "\u{E92A}",
            color: ColorToken::StormCobalt,
            a11y_label: "Cluster burst active",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("cloud-off"),
        spec: GlyphSpec {
            id: "degraded-queued",
            vector: TRINITY_VECTORS[43].2,
            svg_bytes: srx_svg!(
                r#"<path d="M3 3l18 18"/><path d="M7 18a4 4 0 0 1-.5-8 5.5 5.5 0 0 1 9-2.8"/>"#
            ),
            tui_unicode: "◴",
            tui_ascii: "DQ",
            tui_nerd_font: "\u{E92B}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Offline queue mode",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::SafetyVoiceCollab,
        alias: Some("hard-drive"),
        spec: GlyphSpec {
            id: "local-full",
            vector: TRINITY_VECTORS[44].2,
            svg_bytes: srx_svg!(
                r#"<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5 13l2-8h10l2 8M7 16.5h.01M11 16.5h.01"/>"#
            ),
            tui_unicode: "▣",
            tui_ascii: "LF",
            tui_nerd_font: "\u{E92C}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Local full mode",
            license_tag: "Apache-2.0",
        },
    },
    // 7. Plan task status glyphs (7) — strictly disjoint from OSC 7501 AgentLifecycle
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("inbox"),
        spec: GlyphSpec {
            id: "task-backlog",
            vector: TRINITY_VECTORS[45].2,
            svg_bytes: srx_svg!(
                r#"<path d="M4 13l2-8h12l2 8v6H4z"/><path d="M4 13h5l1.5 2h3L15 13h5"/>"#
            ),
            tui_unicode: "☐",
            tui_ascii: "BKLG",
            tui_nerd_font: "\u{E92D}",
            color: ColorToken::MutedAsh,
            a11y_label: "Task status backlog",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("circle-dashed"),
        spec: GlyphSpec {
            id: "task-todo",
            vector: TRINITY_VECTORS[46].2,
            svg_bytes: srx_svg!(r#"<circle cx="12" cy="12" r="9" stroke-dasharray="3 3"/>"#),
            tui_unicode: "□",
            tui_ascii: "TODO",
            tui_nerd_font: "\u{E92E}",
            color: ColorToken::SilverCrescent,
            a11y_label: "Task status todo",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("loader"),
        spec: GlyphSpec {
            id: "task-in-progress",
            vector: TRINITY_VECTORS[47].2,
            svg_bytes: srx_svg!(
                r#"<path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>"#
            ),
            tui_unicode: "◔",
            tui_ascii: "WIP",
            tui_nerd_font: "\u{E92F}",
            color: ColorToken::StormCobalt,
            a11y_label: "Task status in progress",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("git-pull-request"),
        spec: GlyphSpec {
            id: "task-in-review",
            vector: TRINITY_VECTORS[48].2,
            svg_bytes: srx_svg!(
                r#"<circle cx="6" cy="6" r="2.5"/><circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M6 8.5v7M13 6h3a2 2 0 0 1 2 2v7.5"/>"#
            ),
            tui_unicode: "◩",
            tui_ascii: "REV",
            tui_nerd_font: "\u{E930}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Task status in review",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("octagon-alert"),
        spec: GlyphSpec {
            id: "task-blocked",
            vector: TRINITY_VECTORS[49].2,
            svg_bytes: srx_svg!(
                r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8z"/><path d="M12 8v5M12 16h.01"/>"#
            ),
            tui_unicode: "⊠",
            tui_ascii: "BLK",
            tui_nerd_font: "\u{E931}",
            color: ColorToken::CrimsonFury,
            a11y_label: "Task status blocked",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("check-square"),
        spec: GlyphSpec {
            id: "task-done",
            vector: TRINITY_VECTORS[50].2,
            svg_bytes: srx_svg!(
                r#"<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8.5 12l2.5 2.5 4.5-5"/>"#
            ),
            tui_unicode: "☑",
            tui_ascii: "DONE",
            tui_nerd_font: "\u{E932}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Task status done",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::PlanTaskStatus,
        alias: Some("x-square"),
        spec: GlyphSpec {
            id: "task-cancelled",
            vector: TRINITY_VECTORS[51].2,
            svg_bytes: srx_svg!(
                r#"<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M9 9l6 6M15 9l-6 6"/>"#
            ),
            tui_unicode: "☒",
            tui_ascii: "CANC",
            tui_nerd_font: "\u{E933}",
            color: ColorToken::MutedAsh,
            a11y_label: "Task status cancelled",
            license_tag: "Apache-2.0",
        },
    },
    // 8. Reduced-motion static fallback (1)
    GlyphEntry {
        group: GlyphGroup::MotionFallback,
        alias: Some("hourglass"),
        spec: GlyphSpec {
            id: "reduced-motion-wait",
            vector: TRINITY_VECTORS[52].2,
            svg_bytes: srx_svg!(r#"<path d="M6 3h12M6 21h12M7 3v4l5 5-5 5v4M17 3v4l-5 5 5 5v4"/>"#),
            tui_unicode: "⌛",
            tui_ascii: "..",
            tui_nerd_font: "\u{E934}",
            color: ColorToken::MoltenAmber,
            a11y_label: "Operation waiting",
            license_tag: "Apache-2.0",
        },
    },
    // 9. Sharbh Trinity wings (2)
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: Some("sn"),
        spec: GlyphSpec {
            id: "shulni-lang",
            vector: TRINITY_VECTORS[53].2,
            svg_bytes: srx_svg!(
                r#"<path d="M14 3v18"/><path d="M14 11c3 0 5-2 5-6"/><path d="M11 10C8 8.8 5.8 6.8 4 4"/><path d="M11 13.8C8.5 13 6.8 11.7 5.5 10"/><path d="M11 17h6"/>"#
            ),
            tui_unicode: "λ",
            tui_ascii: "SN",
            tui_nerd_font: "\u{E935}",
            color: ColorToken::EmeraldSeal,
            a11y_label: "Shulni language",
            license_tag: "Apache-2.0",
        },
    },
    GlyphEntry {
        group: GlyphGroup::CustomDomain,
        alias: Some("pn"),
        spec: GlyphSpec {
            id: "prangri-gui",
            vector: TRINITY_VECTORS[54].2,
            svg_bytes: srx_svg!(
                r#"<path d="M10 3v18"/><path d="M10 3L5 7v4c0 2 2 3 5 3"/><path d="M13 10C16 8.8 18.2 6.8 20 4"/><path d="M13 13.8C15.5 13 17.2 11.7 18.5 10"/><path d="M7 17h6"/>"#
            ),
            tui_unicode: "Φ",
            tui_ascii: "PN",
            tui_nerd_font: "\u{E936}",
            color: ColorToken::StormCobalt,
            a11y_label: "Prangri graphics engine",
            license_tag: "Apache-2.0",
        },
    },
];

/// Flat array of all canonical `GlyphSpec` items.
pub(crate) const ALL_GLYPH_SPECS: &[GlyphSpec] = &[
    GLYPH_ENTRIES[0].spec,
    GLYPH_ENTRIES[1].spec,
    GLYPH_ENTRIES[2].spec,
    GLYPH_ENTRIES[3].spec,
    GLYPH_ENTRIES[4].spec,
    GLYPH_ENTRIES[5].spec,
    GLYPH_ENTRIES[6].spec,
    GLYPH_ENTRIES[7].spec,
    GLYPH_ENTRIES[8].spec,
    GLYPH_ENTRIES[9].spec,
    GLYPH_ENTRIES[10].spec,
    GLYPH_ENTRIES[11].spec,
    GLYPH_ENTRIES[12].spec,
    GLYPH_ENTRIES[13].spec,
    GLYPH_ENTRIES[14].spec,
    GLYPH_ENTRIES[15].spec,
    GLYPH_ENTRIES[16].spec,
    GLYPH_ENTRIES[17].spec,
    GLYPH_ENTRIES[18].spec,
    GLYPH_ENTRIES[19].spec,
    GLYPH_ENTRIES[20].spec,
    GLYPH_ENTRIES[21].spec,
    GLYPH_ENTRIES[22].spec,
    GLYPH_ENTRIES[23].spec,
    GLYPH_ENTRIES[24].spec,
    GLYPH_ENTRIES[25].spec,
    GLYPH_ENTRIES[26].spec,
    GLYPH_ENTRIES[27].spec,
    GLYPH_ENTRIES[28].spec,
    GLYPH_ENTRIES[29].spec,
    GLYPH_ENTRIES[30].spec,
    GLYPH_ENTRIES[31].spec,
    GLYPH_ENTRIES[32].spec,
    GLYPH_ENTRIES[33].spec,
    GLYPH_ENTRIES[34].spec,
    GLYPH_ENTRIES[35].spec,
    GLYPH_ENTRIES[36].spec,
    GLYPH_ENTRIES[37].spec,
    GLYPH_ENTRIES[38].spec,
    GLYPH_ENTRIES[39].spec,
    GLYPH_ENTRIES[40].spec,
    GLYPH_ENTRIES[41].spec,
    GLYPH_ENTRIES[42].spec,
    GLYPH_ENTRIES[43].spec,
    GLYPH_ENTRIES[44].spec,
    GLYPH_ENTRIES[45].spec,
    GLYPH_ENTRIES[46].spec,
    GLYPH_ENTRIES[47].spec,
    GLYPH_ENTRIES[48].spec,
    GLYPH_ENTRIES[49].spec,
    GLYPH_ENTRIES[50].spec,
    GLYPH_ENTRIES[51].spec,
    GLYPH_ENTRIES[52].spec,
    GLYPH_ENTRIES[53].spec,
    GLYPH_ENTRIES[54].spec,
];

/// Maps spinning icon IDs to the static hourglass under `reduced_motion`.
pub fn resolve_reduced_motion(id: &str, reduced_motion: bool) -> &str {
    if reduced_motion
        && matches!(
            id,
            "agent-running-tool" | "voice-waking-model" | "loader-circle"
        )
    {
        "reduced-motion-wait"
    } else {
        id
    }
}

/// Returns all glyphs belonging to one semantic group.
pub fn group_specs(group: GlyphGroup) -> Vec<&'static GlyphSpec> {
    GLYPH_ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, e)| e.group == group)
        .filter_map(|(idx, _)| ALL_GLYPH_SPECS.get(idx))
        .collect()
}

/// Total size in bytes of all embedded SVG payloads.
pub fn total_embedded_bytes() -> usize {
    ALL_GLYPH_SPECS.iter().map(|s| s.svg_bytes.len()).sum()
}
