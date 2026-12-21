//! Native GPUI desktop shell rendered behind the `gpui-native` feature (`ADR-0001`).
//!
//! Connects `DesktopShell` and `DesktopDaemonClient` to native macOS Metal,
//! Linux Wayland/X11, and Windows Direct3D windows through vendored zero-`cbindgen`
//! `gpui_platform_apple` and zero-`option-ext` `zed-font-kit`.

use crate::backend::HeadlessDesktopBackend;
use crate::daemon::{DesktopLiveAction, DesktopLiveResult};
use crate::shell::DesktopShell;
use gpui::{
    App, Bounds, Context, Rgba, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use srx_icons::theme::{Rgba8, ThemeId};
use srx_kit::{SurfaceError, WorkspaceMode};
use srx_proto::{
    ApprovalDecideReq, PairCreateReq, PairRevokeReq, SessionReadReq, SessionSpawnReq,
    WorktreeCardState, WorktreeCreateReq,
};
use std::path::PathBuf;

/// Active center workspace tab inside [`SharbhDesktopView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopTab {
    Board,
    Sessions,
    Approvals,
    Pairing,
}

impl DesktopTab {
    /// Returns the short UI tab label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Board => "Board",
            Self::Sessions => "Sessions",
            Self::Approvals => "Approvals",
            Self::Pairing => "Pairing",
        }
    }
}

/// Converts a compiled `srx-icons` RGBA8 token into a normalized GPUI [`Rgba`] color.
pub fn rgba8_to_gpui(c: Rgba8) -> Rgba {
    Rgba {
        r: f32::from(c.r) / 255.0,
        g: f32::from(c.g) / 255.0,
        b: f32::from(c.b) / 255.0,
        a: f32::from(c.a) / 255.0,
    }
}

/// Returns the active native GPUI backend label for the current target OS.
pub const fn native_backend_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "gpui-metal"
    } else if cfg!(target_os = "windows") {
        "gpui-d3d11"
    } else {
        "gpui-vulkan"
    }
}

/// Root GPUI view wrapping [`DesktopShell`] and live `srxd` orchestration actions.
pub struct SharbhDesktopView {
    pub shell: DesktopShell,
    pub active_tab: DesktopTab,
    theme_index: usize,
    pub selected_worktree: Option<String>,
    pub selected_session: Option<String>,
    pub session_output: String,
    pub status_message: String,
    worktree_counter: u32,
}

impl SharbhDesktopView {
    /// Creates a native desktop view and runs one non-fatal daemon sync when `state_dir` is set.
    pub fn new(
        state_dir: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
    ) -> Self {
        let backend = Box::new(HeadlessDesktopBackend::default());
        let mut shell = DesktopShell::new(backend, kiosk_tv, theme_id);
        shell.set_theme(theme_id, cvd_safe);
        let theme_index = ThemeId::ALL
            .iter()
            .position(|id| *id == theme_id)
            .unwrap_or(0);
        let status_message = if let Some(dir) = state_dir {
            shell.attach_daemon(dir);
            match shell.sync_daemon() {
                Ok(state) => format!(
                    "Synced srxd: {} worktrees, {} sessions.",
                    state.worktrees.len(),
                    state.sessions.len()
                ),
                Err(_) => "Daemon offline. Click Refresh to retry.".to_owned(),
            }
        } else {
            "No daemon path set. Pass --state-dir to connect.".to_owned()
        };

        let selected_worktree = shell.live_state().worktrees.first().map(|w| w.id.clone());
        let selected_session = shell
            .live_state()
            .sessions
            .first()
            .map(|s| s.session_id.clone());

        Self {
            shell,
            active_tab: DesktopTab::Board,
            theme_index,
            selected_worktree,
            selected_session,
            session_output: String::new(),
            status_message,
            worktree_counter: 1,
        }
    }

    /// Selects the active center workspace tab.
    pub fn select_tab(&mut self, tab: DesktopTab) {
        self.active_tab = tab;
    }

    /// Cycles to the next compiled `srx-icons` schema v2 theme while preserving CVD-safe mode.
    pub fn cycle_theme(&mut self) -> ThemeId {
        self.theme_index = (self.theme_index + 1) % ThemeId::ALL.len();
        let next = ThemeId::ALL[self.theme_index];
        let cvd = self.shell.is_cvd_safe();
        self.shell.set_theme(next, cvd);
        self.status_message = if cvd {
            format!("Theme: {} (CVD)", next.slug())
        } else {
            format!("Theme: {}", next.slug())
        };
        next
    }

