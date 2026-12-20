//! Desktop `DesktopShell` integrating `srx-kit`, `srx-editor`, `srx-icons`, and `srx-policy`.

use crate::backend::{RgbaFrame, SurfaceBackend};
use srx_editor::KeymapMode;
use srx_icons::DefaultIconRegistry;
use srx_icons::theme::{THEMES, ThemeId, ThemeSpec};
use srx_kit::{
    DefaultMcpAppHost, HeadlessDiffReview, KeybindingResolver, LayoutTree, McpAppHost,
    McpAppManifest, OverlayDispatcher, PlanBoardModel, SurfaceError, TuiFallbackNode, UiStateStore,
    WorkspaceMode,
};
use srx_policy::{LinearSecretMatcher, ReportPolicyError, validate_report_draft};
use srx_proto::{ProtoVersion, ReportDraft, ReportValidationResult, SurfaceKind};

/// Structured output emitted by `srx-ui --smoke-render`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmokeSummary {
    pub backend: &'static str,
    pub theme_slug: &'static str,
    pub mode: WorkspaceMode,
    pub kiosk_tv: bool,
    pub webview_count: usize,
    pub width: u32,
    pub height: u32,
    pub tick_hz_idle: u32,
    pub daemon_proto: ProtoVersion,
}

/// Pure-Rust desktop and TV kiosk shell built over [`SurfaceBackend`] (`ADR-0001`).
pub struct DesktopShell {
    pub layout: LayoutTree,
    pub mcp_host: DefaultMcpAppHost,
    pub overlays: OverlayDispatcher,
    pub keybindings: KeybindingResolver,
    pub ui_state: UiStateStore,
    pub icons: DefaultIconRegistry,
    pub diff_review: HeadlessDiffReview,
    pub plan_board: PlanBoardModel,
    pub keymap_mode: KeymapMode,
    backend: Box<dyn SurfaceBackend>,
    theme_id: ThemeId,
    cvd_safe: bool,
    kiosk_tv: bool,
    daemon_proto: ProtoVersion,
}

impl DesktopShell {
    /// Creates a new desktop or TV kiosk shell with zero child WebViews.
    pub fn new(backend: Box<dyn SurfaceBackend>, kiosk_tv: bool, theme_id: ThemeId) -> Self {
        Self {
            layout: LayoutTree::new(1440),
            mcp_host: DefaultMcpAppHost::new(),
            overlays: OverlayDispatcher::new(),
            keybindings: KeybindingResolver::with_defaults(),
            ui_state: UiStateStore::default(),
            icons: DefaultIconRegistry::new(),
            diff_review: HeadlessDiffReview::default(),
            plan_board: PlanBoardModel::default(),
            keymap_mode: KeymapMode::Cua,
            backend,
            theme_id,
            cvd_safe: false,
            kiosk_tv,
            daemon_proto: ProtoVersion::CURRENT,
        }
    }

    /// Toggles `ThreadFirst <-> IdeFull` workspace mode while preserving pane identity (`VER-SURF-26`).
    pub fn morph_workspace(&mut self) -> WorkspaceMode {
        let next = self.layout.morph();
        self.ui_state.mode = next;
        next
    }

    /// Mounts an `MCP Apps` widget using native `tui_fallback` nodes (`0` WebViews in `v0.1.0`).
    pub fn mount_mcp_app(
        &mut self,
        manifest: McpAppManifest,
    ) -> Result<(u64, Vec<TuiFallbackNode>), SurfaceError> {
        let fallback = manifest.tui_fallback.clone();
        let mount_id = self.mcp_host.mount(manifest)?;
        Ok((mount_id, fallback))
    }

    /// Negotiates daemon protocol after a restart, rejecting `N-2` or incompatible peers.
    pub fn handle_daemon_restart(
        &mut self,
        peer_min: ProtoVersion,
        peer_max: ProtoVersion,
    ) -> Result<ProtoVersion, SurfaceError> {
        let chosen = ProtoVersion::CURRENT
            .negotiate_local_n1(peer_min, peer_max)
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        self.daemon_proto = chosen;
        Ok(chosen)
    }

    /// Loads `ui-state.v1.json` safely or rotates to a clean default on corruption or repo mismatch.
    pub fn load_or_rotate_ui_state(bytes: &[u8], expected_repo_hash: [u8; 32]) -> UiStateStore {
        if let Ok(state) = UiStateStore::decode_bounded(bytes)
            && state.repo_root_hash == expected_repo_hash
        {
            return state;
        }
        UiStateStore {
            repo_root_hash: expected_repo_hash,
            ..UiStateStore::default()
        }
    }

