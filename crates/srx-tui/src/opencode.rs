//! OpenCode TUI parity state: multiline composer, cursor/history, `@`/`/` autocomplete,
//! `!` shell mode, interactive pickers (all 36 JSON themes), `/btw` overlay, and scrollable diff.

use crate::theme::builtin_json_theme_slugs;

/// Interactive picker modal kind (`Ctrl+P` command palette, models, agents, themes, sessions).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerKind {
    CommandPalette,
    ModelPicker,
    AgentPicker,
    ThemePicker,
    SessionPicker,
}

impl PickerKind {
    pub const fn title(self) -> &'static str {
        match self {
            Self::CommandPalette => "Command Palette (Ctrl+P)",
            Self::ModelPicker => "Select Model",
            Self::AgentPicker => "Select Agent Mode",
            Self::ThemePicker => "Select Theme (36 JSON themes)",
            Self::SessionPicker => "Switch Session",
        }
    }
}

/// One selectable entry inside [`PickerModal`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerItem {
    pub id: String,
    pub label: String,
    pub detail: String,
}

/// Interactive filterable picker dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerModal {
    pub kind: PickerKind,
    pub query: String,
    pub selected: usize,
    pub items: Vec<PickerItem>,
}

impl PickerModal {
    /// Creates a picker pre-populated with entries for `kind`.
    pub fn open(kind: PickerKind, sessions: &[String]) -> Self {
        let items = match kind {
            PickerKind::CommandPalette => vec![
                item(
                    "/btw",
                    "Side Question (/btw)",
                    "Read-only query without mutating history",
                ),
                item(
                    "/undo",
                    "Undo Last Turn",
                    "Revert the last turn via ghost commit",
                ),
                item(
                    "/compact",
                    "Compact Context",
                    "Summarize older turns (20% buffer)",
                ),
                item("/models", "Switch Model", "Pick from 39 offline providers"),
                item(
                    "/agents",
                    "Switch Agent Mode",
                    "Build / Plan / General / Explore",
                ),
                item("/themes", "Switch Theme", "All 36 WCAG JSON themes"),
                item(
                    "/sessions",
                    "Switch Session",
                    "Resume or pin a chat session",
                ),
                item(
                    "/report",
                    "Report Bug / Feedback",
                    "Open secret-scrubbed report modal",
                ),
            ],
            PickerKind::ModelPicker => vec![
                item(
                    "claude-sonnet-4",
                    "Claude Sonnet 4",
                    "anthropic · 200k · tools/vision/reason",
                ),
                item("gpt-5", "GPT-5", "openai · 200k · tools/vision/reason"),
                item(
                    "gemini-2.5-pro",
                    "Gemini 2.5 Pro",
                    "google · 1M · tools/vision/reason",
                ),
                item("deepseek-r1", "DeepSeek R1", "deepseek · 128k · reasoning"),
                item(
                    "qwen3-coder-plus",
                    "Qwen3 Coder Plus",
                    "qwen · 262k · tools/reason",
                ),
                item(
                    "qwen2.5-coder:7b",
                    "Qwen2.5 Coder 7B",
                    "ollama · local · 32k",
                ),
                item("local-gguf", "Local GGUF", "llama-cpp · airgap · 32k"),
            ],
            PickerKind::AgentPicker => vec![
                item("Build", "Build", "Full read/write/edit workspace tools"),
                item("Plan", "Plan", "Read-only proposal mode (Cedar inv-9)"),
                item("General", "General", "Balanced multi-step reasoning"),
                item("Explore", "Explore", "Read-only fast search and mapping"),
            ],
            PickerKind::ThemePicker => builtin_json_theme_slugs()
                .iter()
                .map(|slug| item(slug, slug, "WCAG JSON theme"))
                .collect(),
            PickerKind::SessionPicker => sessions
                .iter()
                .map(|s| item(s, s, "Resume session"))
                .collect(),
        };
        Self {
            kind,
            query: String::new(),
            selected: 0,
            items,
        }
    }

    /// Returns items matching the current filter query.
    pub fn filtered(&self) -> Vec<&PickerItem> {
        let q = self.query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.items.iter().collect();
        }
        self.items
            .iter()
            .filter(|it| {
                it.id.to_ascii_lowercase().contains(&q)
                    || it.label.to_ascii_lowercase().contains(&q)
                    || it.detail.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    /// Moves selection downward safely.
    pub fn select_next(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            self.selected = (self.selected + 1) % len;
        }
    }

    /// Moves selection upward safely.
    pub fn select_prev(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            self.selected = (self.selected + len - 1) % len;
        }
    }

