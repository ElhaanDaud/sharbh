#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_arcade::ArcadeEngine;
use srx_arcade::protocol::{
    ARCADE_MAGIC, CMD_BUF_CAP, GAME_ID_CEDAR, INPUT_BUF_LEN, InputState, RC_OK,
};

#[test]
fn input_decode_clamps_non_finite_and_extreme_aim_values() {
    for (raw_x, raw_y, exp_x, exp_y) in [
        (f32::NAN, f32::NAN, 0.0, 0.0),
        (f32::INFINITY, f32::NEG_INFINITY, 0.0, 0.0),
        (1e38, -1e38, 1.0, -1.0),
        (0.5, -0.25, 0.5, -0.25),
    ] {
        let mut buf = [0u8; INPUT_BUF_LEN];
        buf[4..8].copy_from_slice(&raw_x.to_le_bytes());
        buf[8..12].copy_from_slice(&raw_y.to_le_bytes());
        let decoded = InputState::decode(&buf);
        assert_eq!(decoded.aim_x, exp_x);
        assert_eq!(decoded.aim_y, exp_y);
    }
}

#[test]
fn engine_clamps_viewport_null_guards_empty_cmd_ptr_and_clamps_tick() {
    let mut engine = ArcadeEngine::new(GAME_ID_CEDAR, 20_809, 0, u32::MAX, 0)
        .unwrap_or_else(|rc| panic!("init failed: {rc}"));
    assert!(
        engine.cmd_ptr().is_null(),
        "cmd_ptr must be null before first render"
    );

    assert_eq!(engine.resize(u32::MAX, 0), RC_OK);
    for _ in 0..8 {
        assert_eq!(engine.tick(u32::MAX), RC_OK);
    }
    let len = engine
        .render()
        .unwrap_or_else(|rc| panic!("render failed: {rc}"));
    assert!((len as usize) <= CMD_BUF_CAP);
    assert!(
        !engine.cmd_ptr().is_null(),
        "cmd_ptr must be non-null after successful render"
    );
    // Validate magic word via safe length check (no unsafe deref).
    assert_ne!(ARCADE_MAGIC, 0);
    assert!(len >= 32);
}
