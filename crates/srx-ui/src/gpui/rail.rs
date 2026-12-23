//! Left worktree and file explorer rail (`design/workbench.md`).

use crate::gpui::assets::icon;
use crate::gpui::tokens::{RAIL_W, rgba8};
use crate::gpui_app::SharbhDesktopView;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

/// Renders the collapsible 248 px worktree and explorer rail.
pub fn render_rail(
    view: &SharbhDesktopView,
    cx: &mut Context<'_, SharbhDesktopView>,
) -> impl IntoElement {
    let chrome = view.shell.active_theme().chrome();
    let live = view.shell.live_state();
    let kiosk = view.shell.is_kiosk_tv();
    let selected_wt = view.selected_worktree.clone();
    let active_rel = view
        .workspace
        .active_doc
        .as_ref()
        .map(|d| d.rel_path.clone());

    let mut wt_list = div().flex().flex_col().gap_1();
    if live.worktrees.is_empty() {
        wt_list = wt_list.child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(rgba8(chrome.fg_muted))
                .child("No worktrees"),
        );
    } else {
        for wt in &live.worktrees {
            let wt_id = wt.id.clone();
            let is_sel = selected_wt.as_deref() == Some(wt.id.as_str());
            let bg = if is_sel {
                chrome.bg_selection
            } else {
                chrome.bg_recessed
            };
            wt_list = wt_list.child(
                div()
                    .id(SharedString::from(format!("rail-wt-{}", wt.id)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgba8(bg))
                    .when(is_sel, |el| {
                        el.border_l_2().border_color(rgba8(chrome.accent_primary))
                    })
                    .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_worktree(wt_id.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(icon(
                                "git-branch",
                                13.0,
                                if is_sel {
                                    chrome.accent_primary
                                } else {
                                    chrome.fg_muted
                                },
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgba8(chrome.fg_primary))
                                            .child(wt.slug.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgba8(chrome.fg_muted))
                                            .child(wt.branch.clone()),
                                    ),
                            ),
                    ),
            );
        }
    }

    let mut filters = div().flex().flex_row().gap_1().px_1();
    for (label, query) in [
        ("All", ""),
        (".rs", ".rs"),
        (".md", ".md"),
        ("TOML", ".toml"),
    ] {
        let active = view.workspace.quick_open_query == query;
        let q = query.to_owned();
        filters = filters.child(
            div()
                .id(SharedString::from(format!("rail-filter-{label}")))
                .px_2()
                .py_1()
                .rounded_sm()
                .bg(rgba8(if active {
                    chrome.bg_selection
                } else {
                    chrome.bg_recessed
                }))
                .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                .text_xs()
                .text_color(rgba8(if active {
                    chrome.accent_primary
                } else {
                    chrome.fg_muted
                }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_quick_open_query(q.clone());
                    cx.notify();
                }))
                .child(label),
        );
    }

    let matches = view.workspace.quick_open_results(48);
    let mut file_list = div().flex().flex_col().gap_1();
    if matches.is_empty() {
        file_list = file_list.child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(rgba8(chrome.fg_muted))
                .child("Open a folder via Cmd+K"),
        );
    } else {
        for (entry, _score) in matches {
            let rel = entry.rel_path.clone();
            let is_active = active_rel.as_deref() == Some(entry.rel_path.as_str());
            let file_name = rel.rsplit('/').next().unwrap_or(rel.as_str()).to_owned();
            file_list = file_list.child(
                div()
                    .id(SharedString::from(format!("rail-file-{}", entry.rel_path)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .bg(rgba8(if is_active {
                        chrome.bg_selection
                    } else {
                        chrome.bg_recessed
                    }))
                    .when(is_active, |el| {
                        el.border_l_2().border_color(rgba8(chrome.accent_primary))
                    })
                    .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let res = this.open_workspace_file(&rel);
                        this.apply_action_status(res);
                        cx.notify();
                    }))
                    .child(icon(
                        "file",
                        13.0,
                        if is_active {
                            chrome.accent_primary
                        } else {
                            chrome.fg_muted
                        },
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgba8(if is_active {
                                chrome.fg_primary
                            } else {
                                chrome.fg_secondary
                            }))
                            .child(file_name),
                    ),
            );
        }
    }

    let scroll_body = div()
        .id("rail-scroll-area")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_4()
        .p_2()
        .overflow_y_scroll()
        .track_scroll(&view.rail_scroll)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8(chrome.fg_muted))
                                .child("WORKTREES"),
                        )
                        .when(!kiosk, |el| {
                            el.child(
                                div()
                                    .id("rail-new-wt")
                                    .p_1()
                                    .rounded_sm()
                                    .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let res = this.create_quick_worktree();
                                        this.apply_action_status(res);
                                        cx.notify();
                                    }))
                                    .child(icon("plus", 12.0, chrome.fg_secondary)),
                            )
                        }),
                )
                .child(wt_list),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgba8(chrome.fg_muted))
                                .child("EXPLORER"),
                        )
                        .child(
                            div()
                                .id("rail-rescan")
                                .p_1()
                                .rounded_sm()
                                .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let res = this.rescan_workspace().map(|_| ());
                                    this.apply_action_status(res);
                                    cx.notify();
                                }))
                                .child(icon("refresh", 12.0, chrome.fg_muted)),
                        ),
                )
                .child(filters)
                .child(file_list),
        );

    let health_col = if live.connected {
        chrome.status_pass
    } else {
        chrome.status_warn
    };
    let footer = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_t_1()
        .border_color(rgba8(chrome.border_subtle))
        .child(
            div()
                .id("rail-open-settings")
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .text_xs()
                .text_color(rgba8(chrome.fg_secondary))
                .hover(|s| s.text_color(rgba8(chrome.fg_primary)))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open_settings();
                    cx.notify();
                }))
                .child(icon("settings", 13.0, chrome.fg_muted))
                .child("Settings"),
        )
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded_full()
                .bg(rgba8(health_col)),
        );

    div()
        .flex()
        .flex_col()
        .w(px(RAIL_W))
        .min_h_0()
        .bg(rgba8(chrome.bg_recessed))
        .border_r_1()
        .border_color(rgba8(chrome.border_subtle))
        .child(scroll_body)
        .child(footer)
}
