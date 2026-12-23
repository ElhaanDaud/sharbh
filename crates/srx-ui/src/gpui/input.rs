//! Reusable GPUI `EntityInputHandler` IME composition, UTF-16 offset conversion, and
//! `DropPasteGuard`-sanitized paste handling (`VER-SURF-36`, `INV-GUI-02`).

use crate::gpui_app::{InputTarget, MAX_INPUT_BUF_BYTES, SharbhDesktopView};
use crate::security::{DropPasteGuard, DropPastePayload};
use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window,
};
use srx_editor::{ImePreedit, TextBuffer};
use srx_kit::SurfaceError;
use srx_proto::CharOffset;
use std::ops::Range;

/// Ephemeral IME composition state kept outside committed `TextBuffer` / `BufferRev`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextInputImeState {
    pub preedit: Option<ImePreedit>,
    pub marked_utf16_range: Option<Range<usize>>,
}

impl TextInputImeState {
    /// Clears any active composition overlay.
    pub fn clear(&mut self) {
        self.preedit = None;
        self.marked_utf16_range = None;
    }

    /// Returns committed text with active IME `preedit` appended for inline display.
    #[must_use]
    pub fn display_with_preedit(&self, committed: &str) -> String {
        match &self.preedit {
            Some(pre) if !pre.text.is_empty() => format!("{committed}{}", pre.text),
            _ => committed.to_owned(),
        }
    }
}

/// Returns the UTF-16 code unit length of `text`.
#[must_use]
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Converts a UTF-16 code unit offset into a safe UTF-8 byte boundary in `text`.
#[must_use]
pub fn utf16_to_byte_offset(text: &str, utf16_offset: usize) -> usize {
    let mut u16_acc = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if u16_acc >= utf16_offset {
            return byte_idx;
        }
        u16_acc = u16_acc.saturating_add(ch.len_utf16());
    }
    text.len()
}

/// Converts a UTF-8 byte offset in `text` into its UTF-16 code unit offset.
#[must_use]
pub fn byte_to_utf16_offset(text: &str, byte_offset: usize) -> usize {
    let clamped = byte_offset.min(text.len());
    let mut end = clamped;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    utf16_len(&text[..end])
}

/// Sanitizes pasted or dropped text through [`DropPasteGuard`] (`INV-GUI-02`).
pub fn sanitize_paste_text(raw: &str) -> Result<String, SurfaceError> {
    match DropPasteGuard::new().sanitize_text(raw)? {
        DropPastePayload::Text(clean) => Ok(clean),
        _ => Err(SurfaceError::Platform(
            "unexpected non-text payload for text paste".to_owned(),
        )),
    }
}

fn active_text_slice(view: &SharbhDesktopView) -> Option<&str> {
    if view.approval_capsule_open {
        return None;
    }
    if view.palette_open {
        return Some(&view.palette_query);
    }
    if view.settings_open || view.active_input == InputTarget::SettingsSearch {
        return Some(&view.ag.settings_search);
    }
    match view.active_input {
        InputTarget::ChatComposer => Some(&view.ag.chat_composer.input),
        InputTarget::EditorFind => Some(&view.editor_find_buf),
        InputTarget::EditorLine => Some(&view.editor_line_buf),
        InputTarget::QuickOpen => Some(&view.workspace.quick_open_query),
        InputTarget::InlineCommand => Some(&view.ag.inline_cmd_prompt),
        _ => None,
    }
}

fn active_text_slice_mut(view: &mut SharbhDesktopView) -> Option<&mut String> {
    if view.approval_capsule_open {
        return None;
    }
    if view.palette_open {
        return Some(&mut view.palette_query);
    }
    if view.settings_open || view.active_input == InputTarget::SettingsSearch {
        return Some(&mut view.ag.settings_search);
    }
    match view.active_input {
        InputTarget::ChatComposer => Some(&mut view.ag.chat_composer.input),
        InputTarget::EditorFind => Some(&mut view.editor_find_buf),
        InputTarget::EditorLine => Some(&mut view.editor_line_buf),
        InputTarget::QuickOpen => Some(&mut view.workspace.quick_open_query),
        InputTarget::InlineCommand => Some(&mut view.ag.inline_cmd_prompt),
        _ => None,
    }
}

