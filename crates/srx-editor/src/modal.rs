//! Modal keymap engine, `Goto Anything`, leader HUD, `Tab` arbitration (`U-03`),
//! and `Zeta2` partial ghost-prediction acceptance (`VER-SURF-04`, `20`, `36`, `38`).

use serde::{Deserialize, Serialize};
use srx_proto::BufferRev;

/// Active modal keymap family (`specs/surfaces.md` Section 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum KeymapMode {
    #[default]
    Cua,
    Vim,
    Helix,
}

/// Vim modal sub-state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum VimSubMode {
    #[default]
    Normal,
    Insert,
    Visual,
    VisualLine,
    VisualBlock,
    Command,
}

/// Helix modal sub-state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum HelixSubMode {
    #[default]
    Normal,
    Insert,
    Select,
    Space,
    Goto,
    Match,
}

/// Parsed `Goto Anything` overlay query (`specs/surfaces.md` Section 2.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GotoQuery {
    File(String),
    Symbol(String),
    Line(u64),
    Command(String),
}

impl GotoQuery {
    /// Parses `@symbol`, `:line`, `>command`, or plain file query.
    pub fn parse(input: &str) -> Self {
        let trimmed = input.trim();
        if let Some(sym) = trimmed.strip_prefix('@') {
            Self::Symbol(sym.trim().to_owned())
        } else if let Some(cmd) = trimmed.strip_prefix('>') {
            Self::Command(cmd.trim().to_owned())
        } else if let Some(line_raw) = trimmed.strip_prefix(':') {
            let line = line_raw
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|&n| n >= 1)
                .unwrap_or(1);
            Self::Line(line)
        } else {
            Self::File(trimmed.to_owned())
        }
    }
}

/// Entry displayed inside the leader HUD (`which-key` overlay).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderHudEntry {
    pub chord: String,
    pub label: String,
    pub command_id: String,
    pub is_group: bool,
}

/// Normative modal keymap engine trait (`specs/surfaces.md` Section 2.1).
pub trait ModalEngine: Send + Sync {
    fn mode(&self) -> KeymapMode;
    fn set_mode(&mut self, mode: KeymapMode);
    fn leader_hud(&self, prefix: &str) -> Vec<LeaderHudEntry>;
    fn jump_labels(&self, count: usize) -> Vec<String>;
}

/// Arbitrates `Tab` when LSP completions and `Zeta2` predictions appear together (`U-03`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum TabArbitrationPolicy {
    #[default]
    LspMenuFirst,
    PredictionFirst,
    DedicatedKey,
}

/// Single winning outcome emitted by [`arbitrate_tab`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TabDecision {
    AcceptLsp,
    AcceptPrediction,
    InsertTab,
    Noop,
}

/// Arbitrates `Tab` without dual-apply collisions (`VER-SURF-20`).
pub fn arbitrate_tab(
    policy: TabArbitrationPolicy,
    lsp_menu_open: bool,
    prediction_active: bool,
    dedicated_key: bool,
) -> TabDecision {
    match policy {
        TabArbitrationPolicy::LspMenuFirst => {
            if lsp_menu_open {
                TabDecision::AcceptLsp
            } else if prediction_active {
                TabDecision::AcceptPrediction
            } else {
                TabDecision::InsertTab
            }
        }
        TabArbitrationPolicy::PredictionFirst => {
            if prediction_active {
                TabDecision::AcceptPrediction
            } else if lsp_menu_open {
                TabDecision::AcceptLsp
            } else {
                TabDecision::InsertTab
            }
        }
        TabArbitrationPolicy::DedicatedKey => {
            if dedicated_key {
                if prediction_active {
                    TabDecision::AcceptPrediction
                } else {
                    TabDecision::Noop
                }
            } else if lsp_menu_open {
                TabDecision::AcceptLsp
            } else {
                TabDecision::InsertTab
            }
        }
    }
}

/// Inline ghost-text prediction bound to one `BufferRev` (`specs/surfaces.md` Section 2.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhostPredictionState {
    pub target_line: u64,
    pub suggestion: String,
    pub buffer_rev: BufferRev,
}

/// Granularity for `Zeta2` partial ghost-prediction acceptance (`VER-SURF-38`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartialAcceptKind {
    Word,
    Line,
    Hunk,
}

