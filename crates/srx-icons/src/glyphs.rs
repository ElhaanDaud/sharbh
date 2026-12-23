//! Semantic glyph specs, packed vector IR references, and terminal fallback modes (`brand/ICONOGRAPHY.md`).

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

/// Complete static catalog of Sharbh semantic glyphs (`55` entries).
pub(crate) const GLYPH_ENTRIES: &[GlyphEntry] = &[
    // 1. Brand marks (2)
    GlyphEntry {
        group: GlyphGroup::BrandMark,
        alias: Some("mark"),
        spec: GlyphSpec {
            id: "sharbh-mark",
            vector: TRINITY_VECTORS[0].2,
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

/// Total size in bytes of all embedded packed vector IR payloads in `ALL_GLYPH_SPECS` (`0 B` static SVG strings).
pub fn total_embedded_bytes() -> usize {
    ALL_GLYPH_SPECS.iter().map(|s| s.vector.len()).sum()
}
