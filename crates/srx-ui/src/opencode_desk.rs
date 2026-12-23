//! OpenCode Desktop parity state and pure-Rust helpers for `srx-ui`.
//!
//! Zero `libwebkit*`, `libgtk*`, `WebView2`, or `libssl*` linkage.

use sha2::{Digest, Sha256};
use srx_editor::KeymapMode;
use srx_kit::{BreakpointClass, ContextAuditSnapshot, WorkspaceMode};
use srx_proto::{
    ChatInboxItemDto, ChatNodeRecord, ChatSessionRecord, DiffCommentRecord, InboxDeliveryMode,
    MachineRecord,
};

/// Unified OpenCode Desktop interactive workbench state (`Chat`, `Inbox`, `Pins`, `DiffComments`,
/// `CommandPalette`, `Voice`, `Machines`, `ProviderConnect`, and `BreakpointClass` responsive drawer).
#[derive(Debug, Clone)]
pub struct OpenCodeDeskState {
    pub sessions: Vec<ChatSessionRecord>,
    pub active_session_id: Option<String>,
    pub nodes: Vec<ChatNodeRecord>,
    pub inbox: Vec<ChatInboxItemDto>,
    pub pinned_ids: Vec<String>,
    pub composer_text: String,
    pub delivery_mode: InboxDeliveryMode,
    pub agent_mode: String,
    pub selected_model: String,
    pub btw_question: String,
    pub btw_answer: Option<String>,
    pub timeline_find: String,
    pub diff_comments: Vec<DiffCommentRecord>,
    pub machines: Vec<MachineRecord>,
    pub command_palette_open: bool,
    pub command_palette_query: String,
    pub settings_open: bool,
    pub voice_status: String,
    pub keymap_mode: KeymapMode,
    pub workspace_mode: WorkspaceMode,
    pub breakpoint: BreakpointClass,
    pub context_snapshot: Option<ContextAuditSnapshot>,
    pub last_pair_qr_uri: Option<String>,
}

impl Default for OpenCodeDeskState {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            active_session_id: None,
            nodes: Vec::new(),
            inbox: Vec::new(),
            pinned_ids: Vec::new(),
            composer_text: String::new(),
            delivery_mode: InboxDeliveryMode::Steer,
            agent_mode: "Build".to_owned(),
            selected_model: "claude-sonnet-4".to_owned(),
            btw_question: String::new(),
            btw_answer: None,
            timeline_find: String::new(),
            diff_comments: Vec::new(),
            machines: Vec::new(),
            command_palette_open: false,
            command_palette_query: String::new(),
            settings_open: false,
            voice_status: "idle (local safety gate active)".to_owned(),
            keymap_mode: KeymapMode::default(),
            workspace_mode: WorkspaceMode::ThreadFirst,
            breakpoint: BreakpointClass::Expanded,
            context_snapshot: None,
            last_pair_qr_uri: None,
        }
    }
}

impl OpenCodeDeskState {
    /// Updates responsive drawer breakpoint from viewport pixel width (`FF-070`).
    pub fn update_viewport_width(&mut self, width_px: u32) {
        self.breakpoint = if width_px < 768 {
            BreakpointClass::Compact
        } else if width_px < 1200 {
            BreakpointClass::Medium
        } else {
            BreakpointClass::Expanded
        };
    }

    /// Toggles `session_id` in the local pinned list and returns the new ordered IDs.
    pub fn toggle_pin_local(&mut self, session_id: &str) -> Vec<String> {
        if let Some(pos) = self.pinned_ids.iter().position(|id| id == session_id) {
            self.pinned_ids.remove(pos);
        } else {
            self.pinned_ids.push(session_id.to_owned());
        }
        self.pinned_ids.clone()
    }

    /// Filters conversation nodes by `timeline_find` (case-insensitive substring).
    pub fn filtered_nodes(&self) -> Vec<&ChatNodeRecord> {
        let q = self.timeline_find.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.nodes.iter().collect();
        }
        self.nodes
            .iter()
            .filter(|n| n.content.to_ascii_lowercase().contains(&q))
            .collect()
    }

    /// Builds a deterministic 8x16 visual pairing QR preview matrix for the GPUI Pairing tab.
    pub fn pairing_qr_rows(uri: &str) -> Vec<String> {
        let digest = Sha256::digest(uri.as_bytes());
        let mut rows = Vec::with_capacity(8);
        for row in 0..8usize {
            let mut line = String::with_capacity(32);
            for col in 0..16usize {
                let bit_idx = row * 16 + col;
                let on = (digest[(bit_idx / 8) % digest.len()] >> (bit_idx % 8)) & 1 == 1;
                line.push_str(if on { "██" } else { "  " });
            }
            rows.push(line);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_desk_breakpoints_pins_filter_and_qr() {
        let mut desk = OpenCodeDeskState::default();
        desk.update_viewport_width(640);
        assert_eq!(desk.breakpoint, BreakpointClass::Compact);
        desk.update_viewport_width(1440);
        assert_eq!(desk.breakpoint, BreakpointClass::Expanded);

        assert_eq!(desk.toggle_pin_local("s1"), vec!["s1"]);
        assert!(desk.toggle_pin_local("s1").is_empty());

        let rows = OpenCodeDeskState::pairing_qr_rows("sharbh://pair?code=SRX-123456");
        assert_eq!(rows.len(), 8);
    }
}
