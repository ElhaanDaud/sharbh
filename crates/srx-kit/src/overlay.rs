//! `OverlayDispatcher`, `KeybindingResolver`, `RenderGuard`, and throttled `AccessKit` adapter.

use crate::{
    DiffScopeMode, DpadDir, PaneId, PaneKind, SurfaceError, WebRenderBackend, WorkspaceMode,
};
use srx_editor::KeymapMode;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Duration;

/// Maximum buffered `AccessKit` semantic blocks before oldest entries are evicted.
pub const MAX_PENDING_A11Y_BLOCKS: usize = 1_024;
const MAX_CONTEXT_EXPR_DEPTH: usize = 64;

/// Overlay layer kinds managed by [`OverlayDispatcher`] (`VER-SURF-27`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKind {
    Palette,
    Search,
    Modal,
    ApprovalCard,
    UndoToast,
    WebViewHost,
}

impl OverlayKind {
    /// Returns `true` when `Esc` is forbidden from dismissing or denying this overlay.
    pub const fn ignores_escape(self) -> bool {
        matches!(self, Self::ApprovalCard | Self::UndoToast)
    }

    /// Returns `true` when opening this overlay must hide native child WebViews (`INV-GUI-08`).
    pub const fn occludes_webview(self) -> bool {
        matches!(
            self,
            Self::Palette | Self::Search | Self::Modal | Self::ApprovalCard
        )
    }
}

/// Strict LIFO overlay stack enforcing `Esc` safety and `WebViewOcclusion`.
#[derive(Debug, Default)]
pub struct OverlayDispatcher {
    stack: Vec<OverlayKind>,
}

impl OverlayDispatcher {
    /// Creates an empty overlay stack.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes an overlay onto the top of the LIFO stack.
    pub fn push(&mut self, kind: OverlayKind) {
        self.stack.push(kind);
    }

    /// Returns `true` when any modal or approval card must hide native WebViews.
    pub fn webview_occluded(&self) -> bool {
        self.stack.iter().any(|k| k.occludes_webview())
    }

    /// Pops the top overlay when it is `Esc`-dismissible, never reaching behind protected overlays.
    pub fn handle_escape(&mut self) -> Option<OverlayKind> {
        if self.stack.last().is_some_and(|k| !k.ignores_escape()) {
            self.stack.pop()
        } else {
            None
        }
    }

    /// Returns the current stack depth.
    pub fn len(&self) -> usize {
        self.stack.len()
    }

    /// Returns `true` when no overlays remain open.
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }
}

/// Boolean context expression guarding keybinding activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextKeyExpr {
    Flag(String),
    Not(Box<ContextKeyExpr>),
    And(Box<ContextKeyExpr>, Box<ContextKeyExpr>),
    Or(Box<ContextKeyExpr>, Box<ContextKeyExpr>),
}

impl ContextKeyExpr {
    /// Evaluates the expression against active context flags with bounded recursion depth.
    pub fn eval(&self, active_flags: &BTreeSet<String>) -> bool {
        self.eval_bounded(active_flags, 0)
    }

    fn eval_bounded(&self, active_flags: &BTreeSet<String>, depth: usize) -> bool {
        if depth >= MAX_CONTEXT_EXPR_DEPTH {
            return false;
        }
        match self {
            Self::Flag(name) => active_flags.contains(name),
            Self::Not(inner) => !inner.eval_bounded(active_flags, depth + 1),
            Self::And(a, b) => {
                a.eval_bounded(active_flags, depth + 1) && b.eval_bounded(active_flags, depth + 1)
            }
            Self::Or(a, b) => {
                a.eval_bounded(active_flags, depth + 1) || b.eval_bounded(active_flags, depth + 1)
            }
        }
    }
}

/// One root keybinding rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeybindingRule {
    pub chord: String,
    pub mode: Option<KeymapMode>,
    pub when: Option<ContextKeyExpr>,
    pub command_id: String,
}

/// Policy resolving `Tab` collisions between LSP and `Zeta2` (`U-03`, `INV-SURF-18`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabArbitrationPolicy {
    #[default]
    LspFirst,
    Zeta2First,
    ExplicitOnly,
}

