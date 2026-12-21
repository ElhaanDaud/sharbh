//! Pure-Rust zero-dependency procedural 3D WebGL2 arcade engine for Sharbh.

pub mod boot;
pub mod protocol;

use crate::protocol::{
    ARCADE_ABI_VERSION, ARCADE_MAGIC, ArcadeHeader, CMD_BUF_CAP, GAME_ID_CEDAR, HEADER_SIZE,
    INPUT_BUF_LEN, InputState, MAX_AUDIO_EVENTS, RC_INVALID_GAME, RC_OK, RC_OVERFLOW,
};

/// M0 stub engine state; M1 and M2 expand math, meshes, shaders, and Cedar gameplay.
pub struct ArcadeEngine {
    game_id: u32,
    utc_day: u32,
    width: u32,
    height: u32,
    flags: u32,
    ticks: u64,
    input_buf: [u8; INPUT_BUF_LEN],
    cmd_buf: Vec<u8>,
    audio_events: Vec<u8>,
}

impl ArcadeEngine {
    /// Initialize the engine for a supported `game_id`.
    pub fn new(
        game_id: u32,
        utc_day: u32,
        width: u32,
        height: u32,
        flags: u32,
    ) -> Result<Self, u32> {
        if game_id != GAME_ID_CEDAR {
            return Err(RC_INVALID_GAME);
        }
        Ok(Self {
            game_id,
            utc_day,
            width: width.max(1),
            height: height.max(1),
            flags,
            ticks: 0,
            input_buf: [0u8; INPUT_BUF_LEN],
            cmd_buf: Vec::with_capacity(1024),
            audio_events: Vec::with_capacity(MAX_AUDIO_EVENTS),
        })
    }

    /// Update viewport dimensions.
    pub fn resize(&mut self, width: u32, height: u32) -> u32 {
        self.width = width.max(1);
        self.height = height.max(1);
        RC_OK
    }

    /// Return mutable pointer to the fixed input buffer.
    pub fn input_ptr(&mut self) -> *mut u8 {
        self.input_buf.as_mut_ptr()
    }

    /// Return const pointer to the command buffer.
    pub fn cmd_ptr(&self) -> *const u8 {
        self.cmd_buf.as_ptr()
    }

    /// Advance simulation by `dt_us` microseconds.
    pub fn tick(&mut self, _dt_us: u32) -> u32 {
        let input = InputState::decode(&self.input_buf);
        if input.actions & crate::protocol::IN_XRAY != 0 {
            self.flags ^= crate::protocol::HDR_FLAG_XRAY;
        }
        self.ticks = self.ticks.saturating_add(1);
        RC_OK
    }

    /// Serialize [`ArcadeHeader`], audio cues, draw commands, and HUD JSON.
    pub fn render(&mut self) -> Result<u32, u32> {
        self.cmd_buf.clear();
        self.cmd_buf.resize(HEADER_SIZE, 0);

        let audio_count = self.audio_events.len().min(MAX_AUDIO_EVENTS);
        self.cmd_buf
            .extend_from_slice(&self.audio_events[..audio_count]);
        self.audio_events.clear();

        let hud_offset = self.cmd_buf.len();
        let hud_json = format!(
            "{{\"game\":{},\"day\":{},\"w\":{},\"h\":{},\"wave\":1,\"hp\":100,\"score\":0,\"caption\":\"Vault ready. Press Ignite Vault.\",\"summary\":\"SHARBH CEDAR:BREACH day={} score=0 https://sharbh.dev/learn/play/cedar/\"}}",
            self.game_id, self.utc_day, self.width, self.height, self.utc_day
        );
        self.cmd_buf.extend_from_slice(hud_json.as_bytes());
        let hud_bytes = hud_json.len();

        if self.cmd_buf.len() > CMD_BUF_CAP {
            return Err(RC_OVERFLOW);
        }

        let header = ArcadeHeader {
            magic: ARCADE_MAGIC,
            abi_version: ARCADE_ABI_VERSION,
            cmd_bytes: 0,
            audio_event_count: audio_count as u32,
            hud_offset: hud_offset as u32,
            hud_bytes: hud_bytes as u32,
            flags: self.flags,
            draw_calls: 0,
        };
        let hdr_words = [
            header.magic,
            header.abi_version,
            header.cmd_bytes,
            header.audio_event_count,
            header.hud_offset,
            header.hud_bytes,
            header.flags,
            header.draw_calls,
        ];
        for (i, w) in hdr_words.iter().enumerate() {
            self.cmd_buf[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
        }
        Ok(self.cmd_buf.len() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boot::{BOOT_JS_GZIP_HARD_CAP, render_boot_js};

    #[test]
    fn header_size_matches_contract() {
        assert_eq!(HEADER_SIZE, 32);
    }

    #[test]
    fn reject_unknown_game_id() {
        assert_eq!(
            ArcadeEngine::new(99, 20_000, 800, 600, 0).err(),
            Some(RC_INVALID_GAME)
        );
    }

    #[test]
    fn boot_js_renders_under_size_guard() {
        let js = render_boot_js();
        assert!(js.contains("arcade_init"));
        assert!(js.contains("webgl2"));
        assert!(js.len() < BOOT_JS_GZIP_HARD_CAP * 2);
    }

    #[test]
    fn render_emits_magic_and_abi_version() {
        let mut engine = ArcadeEngine::new(GAME_ID_CEDAR, 20_000, 960, 540, 0)
            .unwrap_or_else(|e| panic!("init failed: {e}"));
        let len = engine
            .render()
            .unwrap_or_else(|e| panic!("render failed: {e}"));
        assert!(len as usize >= HEADER_SIZE);
        let bytes = &engine.cmd_buf;
        assert_eq!(
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            ARCADE_MAGIC
        );
        assert_eq!(
            u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            ARCADE_ABI_VERSION
        );
    }
}
