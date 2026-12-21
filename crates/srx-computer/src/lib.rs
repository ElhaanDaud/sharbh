#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Default-off three-OS accessibility automation guard, `INV-GUI-10` self-click defense,
//! destructive-chord filter, and Ed25519-verified emulator interop (`FF-108`, `FF-109`).

mod backend;
mod controller;
mod emulator;
mod guard;
mod types;

pub use backend::{AccessibilityBackend, DryRunAccessibilityBackend, NativeOsAccessibilityBackend};
pub use controller::GuardedComputerController;
pub use emulator::{
    DEFAULT_ALLOWLISTED_ORIGINS, DryRunEmulatorRunner, EmulatorRunner, MAX_HELPER_ORIGIN_BYTES,
    VerifiedLocalEmulatorRunner, canonical_helper_manifest_bytes, sign_helper_manifest,
    verify_helper_binary_under, verify_helper_manifest,
};
pub use guard::{
    ChordGuard, ComputerSessionGate, MAX_ALLOWLIST_ENTRIES, MAX_GRANT_ID_BYTES,
    authorize_computer_policy, is_blocked_window,
};
pub use types::{
    ComputerControl, ComputerError, EmulatorKind, InputEvent, KEY_A, KEY_DELETE, KEY_ESC, KEY_F4,
    KEY_L, KEY_Q, KEY_R, KEY_SPACE, KEY_TAB, MAX_CAPTURE_FRAME_BYTES, MAX_HELPER_BINARY_BYTES,
    MOD_ALT, MOD_CTRL, MOD_META, MOD_SHIFT, OsPlatform, SignedHelperManifest, WindowInfo,
};
