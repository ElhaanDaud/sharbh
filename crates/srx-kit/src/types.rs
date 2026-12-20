//! Headless UI errors, pane IDs, diff review, context audit, sparklines, and surface selection.

use serde::{Deserialize, Serialize};
use srx_icons::ColorToken;
use srx_proto::{ChangeId, ContentDigest};
use thiserror::Error;

/// Default undo toast lifetime after batch `Reject All` (`U-01`).
pub const DEFAULT_UNDO_TOAST_TTL_MS: u64 = 10_000;
/// Maximum persisted `ui-state.v1.json` size (`1 MiB`).
pub const MAX_UI_STATE_BYTES: usize = 1024 * 1024;
/// Minimum WCAG contrast percentage (`450` = `4.5:1`) for inline Mermaid themes (`U-09`).
pub const MIN_MERMAID_CONTRAST_PCT: u16 = 450;

/// Typed error shared across UI, widget host, design preview, and mobile bridge traits.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum SurfaceError {
    #[error("render budget exceeded for pane {pane_id}: {reason}")]
    RenderBudgetExceeded { pane_id: u64, reason: String },
    #[error("widget URI scheme rejected: {uri}")]
    InvalidWidgetUri { uri: String },
    #[error("widget message exceeds cap: {bytes} > {cap}")]
    WidgetFrameTooLarge { bytes: usize, cap: usize },
    #[error("widget rate limit exceeded for mount {mount_id}")]
    WidgetRateLimited { mount_id: u64 },
    #[error("preview host blocked by policy: {url}")]
    PreviewHostBlocked { url: String },
    #[error("pairing ticket invalid or expired")]
    PairingTicketInvalid,
    #[error("biometric assertion denied by policy")]
    BiometricDenied,
    #[error("TV kiosk role denies mutation")]
    TvKioskReadOnly,
    #[error("mobile approval card lacks blast-radius context")]
    BlastRadiusMissing,
    #[error("offline approval requires a live nonce")]
    OfflineApprovalRequiresLiveNonce,
    #[error("secret detected in telemetry capture")]
    SecretBlocked,
    #[error("plan DAG exceeded cap: {detail}")]
    PlanCapExceeded { detail: String },
    #[error("transport or platform error: {0}")]
    Platform(String),
}

/// Stable identifier for one pane inside the morphing workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PaneId(pub u64);

/// Top-level morphing workspace mode (`ThreadFirst <-> IdeFull`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WorkspaceMode {
    #[default]
    ThreadFirst,
    IdeFull,
}

/// Canonical pane kinds across Sharbh surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaneKind {
    Editor,
    Terminal,
    TaskDag,
    DiffReview,
    ThreadTimeline,
    LiveInbox,
    SubagentTree,
    DocsOutline,
    KanbanBoard,
    VoiceConsole,
    DesignPreview,
    McpWidget,
    CollabRoom,
}

/// Machine-local UI geometry persisted at `$XDG_STATE_HOME/srx/ui-state.v1.json` (`<= 1 MiB`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiStateStore {
    pub schema_ver: u16,
    pub repo_root_hash: [u8; 32],
    pub mode: WorkspaceMode,
    pub left_rail_open: bool,
    pub split_ratios: Vec<f32>,
}

impl Default for UiStateStore {
    fn default() -> Self {
        Self {
            schema_ver: 1,
            repo_root_hash: [0u8; 32],
            mode: WorkspaceMode::ThreadFirst,
            left_rail_open: true,
            split_ratios: vec![0.24, 0.52, 0.24],
        }
    }
}

impl UiStateStore {
    /// Parses JSON bytes safely, enforcing the `1 MiB` size ceiling and schema version `1`.
    pub fn decode_bounded(bytes: &[u8]) -> Result<Self, SurfaceError> {
        if bytes.len() > MAX_UI_STATE_BYTES {
            return Err(SurfaceError::Platform(
                "ui-state exceeds 1 MiB cap".to_owned(),
            ));
        }
        let state: Self =
            serde_json::from_slice(bytes).map_err(|e| SurfaceError::Platform(e.to_string()))?;
        if state.schema_ver != 1 {
            return Err(SurfaceError::Platform(format!(
                "unsupported ui-state schema_ver {}",
                state.schema_ver
            )));
        }
        Ok(state)
    }

