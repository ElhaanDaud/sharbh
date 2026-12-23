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