    /// Toggles the CVD-safe semantic palette variant for the active theme.
    pub fn toggle_cvd_safe(&mut self) -> bool {
        let next_cvd = !self.shell.is_cvd_safe();
        self.shell
            .set_theme(ThemeId::ALL[self.theme_index], next_cvd);
        self.status_message = if next_cvd {
            "Palette: CVD-safe enabled.".to_owned()
        } else {
            "Palette: Standard.".to_owned()
        };
        next_cvd
    }

    /// Toggles the workspace layout between `ThreadFirst` and `IdeFull`.
    pub fn toggle_workspace_mode(&mut self) -> WorkspaceMode {
        let next = match self.shell.layout.mode {
            WorkspaceMode::ThreadFirst => WorkspaceMode::IdeFull,
            WorkspaceMode::IdeFull => WorkspaceMode::ThreadFirst,
        };
        self.shell.layout.mode = next;
        self.status_message = match next {
            WorkspaceMode::ThreadFirst => "Layout: Thread".to_owned(),
            WorkspaceMode::IdeFull => "Layout: IDE".to_owned(),
        };
        next
    }

    /// Pulls fresh state from `srxd` and updates the status footer.
    pub fn refresh_daemon(&mut self) {
        match self.shell.sync_daemon() {
            Ok(state) => {
                if self.selected_worktree.is_none() {
                    self.selected_worktree = state.worktrees.first().map(|w| w.id.clone());
                }
                if self.selected_session.is_none() {
                    self.selected_session = state.sessions.first().map(|s| s.session_id.clone());
                }
                self.status_message = format!(
                    "Synced: {} worktrees, {} sessions, {} approvals.",
                    state.worktrees.len(),
                    state.sessions.len(),
                    state.pending_approval_count
                );
            }
            Err(err) => {
                self.status_message = format!("Sync failed: {err}");
            }
        }
    }

