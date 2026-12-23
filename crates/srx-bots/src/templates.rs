//! Built-in declarative bot templates (`FF-099`, exactly `24` templates).

use serde::{Deserialize, Serialize};
use srx_proto::{AutonomyMode, EgressTier};

/// Exact number of built-in declarative bot templates shipped in `srx-bots`.
pub const BOT_TEMPLATE_COUNT: usize = 24;

/// Declarative definition for one built-in bot template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BotTemplate {
    pub id: &'static str,
    pub folder: &'static str,
    pub summary: &'static str,
    pub default_autonomy: AutonomyMode,
    pub default_egress: EgressTier,
    pub allowed_sources: &'static [&'static str],
    pub read_only_look_around: bool,
    pub soul_skeleton: &'static str,
}

/// Serializable view of a [`BotTemplate`] for CLI and UI output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotTemplateView {
    pub id: String,
    pub folder: String,
    pub summary: String,
    pub default_autonomy: AutonomyMode,
    pub default_egress: EgressTier,
    pub allowed_sources: Vec<String>,
    pub read_only_look_around: bool,
    pub soul_skeleton: String,
}

impl From<&BotTemplate> for BotTemplateView {
    fn from(tpl: &BotTemplate) -> Self {
        Self {
            id: tpl.id.to_owned(),
            folder: tpl.folder.to_owned(),
            summary: tpl.summary.to_owned(),
            default_autonomy: tpl.default_autonomy,
            default_egress: tpl.default_egress,
            allowed_sources: tpl
                .allowed_sources
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            read_only_look_around: tpl.read_only_look_around,
            soul_skeleton: tpl.soul_skeleton.to_owned(),
        }
    }
}

