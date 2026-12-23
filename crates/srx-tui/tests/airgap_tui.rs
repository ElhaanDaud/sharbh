#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for persistent `[AIRGAP:LOCAL]` and `[BLE:ACTIVE]` header badges in `srx-tui`.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_kit::ProximitySurfaceView;
use srx_proto::{EgressTier, HostRadioAdvisory};
use srx_tui::{TuiApp, render_app};

fn render_header_text(app: &TuiApp) -> Result<String, Box<dyn std::error::Error>> {
    let backend = TestBackend::new(140, 32);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|frame| render_app(frame, app))?;
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..3u16 {
        for x in 0..140u16 {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    Ok(text)
}

#[test]
fn tui_header_shows_airgap_and_ble_badges_with_airgap_override()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TuiApp::new();
    let initial = render_header_text(&app)?;
    assert!(initial.contains("[AIRGAP:LOCAL]"), "header was:\n{initial}");
    assert!(!initial.contains("[BLE:ACTIVE]"), "header was:\n{initial}");

    // Under AirgapLocal, attempting to activate proximity stays overridden.
    app.set_proximity_view(ProximitySurfaceView::active(600, None));
    assert!(!app.proximity_view.radio_active);
    let still_airgap = render_header_text(&app)?;
    assert!(still_airgap.contains("[AIRGAP:LOCAL]"));
    assert!(!still_airgap.contains("[BLE:ACTIVE]"));

    // Transition to LanVpnMesh and activate proximity badge.
    app.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Clear);
    app.set_proximity_view(ProximitySurfaceView::active(600, None));
    let active_ble = render_header_text(&app)?;
    assert!(!active_ble.contains("[AIRGAP:LOCAL]"));
    assert!(
        active_ble.contains("[BLE:ACTIVE]"),
        "header was:\n{active_ble}"
    );

    // Returning to AirgapLocal immediately suppresses [BLE:ACTIVE].
    app.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Partial);
    assert!(!app.proximity_view.radio_active);
    let reverted = render_header_text(&app)?;
    assert!(reverted.contains("[AIRGAP:LOCAL]"));
    assert!(!reverted.contains("[BLE:ACTIVE]"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn tui_daemon_bridge_syncs_egress_and_proximity_badges_live()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CMD_PING, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
        SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_tui::DaemonBridge;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/stui-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    std::fs::create_dir_all(&dir)?;
    let sock = dir.join("client.sock");
    let listener = UnixListener::bind(&sock)?;

    let server = std::thread::spawn(move || {
        for stream in listener.incoming().take(2).flatten() {
            let mut s = stream;
            let mut rx = StreamSeqTracker::new();
            let Ok((_h, hello)) = read_wire_frame(&mut s, true, &mut rx) else {
                continue;
            };
            if hello.kind != KIND_CLIENT_HELLO {
                continue;
            }
            let mut sh_bytes = Vec::with_capacity(36);
            sh_bytes.extend_from_slice(&[1u8, 0u8]);
            sh_bytes.extend_from_slice(&[3u8; 32]);
            sh_bytes.extend_from_slice(&[0u8, 0u8]);
            let sh = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: KIND_SERVER_HELLO,
                body_bytes: sh_bytes,
                ext_bytes: Vec::new(),
            };
            if write_wire_frame(
                &mut s,
                SocketPlane::Client,
                FrameFlags::empty(),
                0,
                &sh,
                true,
            )
            .is_err()
            {
                continue;
            }
            if read_wire_frame(&mut s, true, &mut rx).is_err() {
                continue;
            }
            let mut tx_seq = 1u64;
            while let Ok((_hdr, req)) = read_wire_frame(&mut s, false, &mut rx) {
                let body_bytes = match req.kind {
                    CMD_PING => br#"{"egress_tier":1}"#.to_vec(),
                    k if k == rpc_kind::CMD_PROXIMITY_STATUS => {
                        br#"{"active":true,"remaining_ttl_secs":900}"#.to_vec()
                    }
                    _ => b"[]".to_vec(),
                };
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut s,
                    SocketPlane::Client,
                    FrameFlags::empty(),
                    tx_seq,
                    &resp,
                    false,
                )
                .is_err()
                {
                    break;
                }
                tx_seq += 1;
            }
        }
    });

    let mut bridge = DaemonBridge::new(dir.clone());
    let mut app = TuiApp::new();
    assert!(bridge.sync_into(&mut app));
    assert_eq!(app.airgap_view.egress_tier, EgressTier::LanVpnMesh);
    assert!(app.proximity_view.radio_active);
    assert_eq!(app.proximity_view.ttl_remaining_secs, 900);
    let header = render_header_text(&app)?;
    assert!(!header.contains("[AIRGAP:LOCAL]"), "header was:\n{header}");
    assert!(header.contains("[BLE:ACTIVE]"), "header was:\n{header}");

    let prox = bridge
        .query_proximity_status()
        .map_err(|e| format!("query_proximity_status: {e}"))?;
    assert!(prox.radio_active);
    assert_eq!(prox.ttl_remaining_secs, 900);

    drop(bridge);
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
