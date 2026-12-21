//! Signed emulator helper verification and runner interfaces (`FF-109`).

use crate::types::{ComputerError, EmulatorKind, MAX_HELPER_BINARY_BYTES, SignedHelperManifest};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};
use srx_proto::Sha256Digest;
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::sync::Mutex;
use subtle::ConstantTimeEq;

/// Default pinned HTTPS release origins for verified emulator helpers.
pub const DEFAULT_ALLOWLISTED_ORIGINS: &[&str] = &[
    "https://releases.sharbh.dev",
    "https://github.com/Genymobile/scrcpy/releases",
    "https://github.com/SharbhDev/sharbh/releases",
];

fn push_len_prefixed(out: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(bytes);
}

/// Builds canonical Ed25519 signing bytes for a [`SignedHelperManifest`].
pub fn canonical_helper_manifest_bytes(manifest: &SignedHelperManifest) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        13 + 4
            + manifest.name.len()
            + 4
            + manifest.version.len()
            + 32
            + 4
            + manifest.allowlisted_origin.len(),
    );
    out.extend_from_slice(b"srx.helper.v1");
    push_len_prefixed(&mut out, manifest.name.as_bytes());
    push_len_prefixed(&mut out, manifest.version.as_bytes());
    out.extend_from_slice(&manifest.sha256.0);
    push_len_prefixed(&mut out, manifest.allowlisted_origin.as_bytes());
    out
}

/// Signs a [`SignedHelperManifest`] deterministically with `signing_key`.
pub fn sign_helper_manifest(
    signing_key: &SigningKey,
    name: String,
    version: String,
    sha256: Sha256Digest,
    allowlisted_origin: String,
) -> SignedHelperManifest {
    let mut manifest = SignedHelperManifest {
        name,
        version,
        sha256,
        ed25519_sig: [0u8; 64],
        allowlisted_origin,
    };
    let msg = canonical_helper_manifest_bytes(&manifest);
    let sig = signing_key.sign(&msg);
    manifest.ed25519_sig = sig.to_bytes();
    manifest
}

fn is_valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'+')
}

fn origin_matches_allowlist(origin: &str, allowlist: &[&str]) -> bool {
    if !origin.starts_with("https://")
        || origin.contains('@')
        || origin.contains("..")
        || origin.contains('\\')
        || origin
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return false;
    }
    allowlist.iter().any(|allowed| {
        if origin == *allowed {
            return true;
        }
        origin
            .strip_prefix(allowed)
            .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Verifies helper name, version, HTTPS origin allowlist, and Ed25519 signature (`FF-109`).
pub fn verify_helper_manifest(
    kind: EmulatorKind,
    manifest: &SignedHelperManifest,
    pinned_verifying_key: &[u8; 32],
    allowlisted_origins: &[&str],
) -> Result<(), ComputerError> {
    let expected_name = kind.expected_helper_name();
    if manifest.name != expected_name {
        return Err(ComputerError::InvalidHelperManifest(format!(
            "expected helper name '{expected_name}', got '{}'",
            manifest.name
        )));
    }
    if !is_valid_version(&manifest.version) {
        return Err(ComputerError::InvalidHelperManifest(format!(
            "invalid helper version '{}'",
            manifest.version
        )));
    }
    if !origin_matches_allowlist(&manifest.allowlisted_origin, allowlisted_origins) {
        return Err(ComputerError::UntrustedHelperOrigin(
            manifest.allowlisted_origin.clone(),
        ));
    }
    let key = VerifyingKey::from_bytes(pinned_verifying_key)
        .map_err(|_| ComputerError::HelperSignatureInvalid)?;
    let sig = Signature::from_bytes(&manifest.ed25519_sig);
    let msg = canonical_helper_manifest_bytes(manifest);
    key.verify(&msg, &sig)
        .map_err(|_| ComputerError::HelperSignatureInvalid)
}

/// Verifies a helper binary beneath `root` against `expected_sha256` using constant-time equality.
pub fn verify_helper_binary_under(
    root: &ConfinedDir,
    rel_path: &str,
    expected_sha256: &Sha256Digest,
    max_bytes: u64,
) -> Result<usize, ComputerError> {
    let cap = max_bytes.min(MAX_HELPER_BINARY_BYTES);
    let bytes = NativeFs
        .read_capped_under(root, rel_path, cap)
        .map_err(|e| ComputerError::HelperBinaryTampered(e.to_string()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let actual = hasher.finalize();
    if !bool::from(actual.as_slice().ct_eq(&expected_sha256.0)) {
        return Err(ComputerError::HelperBinaryTampered(format!(
            "SHA-256 mismatch for '{rel_path}'"
        )));
    }
    Ok(bytes.len())
}

/// Runner contract invoked strictly after manifest verification passes.
pub trait EmulatorRunner: Send + Sync {
    fn launch_verified(
        &self,
        kind: EmulatorKind,
        manifest: &SignedHelperManifest,
    ) -> Result<(), ComputerError>;
}

/// Recording dry-run emulator runner for headless testing and CI self-tests.
#[derive(Default)]
pub struct DryRunEmulatorRunner {
    launches: Mutex<Vec<(EmulatorKind, String)>>,
}

impl DryRunEmulatorRunner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn recorded_launches(&self) -> Result<Vec<(EmulatorKind, String)>, ComputerError> {
        let guard = self.launches.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("launch log lock poisoned".to_owned())
        })?;
        Ok(guard.clone())
    }
}

impl EmulatorRunner for DryRunEmulatorRunner {
    fn launch_verified(
        &self,
        kind: EmulatorKind,
        manifest: &SignedHelperManifest,
    ) -> Result<(), ComputerError> {
        let mut guard = self.launches.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("launch log lock poisoned".to_owned())
        })?;
        guard.push((kind, manifest.version.clone()));
        Ok(())
    }
}

/// Local emulator runner that verifies the helper binary inside a [`ConfinedDir`] before launch.
pub struct VerifiedLocalEmulatorRunner {
    root: ConfinedDir,
    rel_path: String,
    max_bytes: u64,
}

impl VerifiedLocalEmulatorRunner {
    /// Creates a runner pinned to one confined directory and relative helper binary path.
    pub fn new(root: ConfinedDir, rel_path: String, max_bytes: u64) -> Self {
        Self {
            root,
            rel_path,
            max_bytes,
        }
    }
}

impl EmulatorRunner for VerifiedLocalEmulatorRunner {
    fn launch_verified(
        &self,
        kind: EmulatorKind,
        manifest: &SignedHelperManifest,
    ) -> Result<(), ComputerError> {
        let _len = verify_helper_binary_under(
            &self.root,
            &self.rel_path,
            &manifest.sha256,
            self.max_bytes,
        )?;
        Err(ComputerError::PlatformUnavailable(format!(
            "verified {} {} binary; live process spawn deferred to desktop host",
            kind.expected_helper_name(),
            manifest.version
        )))
    }
}