    /// Encodes JSON bytes safely within the `1 MiB` ceiling.
    pub fn encode_bounded(&self) -> Result<Vec<u8>, SurfaceError> {
        let bytes = serde_json::to_vec(self).map_err(|e| SurfaceError::Platform(e.to_string()))?;
        if bytes.len() > MAX_UI_STATE_BYTES {
            return Err(SurfaceError::Platform(
                "ui-state exceeds 1 MiB cap".to_owned(),
            ));
        }
        Ok(bytes)
    }
}

/// Thread card discriminator rendered inside `ThreadTimeline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadCardKind {
    Prompt,
    ToolCall,
    CommandBlock,
    DiffSummary,
    Approval,
    Handoff,
}

/// `@mention` target kinds inside the composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentionKind {
    File,
    Symbol,
    Worktree,
    Rule,
    UrlUntrusted,
}

/// Composer autonomy cycle modes (`Shift+Tab` never enters `DarkFactory`, `VER-SURF-37`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComposerCycleMode {
    Manual,
    #[default]
    PairXp,
    PlanOnly,
}

impl ComposerCycleMode {
    /// Advances strictly across `Manual`, `PairXp`, and `PlanOnly`.
    pub fn next(self) -> Self {
        match self {
            Self::Manual => Self::PairXp,
            Self::PairXp => Self::PlanOnly,
            Self::PlanOnly => Self::Manual,
        }
    }
}

/// Four-choice approval card decision option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecisionOption {
    AllowOnce,
    AllowScopedSession,
    Deny,
    AskQuestion,
}

/// Scoped session grant emitted when `AllowScopedSession` is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowScopedSession {
    pub rule_id: String,
    pub scope_prefix: String,
    pub expires_ns: i64,
}

/// Collapsible `OSC 133` command block card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandBlockCard {
    pub block_id: u64,
    pub cmd: String,
    pub exit_code: i32,
    pub collapsed: bool,
}

/// One review finding stop inside a walkthrough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFindingCard {
    pub finding_id: [u8; 16],
    pub path: String,
    pub line: u32,
    pub summary: String,
    pub deterministic: bool,
}

/// Guided diff review walkthrough state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewWalkthroughModel {
    pub stops: Vec<ReviewFindingCard>,
    pub active_stop: usize,
    pub narration_only: bool,
}

/// Pinned element annotation from `srx-design` preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewPinAnnotation {
    pub pin_id: u32,
    pub selector: String,
    pub x_px: i32,
    pub y_px: i32,
    pub comment: String,
}

/// CSS token scrubber control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssTokenControl {
    pub token_name: String,
    pub css_var: String,
    pub value: String,
}

/// Bounded 5-way navigation history (`back`/`forward`, `VER-SURF-39`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NavHistory {
    pub entries: Vec<String>,
    pub cursor: usize,
}

impl NavHistory {
    /// Pushes a new location, truncating forward entries after `cursor`.
    pub fn push(&mut self, location: impl Into<String>) {
        if !self.entries.is_empty() {
            self.entries.truncate(self.cursor + 1);
        }
        self.entries.push(location.into());
        self.cursor = self.entries.len() - 1;
    }

    /// Moves backward one entry when possible.
    pub fn back(&mut self) -> Option<&str> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        self.entries.get(self.cursor).map(String::as_str)
    }

    /// Moves forward one entry when possible.
    pub fn forward(&mut self) -> Option<&str> {
        if self.cursor + 1 >= self.entries.len() {
            return None;
        }
        self.cursor += 1;
        self.entries.get(self.cursor).map(String::as_str)
    }
}

