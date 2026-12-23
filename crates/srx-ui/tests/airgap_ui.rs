#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `DesktopShell` air-gap and proximity posture badges (`ADR-0017`/`ADR-0018`).

use srx_icons::theme::ThemeId;
use srx_kit::{
    AIRGAP_BADGE_LOCAL, PROXIMITY_BADGE_ACTIVE, ProximitySurfaceView, sanitize_lane_b_display,
};
use srx_proto::{EgressTier, HostRadioAdvisory};
use srx_ui::{DesktopShell, HeadlessDesktopBackend};

#[test]
fn desktop_shell_enforces_posture_badges_and_airgap_override() {
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::SharbhDark,
    );
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);

    // Proximity cannot activate under default AirgapLocal.
    shell.set_proximity_view(ProximitySurfaceView::active(1_200, None));
    assert!(!shell.proximity_view.radio_active);
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);

    // Switching to LanVpnMesh allows active BLE:ACTIVE badge.
    shell.set_airgap_posture(EgressTier::LanVpnMesh, HostRadioAdvisory::Clear);
    assert!(shell.posture_badges().is_empty());
    shell.set_proximity_view(ProximitySurfaceView::active(1_200, None));
    assert_eq!(
        shell.posture_badges(),
        vec![PROXIMITY_BADGE_ACTIVE.to_owned()]
    );

    // Reverting to AirgapLocal clears proximity immediately.
    shell.set_airgap_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Active);
    assert!(!shell.proximity_view.radio_active);
    assert_eq!(shell.posture_badges(), vec![AIRGAP_BADGE_LOCAL.to_owned()]);

    // Lane B diff sanitization strips ANSI escapes and BiDi overrides.
    let raw = "\x1b[31m-secret\x1b[0m\u{202E}rlo\n+ok";
    assert_eq!(sanitize_lane_b_display(raw), "-secretrlo\n+ok");
}