/// Accepts part (or all) of a ghost prediction if its `BufferRev` still matches.
///
/// Returns `None` on stale `BufferRev` or empty suggestion.
/// Otherwise returns `(accepted_slice, remaining_prediction)`.
pub fn accept_prediction_partial(
    state: &GhostPredictionState,
    current_rev: BufferRev,
    kind: PartialAcceptKind,
) -> Option<(String, Option<GhostPredictionState>)> {
    if state.buffer_rev != current_rev || state.suggestion.is_empty() {
        return None;
    }
    let text = state.suggestion.as_str();
    let split_at = match kind {
        PartialAcceptKind::Hunk => text.len(),
        PartialAcceptKind::Line => match text.find('\n') {
            Some(idx) => idx + 1,
            None => text.len(),
        },
        PartialAcceptKind::Word => {
            let mut seen_non_ws = false;
            let mut end = text.len();
            for (idx, ch) in text.char_indices() {
                if ch.is_whitespace() {
                    if seen_non_ws {
                        end = idx;
                        break;
                    }
                } else {
                    seen_non_ws = true;
                }
            }
            end
        }
    };
    let (accepted, rest) = text.split_at(split_at);
    let remaining = if rest.is_empty() {
        None
    } else {
        Some(GhostPredictionState {
            target_line: state.target_line + accepted.matches('\n').count() as u64,
            suggestion: rest.to_owned(),
            buffer_rev: current_rev,
        })
    };
    Some((accepted.to_owned(), remaining))
}

/// Default modal engine covering CUA, Vim, and Helix modes.
#[derive(Debug, Clone, Default)]
pub struct DefaultModalEngine {
    mode: KeymapMode,
    vim_sub: VimSubMode,
    helix_sub: HelixSubMode,
}

impl DefaultModalEngine {
    /// Creates a new modal engine in CUA mode.
    pub const fn new() -> Self {
        Self {
            mode: KeymapMode::Cua,
            vim_sub: VimSubMode::Normal,
            helix_sub: HelixSubMode::Normal,
        }
    }

    /// Returns the active Vim sub-mode.
    pub const fn vim_sub_mode(&self) -> VimSubMode {
        self.vim_sub
    }

    /// Sets the Vim sub-mode.
    pub fn set_vim_sub_mode(&mut self, sub: VimSubMode) {
        self.vim_sub = sub;
    }

    /// Returns the active Helix sub-mode.
    pub const fn helix_sub_mode(&self) -> HelixSubMode {
        self.helix_sub
    }

    /// Sets the Helix sub-mode.
    pub fn set_helix_sub_mode(&mut self, sub: HelixSubMode) {
        self.helix_sub = sub;
    }

    /// Returns `true` when IME input must be auto-suspended (`VER-SURF-36`).
    pub const fn ime_suspended(&self) -> bool {
        match self.mode {
            KeymapMode::Cua => false,
            KeymapMode::Vim => matches!(self.vim_sub, VimSubMode::Normal),
            KeymapMode::Helix => matches!(self.helix_sub, HelixSubMode::Normal),
        }
    }

    /// Returns the default leader chord for the active mode.
    pub const fn leader_key(&self) -> &'static str {
        match self.mode {
            KeymapMode::Cua => "Ctrl+K",
            KeymapMode::Vim | KeymapMode::Helix => "Space",
        }
    }
}

const JUMP_ALPHABET: &[char] = &[
    'a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'q', 'w', 'e', 'r',
];

impl ModalEngine for DefaultModalEngine {
    fn mode(&self) -> KeymapMode {
        self.mode
    }

    fn set_mode(&mut self, mode: KeymapMode) {
        self.mode = mode;
        if mode == KeymapMode::Vim {
            self.vim_sub = VimSubMode::Normal;
        } else if mode == KeymapMode::Helix {
            self.helix_sub = HelixSubMode::Normal;
        }
    }

    fn leader_hud(&self, prefix: &str) -> Vec<LeaderHudEntry> {
        let trimmed = prefix.trim();
        let all = [
            LeaderHudEntry {
                chord: "f".into(),
                label: "Find file".into(),
                command_id: "goto.file".into(),
                is_group: false,
            },
            LeaderHudEntry {
                chord: "w m".into(),
                label: "Toggle IDE mode".into(),
                command_id: "surface.morph".into(),
                is_group: false,
            },
            LeaderHudEntry {
                chord: "w".into(),
                label: "Workspace".into(),
                command_id: "group.workspace".into(),
                is_group: true,
            },
            LeaderHudEntry {
                chord: "g".into(),
                label: "Goto".into(),
                command_id: "group.goto".into(),
                is_group: true,
            },
        ];
        if trimmed.is_empty() {
            return all.into_iter().filter(|e| !e.chord.contains(' ')).collect();
        }
        all.into_iter()
            .filter(|e| {
                e.chord
                    .strip_prefix(trimmed)
                    .is_some_and(|rest| rest.starts_with(' '))
            })
            .collect()
    }

    fn jump_labels(&self, count: usize) -> Vec<String> {
        if count == 0 {
            return Vec::new();
        }
        let base = JUMP_ALPHABET.len();
        if count <= base {
            return JUMP_ALPHABET
                .iter()
                .take(count)
                .map(|c| c.to_string())
                .collect();
        }
        // Two-keystroke prefix-free labels when count exceeds single-key alphabet.
        let mut out = Vec::with_capacity(count);
        'outer: for &a in JUMP_ALPHABET {
            for &b in JUMP_ALPHABET {
                let mut s = String::with_capacity(2);
                s.push(a);
                s.push(b);
                out.push(s);
                if out.len() == count {
                    break 'outer;
                }
            }
        }
        out
    }
}
