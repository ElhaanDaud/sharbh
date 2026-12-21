//! `ExtensionRuntime` host enforcing manifest signatures, immutable CAS FD loads,
//! capability imports, and fuel/memory limits (`specs/sandbox.md` §2.5, `FF-116`).

use crate::error::WasmError;
use crate::module::{NullHostDispatcher, ParsedWasmModule};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::OwnedIpcHandle;
use srx_wit::{
    ExtensionLimits, MAX_PUT_BLOB_BYTES, PluginManifest, SigstorePin, WitCapabilitySet,
    verify_plugin_manifest,
};
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Mutex;

/// Invocation envelope for a verified plugin (`specs/sandbox.md` §2.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionCall {
    pub extension_id: String,
    pub cas_digest: [u8; 32],
    pub export_name: String,
    pub payload: Vec<u8>,
    pub limits: ExtensionLimits,
    pub pin: SigstorePin,
}

/// Durable polyglot extension runtime trait (`specs/sandbox.md` §2.5).
pub trait ExtensionRuntime: Send + Sync {
    fn verify_and_load_cas(
        &self,
        cas_handle: OwnedIpcHandle,
        pin: &SigstorePin,
    ) -> Result<String, WasmError>;
    fn invoke(&self, call: &ExtensionCall) -> Result<Vec<u8>, WasmError>;
    fn unload(&self, extension_id: &str) -> Result<(), WasmError>;
}

struct LoadedPlugin {
    manifest: PluginManifest,
    _caps: WitCapabilitySet,
    module: ParsedWasmModule,
}

/// Standalone `srx-wasm` extension host with fail-closed verification and resource caps.
pub struct SandboxedWasmHost {
    trusted_signers: Vec<[u8; 32]>,
    pending_manifests: Mutex<BTreeMap<[u8; 32], PluginManifest>>,
    loaded: Mutex<BTreeMap<String, LoadedPlugin>>,
}

impl SandboxedWasmHost {
    /// Creates a new plugin host trusting only the supplied Ed25519 verifying keys.
    pub fn new(trusted_signers: Vec<[u8; 32]>) -> Self {
        Self {
            trusted_signers,
            pending_manifests: Mutex::new(BTreeMap::new()),
            loaded: Mutex::new(BTreeMap::new()),
        }
    }

    /// Registers a signed [`PluginManifest`] keyed by `wasm_sha256` ahead of CAS FD loading.
    pub fn register_manifest(&self, manifest: PluginManifest) -> Result<(), WasmError> {
        let mut pending = self
            .pending_manifests
            .lock()
            .map_err(|_| WasmError::GuestTrap("manifest registry lock poisoned".to_owned()))?;
        pending.insert(manifest.wasm_sha256, manifest);
        Ok(())
    }

    /// Verifies manifest signature, digest, imports, memory, and table ceilings before admitting.
    pub fn verify_and_load_manifest_and_wasm(
        &self,
        manifest: &PluginManifest,
        wasm_bytes: &[u8],
    ) -> Result<String, WasmError> {
        let caps = verify_plugin_manifest(manifest, wasm_bytes, &self.trusted_signers)
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        let module = ParsedWasmModule::parse(wasm_bytes)?;
        module.validate_against(&caps, &manifest.limits)?;

        let id = manifest.plugin_id.clone();
        let mut loaded = self
            .loaded
            .lock()
            .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
        loaded.insert(
            id.clone(),
            LoadedPlugin {
                manifest: manifest.clone(),
                _caps: caps,
                module,
            },
        );
        Ok(id)
    }

    /// Returns whether `extension_id` is currently loaded.
    pub fn is_loaded(&self, extension_id: &str) -> bool {
        self.loaded
            .lock()
            .map(|m| m.contains_key(extension_id))
            .unwrap_or(false)
    }
}

fn decode_i32_args(payload: &[u8]) -> Vec<i32> {
    if payload.is_empty() {
        return Vec::new();
    }
    if let Ok(vals) = serde_json::from_slice::<Vec<i32>>(payload) {
        return vals;
    }
    if payload.len().is_multiple_of(4) {
        return payload
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| i32::from_le_bytes(*c))
            .collect();
    }
    Vec::new()
}

impl ExtensionRuntime for SandboxedWasmHost {
    fn verify_and_load_cas(
        &self,
        cas_handle: OwnedIpcHandle,
        pin: &SigstorePin,
    ) -> Result<String, WasmError> {
        pin.validate()
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        let file = std::fs::File::from(cas_handle);
        let mut limited = file.take((MAX_PUT_BLOB_BYTES as u64) + 1);
        let mut bytes = Vec::new();
        limited
            .read_to_end(&mut bytes)
            .map_err(|e| WasmError::InvalidModule(format!("read CAS handle failed: {e}")))?;
        if bytes.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }

        let actual: [u8; 32] = Sha256::digest(&bytes).into();
        if actual != pin.expected_sha256 {
            return Err(WasmError::CasDigestMismatch);
        }

        let manifest = {
            let pending = self
                .pending_manifests
                .lock()
                .map_err(|_| WasmError::GuestTrap("manifest registry lock poisoned".to_owned()))?;
            pending.get(&actual).cloned().ok_or_else(|| {
                WasmError::SignatureVerificationFailed(
                    "no signed manifest registered for CAS digest".to_owned(),
                )
            })?
        };
        if manifest.sigstore_pin != *pin {
            return Err(WasmError::SignatureVerificationFailed(
                "sigstore pin mismatch against registered manifest".to_owned(),
            ));
        }
        self.verify_and_load_manifest_and_wasm(&manifest, &bytes)
    }

    fn invoke(&self, call: &ExtensionCall) -> Result<Vec<u8>, WasmError> {
        call.limits
            .validate()
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        if call.cas_digest != call.pin.expected_sha256 {
            return Err(WasmError::CasDigestMismatch);
        }
        let loaded = self
            .loaded
            .lock()
            .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
        let plugin = loaded
            .get(&call.extension_id)
            .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
        if plugin.manifest.wasm_sha256 != call.cas_digest {
            return Err(WasmError::CasDigestMismatch);
        }
        let effective_limits = plugin.manifest.limits.clamp(&call.limits);
        let args = decode_i32_args(&call.payload);
        let mut dispatcher = NullHostDispatcher;
        let exec = plugin.module.execute_export(
            &call.export_name,
            &args,
            &effective_limits,
            &mut dispatcher,
        )?;
        serde_json::to_vec(&serde_json::json!({
            "values": exec.values,
            "fuel_used": exec.fuel_used,
            "memory_pages": exec.memory_pages,
        }))
        .map_err(|e| WasmError::GuestTrap(format!("encode exec output failed: {e}")))
    }

    fn unload(&self, extension_id: &str) -> Result<(), WasmError> {
        let mut loaded = self
            .loaded
            .lock()
            .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
        loaded
            .remove(extension_id)
            .map(|_| ())
            .ok_or_else(|| WasmError::PluginNotFound(extension_id.to_owned()))
    }
}
