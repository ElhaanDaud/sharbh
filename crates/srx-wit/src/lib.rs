#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Typed `WASI 0.3` WIT contracts, signed plugin manifests, capability sets,
//! and Codemode IPC schemas (`FF-039`, `FF-116`).

pub mod capability;
pub mod codemode;
pub mod error;
pub mod manifest;
pub mod v2;

/// Embedded normative WIT package definition (`sharbh:core@1.0.0`).
pub const SHARBH_CORE_WIT: &str = include_str!("../wit/sharbh-core.wit");

/// Embedded modular `sharbh:core@2.0.0` WIT package definition (`FF-172`, `ADR-0015`).
pub const SHARBH_CORE_V2_WIT: &str = include_str!("../wit/sharbh-core-v2.wit");

pub use capability::{
    MAX_CAPABILITIES_PER_PLUGIN, MAX_INTERFACE_ID_BYTES, MAX_PUT_BLOB_BYTES, WitCapability,
    WitCapabilitySet, WitInterfaceId, validate_blob_size,
};
pub use codemode::{
    CodemodeIpcRequest, CodemodeIpcResponse, CodemodePlan, CodemodeStep, CodemodeToolCall,
    HARD_MAX_PTC_HEAP_BYTES, HARD_MAX_PTC_HOST_CALLS, HARD_MAX_PTC_STEPS,
    HARD_MAX_PTC_WALL_TIMEOUT_MS, MAX_CODEMODE_PAYLOAD_BYTES, MAX_CODEMODE_STEPS, PtcLimits,
    PtcOutcome,
};
pub use error::WitError;
pub use manifest::{
    DEFAULT_FUEL_BUDGET, DEFAULT_MAX_LINEAR_MEMORY_BYTES, DEFAULT_MAX_TABLE_ELEMENTS,
    DEFAULT_WALL_TIMEOUT_MS, ExtensionLimits, HARD_MAX_FUEL_BUDGET, HARD_MAX_LINEAR_MEMORY_BYTES,
    HARD_MAX_TABLE_ELEMENTS, HARD_MAX_WALL_TIMEOUT_MS, MAX_SIGSTORE_FIELD_BYTES, PluginManifest,
    SigstorePin, manifest_signing_digest, sign_plugin_manifest, verify_plugin_manifest,
};
pub use v2::{
    MAX_CAS_HANDLE_BYTES, OpaqueCasHandle, WasiPluginWorldKind, WitPolicyGateVerdict,
    validate_wasi_capability_proof,
};
