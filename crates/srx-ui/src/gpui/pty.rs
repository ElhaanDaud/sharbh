//! GPU-rendered monospace terminal pane powered by `alacritty_terminal` and `AnsiTokens`.

use crate::gpui::assets::icon;
use crate::gpui::tokens::{
    TERM_CELL_W_APPROX, TERM_FONT_PX, TERM_LINE_H, chrome_border, hsla8, pane_border,
    resolve_mono_font, rgba8,
};
use crate::gpui_app::{InputTarget, SharbhDesktopView};
use crate::terminal::{MAX_TERM_COLS, MAX_TERM_ROWS, MIN_TERM_COLS, MIN_TERM_ROWS, TerminalScreen};
use gpui::{
    ClipboardItem, Context, FontStyle, FontWeight, HighlightStyle, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, ScrollDelta, ScrollEvent,
    SharedString, StatefulInteractiveElement, Styled, StyledText, UnderlineStyle, canvas, div,
    prelude::FluentBuilder, px,
};
use std::ops::Range;
use std::path::Path;

/// Renders the live interactive terminal pane with `StyledText` rows, selection, and resize.
pub fn render_terminal_pane(
    view: &SharbhDesktopView,
    cx: &mut Context<'_, SharbhDesktopView>,
) -> impl IntoElement {
    let theme_id = view.shell.theme_id();
    let spec = view.shell.active_theme();
    let chrome = spec.chrome();
    let ansi = spec.ansi();
    let border = chrome_border(theme_id, chrome);
    let kiosk = view.shell.is_kiosk_tv();
    let is_focused = view.active_input == InputTarget::TerminalLive;
    let sessions = &view.shell.live_state().sessions;
    let selected = view.selected_session.clone();
    let mono = resolve_mono_font(view.shell.font_profile());

    let mut tabs = div().flex().flex_row().items_center().gap_1();
    for (idx, sess) in sessions.iter().enumerate() {
        let sid = sess.session_id.clone();
        let is_sel = selected.as_deref() == Some(sess.session_id.as_str());
        let label = view
            .terminal_emulators
            .get(&sess.session_id)
            .map(TerminalScreen::title)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                let short = Path::new(&sess.program)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("sh");
                format!("{short} #{}", idx + 1)
            });
        let dot_col = if sess.alive {
            chrome.status_pass
        } else {
            chrome.fg_muted
        };
        tabs = tabs.child(
            div()
                .id(SharedString::from(format!("pty-tab-{}", sess.session_id)))
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .px_2()
                .py_1()
                .rounded_sm()
                .bg(rgba8(if is_sel {
                    ansi.terminal_bg
                } else {
                    chrome.bg_recessed
                }))
                .when(is_sel, |el| {
                    el.border_b_2().border_color(rgba8(chrome.accent_primary))
                })
                .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                .text_xs()
                .when(is_sel, |el| el.font_weight(FontWeight::SEMIBOLD))
                .text_color(rgba8(if is_sel {
                    chrome.fg_primary
                } else {
                    chrome.fg_muted
                }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_session_and_focus(sid.clone());
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgba8(dot_col)),
                )
                .child(label),
        );
    }

    let (cols, rows, scroll_offset) = view
        .selected_session
        .as_deref()
        .and_then(|sid| view.terminal_emulators.get(sid))
        .map(|t| (t.cols(), t.rows(), t.scroll_offset()))
        .unwrap_or((120, 28, 0));

    let has_selection = view.term_selection.is_some();
    let header = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .h(px(32.0))
        .px_2()
        .bg(rgba8(chrome.bg_recessed))
        .border_b_1()
        .border_color(rgba8(border))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(icon("terminal", 13.0, chrome.accent_primary))
                .child(tabs)
                .when(!kiosk, |el| {
                    el.child(
                        div()
                            .id("pty-btn-new")
                            .p_1()
                            .rounded_sm()
                            .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.new_terminal_and_focus();
                                cx.notify();
                            }))
                            .child(icon("plus", 12.0, chrome.fg_secondary)),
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
                        .font_family(mono.clone())
                        .text_xs()
                        .text_color(rgba8(chrome.fg_muted))
                        .child(format!("{cols}x{rows}")),
                )
                .when(has_selection, |el| {
                    el.child(
                        div()
                            .id("pty-btn-copy")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgba8(chrome.bg_elevated))
                            .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                            .text_xs()
                            .text_color(rgba8(chrome.accent_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(text) = this.copy_terminal_selection() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                                }
                                cx.notify();
                            }))
                            .child(icon("copy", 11.0, chrome.accent_primary))
                            .child("Copy"),
                    )
                })
                .child(
                    div()
                        .id("pty-btn-clear")
                        .p_1()
                        .rounded_sm()
                        .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_selected_session_output();
                            cx.notify();
                        }))
                        .child(icon("trash", 12.0, chrome.fg_muted)),
                )
                .when(!kiosk && selected.is_some(), |el| {
                    el.child(
                        div()
                            .id("pty-btn-kill")
                            .p_1()
                            .rounded_sm()
                            .hover(|s| s.bg(rgba8(chrome.bg_hover)))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let res = this.kill_selected_session();
                                this.apply_action_status(res);
                                cx.notify();
                            }))
                            .child(icon("x", 12.0, chrome.status_fail)),
                    )
                }),
        );

    let sel_norm = view
        .term_selection
        .map(|(a, b)| if a <= b { (a, b) } else { (b, a) });
    let mut rows_el = div().flex().flex_col().flex_1().min_h_0().w_full();

    if let Some(sid) = &view.selected_session {
        if let Some(term) = view.terminal_emulators.get(sid) {
            let visible = term.visible_rows(rows);
            for (row_idx, row) in visible.into_iter().enumerate() {
                if row.spans.is_empty() {
                    rows_el = rows_el.child(div().h(px(TERM_LINE_H)).child(" "));
                    continue;
                }
                let mut line_text = String::new();
                let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
                let mut col_cursor = 0usize;
                for span in row.spans {
                    let start = line_text.len();
                    let span_chars = span.text.chars().count();
                    line_text.push_str(&span.text);
                    let end = line_text.len();

                    let (raw_fg, raw_bg) = if span.inverse {
                        (
                            span.bg.to_bg_rgba8_with_ansi(ansi),
                            span.fg.to_fg_rgba8(ansi),
                        )
                    } else {
                        (
                            span.fg.to_fg_rgba8(ansi),
                            span.bg.to_bg_rgba8_with_ansi(ansi),
                        )
                    };
                    let in_sel = sel_norm.is_some_and(|((r0, c0), (r1, c1))| {
                        row_idx >= r0
                            && row_idx <= r1
                            && (row_idx > r0 || col_cursor >= c0)
                            && (row_idx < r1 || col_cursor <= c1)
                    });
                    let (fg, bg) = if span.is_cursor {
                        if is_focused {
                            (ansi.cursor_fg, ansi.cursor_bg)
                        } else {
                            (raw_fg, ansi.selection_bg)
                        }
                    } else if in_sel {
                        (ansi.terminal_fg, ansi.selection_bg)
                    } else {
                        (raw_fg, raw_bg)
                    };
                    let mut hs = HighlightStyle {
                        color: Some(hsla8(fg)),
                        ..HighlightStyle::default()
                    };
                    if bg != ansi.terminal_bg || span.is_cursor || in_sel {
                        hs.background_color = Some(hsla8(bg));
                    }
                    if span.bold {
                        hs.font_weight = Some(FontWeight::BOLD);
                    }
                    if span.italic {
                        hs.font_style = Some(FontStyle::Italic);
                    }
                    if span.dim {
                        hs.fade_out = Some(0.45);
                    }
                    if span.underline {
                        hs.underline = Some(UnderlineStyle {
                            thickness: px(1.0),
                            color: Some(hsla8(fg)),
                            wavy: false,
                        });
                    }
                    highlights.push((start..end, hs));
                    col_cursor = col_cursor.saturating_add(span_chars);
                }
                rows_el = rows_el.child(
                    div()
                        .h(px(TERM_LINE_H))
                        .child(StyledText::new(line_text).with_highlights(highlights)),
                );
            }
        } else {
            rows_el = rows_el.child(
                div()
                    .text_xs()
                    .text_color(rgba8(chrome.fg_muted))
                    .child("Shell connected. Type a command..."),
            );
        }
    } else {
        rows_el = rows_el.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .gap_3()
                .child(icon("terminal", 24.0, chrome.fg_muted))
                .child(div().text_xs().text_color(rgba8(chrome.fg_muted)).child(
                    if view.shell.live_state().connected {
                        "No active shell session"
                    } else {
                        "Daemon offline - start srxd or press Cmd+K"
                    },
                ))
                .when(!kiosk && view.shell.live_state().connected, |el| {
                    el.child(
                        div()
                            .id("pty-empty-spawn")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgba8(chrome.accent_primary))
                            .text_xs()
                            .text_color(rgba8(chrome.accent_on_primary))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.new_terminal_and_focus();
                                cx.notify();
                            }))
                            .child("Start Interactive Shell"),
                    )
                }),
        );
    }

    let entity = cx.entity().clone();
    let bounds_probe = canvas(
        move |bounds, _, cx| {
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            let target_cols = ((w - 20.0) / TERM_CELL_W_APPROX)
                .floor()
                .clamp(MIN_TERM_COLS as f32, MAX_TERM_COLS as f32)
                as u16;
            let target_rows = ((h - 16.0) / TERM_LINE_H)
                .floor()
                .clamp(MIN_TERM_ROWS as f32, MAX_TERM_ROWS as f32)
                as u16;
            entity.update(cx, |this, _| {
                this.last_term_bounds = Some(bounds);
                if this.selected_session.is_some()
                    && !this.shell.is_kiosk_tv()
                    && this.last_term_bounds_resize_needed(target_cols, target_rows)
                {
                    let _ = this.resize_selected_session(target_cols, target_rows);
                }
            });
        },
        |_, _, _, _| {},
    )
    .size_full();

    let viewport = div()
        .id("pty-live-viewport")
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .p_2()
        .bg(rgba8(ansi.terminal_bg))
        .font_family(mono)
        .text_size(px(TERM_FONT_PX))
        .text_color(rgba8(ansi.terminal_fg))
        .cursor_text()
        .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
            let dy_px: f32 = match ev.delta {
                ScrollDelta::Lines(p) => p.y * TERM_LINE_H * 3.0,
                ScrollDelta::Pixels(p) => p.y.into(),
            };
            this.scroll_active_terminal_px(dy_px);
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                if !this.shell.is_kiosk_tv() {
                    if this.selected_session.is_none() && this.shell.live_state().connected {
                        let _ = this.spawn_shell_session();
                    }
                    let _ = this.focus_input(InputTarget::TerminalLive);
                }
                if let Some((r, c)) = this.pixel_to_term_cell(ev.position) {
                    if ev.click_count >= 3 {
                        this.term_selection = Some(((r, 0), (r, 399)));
                        this.term_dragging = false;
                    } else if ev.click_count == 2 {
                        if let Some(sid) = &this.selected_session
                            && let Some(term) = this.terminal_emulators.get(sid)
                        {
                            this.term_selection = Some(term.word_bounds_at(r, c));
                        }
                        this.term_dragging = false;
                    } else {
                        this.term_selection = Some(((r, c), (r, c)));
                        this.term_dragging = true;
                    }
                }
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
            if this.term_dragging
                && let Some((anchor, _)) = this.term_selection
                && let Some(cell) = this.pixel_to_term_cell(ev.position)
            {
                this.term_selection = Some((anchor, cell));
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                if this.term_dragging {
                    this.term_dragging = false;
                    if let Some((a, b)) = this.term_selection
                        && a == b
                    {
                        this.term_selection = None;
                    }
                    cx.notify();
                }
            }),
        )
        .child(div().absolute().inset_0().child(bounds_probe))
        .child(rows_el)
        .when(scroll_offset > 0, |el| {
            el.child(
                div()
                    .id("pty-jump-bottom")
                    .absolute()
                    .bottom_2()
                    .right_3()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgba8(chrome.accent_primary))
                    .text_xs()
                    .text_color(rgba8(chrome.accent_on_primary))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.snap_active_terminal_bottom();
                        cx.notify();
                    }))
                    .child(icon("arrow-down", 11.0, chrome.accent_on_primary))
                    .child(format!("{scroll_offset} lines")),
            )
        });

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .rounded_md()
        .bg(rgba8(ansi.terminal_bg))
        .border_1()
        .border_color(rgba8(pane_border(is_focused, theme_id, chrome)))
        .overflow_hidden()
        .child(header)
        .child(viewport)
}
