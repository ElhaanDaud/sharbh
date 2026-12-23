//! Fuzzy Command Palette and Action Registry (`FF-148`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, zero `gpui`, and `wasm32`-clean.

use crate::overlay::ContextKeyExpr;
use srx_editor::score_fuzzy;
use std::collections::BTreeSet;

/// Default maximum results returned by [`CommandPalette::search`].
pub const DEFAULT_PALETTE_LIMIT: usize = 32;

/// One command registered in the Sharbh Command Palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionEntry {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub keybinding: Option<&'static str>,
    pub when: Option<ContextKeyExpr>,
}

/// Returns the canonical built-in Zed-parity action registry.
pub fn builtin_actions() -> Vec<ActionEntry> {
    let act = |id, title, category, keybinding| ActionEntry {
        id,
        title,
        category,
        keybinding,
        when: None,
    };
    vec![
        act("editor: save", "Save Active File", "Editor", Some("Cmd+S")),
        act("editor: undo", "Undo Last Edit", "Editor", Some("Cmd+Z")),
        act("editor: redo", "Redo Edit", "Editor", Some("Cmd+Shift+Z")),
        act(
            "editor: toggle fold",
            "Toggle Code Fold at Cursor",
            "Editor",
            Some("Cmd+Alt+["),
        ),
        act("editor: fold all", "Fold All Blocks", "Editor", None),
        act("editor: unfold all", "Unfold All Blocks", "Editor", None),
        act(
            "editor: format",
            "Format Document",
            "Editor",
            Some("Cmd+Shift+I"),
        ),
        act("editor: find", "Find in File", "Editor", Some("Cmd+F")),
        act("editor: goto line", "Go to Line", "Editor", Some("Ctrl+G")),
        act(
            "editor: toggle vim mode",
            "Toggle Vim Keymap Mode",
            "Editor",
            None,
        ),
        act(
            "editor: toggle helix mode",
            "Toggle Helix Keymap Mode",
            "Editor",
            None,
        ),
        act(
            "editor: toggle cua mode",
            "Switch to CUA Keymap Mode",
            "Editor",
            None,
        ),
        act(
            "workspace: split right",
            "Split Pane Right",
            "Workspace",
            Some("Cmd+\\"),
        ),
        act(
            "workspace: split down",
            "Split Pane Down",
            "Workspace",
            Some("Cmd+Shift+\\"),
        ),
        act(
            "workspace: close pane",
            "Close Active Pane",
            "Workspace",
            None,
        ),
        act(
            "workspace: close tab",
            "Close Active Tab",
            "Workspace",
            Some("Cmd+W"),
        ),
        act(
            "workspace: toggle zoom",
            "Toggle Pane Zoom",
            "Workspace",
            Some("Cmd+Shift+M"),
        ),
        act(
            "workspace: toggle left dock",
            "Toggle Left Dock",
            "Workspace",
            Some("Cmd+B"),
        ),
        act(
            "workspace: toggle right dock",
            "Toggle Right Dock",
            "Workspace",
            Some("Cmd+Shift+B"),
        ),
        act(
            "workspace: toggle bottom dock",
            "Toggle Bottom Dock",
            "Workspace",
            Some("Cmd+J"),
        ),
        act(
            "workspace: project search",
            "Project Find and Replace",
            "Workspace",
            Some("Cmd+Shift+F"),
        ),
        act(
            "workspace: quick open",
            "Quick Open File",
            "Workspace",
            Some("Cmd+P"),
        ),
        act(
            "workspace: open settings",
            "Open Settings",
            "Workspace",
            Some("Cmd+,"),
        ),
        act(
            "tabs: switch mru",
            "Switch to Previous MRU Tab",
            "Tabs",
            Some("Ctrl+Tab"),
        ),
        act("tabs: next", "Next Tab", "Tabs", Some("Ctrl+PageDown")),
        act("tabs: prev", "Previous Tab", "Tabs", Some("Ctrl+PageUp")),
        act(
            "lsp: goto definition",
            "Go to Definition",
            "LSP",
            Some("F12"),
        ),
        act(
            "lsp: find references",
            "Find All References",
            "LSP",
            Some("Shift+F12"),
        ),
        act("lsp: rename symbol", "Rename Symbol", "LSP", Some("F2")),
        act(
            "lsp: code actions",
            "Show Code Actions",
            "LSP",
            Some("Cmd+."),
        ),
        act(
            "lsp: show outline",
            "Show Outline Panel",
            "LSP",
            Some("Cmd+Shift+O"),
        ),
        act(
            "lsp: show diagnostics",
            "Show Diagnostics Panel",
            "LSP",
            Some("Cmd+Shift+D"),
        ),
    ]
}

/// Stateful fuzzy Command Palette model.
#[derive(Debug, Clone)]
pub struct CommandPalette {
    actions: Vec<ActionEntry>,
    pub open: bool,
    pub query: String,
    pub selected_index: usize,
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandPalette {
    /// Creates a closed palette pre-loaded with [`builtin_actions`].
    pub fn new() -> Self {
        Self {
            actions: builtin_actions(),
            open: false,
            query: String::new(),
            selected_index: 0,
        }
    }

    /// Registers an additional action entry.
    pub fn register(&mut self, entry: ActionEntry) {
        if !self.actions.iter().any(|a| a.id == entry.id) {
            self.actions.push(entry);
        }
    }

    /// Opens the palette and resets the query and selection.
    pub fn open_palette(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected_index = 0;
    }

    /// Closes the palette and clears query text.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.selected_index = 0;
    }

    /// Returns all registered actions.
    pub fn actions(&self) -> &[ActionEntry] {
        &self.actions
    }

    /// Ranks actions against `query` using `srx_editor::score_fuzzy`, filtered by `active_flags`.
    pub fn search(
        &self,
        query: &str,
        active_flags: &BTreeSet<String>,
        limit: usize,
    ) -> Vec<(&ActionEntry, i64)> {
        if limit == 0 {
            return Vec::new();
        }
        let trimmed = query.trim();
        let mut results: Vec<(&ActionEntry, i64)> = self
            .actions
            .iter()
            .filter(|a| a.when.as_ref().is_none_or(|expr| expr.eval(active_flags)))
            .filter_map(|a| {
                if trimmed.is_empty() {
                    return Some((a, 0i64));
                }
                let haystack = format!("{}: {} {}", a.category, a.title, a.id);
                score_fuzzy(trimmed, &haystack).map(|m| (a, i64::from(m.score)))
            })
            .collect();
        if !trimmed.is_empty() {
            results.sort_by(|(aa, sa), (ab, sb)| sb.cmp(sa).then_with(|| aa.id.cmp(ab.id)));
        }
        results.truncate(limit);
        results
    }

    /// Moves selection down/up within the current result length.
    pub fn move_selection(&mut self, delta: isize, result_len: usize) {
        if result_len == 0 {
            self.selected_index = 0;
            return;
        }
        let cur = self.selected_index.min(result_len - 1) as isize;
        let next = (cur + delta).rem_euclid(result_len as isize) as usize;
        self.selected_index = next;
    }

    /// Returns the ID of the currently highlighted action for the active query.
    pub fn selected_action_id(&self, active_flags: &BTreeSet<String>) -> Option<&'static str> {
        let hits = self.search(&self.query, active_flags, DEFAULT_PALETTE_LIMIT);
        let idx = self.selected_index.min(hits.len().saturating_sub(1));
        hits.get(idx).map(|(entry, _)| entry.id)
    }
}