    /// Creates a quick worktree via `srxd` (blocked in TV kiosk mode).
    pub fn create_quick_worktree(&mut self) -> Result<(), SurfaceError> {
        let slug = format!("wt-{}", self.worktree_counter);
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: slug.clone(),
                branch: Some(format!("task/{slug}")),
                base_ref: None,
                cow_seed: false,
            }))?;
        self.worktree_counter = self.worktree_counter.saturating_add(1);
        if let DesktopLiveResult::Worktree(record) = result {
            self.selected_worktree = Some(record.id);
            self.status_message = format!("Created worktree {}.", record.slug);
        }
        self.refresh_daemon();
        Ok(())
    }

    /// Spawns a shell PTY session via `srxd` (blocked in TV kiosk mode).
    pub fn spawn_shell_session(&mut self) -> Result<(), SurfaceError> {
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::SpawnSession(SessionSpawnReq {
                worktree_id: self.selected_worktree.clone(),
                cwd: None,
                program: None,
                args: Vec::new(),
                cols: Some(120),
                rows: Some(36),
            }))?;
        if let DesktopLiveResult::Session(info) = result {
            self.selected_session = Some(info.session_id.clone());
            self.status_message = format!("Spawned session {}.", info.session_id);
        }
        self.refresh_daemon();
        Ok(())
    }

    /// Reads incremental output from the selected PTY session.
    pub fn read_selected_session(&mut self) -> Result<(), SurfaceError> {
        let Some(session_id) = self.selected_session.clone() else {
            self.status_message = "Select a session first.".to_owned();
            return Ok(());
        };
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::ReadSession(SessionReadReq {
                session_id,
                after_seq: 0,
                max_bytes: Some(16_384),
            }))?;
        if let DesktopLiveResult::SessionOutput(resp) = result {
            self.session_output = resp.data_utf8;
            self.status_message = format!("Read output through seq {}.", resp.next_seq);
        }
        Ok(())
    }

    /// Approves or denies one pending approval item (blocked in TV kiosk mode).
    pub fn decide_approval(
        &mut self,
        approval_id: String,
        allow: bool,
    ) -> Result<(), SurfaceError> {
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::DecideApproval(ApprovalDecideReq {
                approval_id: approval_id.clone(),
                allow,
                actor: "desktop-user".to_owned(),
                note: None,
            }))?;
        let verb = if allow { "Approved" } else { "Denied" };
        self.status_message = format!("{verb} {approval_id}.");
        self.refresh_daemon();
        Ok(())
    }

    /// Creates a new mobile pairing ticket via `srxd` (blocked in TV kiosk mode).
    pub fn create_pair_ticket(&mut self) -> Result<(), SurfaceError> {
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::CreatePair(PairCreateReq {
                surface: "mobile".to_owned(),
                ttl_secs: Some(300),
            }))?;
        if let DesktopLiveResult::Pair(record) = result {
            self.status_message = format!("Pair ticket: {}", record.ticket_code);
        }
        self.refresh_daemon();
        Ok(())
    }

    /// Revokes one paired device record via `srxd` (blocked in TV kiosk mode).
    pub fn revoke_pair(&mut self, device_id: String) -> Result<(), SurfaceError> {
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::RevokePair(PairRevokeReq {
                device_id: device_id.clone(),
            }))?;
        self.status_message = format!("Revoked pair {device_id}.");
        self.refresh_daemon();
        Ok(())
    }

    fn apply_action_status(&mut self, res: Result<(), SurfaceError>) {
        if let Err(err) = res {
            self.status_message = format!("Action failed: {err}");
        }
    }

    fn render_top_bar(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let connected = self.shell.live_state().connected;
        let conn_color = if connected {
            rgba8_to_gpui(chrome.status_pass)
        } else {
            rgba8_to_gpui(chrome.status_warn)
        };
        let conn_label = if connected { "Connected" } else { "Offline" };
        let mode_label = match self.shell.layout.mode {
            WorkspaceMode::ThreadFirst => "Thread",
            WorkspaceMode::IdeFull => "IDE",
        };
        let theme_label = format!("Theme: {}", ThemeId::ALL[self.theme_index].slug());
        let kiosk = self.shell.is_kiosk_tv();

        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(rgba8_to_gpui(chrome.bg_recessed))
            .border_b_1()
            .border_color(rgba8_to_gpui(chrome.border_subtle))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_base()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .child("Sharbh"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .text_xs()
                            .text_color(conn_color)
                            .child(conn_label),
                    )
                    .when(kiosk, |el| {
                        el.child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .bg(rgba8_to_gpui(chrome.bg_elevated))
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.status_warn))
                                .child("TV Kiosk (Read-Only)"),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-theme")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .border_1()
                            .border_color(rgba8_to_gpui(chrome.border_subtle))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.cycle_theme();
                                cx.notify();
                            }))
                            .child(theme_label),
                    )
                    .child({
                        let cvd_on = self.shell.is_cvd_safe();
                        let bg = if cvd_on {
                            rgba8_to_gpui(chrome.accent_primary)
                        } else {
                            rgba8_to_gpui(chrome.bg_elevated)
                        };
                        let fg = if cvd_on {
                            rgba8_to_gpui(chrome.accent_on_primary)
                        } else {
                            rgba8_to_gpui(chrome.fg_primary)
                        };
                        let label = if cvd_on { "CVD: On" } else { "CVD: Off" };
                        let el = div()
                            .id("btn-cvd")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(bg)
                            .text_xs()
                            .text_color(fg)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_cvd_safe();
                                cx.notify();
                            }))
                            .child(label);
                        if cvd_on {
                            el
                        } else {
                            el.border_1()
                                .border_color(rgba8_to_gpui(chrome.border_subtle))
                        }
                    })
                    .child(
                        div()
                            .id("btn-mode")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .border_1()
                            .border_color(rgba8_to_gpui(chrome.border_subtle))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_workspace_mode();
                                cx.notify();
                            }))
                            .child(mode_label),
                    )
                    .child(
                        div()
                            .id("btn-refresh")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.accent_primary))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.accent_on_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.refresh_daemon();
                                cx.notify();
                            }))
                            .child("Refresh"),
                    ),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let live = self.shell.live_state();
        let kiosk = self.shell.is_kiosk_tv();
        let selected_wt = self.selected_worktree.clone();

        let mut wt_list = div().flex().flex_col().gap_1();
        if live.worktrees.is_empty() {
            wt_list = wt_list.child(
                div()
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_muted))
                    .child("No worktrees yet."),
            );
        } else {
            for wt in &live.worktrees {
                let wt_id = wt.id.clone();
                let is_selected = selected_wt.as_deref() == Some(wt.id.as_str());
                let bg = if is_selected {
                    rgba8_to_gpui(chrome.bg_selection)
                } else {
                    rgba8_to_gpui(chrome.bg_elevated)
                };
                wt_list = wt_list.child(
                    div()
                        .id(SharedString::from(format!("wt-{}", wt.id)))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .rounded_sm()
                        .bg(bg)
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_worktree = Some(wt_id.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.fg_primary))
                                .child(wt.slug.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.fg_muted))
                                .child(format!("{} | {}", wt.branch, wt.card_state.as_str())),
                        ),
                );
            }
        }

        let mut run_list = div().flex().flex_col().gap_1();
        if live.runs.is_empty() {
            run_list = run_list.child(
                div()
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_muted))
                    .child("No runs active."),
            );
        } else {
            for run in &live.runs {
                run_list = run_list.child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_secondary))
                        .child(format!("{} ({})", run.name, run.status)),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(260.0))
            .p_3()
            .bg(rgba8_to_gpui(chrome.bg_recessed))
            .border_r_1()
            .border_color(rgba8_to_gpui(chrome.border_subtle))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgba8_to_gpui(chrome.fg_primary))
                                    .child("Worktrees"),
                            )
                            .when(!kiosk, |el| {
                                el.child(
                                    div()
                                        .id("btn-new-worktree")
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                                        .border_1()
                                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let res = this.create_quick_worktree();
                                            this.apply_action_status(res);
                                            cx.notify();
                                        }))
                                        .child("+ Worktree"),
                                )
                            }),
                    )
                    .child(wt_list),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .child("Runs"),
                    )
                    .child(run_list),
            )
    }

    fn render_board_tab(&self) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let worktrees = &self.shell.live_state().worktrees;
        let columns = [
            ("Todo", WorktreeCardState::Todo),
            ("In Progress", WorktreeCardState::InProgress),
            ("In Review", WorktreeCardState::InReview),
            ("Done", WorktreeCardState::Completed),
        ];

        let mut row = div().flex().flex_row().flex_1().gap_3();
        for (title, state) in columns {
            let matching: Vec<_> = worktrees.iter().filter(|w| w.card_state == state).collect();
            let mut col = div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_2()
                .p_3()
                .rounded_sm()
                .bg(rgba8_to_gpui(chrome.bg_recessed))
                .border_1()
                .border_color(rgba8_to_gpui(chrome.border_subtle))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .child(format!("{title} ({})", matching.len())),
                );

            for wt in matching {
                col = col.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.fg_primary))
                                .child(wt.slug.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.fg_muted))
                                .child(wt.branch.clone()),
                        ),
                );
            }
            row = row.child(col);
        }
        row
    }

    fn render_sessions_tab(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let sessions = &self.shell.live_state().sessions;
        let selected = self.selected_session.clone();
        let kiosk = self.shell.is_kiosk_tv();

        let mut list = div().flex().flex_col().gap_1();
        if sessions.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_muted))
                    .child("No active PTY sessions."),
            );
        } else {
            for sess in sessions {
                let sid = sess.session_id.clone();
                let is_sel = selected.as_deref() == Some(sess.session_id.as_str());
                let bg = if is_sel {
                    rgba8_to_gpui(chrome.bg_selection)
                } else {
                    rgba8_to_gpui(chrome.bg_elevated)
                };
                let state_text = if sess.alive { "alive" } else { "exited" };
                list = list.child(
                    div()
                        .id(SharedString::from(format!("sess-{}", sess.session_id)))
                        .p_2()
                        .rounded_sm()
                        .bg(bg)
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_session = Some(sid.clone());
                            cx.notify();
                        }))
                        .child(format!(
                            "{} | {} | pid {} | {}",
                            sess.session_id, sess.program, sess.pid, state_text
                        )),
                );
            }
        }

        let output_text = if self.session_output.is_empty() {
            "Select a session and click Read Output.".to_owned()
        } else {
            self.session_output.clone()
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .when(!kiosk, |el| {
                        el.child(
                            div()
                                .id("btn-spawn-session")
                                .px_3()
                                .py_1()
                                .rounded_sm()
                                .bg(rgba8_to_gpui(chrome.accent_primary))
                                .text_xs()
                                .text_color(rgba8_to_gpui(chrome.accent_on_primary))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let res = this.spawn_shell_session();
                                    this.apply_action_status(res);
                                    cx.notify();
                                }))
                                .child("Spawn Shell"),
                        )
                    })
                    .child(
                        div()
                            .id("btn-read-session")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .border_1()
                            .border_color(rgba8_to_gpui(chrome.border_subtle))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let res = this.read_selected_session();
                                this.apply_action_status(res);
                                cx.notify();
                            }))
                            .child("Read Output"),
                    ),
            )
            .child(list)
            .child(
                div()
                    .flex_1()
                    .p_3()
                    .rounded_sm()
                    .bg(rgba8_to_gpui(chrome.bg_recessed))
                    .border_1()
                    .border_color(rgba8_to_gpui(chrome.border_subtle))
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_secondary))
                    .child(output_text),
            )
    }

    fn render_approvals_tab(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let approvals = &self.shell.live_state().approvals;
        let kiosk = self.shell.is_kiosk_tv();

        let mut list = div().flex().flex_col().gap_2();
        if approvals.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_muted))
                    .child("No approvals queued."),
            );
        } else {
            for item in approvals {
                let id_allow = item.id.clone();
                let id_deny = item.id.clone();
                let is_pending = item.status == "pending";
                list = list.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .p_3()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                                        .child(item.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.fg_muted))
                                        .child(format!("{} | {}", item.scope, item.status)),
                                ),
                        )
                        .when(!kiosk && is_pending, |el| {
                            el.child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("approve-{}", item.id)))
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(rgba8_to_gpui(chrome.status_pass))
                                            .text_xs()
                                            .text_color(rgba8_to_gpui(chrome.fg_inverse))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let res =
                                                    this.decide_approval(id_allow.clone(), true);
                                                this.apply_action_status(res);
                                                cx.notify();
                                            }))
                                            .child("Approve"),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("deny-{}", item.id)))
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(rgba8_to_gpui(chrome.status_fail))
                                            .text_xs()
                                            .text_color(rgba8_to_gpui(chrome.fg_inverse))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let res =
                                                    this.decide_approval(id_deny.clone(), false);
                                                this.apply_action_status(res);
                                                cx.notify();
                                            }))
                                            .child("Deny"),
                                    ),
                            )
                        }),
                );
            }
        }
        list
    }

    fn render_pairing_tab(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let devices = &self.shell.live_state().paired_devices;
        let kiosk = self.shell.is_kiosk_tv();

        let mut list = div().flex().flex_col().gap_2();
        if devices.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgba8_to_gpui(chrome.fg_muted))
                    .child("No paired devices."),
            );
        } else {
            for dev in devices {
                let dev_id = dev.id.clone();
                let state_label = if dev.revoked { "revoked" } else { "active" };
                list = list.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .p_3()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                                        .child(format!("{} | {}", dev.surface, dev.ticket_code)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.fg_muted))
                                        .child(state_label),
                                ),
                        )
                        .when(!kiosk && !dev.revoked, |el| {
                            el.child(
                                div()
                                    .id(SharedString::from(format!("revoke-{}", dev.id)))
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(rgba8_to_gpui(chrome.status_fail))
                                    .text_xs()
                                    .text_color(rgba8_to_gpui(chrome.fg_inverse))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let res = this.revoke_pair(dev_id.clone());
                                        this.apply_action_status(res);
                                        cx.notify();
                                    }))
                                    .child("Revoke"),
                            )
                        }),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap_3()
            .when(!kiosk, |el| {
                el.child(
                    div().flex().flex_row().child(
                        div()
                            .id("btn-new-pair")
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.accent_primary))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.accent_on_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let res = this.create_pair_ticket();
                                this.apply_action_status(res);
                                cx.notify();
                            }))
                            .child("New Pair Ticket"),
                    ),
                )
            })
            .child(list)
    }

    fn render_footer(&self) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let live = self.shell.live_state();
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_4()
            .py_1()
            .bg(rgba8_to_gpui(chrome.bg_recessed))
            .border_t_1()
            .border_color(rgba8_to_gpui(chrome.border_subtle))
            .text_xs()
            .text_color(rgba8_to_gpui(chrome.fg_muted))
            .child(format!(
                "{} | wt={} sess={} appr={} | 0 WebViews",
                native_backend_label(),
                live.worktrees.len(),
                live.sessions.len(),
                live.pending_approval_count
            ))
            .child(self.status_message.clone())
    }
}