/// Exclusive owner for a `Tab` press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabOwner {
    LspMenu,
    Zeta2Prediction,
    EditorIndent,
}

/// Routes `Tab` to at most one owner per [`TabArbitrationPolicy`].
pub const fn resolve_tab(
    policy: TabArbitrationPolicy,
    lsp_open: bool,
    zeta2_active: bool,
) -> TabOwner {
    match policy {
        TabArbitrationPolicy::LspFirst => {
            if lsp_open {
                TabOwner::LspMenu
            } else if zeta2_active {
                TabOwner::Zeta2Prediction
            } else {
                TabOwner::EditorIndent
            }
        }
        TabArbitrationPolicy::Zeta2First => {
            if zeta2_active {
                TabOwner::Zeta2Prediction
            } else if lsp_open {
                TabOwner::LspMenu
            } else {
                TabOwner::EditorIndent
            }
        }
        TabArbitrationPolicy::ExplicitOnly => TabOwner::EditorIndent,
    }
}

/// Single root keystroke interceptor resolving `CUA`, `Vim`, and `Helix` chords.
#[derive(Debug, Clone)]
pub struct KeybindingResolver {
    rules: Vec<KeybindingRule>,
}

impl Default for KeybindingResolver {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl KeybindingResolver {
    /// Loads default Sharbh bindings (`Cmd+Alt+M`, `SPC w m`, `Shift+Esc`, `Ctrl+K`, `Ctrl+Space`).
    pub fn with_defaults() -> Self {
        Self {
            rules: vec![
                KeybindingRule {
                    chord: "Ctrl+Space".to_owned(),
                    mode: None,
                    when: None,
                    command_id: "lsp.complete".to_owned(),
                },
                KeybindingRule {
                    chord: "Cmd+Alt+M".to_owned(),
                    mode: Some(KeymapMode::Cua),
                    when: None,
                    command_id: "workspace.morph".to_owned(),
                },
                KeybindingRule {
                    chord: "SPC w m".to_owned(),
                    mode: Some(KeymapMode::Vim),
                    when: None,
                    command_id: "workspace.morph".to_owned(),
                },
                KeybindingRule {
                    chord: "SPC w m".to_owned(),
                    mode: Some(KeymapMode::Helix),
                    when: None,
                    command_id: "workspace.morph".to_owned(),
                },
                KeybindingRule {
                    chord: "Shift+Esc".to_owned(),
                    mode: None,
                    when: None,
                    command_id: "terminal.toggle_raw_lock".to_owned(),
                },
                KeybindingRule {
                    chord: "Ctrl+K".to_owned(),
                    mode: Some(KeymapMode::Cua),
                    when: None,
                    command_id: "palette.open".to_owned(),
                },
                KeybindingRule {
                    chord: "Shift+Tab".to_owned(),
                    mode: None,
                    when: None,
                    command_id: "composer.cycle_safe_mode".to_owned(),
                },
            ],
        }
    }

    /// Resolves one key chord inside `mode` and active context flags.
    pub fn resolve(
        &self,
        chord: &str,
        mode: KeymapMode,
        active_flags: &BTreeSet<String>,
    ) -> Option<&str> {
        self.rules.iter().find_map(|rule| {
            let mode_ok = rule.mode.is_none() || rule.mode == Some(mode);
            let when_ok = rule
                .when
                .as_ref()
                .is_none_or(|expr| expr.eval(active_flags));
            (mode_ok && when_ok && rule.chord == chord).then_some(rule.command_id.as_str())
        })
    }
}

/// Automated paint and RSS budget enforced on every pane (`VER-SURF-05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderBudget {
    pub max_renders_per_keystroke: u32,
    pub max_base_rss_bytes: u64,
    pub target_frame_time: Duration,
}

impl Default for RenderBudget {
    fn default() -> Self {
        Self {
            max_renders_per_keystroke: 1,
            max_base_rss_bytes: 250 * 1024 * 1024,
            target_frame_time: Duration::from_millis(8),
        }
    }
}

/// Per-pane render counter trait enforcing zero wasted redraws.
pub trait RenderGuard: Send + Sync {
    fn record_paint(&mut self, pane: PaneId, kind: PaneKind, damaged_area_px: u64);
    fn reset_counters(&mut self);
    fn assert_budget(&self, pane: PaneId, budget: &RenderBudget) -> Result<(), SurfaceError>;
}