/// Diff scope filter for review panes (`U-01`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffScopeMode {
    #[default]
    LastTurnOnly,
    CumulativeUnreviewed,
}

/// Non-destructive undo toast emitted after batch `Reject All` (`U-01`, `INV-SURF-17`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoToast {
    pub toast_id: [u8; 16],
    pub ttl_ms: u64,
    pub checkpoint_ref: ContentDigest,
    pub paused: bool,
    pub remaining_ms: u64,
}

/// One pending diff hunk tracked by [`HeadlessDiffReview`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewHunkEntry {
    pub path: String,
    pub text: String,
    pub is_human_edit: bool,
    pub change_id: ChangeId,
}

/// Review pane controller managing turn scope and undo recovery (`U-01`).
pub trait DiffReviewController: Send + Sync {
    fn set_scope(&mut self, mode: DiffScopeMode);
    fn reject_all(&mut self) -> Result<UndoToast, SurfaceError>;
    fn restore_toast(&mut self, toast_id: [u8; 16]) -> Result<(), SurfaceError>;
}

/// Headless diff review controller protecting manual human edits (`INV-SURF-17`).
#[derive(Debug, Default)]
pub struct HeadlessDiffReview {
    pub scope: DiffScopeMode,
    pub hunks: Vec<ReviewHunkEntry>,
    pub active_toast: Option<UndoToast>,
    saved_agent_hunks: Vec<ReviewHunkEntry>,
    toast_seq: u8,
}

impl HeadlessDiffReview {
    /// Pauses or resumes the active `UndoToast` countdown on hover, focus, or `AccessKit`.
    pub fn set_toast_paused(&mut self, paused: bool) {
        if let Some(toast) = &mut self.active_toast {
            toast.paused = paused;
        }
    }

    /// Advances the active toast clock and clears expired banners when not paused.
    pub fn tick_toast_ms(&mut self, elapsed_ms: u64) {
        let should_clear = match &mut self.active_toast {
            Some(toast) if !toast.paused => {
                toast.remaining_ms = toast.remaining_ms.saturating_sub(elapsed_ms);
                toast.remaining_ms == 0
            }
            _ => false,
        };
        if should_clear {
            self.active_toast = None;
        }
    }
}

impl DiffReviewController for HeadlessDiffReview {
    fn set_scope(&mut self, mode: DiffScopeMode) {
        self.scope = mode;
    }

    fn reject_all(&mut self) -> Result<UndoToast, SurfaceError> {
        // Protect manual human edits while snapshotting rejected agent hunks (INV-SURF-17).
        let (human, agent): (Vec<_>, Vec<_>) = self.hunks.drain(..).partition(|h| h.is_human_edit);
        self.hunks = human;
        self.saved_agent_hunks = agent;
        self.toast_seq = self.toast_seq.wrapping_add(1);
        let toast = UndoToast {
            toast_id: [self.toast_seq; 16],
            ttl_ms: DEFAULT_UNDO_TOAST_TTL_MS,
            checkpoint_ref: ContentDigest([self.toast_seq; 32]),
            paused: false,
            remaining_ms: DEFAULT_UNDO_TOAST_TTL_MS,
        };
        self.active_toast = Some(toast.clone());
        Ok(toast)
    }

    fn restore_toast(&mut self, toast_id: [u8; 16]) -> Result<(), SurfaceError> {
        match &self.active_toast {
            Some(toast) if toast.toast_id == toast_id => {
                self.hunks.append(&mut self.saved_agent_hunks);
                self.active_toast = None;
                Ok(())
            }
            _ => Err(SurfaceError::Platform(
                "undo toast expired or missing".to_owned(),
            )),
        }
    }
}

/// Segment classes audited by `/context` (`U-07`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextSegmentKind {
    SystemPrompt,
    SkillStub,
    Memory,
    Rules,
    DeferredMcpBlock,
}