impl Render for SharbhDesktopView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let chrome = self.shell.active_theme().chrome();
        let tabs = [
            DesktopTab::Board,
            DesktopTab::Sessions,
            DesktopTab::Approvals,
            DesktopTab::Pairing,
        ];

        let mut tab_bar = div().flex().flex_row().gap_2();
        for tab in tabs {
            let active = self.active_tab == tab;
            let bg = if active {
                rgba8_to_gpui(chrome.accent_primary)
            } else {
                rgba8_to_gpui(chrome.bg_elevated)
            };
            let fg = if active {
                rgba8_to_gpui(chrome.accent_on_primary)
            } else {
                rgba8_to_gpui(chrome.fg_primary)
            };
            tab_bar = tab_bar.child(
                div()
                    .id(SharedString::from(format!("tab-{}", tab.label())))
                    .px_3()
                    .py_1()
                    .rounded_sm()
                    .bg(bg)
                    .border_1()
                    .border_color(rgba8_to_gpui(chrome.border_subtle))
                    .text_xs()
                    .text_color(fg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_tab(tab);
                        cx.notify();
                    }))
                    .child(tab.label()),
            );
        }

        let body = match self.active_tab {
            DesktopTab::Board => self.render_board_tab().into_any_element(),
            DesktopTab::Sessions => self.render_sessions_tab(cx).into_any_element(),
            DesktopTab::Approvals => self.render_approvals_tab(cx).into_any_element(),
            DesktopTab::Pairing => self.render_pairing_tab(cx).into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba8_to_gpui(chrome.bg_canvas))
            .text_color(rgba8_to_gpui(chrome.fg_primary))
            .child(self.render_top_bar(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .child(self.render_sidebar(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap_3()
                            .p_4()
                            .child(tab_bar)
                            .child(body),
                    ),
            )
            .child(self.render_footer())
    }
}