/// Default in-memory [`RenderGuard`].
#[derive(Debug, Default)]
pub struct DefaultRenderGuard {
    counts: BTreeMap<PaneId, (PaneKind, u32, u64)>,
}

impl DefaultRenderGuard {
    /// Returns the recorded paint count for `pane` inside the current cycle.
    pub fn paint_count(&self, pane: PaneId) -> u32 {
        self.counts.get(&pane).map_or(0, |(_, count, _)| *count)
    }
}

impl RenderGuard for DefaultRenderGuard {
    fn record_paint(&mut self, pane: PaneId, kind: PaneKind, damaged_area_px: u64) {
        let entry = self.counts.entry(pane).or_insert((kind, 0, 0));
        entry.1 = entry.1.saturating_add(1);
        entry.2 = entry.2.saturating_add(damaged_area_px);
    }

    fn reset_counters(&mut self) {
        self.counts.clear();
    }

    fn assert_budget(&self, pane: PaneId, budget: &RenderBudget) -> Result<(), SurfaceError> {
        if let Some((_, count, _)) = self.counts.get(&pane)
            && *count > budget.max_renders_per_keystroke
        {
            return Err(SurfaceError::RenderBudgetExceeded {
                pane_id: pane.0,
                reason: format!(
                    "painted {count} times > max {}",
                    budget.max_renders_per_keystroke
                ),
            });
        }
        Ok(())
    }
}

/// Semantic accessibility block emitted to `AccessKit` (`INV-SURF-12`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A11ySemanticBlock {
    pub id: u64,
    pub role: String,
    pub label: String,
    pub osc133_zone: Option<char>,
    pub osc7501_state: Option<String>,
    pub collapsed: bool,
}

/// Throttled `AccessKit` adapter (`10-15 Hz` streaming, `0 ms` focus/typing flush).
pub trait A11yAdapter: Send + Sync {
    fn min_commit_interval(&self) -> Duration;
    fn enqueue_semantic_block(&mut self, block: A11ySemanticBlock);
    fn flush_if_due(&mut self, now_ms: u64) -> bool;
    fn flush_focus_change(&mut self, node_id: u64);
}

/// Default coalescing `AccessKit` adapter (`INV-SURF-12`, `VER-SURF-06`).
#[derive(Debug)]
pub struct ThrottledA11yAdapter {
    min_interval_ms: u64,
    last_flush_ms: Option<u64>,
    pending: VecDeque<A11ySemanticBlock>,
    pub flushed_batches: u64,
    pub immediate_focus_flushes: u64,
}

impl Default for ThrottledA11yAdapter {
    fn default() -> Self {
        Self::new(80) // 12.5 Hz inside the normative 66..=100 ms range.
    }
}

impl ThrottledA11yAdapter {
    /// Creates an adapter clamped inside the normative `66..=100 ms` range.
    pub fn new(interval_ms: u64) -> Self {
        Self {
            min_interval_ms: interval_ms.clamp(66, 100),
            last_flush_ms: None,
            pending: VecDeque::new(),
            flushed_batches: 0,
            immediate_focus_flushes: 0,
        }
    }
}

impl A11yAdapter for ThrottledA11yAdapter {
    fn min_commit_interval(&self) -> Duration {
        Duration::from_millis(self.min_interval_ms)
    }

    fn enqueue_semantic_block(&mut self, block: A11ySemanticBlock) {
        if self.pending.len() >= MAX_PENDING_A11Y_BLOCKS {
            let _ = self.pending.pop_front();
        }
        self.pending.push_back(block);
    }

