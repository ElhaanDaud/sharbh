//! Antigravity ADE workbench state, Auxiliary Pane, Chat/Schedule/Plugins/Browser/Settings
//! views, and native IDE overlay integrations for `srx-ui` (zero `libwebkit`/`WebView2` linkage).

use srx_editor::{
    CodeLensItem, EditorDiagnostic, IdeCompletionState, InlineCommandSession, InlineDiffOverlay,
    extract_code_lenses,
};
use srx_kit::{AuxPaneTab, ChatComposerState, SettingsSection, WorkspaceSettingsModel};
use srx_proto::{BrowserElementRefDto, CustomizationListResp, ScheduleRecord, UsageSummaryResp};

/// Shared Antigravity ADE + IDE state held by [`SharbhDesktopView`](crate::gpui_app::SharbhDesktopView).
#[derive(Debug, Clone)]
pub struct AntigravityDeskState {
    pub chat_composer: ChatComposerState,
    pub chat_messages: Vec<String>,
    pub btw_drawer: Vec<String>,
    pub aux_pane_open: bool,
    pub aux_tab: AuxPaneTab,
    pub settings_model: WorkspaceSettingsModel,
    pub settings_section: SettingsSection,
    pub settings_search: String,
    pub usage: Option<UsageSummaryResp>,
    pub schedules: Vec<ScheduleRecord>,
    pub customizations: CustomizationListResp,
    pub browser_url: String,
    pub browser_refs: Vec<BrowserElementRefDto>,
    pub browser_status: String,
    pub ide_completion: IdeCompletionState,
    pub inline_command: Option<InlineCommandSession>,
    pub inline_diff: Option<InlineDiffOverlay>,
    pub diagnostics: Vec<EditorDiagnostic>,
    pub code_lenses: Vec<CodeLensItem>,
}

impl Default for AntigravityDeskState {
    fn default() -> Self {
        Self {
            chat_composer: ChatComposerState::default(),
            chat_messages: vec![
                "Sharbh ADE ready. Use / for commands or @ for context.".to_owned(),
            ],
            btw_drawer: Vec::new(),
            aux_pane_open: true,
            aux_tab: AuxPaneTab::Subagents,
            settings_model: WorkspaceSettingsModel::default(),
            settings_section: SettingsSection::Preferences,
            settings_search: String::new(),
            usage: None,
            schedules: Vec::new(),
            customizations: CustomizationListResp::default(),
            browser_url: "https://example.com".to_owned(),
            browser_refs: Vec::new(),
            browser_status: "Isolated out-of-process srx-webview (vault domains auto-blocked)"
                .to_owned(),
            ide_completion: IdeCompletionState::new(),
            inline_command: None,
            inline_diff: None,
            diagnostics: Vec::new(),
            code_lenses: Vec::new(),
        }
    }
}

impl AntigravityDeskState {
    /// Refreshes inline code lenses from the active buffer text and extension.
    pub fn refresh_code_lenses(&mut self, text: &str, ext: &str) {
        self.code_lenses = extract_code_lenses(text, ext);
    }

    /// Toggles the collapsible right-hand auxiliary pane.
    pub fn toggle_aux_pane(&mut self) -> bool {
        self.aux_pane_open = !self.aux_pane_open;
        self.aux_pane_open
    }

    /// Returns filtered settings entries matching `self.settings_search`.
    pub fn filtered_settings(&self) -> Vec<(SettingsSection, &'static str, String)> {
        self.settings_model.search_settings(&self.settings_search)
    }
}

#[cfg(feature = "gpui-native")]
mod gpui_views {
    use crate::gpui_app::{DesktopTab, SharbhDesktopView, rgba8_to_gpui};
    use gpui::{Context, IntoElement, SharedString, div, prelude::*, px};
    use srx_kit::{AuxPaneTab, SettingsSection};