    /// Redacts `<REPO>`/`<HOME>`, blocks TV kiosk submissions, and scrubs secrets for `/report`.
    pub fn prepare_report_draft(
        &self,
        draft: &mut ReportDraft,
        repo_root: &str,
        home_dir: &str,
    ) -> Result<ReportValidationResult, SurfaceError> {
        if self.kiosk_tv || draft.surface == SurfaceKind::TvKiosk {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let repo_trimmed = repo_root.trim_end_matches('/');
        if !repo_trimmed.is_empty() && repo_trimmed != "/" {
            draft.title = draft.title.replace(repo_trimmed, "<REPO>");
            draft.rendered_body = draft.rendered_body.replace(repo_trimmed, "<REPO>");
            if let Some(scope) = &mut draft.crate_scope {
                *scope = scope.replace(repo_trimmed, "<REPO>");
            }
            for label in &mut draft.labels {
                *label = label.replace(repo_trimmed, "<REPO>");
            }
        }
        let home_trimmed = home_dir.trim_end_matches('/');
        if !home_trimmed.is_empty() && home_trimmed != "/" {
            draft.title = draft.title.replace(home_trimmed, "<HOME>");
            draft.rendered_body = draft.rendered_body.replace(home_trimmed, "<HOME>");
            if let Some(scope) = &mut draft.crate_scope {
                *scope = scope.replace(home_trimmed, "<HOME>");
            }
            for label in &mut draft.labels {
                *label = label.replace(home_trimmed, "<HOME>");
            }
        }
        let matcher = LinearSecretMatcher::default();
        validate_report_draft(draft, &matcher).map_err(|e| match e {
            ReportPolicyError::TvKioskDenied => SurfaceError::TvKioskReadOnly,
            ReportPolicyError::SecretDetected { .. } => SurfaceError::SecretBlocked,
            other => SurfaceError::Platform(other.to_string()),
        })
    }

    /// Renders one frame via the active [`SurfaceBackend`].
    pub fn render_frame(&mut self, frame_index: u64) -> Result<RgbaFrame, SurfaceError> {
        let theme = self.active_theme();
        self.backend
            .render_frame(frame_index, theme, self.layout.mode)
    }

    /// Returns the idle or active tick rate in Hz reported by the backend (`VER-SURF-28`).
    pub fn tick_hz(&self, active_streaming: bool) -> u32 {
        self.backend.tick_hz(active_streaming)
    }

    /// Updates the active theme identifier.
    pub fn set_theme(&mut self, theme_id: ThemeId, cvd_safe: bool) {
        self.theme_id = theme_id;
        self.cvd_safe = cvd_safe;
    }

    /// Returns the active compiled theme specification from `srx-icons`.
    pub fn active_theme(&self) -> &'static ThemeSpec {
        let cvd_idx = usize::from(self.cvd_safe);
        THEMES[self.theme_id.index()][cvd_idx]
    }

    /// Returns the active WebView count (always `0` in `v0.1.0`).
    pub const fn webview_count(&self) -> usize {
        0
    }

    /// Returns whether this shell is running in read-only TV kiosk mode.
    pub const fn is_kiosk_tv(&self) -> bool {
        self.kiosk_tv
    }

    /// Returns the currently negotiated daemon wire protocol version.
    pub const fn daemon_proto(&self) -> ProtoVersion {
        self.daemon_proto
    }

    /// Executes a single deterministic smoke frame and reports diagnostics.
    pub fn smoke_summary(&mut self) -> Result<SmokeSummary, SurfaceError> {
        let frame = self.render_frame(0)?;
        Ok(SmokeSummary {
            backend: self.backend.name(),
            theme_slug: self.theme_id.slug(),
            mode: self.layout.mode,
            kiosk_tv: self.kiosk_tv,
            webview_count: self.webview_count(),
            width: frame.width,
            height: frame.height,
            tick_hz_idle: self.tick_hz(false),
            daemon_proto: self.daemon_proto,
        })
    }
}

/// Parses a theme slug (`dark`, `light`, `hc-dark`, `hc-light`, `parchment`, `twilight`, `oled`).
pub fn parse_theme_slug(slug: &str) -> Option<ThemeId> {
    match slug {
        "dark" => Some(ThemeId::Dark),
        "light" => Some(ThemeId::Light),
        "hc-dark" => Some(ThemeId::HcDark),
        "hc-light" => Some(ThemeId::HcLight),
        "parchment" => Some(ThemeId::Parchment),
        "twilight" => Some(ThemeId::Twilight),
        "oled" => Some(ThemeId::Oled),
        _ => None,
    }
}