    fn flush_if_due(&mut self, now_ms: u64) -> bool {
        if self.pending.is_empty() {
            return false;
        }
        let due = match self.last_flush_ms {
            None => true,
            Some(prev) => now_ms.saturating_sub(prev) >= self.min_interval_ms,
        };
        if due {
            self.pending.clear();
            self.last_flush_ms = Some(now_ms);
            self.flushed_batches = self.flushed_batches.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn flush_focus_change(&mut self, _node_id: u64) {
        self.immediate_focus_flushes = self.immediate_focus_flushes.saturating_add(1);
    }
}

/// Demand-driven 4-tier frame pacing clock (`design/renderer.md` Section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacingTier {
    Interactive120Hz,
    BackgroundStream15Hz,
    TvWallboard2Hz,
    Dormant0Hz,
}

impl PacingTier {
    /// Returns the nominal refresh rate in Hz for this pacing tier.
    pub const fn target_hz(self) -> u32 {
        match self {
            Self::Interactive120Hz => 120,
            Self::BackgroundStream15Hz => 15,
            Self::TvWallboard2Hz => 2,
            Self::Dormant0Hz => 0,
        }
    }

    /// Returns the minimum interval between frames in microseconds (`None` when dormant).
    pub const fn frame_interval_us(self) -> Option<u64> {
        match self {
            Self::Interactive120Hz => Some(8_333),
            Self::BackgroundStream15Hz => Some(66_667),
            Self::TvWallboard2Hz => Some(500_000),
            Self::Dormant0Hz => None,
        }
    }
}

/// Event-driven adaptive frame pacer enforcing `120 Hz` / `15 Hz` / `2 Hz` / `0 Hz` tiers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdaptiveFramePacer {
    last_wake_us: Option<u64>,
    pub wake_count: u64,
}

impl AdaptiveFramePacer {
    /// Creates a new pacer with no prior wake timestamp.
    pub const fn new() -> Self {
        Self {
            last_wake_us: None,
            wake_count: 0,
        }
    }

    /// Resolves the active [`PacingTier`] with dormant override and `2 Hz` TV kiosk ceiling.
    pub const fn resolve_tier(
        dormant: bool,
        kiosk_tv: bool,
        interactive: bool,
        background_stream: bool,
    ) -> PacingTier {
        if dormant {
            PacingTier::Dormant0Hz
        } else if kiosk_tv {
            PacingTier::TvWallboard2Hz
        } else if interactive {
            PacingTier::Interactive120Hz
        } else if background_stream {
            PacingTier::BackgroundStream15Hz
        } else {
            PacingTier::Dormant0Hz
        }
    }

    /// Returns `true` when `now_us` meets the minimum cadence interval for `tier`.
    pub fn should_wake(&mut self, now_us: u64, tier: PacingTier) -> bool {
        let Some(interval_us) = tier.frame_interval_us() else {
            return false;
        };
        let due = match self.last_wake_us {
            None => true,
            Some(prev) => now_us.saturating_sub(prev) >= interval_us,
        };
        if due {
            self.last_wake_us = Some(now_us);
            self.wake_count = self.wake_count.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// Resets wake history and counters.
    pub fn reset(&mut self) {
        self.last_wake_us = None;
        self.wake_count = 0;
    }
}

/// Typed command sent from a UI host into `srx-kit` across the `StranglerSeam`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiIntent {
    MorphWorkspace,
    OpenOverlay(OverlayKind),
    DismissTopOverlay,
    SetDiffScope(DiffScopeMode),
    SwitchKeymap(KeymapMode),
    TvNavigate(DpadDir),
    ReportGpuReset { now_sec: u64 },
    ForceWebCanvas2d,
}

impl UiIntent {
    /// Returns `true` for intents forbidden on read-only TV kiosk surfaces (`INV-SURF-10`).
    pub const fn is_mutating(self) -> bool {
        matches!(
            self,
            Self::MorphWorkspace
                | Self::OpenOverlay(_)
                | Self::SetDiffScope(_)
                | Self::SwitchKeymap(_)
                | Self::ForceWebCanvas2d
        )
    }
}

/// Outcome returned after applying a [`UiIntent`] to a host shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentEffect {
    WorkspaceMorphed(WorkspaceMode),
    OverlayOpened {
        depth: usize,
        webview_occluded: bool,
    },
    OverlayDismissed(Option<OverlayKind>),
    DiffScopeChanged(DiffScopeMode),
    KeymapSwitched(KeymapMode),
    TvFocusMoved(Option<u64>),
    GpuBreakerState {
        tripped: bool,
    },
    WebFallbackForced(WebRenderBackend),
}