const TEMPLATES: [BotTemplate; BOT_TEMPLATE_COUNT] = [
    BotTemplate {
        id: "triage-issues",
        folder: "engineering",
        summary: "Label and summarize incoming GitHub and Linear issues.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["github", "linear", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Triage Issues\nRead incoming reports and propose labels only.\n",
    },
    BotTemplate {
        id: "pr-reviewer",
        folder: "engineering",
        summary: "Post read-only risk notes on open pull requests.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["github", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# PR Reviewer\nInspect diffs and flag regressions without merges.\n",
    },
    BotTemplate {
        id: "ci-watchdog",
        folder: "engineering",
        summary: "Track failing CI jobs and route alerts to owners.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["github", "slack", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# CI Watchdog\nDetect flaky or red builds and notify team rooms.\n",
    },
    BotTemplate {
        id: "dep-auditor",
        folder: "security",
        summary: "Report license and advisory drift across lockfiles.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "github"],
        read_only_look_around: true,
        soul_skeleton: "# Dependency Auditor\nCheck lockfiles against local license rules.\n",
    },
    BotTemplate {
        id: "sec-scanner",
        folder: "security",
        summary: "Run read-only secret and policy checks on diffs.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Security Scanner\nFlag leaked tokens and unsafe defaults.\n",
    },
    BotTemplate {
        id: "incident-scribe",
        folder: "operations",
        summary: "Build chronological timelines from incident rooms.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["slack", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Incident Scribe\nSummarize timestamps and owners without edits.\n",
    },
    BotTemplate {
        id: "release-notes",
        folder: "release",
        summary: "Draft ASD-STE100 release notes from changelog fragments.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "github"],
        read_only_look_around: true,
        soul_skeleton: "# Release Notes\nAssemble short release summaries from CHANGELOG.d.\n",
    },
    BotTemplate {
        id: "docs-ste-linter",
        folder: "docs",
        summary: "Report ASD-STE100 prose violations in pull requests.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "github"],
        read_only_look_around: true,
        soul_skeleton: "# Docs STE Linter\nKeep sentences short, direct, and active.\n",
    },
    BotTemplate {
        id: "changelog-keeper",
        folder: "release",
        summary: "Verify each task ships a matching CHANGELOG.d fragment.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["github", "schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Changelog Keeper\nCheck pull requests for changelog fragments.\n",
    },
    BotTemplate {
        id: "standup-digest",
        folder: "team",
        summary: "Compile daily summaries from signed room updates.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["schedule", "slack"],
        read_only_look_around: true,
        soul_skeleton: "# Standup Digest\nProduce concise daily progress digests.\n",
    },
    BotTemplate {
        id: "oncall-handoff",
        folder: "operations",
        summary: "Draft shift handoff packets for on-call rotations.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["schedule", "slack", "linear"],
        read_only_look_around: true,
        soul_skeleton: "# On-Call Handoff\nList open alerts and next verification steps.\n",
    },
    BotTemplate {
        id: "backlog-groomer",
        folder: "planning",
        summary: "Flag stale backlog items and missing dependency links.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "linear"],
        read_only_look_around: true,
        soul_skeleton: "# Backlog Groomer\nReport stale tasks and cycle risks.\n",
    },
    BotTemplate {
        id: "linear-sync",
        folder: "planning",
        summary: "Mirror read-only Linear status updates into plan summaries.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["linear", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Linear Sync\nKeep external issue references tagged untrusted.\n",
    },
    BotTemplate {
        id: "slack-bridge",
        folder: "bridges",
        summary: "Relay signed Slack @mentions via self-hosted srx-relay.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["slack", "webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Slack Bridge\nVerify HMAC headers and propagate taint rank.\n",
    },
    BotTemplate {
        id: "discord-bridge",
        folder: "bridges",
        summary: "Relay signed Discord @mentions via self-hosted srx-relay.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Discord Bridge\nValidate event signatures before room dispatch.\n",
    },
    BotTemplate {
        id: "telegram-relay",
        folder: "bridges",
        summary: "Handle Telegram commands using srx-proxy broker tokens.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::InternetRelay,
        allowed_sources: &["webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Telegram Relay\nKeep bot tokens strictly inside srx-proxy broker.\n",
    },
    BotTemplate {
        id: "feishu-relay",
        folder: "bridges",
        summary: "Handle Feishu/Lark threads using srx-proxy broker tokens.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::InternetRelay,
        allowed_sources: &["webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Feishu Relay\nPreserve quoted thread context as untrusted input.\n",
    },
    BotTemplate {
        id: "google-calendar",
        folder: "personal",
        summary: "Read schedule summaries via brokered Google Workspace auth.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::InternetRelay,
        allowed_sources: &["schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Calendar Reader\nSummarize upcoming windows without mutating events.\n",
    },
    BotTemplate {
        id: "memory-curator",
        folder: "memory",
        summary: "Run nightly zero-tool MEMORY.md compaction with token caps.",
        default_autonomy: AutonomyMode::Manual,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Memory Curator\nCompact memory strictly with zero tools enabled.\n",
    },
    BotTemplate {
        id: "webhook-router",
        folder: "automation",
        summary: "Verify HMAC webhooks and route events to signed rooms.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::LanVpnMesh,
        allowed_sources: &["webhook"],
        read_only_look_around: true,
        soul_skeleton: "# Webhook Router\nEnforce constant-time HMAC and replay windows.\n",
    },
    BotTemplate {
        id: "perf-monitor",
        folder: "operations",
        summary: "Report RSS and latency regressions from local artifacts.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Performance Monitor\nCompare benchmark snapshots against budget caps.\n",
    },
    BotTemplate {
        id: "adr-reviewer",
        folder: "docs",
        summary: "Check new ADRs for numbering, headers, and links.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule", "github"],
        read_only_look_around: true,
        soul_skeleton: "# ADR Reviewer\nVerify sequential numbering and STE compliance.\n",
    },
    BotTemplate {
        id: "research-sweeper",
        folder: "research",
        summary: "Schedule local literature freshness checks for catalog.yaml.",
        default_autonomy: AutonomyMode::PairXp,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Research Sweeper\nFlag stale sources without mutating citations.\n",
    },
    BotTemplate {
        id: "bot-eval-runner",
        folder: "testing",
        summary: "Execute deterministic offline bot-eval safety fixtures.",
        default_autonomy: AutonomyMode::Manual,
        default_egress: EgressTier::AirgapLocal,
        allowed_sources: &["schedule"],
        read_only_look_around: true,
        soul_skeleton: "# Bot Eval Runner\nRun offline security fixtures with zero egress.\n",
    },
];

/// Returns all `24` built-in declarative bot templates.
pub fn builtin_templates() -> &'static [BotTemplate] {
    &TEMPLATES
}

/// Looks up one built-in template by its exact slug identifier.
pub fn find_template(id: &str) -> Option<&'static BotTemplate> {
    TEMPLATES.iter().find(|t| t.id == id)
}
