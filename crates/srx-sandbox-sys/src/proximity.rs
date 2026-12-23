//! Isolated Phase 0 OS proximity leaf seam (`ADR-0018`, `--features proximity-os`).
//!
//! Keeps `srx-collab` strictly `#![forbid(unsafe_code)]` and keeps `srxd` / `srx-ui` free
//! of any BLE backend dependencies.

use crate::SandboxSysError;
use serde::{Deserialize, Serialize};

/// Maximum BLE GATT ATT attribute value size enforced across OS leaves (`512 B`).
pub const PROXIMITY_GATT_ATT_MAX_BYTES: usize = 512;
/// Sharbh proximity GATT service UUID (`ADR-0018`).
pub const PROXIMITY_SERVICE_UUID: &str = "6E400001-B5A3-F393-E0A9-E50E24DCCA9E";
/// Sharbh proximity TX characteristic UUID (`ADR-0018`).
pub const PROXIMITY_TX_CHAR_UUID: &str = "6E400002-B5A3-F393-E0A9-E50E24DCCA9E";
/// Sharbh proximity RX characteristic UUID (`ADR-0018`).
pub const PROXIMITY_RX_CHAR_UUID: &str = "6E400003-B5A3-F393-E0A9-E50E24DCCA9E";

/// Host OS backend selected for the isolated proximity leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProximityOsBackend {
    LinuxBluezProfile1,
    MacOsCoreBluetoothLeaf,
    WindowsWinrtGattLeaf,
    Unsupported,
}

/// Static capability probe emitted by `srx-proximity --probe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProximityOsProbe {
    pub backend: ProximityOsBackend,
    pub max_att_bytes: usize,
    pub requires_tcc_usage_description: bool,
    pub controller_stays_powered_on_stop: bool,
    pub live_session_ready: bool,
}

/// Reports the compiled OS proximity leaf contract without initializing OS Bluetooth radios.
pub fn probe_proximity_os_leaf() -> ProximityOsProbe {
    let backend = if cfg!(target_os = "linux") {
        ProximityOsBackend::LinuxBluezProfile1
    } else if cfg!(target_os = "macos") {
        ProximityOsBackend::MacOsCoreBluetoothLeaf
    } else if cfg!(target_os = "windows") {
        ProximityOsBackend::WindowsWinrtGattLeaf
    } else {
        ProximityOsBackend::Unsupported
    };
    ProximityOsProbe {
        backend,
        max_att_bytes: PROXIMITY_GATT_ATT_MAX_BYTES,
        requires_tcc_usage_description: cfg!(target_os = "macos"),
        controller_stays_powered_on_stop: true,
        live_session_ready: false,
    }
}

/// Narrow OS leaf interface implemented by future platform Bluetooth adapters.
pub trait OsProximityLeaf: Send {
    /// Returns the maximum permitted ATT payload size in bytes (`<= 512`).
    fn max_att_bytes(&self) -> usize;
    /// Sends one bounded ATT payload (`1..=512` bytes).
    fn send_att_frame(&mut self, payload: &[u8]) -> Result<(), SandboxSysError>;
    /// Receives one bounded ATT payload if available.
    fn recv_att_frame(&mut self) -> Result<Option<Vec<u8>>, SandboxSysError>;
}

/// Fail-closed placeholder leaf enforcing ATT size bounds when no live OS session is bound.
#[derive(Debug, Default)]
pub struct FailClosedOsProximityLeaf;

impl OsProximityLeaf for FailClosedOsProximityLeaf {
    fn max_att_bytes(&self) -> usize {
        PROXIMITY_GATT_ATT_MAX_BYTES
    }

    fn send_att_frame(&mut self, payload: &[u8]) -> Result<(), SandboxSysError> {
        if payload.is_empty() || payload.len() > PROXIMITY_GATT_ATT_MAX_BYTES {
            return Err(SandboxSysError::Unsupported(format!(
                "ATT frame length {} outside 1..={PROXIMITY_GATT_ATT_MAX_BYTES}",
                payload.len()
            )));
        }
        Err(SandboxSysError::Unsupported(
            "no live OS Bluetooth session bound to proximity-os leaf".to_owned(),
        ))
    }

    fn recv_att_frame(&mut self) -> Result<Option<Vec<u8>>, SandboxSysError> {
        Err(SandboxSysError::Unsupported(
            "no live OS Bluetooth session bound to proximity-os leaf".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_reports_platform_contract_without_live_radio() {
        let probe = probe_proximity_os_leaf();
        assert_eq!(probe.max_att_bytes, PROXIMITY_GATT_ATT_MAX_BYTES);
        assert!(probe.controller_stays_powered_on_stop);
        assert!(!probe.live_session_ready);
        assert_eq!(
            probe.requires_tcc_usage_description,
            cfg!(target_os = "macos")
        );
    }

    #[test]
    fn fail_closed_leaf_validates_att_bounds_and_rejects_unbound_io() {
        let mut leaf = FailClosedOsProximityLeaf;
        assert_eq!(leaf.max_att_bytes(), 512);

        let err_empty = leaf.send_att_frame(&[]);
        assert!(
            matches!(err_empty, Err(SandboxSysError::Unsupported(ref m)) if m.contains("outside 1..=512"))
        );

        let oversized = vec![0x42u8; PROXIMITY_GATT_ATT_MAX_BYTES + 1];
        let err_big = leaf.send_att_frame(&oversized);
        assert!(
            matches!(err_big, Err(SandboxSysError::Unsupported(ref m)) if m.contains("outside 1..=512"))
        );

        let err_valid = leaf.send_att_frame(&[0x01, 0x02]);
        assert!(
            matches!(err_valid, Err(SandboxSysError::Unsupported(ref m)) if m.contains("no live OS Bluetooth session"))
        );

        assert!(matches!(
            leaf.recv_att_frame(),
            Err(SandboxSysError::Unsupported(_))
        ));
    }
}