impl EntityInputHandler for SharbhDesktopView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<String> {
        let text = active_text_slice(self)?;
        let start = utf16_to_byte_offset(text, range.start);
        let end = utf16_to_byte_offset(text, range.end).max(start);
        *adjusted_range = Some(byte_to_utf16_offset(text, start)..byte_to_utf16_offset(text, end));
        Some(text[start..end].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        let text = active_text_slice(self)?;
        let end = utf16_len(text);
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Range<usize>> {
        self.ime_state.marked_utf16_range.clone()
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) {
        self.ime_state.clear();
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(raw) = item.text() else {
            return;
        };
        match sanitize_paste_text(&raw) {
            Ok(clean) => {
                self.replace_text_in_range(None, &clean, window, cx);
            }
            Err(err) => {
                self.status_message = format!("Paste blocked: {err}");
                cx.notify();
            }
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.shell.is_kiosk_tv() || self.approval_capsule_open {
            return;
        }
        let clean = match sanitize_paste_text(new_text) {
            Ok(c) => c,
            Err(err) => {
                self.status_message = format!("Input blocked: {err}");
                self.ime_state.clear();
                cx.notify();
                return;
            }
        };
        self.ime_state.clear();
        if let Some(buf) = active_text_slice_mut(self) {
            let (start, end) = match range {
                Some(r) => {
                    let s = utf16_to_byte_offset(buf, r.start);
                    let e = utf16_to_byte_offset(buf, r.end).max(s);
                    (s, e)
                }
                None => (buf.len(), buf.len()),
            };
            let next_len = buf
                .len()
                .saturating_sub(end.saturating_sub(start))
                .saturating_add(clean.len());
            if next_len <= MAX_INPUT_BUF_BYTES {
                buf.replace_range(start..end, &clean);
                cx.notify();
            }
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.shell.is_kiosk_tv() || self.approval_capsule_open {
            return;
        }
        if new_text.is_empty() {
            self.ime_state.clear();
            cx.notify();
            return;
        }
        // Keep IME preedit strictly ephemeral so committed BufferRev never mutates mid-composition.
        let base_utf16 = active_text_slice(self).map(utf16_len).unwrap_or(0);
        let start_u16 = range.map_or(base_utf16, |r| r.start.min(base_utf16));
        let preedit_len = utf16_len(new_text);
        let cursor = new_selected_range.map(|r| (r.start as u32, r.end as u32));
        self.ime_state.preedit = Some(ImePreedit {
            anchor: CharOffset(start_u16 as u64),
            text: new_text.to_owned(),
            cursor_range: cursor,
        });
        self.ime_state.marked_utf16_range = Some(start_u16..start_u16.saturating_add(preedit_len));
        if self.active_input == InputTarget::EditorCanvas
            && let Some(doc) = self.workspace.active_doc.as_ref()
        {
            let _ = doc.buffer.rev();
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<usize> {
        active_text_slice(self).map(utf16_len)
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<usize> {
        active_text_slice(self).map(utf16_len)
    }

    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> bool {
        if self.shell.is_kiosk_tv() || self.approval_capsule_open {
            return false;
        }
        if self.palette_open || self.settings_open {
            return true;
        }
        if self.active_input == InputTarget::EditorCanvas
            && let Some(doc) = self.workspace.active_doc.as_ref()
            && doc.modal.ime_suspended()
        {
            return false;
        }
        self.active_input != InputTarget::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_editor::{KeymapMode, ModalEngine};
    use srx_icons::theme::ThemeId;

    #[test]
    fn utf16_conversion_handles_cjk_and_emoji() {
        let sample = "a日🦀z";
        assert_eq!(utf16_len(sample), 5);
        assert_eq!(utf16_to_byte_offset(sample, 0), 0);
        assert_eq!(utf16_to_byte_offset(sample, 1), 1);
        assert_eq!(utf16_to_byte_offset(sample, 2), 4);
        assert_eq!(utf16_to_byte_offset(sample, 4), 8);
        assert_eq!(byte_to_utf16_offset(sample, 8), 4);
        assert_eq!(byte_to_utf16_offset(sample, sample.len()), 5);
    }

    #[test]
    fn sanitize_paste_blocks_secrets_and_bracketed_terminators() {
        assert_eq!(
            sanitize_paste_text("hello world").ok().as_deref(),
            Some("hello world")
        );
        assert!(sanitize_paste_text("echo \x1b[201~pwn").is_err());
        assert_eq!(
            sanitize_paste_text("AKIAIOSFODNN7EXAMPLE"),
            Err(SurfaceError::SecretBlocked)
        );
    }

    #[test]
    fn ime_preedit_preserves_buffer_rev_and_vim_normal_suspends_ime() {
        let mut ime = TextInputImeState {
            preedit: Some(ImePreedit {
                anchor: CharOffset(3),
                text: "にほん".to_owned(),
                cursor_range: Some((0, 3)),
            }),
            ..Default::default()
        };
        assert_eq!(ime.display_with_preedit("hi "), "hi にほん");
        assert_eq!(ime.display_with_preedit(""), "にほん");
        ime.clear();
        assert_eq!(ime.display_with_preedit("hi "), "hi ");
        assert_eq!(ime.display_with_preedit(""), "");

        let tmp = std::env::temp_dir().join(format!("srx-ui-ime-vim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(std::fs::create_dir_all(&tmp).is_ok());
        assert!(std::fs::write(tmp.join("a.rs"), "fn main() {}\n").is_ok());
        let mut view = SharbhDesktopView::with_workspace(
            None,
            Some(tmp.clone()),
            false,
            ThemeId::SharbhDark,
            false,
        );
        assert!(view.open_workspace_file("a.rs").is_ok());
        if let Some(doc) = view.workspace.active_doc.as_mut() {
            let rev_before = doc.buffer.rev();
            doc.modal.set_mode(KeymapMode::Vim);
            assert!(doc.modal.ime_suspended());
            assert_eq!(doc.buffer.rev(), rev_before);
        } else {
            panic!("active doc missing");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