    impl SharbhDesktopView {
        pub(crate) fn render_chat_tab(&self, _cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let mut list = div().flex().flex_col().gap_1().flex_1();
            for msg in self.ag.chat_messages.iter().rev().take(24).rev() {
                list = list.child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .child(msg.clone()),
                );
            }
            let mode_badge = format!(
                "Mode: {:?} | Model: {} ({}) | Attachments: {}",
                self.ag.chat_composer.active_mode,
                self.ag.chat_composer.selected_model,
                self.ag.chat_composer.thinking_level,
                self.ag.chat_composer.attachments.len()
            );
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .child("ADE Chat Canvas (/ commands, @ mentions, /btw drawer)")
                        .child(mode_badge),
                )
                .child(list)
                .child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_recessed))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_muted))
                        .child(if self.ag.chat_composer.input.is_empty() {
                            "Type prompt, /slash command, or @mention...".to_owned()
                        } else {
                            self.ag.chat_composer.input.clone()
                        }),
                )
        }

        pub(crate) fn render_schedules_tab(&self, _cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let mut list = div().flex().flex_col().gap_1();
            if self.ag.schedules.is_empty() {
                list = list.child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_muted))
                        .child("No scheduled tasks. Use `srx schedule create` or `/schedule`."),
                );
            } else {
                for s in &self.ag.schedules {
                    list = list.child(
                        div()
                            .p_2()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .border_1()
                            .border_color(rgba8_to_gpui(chrome.border_subtle))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .child(format!(
                                "{} | enabled={} | {} | {}",
                                s.automation_id, s.enabled, s.cron_expr, s.prompt_text
                            )),
                    );
                }
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .child("Scheduled Tasks (Cron & One-Shot Timers)"),
                )
                .child(list)
        }

        pub(crate) fn render_plugins_tab(&self, _cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let c = &self.ag.customizations;
            let mut list = div().flex().flex_col().gap_1();
            for (group, items) in [
                ("Rules", &c.rules),
                ("Skills", &c.skills),
                ("Plugins", &c.plugins),
                ("Hooks", &c.hooks),
                ("MCP Servers", &c.mcp_servers),
                ("Sidecars", &c.sidecars),
            ] {
                list = list.child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .child(format!("{group}: {} installed", items.len())),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .child("Plugins, Marketplace & Customizations (.agents/)"),
                )
                .child(list)
        }

        pub(crate) fn render_browser_tab(&self, _cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let mut refs = div().flex().flex_col().gap_1();
            if self.ag.browser_refs.is_empty() {
                refs = refs.child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_muted))
                        .child("No @eN refs snapshotted yet."),
                );
            } else {
                for r in &self.ag.browser_refs {
                    refs = refs.child(
                        div()
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .child(format!(
                                "{} [{}] {} (epoch {})",
                                r.handle, r.role, r.accessible_name, r.frame_epoch
                            )),
                    );
                }
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .child("Out-of-Process Browser (srx-webview IPC | Vault Auto-Block)"),
                )
                .child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .child(format!(
                            "URL: {} — {}",
                            self.ag.browser_url, self.ag.browser_status
                        )),
                )
                .child(refs)
        }

        pub(crate) fn render_settings_tab(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let mut section_row = div().flex().flex_row().gap_2();
            for sec in [
                SettingsSection::Preferences,
                SettingsSection::Agent,
                SettingsSection::System,
            ] {
                let active = self.ag.settings_section == sec;
                let label = format!("{sec:?}");
                section_row = section_row.child(
                    div()
                        .id(SharedString::from(format!("settings-sec-{label}")))
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(if active {
                            chrome.bg_selection
                        } else {
                            chrome.bg_elevated
                        }))
                        .border_1()
                        .border_color(rgba8_to_gpui(chrome.border_subtle))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ag.settings_section = sec;
                            cx.notify();
                        }))
                        .child(label),
                );
            }
            let mut rows = div().flex().flex_col().gap_1();
            for (sec, key, val) in self.ag.filtered_settings() {
                if !self.ag.settings_search.is_empty() || sec == self.ag.settings_section {
                    rows = rows.child(
                        div()
                            .p_2()
                            .rounded_sm()
                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                            .border_1()
                            .border_color(rgba8_to_gpui(chrome.border_subtle))
                            .text_xs()
                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                            .child(format!("{key}: {val}")),
                    );
                }
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .child("Settings (Preferences / Agent / System + Tighten-Only Project Overrides)"),
                )
                .child(section_row)
                .child(rows)
        }

        pub(crate) fn render_aux_pane(&self, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let mut tabs = div().flex().flex_row().flex_wrap().gap_1();
            for tab in AuxPaneTab::ALL {
                let active = self.ag.aux_tab == tab;
                tabs = tabs.child(
                    div()
                        .id(SharedString::from(format!("aux-{}", tab.label())))
                        .px_1()
                        .py_1()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(if active {
                            chrome.bg_selection
                        } else {
                            chrome.bg_elevated
                        }))
                        .text_xs()
                        .text_color(rgba8_to_gpui(if active {
                            chrome.accent_primary
                        } else {
                            chrome.fg_muted
                        }))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ag.aux_tab = tab;
                            cx.notify();
                        }))
                        .child(tab.label()),
                );
            }
            let content = match self.ag.aux_tab {
                AuxPaneTab::Subagents => format!("Subagents active: 0 (cap 16)"),
                AuxPaneTab::BackgroundTasks => format!("Schedules: {}", self.ag.schedules.len()),
                AuxPaneTab::Artifacts => format!("Active tab: {}", self.active_tab.label()),
                AuxPaneTab::FilesChanged => format!(
                    "Inline diff hunks: {}",
                    self.ag.inline_diff.as_ref().map_or(0, |d| d.hunks.len())
                ),
                AuxPaneTab::Terminals => {
                    format!("PTY sessions: {}", self.shell.live_state().sessions.len())
                }
                AuxPaneTab::McpApps => {
                    format!("MCP servers: {}", self.ag.customizations.mcp_servers.len())
                }
                AuxPaneTab::Browser => format!(
                    "{} ({} refs)",
                    self.ag.browser_url,
                    self.ag.browser_refs.len()
                ),
            };
            div()
                .flex()
                .flex_col()
                .gap_2()
                .w(px(260.0))
                .p_2()
                .bg(rgba8_to_gpui(chrome.bg_recessed))
                .border_l_1()
                .border_color(rgba8_to_gpui(chrome.border_subtle))
                .child(tabs)
                .child(
                    div()
                        .p_2()
                        .rounded_sm()
                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.fg_primary))
                        .child(content),
                )
                .child(
                    div()
                        .id("aux-open-chat")
                        .text_xs()
                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_tab(DesktopTab::Chat);
                            cx.notify();
                        }))
                        .child("Open Chat Canvas"),
                )
        }

        pub(crate) fn render_ide_overlay_bar(&self) -> impl IntoElement {
            let chrome = self.shell.active_theme().chrome();
            let tab_hint = if self.ag.ide_completion.is_active() {
                format!("Tab: {:?}", self.ag.ide_completion.kind)
            } else {
                "Tab: idle".to_owned()
            };
            let cmd_hint = if let Some(ref ic) = self.ag.inline_command {
                format!("Cmd+I: {:?}", ic.status)
            } else {
                "Cmd+I: ready".to_owned()
            };
            div()
                .flex()
                .flex_row()
                .justify_between()
                .px_2()
                .py_1()
                .rounded_sm()
                .bg(rgba8_to_gpui(chrome.bg_recessed))
                .border_1()
                .border_color(rgba8_to_gpui(chrome.border_subtle))
                .text_xs()
                .text_color(rgba8_to_gpui(chrome.fg_muted))
                .child(format!(
                    "{tab_hint} | {cmd_hint} | Lenses: {} | Diagnostics: {}",
                    self.ag.code_lenses.len(),
                    self.ag.diagnostics.len()
                ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antigravity_desk_state_settings_aux_and_code_lenses() {
        let mut state = AntigravityDeskState::default();
        assert!(state.aux_pane_open);
        assert!(!state.toggle_aux_pane());
        state.settings_search = "sandbox".to_owned();
        assert_eq!(state.filtered_settings().len(), 1);
        state.refresh_code_lenses("pub fn run_task() {}\n", "rs");
        assert!(
            state
                .code_lenses
                .iter()
                .any(|l| l.symbol_name == "run_task")
        );
    }
}
