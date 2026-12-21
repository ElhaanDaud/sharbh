//! Normative `srx-computer` contracts from `specs/surfaces.md` Section 6.3 (`FF-108`, `FF-109`).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_kit::SurfaceError;
use srx_proto::Sha256Digest;
use thiserror::Error;

/// Maximum permitted frame capture byte budget (`8 MiB`).
pub const MAX_CAPTURE_FRAME_BYTES: u32 = 8 * 1024 * 1024;
/// Maximum allowed helper binary size read during digest pinning (`128 MiB`).
pub const MAX_HELPER_BINARY_BYTES: u64 = 128 * 1024 * 1024;

/// Modifier bitmask for [`InputEvent::KeyPress`].
pub const MOD_SHIFT: u8 = 1 << 0;
/// Control modifier bitmask for [`InputEvent::KeyPress`].
pub const MOD_CTRL: u8 = 1 << 1;
/// Alt / Option modifier bitmask for [`InputEvent::KeyPress`].
pub const MOD_ALT: u8 = 1 << 2;
/// Meta / Cmd / Win modifier bitmask for [`InputEvent::KeyPress`].
pub const MOD_META: u8 = 1 << 3;

/// Canonical virtual key codes used by [`crate::ChordGuard`].
pub const KEY_Q: u16 = 0x0051;
pub const KEY_F4: u16 = 0x0073;
pub const KEY_L: u16 = 0x004C;
pub const KEY_SPACE: u16 = 0x0020;
pub const KEY_R: u16 = 0x0052;
pub const KEY_TAB: u16 = 0x0009;
pub const KEY_ESC: u16 = 0x001B;
pub const KEY_DELETE: u16 = 0x007F;
pub const KEY_A: u16 = 0x0041;

/// Supported external mobile emulator `Interop` targets (`FF-109`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmulatorKind {
    IosSimulator,
    AndroidScrcpy,
}

impl EmulatorKind {
    /// Expected helper binary name inside [`SignedHelperManifest`].
    pub const fn expected_helper_name(self) -> &'static str {
        match self {
            Self::IosSimulator => "simctl",
            Self::AndroidScrcpy => "scrcpy",
        }
    }
}

/// Typed synthetic input event governed by [`crate::ChordGuard`] (`FF-108`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum InputEvent {
    PointerMove { x: i32, y: i32 },
    PointerClick { button: u8 },
    KeyPress { key_code: u16, mods: u8 },
}

/// Ed25519-signed emulator helper release manifest (`FF-109`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedHelperManifest {
    pub name: String,
    pub version: String,
    pub sha256: Sha256Digest,
    #[serde(with = "srx_proto::codec::fixed_bytes_64")]
    pub ed25519_sig: [u8; 64],
    pub allowlisted_origin: String,
}

/// Normative three-OS computer automation contract (`specs/surfaces.md` Section 6.3).
#[async_trait]
pub trait ComputerControl: Send + Sync {
    async fn send_input(
        &self,
        target_window_id: u64,
        event: InputEvent,
    ) -> Result<(), SurfaceError>;
    async fn capture_frame(&self, max_bytes: u32) -> Result<Vec<u8>, SurfaceError>;
    async fn launch_emulator(
        &self,
        kind: EmulatorKind,
        manifest: &SignedHelperManifest,
    ) -> Result<(), SurfaceError>;
}

/// Supported OS accessibility backend families.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OsPlatform {
    MacOsAx,
    WindowsUiAutomation,
    LinuxAtSpi,
}

impl OsPlatform {
    /// Reports the compile-target platform adapter family.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOsAx
        } else if cfg!(target_os = "windows") {
            Self::WindowsUiAutomation
        } else {
            Self::LinuxAtSpi
        }
    }
}

/// Metadata for one candidate target window inspected before input dispatch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowInfo {
    pub window_id: u64,
    pub owner_app: String,
    pub bundle_or_class_id: String,
    pub title: String,
    pub is_sharbh_window: bool,
    pub is_os_security_or_tcc_dialog: bool,
    pub is_cedar_approval_modal: bool,
}

/// Typed failure modes enforced by `srx-computer`.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ComputerError {
    #[error("computer control is disabled by default until explicit operator opt-in")]
    DisabledByDefault,
    #[error("computer control halted by hardware emergency stop")]
    EmergencyStopped,
    #[error("computer control paused while Cedar approval modal is open")]
    CedarModalPaused,
    #[error("target window {0} is not on the operator allowlist")]
    WindowNotAllowlisted(u64),
    #[error("target window {0} belongs to Sharbh and cannot receive synthetic input")]
    SharbhWindowBlocked(u64),
    #[error("target window {0} is an OS security or TCC dialog and cannot receive synthetic input")]
    OsSecurityDialogBlocked(u64),
    #[error("destructive OS chord blocked: {0}")]
    DestructiveChordBlocked(&'static str),
    #[error("Cedar policy denied computer control action: {0}")]
    PolicyDenied(String),
    #[error("frame capture budget exceeded: requested {requested} > max {max}")]
    CaptureBudgetExceeded { requested: u32, max: u32 },
    #[error("invalid emulator helper manifest: {0}")]
    InvalidHelperManifest(String),
    #[error("untrusted emulator helper origin: {0}")]
    UntrustedHelperOrigin(String),
    #[error("emulator helper manifest Ed25519 signature invalid")]
    HelperSignatureInvalid,
    #[error("emulator helper binary verification failed: {0}")]
    HelperBinaryTampered(String),
    #[error("OS accessibility platform unavailable: {0}")]
    PlatformUnavailable(String),
}

impl From<ComputerError> for SurfaceError {
    fn from(err: ComputerError) -> Self {
        SurfaceError::Platform(err.to_string())
    }
}
