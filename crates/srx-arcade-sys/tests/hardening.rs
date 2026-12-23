//! C-ABI boundary, header integrity, and hostile-input hardening tests for `srx-arcade-sys`.

use std::sync::Mutex;

use srx_arcade::protocol::{
    ARCADE_ABI_VERSION, ARCADE_MAGIC, CMD_BUF_CAP, GAME_ID_CEDAR, HEADER_SIZE, INPUT_BUF_LEN,
    MAX_AUDIO_EVENTS, OPT_RESTART, RC_INVALID_GAME, RC_OK,
};
use srx_arcade_sys::{
    arcade_cmd_ptr, arcade_init, arcade_input_ptr, arcade_render, arcade_resize, arcade_tick,
};

static ABI_LOCK: Mutex<()> = Mutex::new(());

fn write_input(payload: &[u8; INPUT_BUF_LEN]) {
    let ptr = arcade_input_ptr();
    assert!(!ptr.is_null(), "arcade_input_ptr returned null");
    // SAFETY: Engine is initialized and ABI_LOCK serializes all C-ABI calls;
    // `ptr` targets the fixed `INPUT_BUF_LEN`-byte input array and is not
    // retained across any subsequent `arcade_*` call.
    #[allow(unsafe_code)]
    unsafe {
        std::ptr::copy_nonoverlapping(payload.as_ptr(), ptr, INPUT_BUF_LEN);
    }
}

fn read_cmd_buf(len: u32) -> Vec<u8> {
    let byte_len = usize::try_from(len).unwrap_or_else(|e| panic!("length overflow: {e}"));
    assert!(byte_len >= HEADER_SIZE);
    assert!(byte_len <= CMD_BUF_CAP);
    let ptr = arcade_cmd_ptr();
    assert!(!ptr.is_null(), "arcade_cmd_ptr returned null after render");
    // SAFETY: Engine is initialized, ABI_LOCK serializes all C-ABI calls, and
    // `arcade_render` just returned `len` bytes for the live command buffer.
    #[allow(unsafe_code)]
    unsafe {
        std::slice::from_raw_parts(ptr, byte_len).to_vec()
    }
}

fn read_u32_le(buf: &[u8], word_idx: usize) -> u32 {
    let start = word_idx * 4;
    u32::from_le_bytes([buf[start], buf[start + 1], buf[start + 2], buf[start + 3]])
}

fn assert_valid_frame(buf: &[u8]) {
    assert!(buf.len() >= HEADER_SIZE);
    assert!(buf.len() <= CMD_BUF_CAP);
    let magic = read_u32_le(buf, 0);
    let abi_version = read_u32_le(buf, 1);
    let cmd_bytes = read_u32_le(buf, 2);
    let audio_event_count = read_u32_le(buf, 3);
    let hud_offset = read_u32_le(buf, 4);
    let hud_bytes = read_u32_le(buf, 5);

    assert_eq!(magic, ARCADE_MAGIC);
    assert_eq!(abi_version, ARCADE_ABI_VERSION);
    assert!(audio_event_count <= MAX_AUDIO_EVENTS as u32);

    let computed_hud_offset = HEADER_SIZE
        .saturating_add(audio_event_count as usize)
        .saturating_add(cmd_bytes as usize);
    assert_eq!(computed_hud_offset, hud_offset as usize);
    assert_eq!(
        (hud_offset as usize).saturating_add(hud_bytes as usize),
        buf.len()
    );

    let hud_slice = &buf[hud_offset as usize..buf.len()];
    let hud_text = std::str::from_utf8(hud_slice)
        .unwrap_or_else(|e| panic!("HUD payload is not valid UTF-8: {e}"));
    assert!(hud_text.starts_with('{'), "HUD JSON must start with '{{'");
    assert!(hud_text.ends_with('}'), "HUD JSON must end with '}}'");
}

#[test]
fn invalid_game_ids_rejected_without_clobbering_live_engine() {
    let _serial = ABI_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    assert_eq!(arcade_init(GAME_ID_CEDAR, 20_809, 960, 540, 0), RC_OK);
    let baseline_len = arcade_render();
    assert!(baseline_len >= HEADER_SIZE as u32);
    assert_valid_frame(&read_cmd_buf(baseline_len));

    for bad_id in [0u32, 2, 99, u32::MAX] {
        assert_eq!(
            arcade_init(bad_id, 20_809, 960, 540, 0),
            RC_INVALID_GAME,
            "expected RC_INVALID_GAME for bad game_id={bad_id}"
        );
    }

    assert_eq!(arcade_resize(800, 600), RC_OK);
    assert_eq!(arcade_tick(16_667), RC_OK);
    let after_len = arcade_render();
    assert_valid_frame(&read_cmd_buf(after_len));
}

#[test]
fn boundary_dimensions_dt_flags_and_non_finite_input_produce_valid_header() {
    let _serial = ABI_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    assert_eq!(
        arcade_init(GAME_ID_CEDAR, u32::MAX, 0, u32::MAX, u32::MAX),
        RC_OK
    );

    let hostile_aims = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1e30, 1e30];
    for aim in hostile_aims {
        let mut payload = [0xFFu8; INPUT_BUF_LEN];
        payload[4..8].copy_from_slice(&aim.to_le_bytes());
        payload[8..12].copy_from_slice(&(-aim).to_le_bytes());
        payload[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        write_input(&payload);

        for dt_us in [0u32, 1, 16_667, u32::MAX] {
            assert_eq!(arcade_tick(dt_us), RC_OK);
        }
        assert_eq!(arcade_resize(0, 0), RC_OK);
        let len_min = arcade_render();
        assert_valid_frame(&read_cmd_buf(len_min));

        assert_eq!(arcade_resize(u32::MAX, u32::MAX), RC_OK);
        let len_max = arcade_render();
        assert_valid_frame(&read_cmd_buf(len_max));
    }
}

#[test]
fn reinit_clears_cmd_buffer_and_resize_reuploads_gpu_state() {
    let _serial = ABI_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    assert_eq!(arcade_init(GAME_ID_CEDAR, 20_809, 960, 540, 0), RC_OK);
    assert!(
        arcade_cmd_ptr().is_null(),
        "freshly initialized engine must expose null cmd_ptr before first render"
    );

    let len0 = arcade_render();
    assert!(len0 >= 2_000);
    assert_valid_frame(&read_cmd_buf(len0));

    let len1 = arcade_render();
    assert!(len1 < len0, "frame 1 should omit initial GPU uploads");
    assert_valid_frame(&read_cmd_buf(len1));

    assert_eq!(arcade_resize(1280, 720), RC_OK);
    let len2 = arcade_render();
    assert!(len2 > len1, "resize should trigger GPU re-upload");
    assert_valid_frame(&read_cmd_buf(len2));

    let mut restart_payload = [0u8; INPUT_BUF_LEN];
    restart_payload[3] = OPT_RESTART;
    write_input(&restart_payload);
    assert_eq!(arcade_tick(8_333), RC_OK);

    let zero_payload = [0u8; INPUT_BUF_LEN];
    write_input(&zero_payload);
    let len_after_restart = arcade_render();
    assert!(len_after_restart >= HEADER_SIZE as u32);
    assert_valid_frame(&read_cmd_buf(len_after_restart));
}