/// Launches the native GPUI desktop window connected to optional `state_dir`.
pub fn run_native_window(
    state_dir: Option<PathBuf>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    cvd_safe: bool,
) -> Result<(), String> {
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            let dir = state_dir.clone();
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_, cx| cx.new(|_| SharbhDesktopView::new(dir, kiosk_tv, theme_id, cvd_safe)),
            );
            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    eprintln!("error: failed to open GPUI window: {err}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::theme::spec_for;

    #[test]
    fn all_themes_convert_to_valid_gpui_rgba() {
        for theme_id in ThemeId::ALL {
            for cvd_safe in [false, true] {
                let chrome = spec_for(theme_id, cvd_safe).chrome();
                for token in [
                    chrome.bg_canvas,
                    chrome.bg_recessed,
                    chrome.bg_elevated,
                    chrome.fg_primary,
                    chrome.accent_primary,
                    chrome.status_pass,
                    chrome.status_warn,
                    chrome.status_fail,
                ] {
                    let color = rgba8_to_gpui(token);
                    assert!((0.0..=1.0).contains(&color.r));
                    assert!((0.0..=1.0).contains(&color.g));
                    assert!((0.0..=1.0).contains(&color.b));
                    assert!((0.0..=1.0).contains(&color.a));
                }
            }
        }
    }

    #[test]
    fn desktop_view_cycles_themes_tabs_and_blocks_kiosk_mutations() {
        let mut view = SharbhDesktopView::new(None, true, ThemeId::SharbhDark, false);
        assert!(!view.shell.is_cvd_safe());
        assert!(view.toggle_cvd_safe());
        assert!(view.shell.is_cvd_safe());
        let first_theme = view.cycle_theme();
        assert_ne!(first_theme, ThemeId::SharbhDark);
        assert!(view.shell.is_cvd_safe());
        assert!(!view.toggle_cvd_safe());
        assert!(!view.shell.is_cvd_safe());

        assert_eq!(view.toggle_workspace_mode(), WorkspaceMode::IdeFull);
        assert_eq!(view.toggle_workspace_mode(), WorkspaceMode::ThreadFirst);

        view.select_tab(DesktopTab::Approvals);
        assert_eq!(view.active_tab, DesktopTab::Approvals);

        assert_eq!(
            view.create_quick_worktree(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.spawn_shell_session(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.decide_approval("appr-1".to_owned(), true),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.create_pair_ticket(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.revoke_pair("dev-1".to_owned()),
            Err(SurfaceError::TvKioskReadOnly)
        );
    }
}
