#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tests for additive `G16` `N-1` `StranglerSeam` air-gap and proximity view models.

use srx_kit::{
    AIRGAP_BADGE_LOCAL, AirgapSurfaceView, PROXIMITY_BADGE_ACTIVE,
    PROXIMITY_CONTROLLER_POWER_DISCLOSURE, PROXIMITY_HOSTNAME_EXPOSURE_WARNING,
    PROXIMITY_OVERSIZE_FALLBACK_HINT, ProximityPairingSheetView, ProximitySurfaceView,
    sanitize_lane_b_display,
};
use srx_proto::{EgressTier, HostRadioAdvisory, ProximityPosture};

#[test]
fn airgap_and_proximity_surface_views_reflect_posture() {
    let airgap = AirgapSurfaceView::from_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Clear);
    assert_eq!(airgap.badge_label, AIRGAP_BADGE_LOCAL);
    assert_eq!(airgap.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(airgap.radio_advisory, HostRadioAdvisory::Clear);
    assert!(airgap.lane_b_diff_sanitized);
    assert!(airgap.pending_receipt.is_none());

    let sheet = ProximityPairingSheetView {
        peer_short_fingerprint: "deadbeef".to_owned(),
        session_ttl_secs: 14_400,
        foreground_manual_only: true,
    };
    let active = ProximitySurfaceView::active(1_800, Some(sheet.clone()));
    assert!(active.radio_active);
    assert_eq!(active.posture, ProximityPosture::PairedTeamDtn);
    assert_eq!(active.badge_label, PROXIMITY_BADGE_ACTIVE);
    assert_eq!(active.ttl_remaining_secs, 1_800);
    assert_eq!(
        active.hostname_exposure_warning,
        PROXIMITY_HOSTNAME_EXPOSURE_WARNING
    );
    assert_eq!(
        active.controller_power_disclosure,
        PROXIMITY_CONTROLLER_POWER_DISCLOSURE
    );
    assert_eq!(
        active.oversize_fallback_hint,
        PROXIMITY_OVERSIZE_FALLBACK_HINT
    );
    assert_eq!(active.pairing_sheet, Some(sheet));

    let overridden = ProximitySurfaceView::for_airgap_override();
    assert!(!overridden.radio_active);
    assert_eq!(overridden.posture, ProximityPosture::Disabled);
    assert_eq!(overridden.ttl_remaining_secs, 0);
    assert!(overridden.badge_label.is_empty());
    assert!(overridden.pairing_sheet.is_none());
}

#[test]
fn g16_n_minus_1_json_ignores_unknown_and_defaults_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    // Missing fields fall back to fail-closed AirgapLocal + Partial.
    let airgap_empty: AirgapSurfaceView = serde_json::from_str("{}")?;
    assert_eq!(airgap_empty.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(airgap_empty.radio_advisory, HostRadioAdvisory::Partial);
    assert!(airgap_empty.lane_b_diff_sanitized);
    assert_eq!(airgap_empty.badge_label, AIRGAP_BADGE_LOCAL);

    // Unknown future fields are ignored cleanly without breaking N-1 decoders.
    let airgap_future: AirgapSurfaceView =
        serde_json::from_str(r#"{"egress_tier":1,"future_v2_field":"ignored"}"#)?;
    assert_eq!(airgap_future.egress_tier, EgressTier::LanVpnMesh);
    assert_eq!(airgap_future.radio_advisory, HostRadioAdvisory::Partial);

    let prox_future: ProximitySurfaceView = serde_json::from_str(r#"{"future_mesh_flag":true}"#)?;
    assert_eq!(prox_future.posture, ProximityPosture::Disabled);
    assert!(!prox_future.radio_active);
    assert_eq!(
        prox_future.oversize_fallback_hint,
        PROXIMITY_OVERSIZE_FALLBACK_HINT
    );
    Ok(())
}

#[test]
fn sanitize_lane_b_display_strips_ansi_control_and_bidi() {
    let raw = "\x1b[32m+clean\x1b[0m\tval\n\x1b]0;title\x07\x1b]8;;https://example.invalid\x1b\\ok\u{202E}rlo\u{200B}zw\x00\u{0085}utf8";
    assert_eq!(sanitize_lane_b_display(raw), "+clean\tval\nokrlozwutf8");
}
