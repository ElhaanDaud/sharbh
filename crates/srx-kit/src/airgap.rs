#![forbid(unsafe_code)]

//! Additive `G16` `N-1` `StranglerSeam` view models for air-gap and proximity posture
//! (`ADR-0017`, `ADR-0018`, `Prangri ADR-0007`).

use serde::{Deserialize, Serialize};
use srx_proto::{EgressTier, HostRadioAdvisory, ProximityPosture};

/// Semantic badge label displayed while `EgressTier::AirgapLocal` is active.
pub const AIRGAP_BADGE_LOCAL: &str = "AIRGAP:LOCAL";

/// Semantic badge label displayed while the out-of-process proximity worker is active.
pub const PROXIMITY_BADGE_ACTIVE: &str = "BLE:ACTIVE";

/// User disclosure warning about BLE Generic Access Device Name (`0x2A00`) exposure.
pub const PROXIMITY_HOSTNAME_EXPOSURE_WARNING: &str =
    "BLE GATT 0x2A00 may expose the OS device hostname to nearby scanners.";

/// User disclosure explaining Bluetooth controller power state after worker shutdown.
pub const PROXIMITY_CONTROLLER_POWER_DISCLOSURE: &str = "Stopping srx-proximity leaves the OS Bluetooth controller powered on; disable Bluetooth in OS settings if required.";

/// Fallback CLI hint displayed for payloads exceeding the proximity transfer limit.
pub const PROXIMITY_OVERSIZE_FALLBACK_HINT: &str = "srx bundle export --change <id>";

const fn default_egress_tier() -> EgressTier {
    EgressTier::AirgapLocal
}

const fn default_radio_advisory() -> HostRadioAdvisory {
    HostRadioAdvisory::Partial
}

/// Pending offline export receipt confirmation payload sent across `StranglerSeam`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AirgapExportReceiptView {
    pub receipt_id: String,
    pub issuer_key_id: String,
    pub org_mdm_authorized: bool,
    pub expires_in_secs: u64,
}

/// Additive air-gap status payload rendered by desktop and SBC `StranglerSeam` shells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AirgapSurfaceView {
    #[serde(default = "default_egress_tier")]
    pub egress_tier: EgressTier,
    #[serde(default = "default_radio_advisory")]
    pub radio_advisory: HostRadioAdvisory,
    pub badge_label: String,
    pub lane_b_diff_sanitized: bool,
    pub pending_receipt: Option<AirgapExportReceiptView>,
}

impl Default for AirgapSurfaceView {
    fn default() -> Self {
        Self::from_posture(EgressTier::AirgapLocal, HostRadioAdvisory::Partial)
    }
}

impl AirgapSurfaceView {
    /// Builds a fail-closed surface view from host egress and radio advisory state.
    pub fn from_posture(egress_tier: EgressTier, radio_advisory: HostRadioAdvisory) -> Self {
        let badge_label = match egress_tier {
            EgressTier::AirgapLocal => AIRGAP_BADGE_LOCAL.to_owned(),
            EgressTier::LanVpnMesh => "LAN:MESH".to_owned(),
            EgressTier::InternetRelay => "EGRESS:RELAY".to_owned(),
        };
        Self {
            egress_tier,
            radio_advisory,
            badge_label,
            lane_b_diff_sanitized: true,
            pending_receipt: None,
        }
    }
}

/// Foreground manual pairing prompt shown only during explicit user pairing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProximityPairingSheetView {
    pub peer_short_fingerprint: String,
    pub session_ttl_secs: u64,
    pub foreground_manual_only: bool,
}

/// Additive proximity status payload rendered by desktop and SBC `StranglerSeam` shells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProximitySurfaceView {
    pub posture: ProximityPosture,
    pub radio_active: bool,
    pub badge_label: String,
    pub ttl_remaining_secs: u64,
    pub hostname_exposure_warning: String,
    pub controller_power_disclosure: String,
    pub oversize_fallback_hint: String,
    pub pairing_sheet: Option<ProximityPairingSheetView>,
}

impl Default for ProximitySurfaceView {
    fn default() -> Self {
        Self::disabled()
    }
}

impl ProximitySurfaceView {
    /// Returns the fail-closed disabled proximity surface view.
    pub fn disabled() -> Self {
        Self {
            posture: ProximityPosture::Disabled,
            radio_active: false,
            badge_label: String::new(),
            ttl_remaining_secs: 0,
            hostname_exposure_warning: PROXIMITY_HOSTNAME_EXPOSURE_WARNING.to_owned(),
            controller_power_disclosure: PROXIMITY_CONTROLLER_POWER_DISCLOSURE.to_owned(),
            oversize_fallback_hint: PROXIMITY_OVERSIZE_FALLBACK_HINT.to_owned(),
            pairing_sheet: None,
        }
    }

    /// Returns an active `PairedTeamDtn` view with mandatory user disclosures.
    pub fn active(
        ttl_remaining_secs: u64,
        pairing_sheet: Option<ProximityPairingSheetView>,
    ) -> Self {
        Self {
            posture: ProximityPosture::PairedTeamDtn,
            radio_active: true,
            badge_label: PROXIMITY_BADGE_ACTIVE.to_owned(),
            ttl_remaining_secs,
            hostname_exposure_warning: PROXIMITY_HOSTNAME_EXPOSURE_WARNING.to_owned(),
            controller_power_disclosure: PROXIMITY_CONTROLLER_POWER_DISCLOSURE.to_owned(),
            oversize_fallback_hint: PROXIMITY_OVERSIZE_FALLBACK_HINT.to_owned(),
            pairing_sheet,
        }
    }

    /// Returns the disabled view enforced when `AirgapLocal` overrides proximity.
    pub fn for_airgap_override() -> Self {
        Self::disabled()
    }
}

const fn is_bidi_or_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// Strips ANSI CSI/OSC escapes, C0/C1 control chars (except `\n` and `\t`), and BiDi/invisible chars.
pub fn sanitize_lane_b_display(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    let _ = chars.next();
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' && chars.peek().copied() == Some('\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        let code = ch as u32;
        if (code <= 0x1F && ch != '\n' && ch != '\t') || (0x7F..=0x9F).contains(&code) {
            continue;
        }
        if is_bidi_or_invisible(ch) {
            continue;
        }
        out.push(ch);
    }
    out
}