/// Exact byte and token total for one `/context` segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextSegment {
    pub kind: ContextSegmentKind,
    pub label: String,
    pub bytes: u64,
    pub tokens: u64,
}

/// Live `/context` audit snapshot and throughput meter (`U-07`, `VER-SURF-21`).
#[derive(Debug, Clone, PartialEq)]
pub struct ContextAuditSnapshot {
    pub segments: Vec<ContextSegment>,
    pub total_bytes: u64,
    pub total_tokens: u64,
    pub tokens_per_sec: f32,
}

impl ContextAuditSnapshot {
    /// Computes exact totals from `segments`.
    pub fn from_segments(segments: Vec<ContextSegment>, tokens_per_sec: f32) -> Self {
        let total_bytes = segments.iter().map(|s| s.bytes).sum();
        let total_tokens = segments.iter().map(|s| s.tokens).sum();
        Self {
            segments,
            total_bytes,
            total_tokens,
            tokens_per_sec,
        }
    }
}

/// High-contrast theme tokens for streaming inline Mermaid blocks (`U-09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MermaidThemeTokens {
    pub background: ColorToken,
    pub foreground: ColorToken,
    pub edge: ColorToken,
    pub accent: ColorToken,
    pub min_contrast_ratio_pct: u16,
}

/// Bounded incremental layout cap for streaming Markdown and Mermaid (`U-09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamLayoutBudget {
    pub max_nodes_per_frame: u32,
    pub max_frame_us: u32,
    pub theme: MermaidThemeTokens,
}

/// Host metric series rendered by compact sparklines (`U-10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceMetricKind {
    CpuPct,
    RamBytes,
    GpuLoadPct,
    VramBytes,
    PowerMilliwatts,
    DiskFreeBytes,
}

/// Bounded sparkline history ring pulled from `srx diag top` (`U-10`, `VER-SURF-23`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceSparkline {
    pub kind: ResourceMetricKind,
    pub samples: Vec<u64>,
    pub max_samples: usize,
    pub source: &'static str,
}

impl ResourceSparkline {
    /// Creates an empty sparkline ring capped at `max_samples`.
    pub fn new(kind: ResourceMetricKind, max_samples: usize) -> Self {
        Self {
            kind,
            samples: Vec::with_capacity(max_samples.min(64)),
            max_samples: max_samples.max(1),
            source: "srx diag top",
        }
    }

    /// Appends one sample, dropping oldest entries past `max_samples`.
    pub fn push(&mut self, sample: u64) {
        if self.samples.len() >= self.max_samples {
            let drop_count = self.samples.len() + 1 - self.max_samples;
            self.samples.drain(..drop_count);
        }
        self.samples.push(sample);
    }
}

/// Provider feeding `ResourceSparkline` widgets.
pub trait SparklineProvider: Send + Sync {
    fn snapshot(
        &self,
        kind: ResourceMetricKind,
        max_samples: usize,
    ) -> Result<ResourceSparkline, SurfaceError>;
}

/// Target surface selected automatically or via CLI flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceChoice {
    Cli,
    Tui,
    Gui,
    Web,
    TvKiosk,
}

/// Auto-select resolver matching `specs/surfaces.md` Section 1.3.
#[derive(Clone, Copy, Debug, Default)]
pub struct SurfaceSelector;

impl SurfaceSelector {
    /// Selects the startup surface from explicit override and host capabilities.
    pub fn select(
        explicit: Option<SurfaceChoice>,
        is_tty: bool,
        has_ssh: bool,
        has_display: bool,
        is_tv_os: bool,
    ) -> SurfaceChoice {
        if let Some(choice) = explicit {
            return choice;
        }
        if !is_tty {
            return SurfaceChoice::Cli;
        }
        if has_ssh || !has_display {
            return SurfaceChoice::Tui;
        }
        if is_tv_os {
            return SurfaceChoice::TvKiosk;
        }
        SurfaceChoice::Gui
    }
}