    /// Returns the currently highlighted item ID.
    pub fn confirm(&self) -> Option<String> {
        self.filtered().get(self.selected).map(|it| it.id.clone())
    }
}

fn item(id: &str, label: &str, detail: &str) -> PickerItem {
    PickerItem {
        id: id.to_owned(),
        label: label.to_owned(),
        detail: detail.to_owned(),
    }
}

/// Multiline prompt composer with UTF-8 char cursor, history, and `!` shell mode.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MultilineComposer {
    pub text: String,
    pub cursor_char: usize,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
    pub shell_mode: bool,
}

impl MultilineComposer {
    /// Inserts a character at the current UTF-8 character cursor.
    pub fn insert_char(&mut self, c: char) {
        let byte_idx = self.char_to_byte(self.cursor_char);
        self.text.insert(byte_idx, c);
        self.cursor_char += 1;
        if self.text == "!" {
            self.shell_mode = true;
        }
    }

    /// Deletes the character immediately before the cursor.
    pub fn backspace(&mut self) {
        if self.cursor_char == 0 {
            return;
        }
        let end = self.char_to_byte(self.cursor_char);
        let start = self.char_to_byte(self.cursor_char - 1);
        self.text.replace_range(start..end, "");
        self.cursor_char -= 1;
        if self.text.is_empty() {
            self.shell_mode = false;
        }
    }

    pub fn move_left(&mut self) {
        self.cursor_char = self.cursor_char.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        let len = self.text.chars().count();
        if self.cursor_char < len {
            self.cursor_char += 1;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor_char = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor_char = self.text.chars().count();
    }

    /// Navigates backward in prompt history.
    pub fn history_prev(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let next = match self.history_idx {
            None => self.history.len() - 1,
            Some(i) => i.saturating_sub(1),
        };
        self.history_idx = Some(next);
        self.text = self.history[next].clone();
        self.cursor_char = self.text.chars().count();
    }

    /// Navigates forward in prompt history.
    pub fn history_next(&mut self) {
        let Some(i) = self.history_idx else {
            return;
        };
        if i + 1 >= self.history.len() {
            self.history_idx = None;
            self.text.clear();
            self.cursor_char = 0;
        } else {
            self.history_idx = Some(i + 1);
            self.text = self.history[i + 1].clone();
            self.cursor_char = self.text.chars().count();
        }
    }

    /// Commits current buffer to history and clears it.
    pub fn take_submit(&mut self) -> Option<String> {
        let trimmed = self.text.trim().to_owned();
        self.text.clear();
        self.cursor_char = 0;
        self.history_idx = None;
        self.shell_mode = false;
        if trimmed.is_empty() {
            None
        } else {
            self.history.push(trimmed.clone());
            if self.history.len() > 200 {
                self.history.remove(0);
            }
            Some(trimmed)
        }
    }

    fn char_to_byte(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map_or(self.text.len(), |(b, _)| b)
    }
}

/// Ephemeral read-only `/btw` overlay state (`FF-024`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BtwOverlay {
    pub visible: bool,
    pub question: String,
    pub answer: String,
}

/// Structured elicitation / question dialog state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionDialog {
    pub visible: bool,
    pub question: String,
    pub options: Vec<String>,
    pub selected: usize,
}

/// Scrollable diff review state with wrap toggle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScrollableDiffState {
    pub scroll_line: usize,
    pub wrap: bool,
}

impl ScrollableDiffState {
    pub fn scroll_down(&mut self, max_lines: usize) {
        if self.scroll_line + 1 < max_lines {
            self.scroll_line += 1;
        }
    }

    pub fn scroll_up(&mut self) {
        self.scroll_line = self.scroll_line.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picker_has_all_36_themes_and_filters() {
        let mut p = PickerModal::open(PickerKind::ThemePicker, &[]);
        assert_eq!(p.items.len(), 36);
        p.query = "sharbh".to_owned();
        assert!(!p.filtered().is_empty());
        assert!(p.confirm().is_some());
    }

    #[test]
    fn multiline_composer_cursor_history_and_shell_mode() {
        let mut c = MultilineComposer::default();
        c.insert_char('!');
        assert!(c.shell_mode);
        c.insert_char('l');
        c.insert_char('s');
        c.move_left();
        c.insert_char(' ');
        assert_eq!(c.text, "!l s");
        c.backspace();
        assert_eq!(c.text, "!ls");
        let submitted = c.take_submit();
        assert_eq!(submitted.as_deref(), Some("!ls"));
        c.history_prev();
        assert_eq!(c.text, "!ls");
    }
}
