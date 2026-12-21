//! Typed errors for the `srx-wasm` plugin host and Codemode runtime (`specs/sandbox.md` §2.5).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum WasmError {
    #[error("sigstore signature verification failed: {0}")]
    SignatureVerificationFailed(String),
    #[error("CAS digest mismatch")]
    CasDigestMismatch,
    #[error("WASI fuel budget exhausted")]
    FuelExhausted,
    #[error("WASI linear memory limit exceeded")]
    MemoryLimitExceeded,
    #[error("guest execution timed out")]
    Timeout,
    #[error("guest trapped: {0}")]
    GuestTrap(String),
    #[error("PTC runtime is disabled")]
    PtcDisabled,
    #[error("policy denied guest call: {0}")]
    PolicyDenied(String),
    #[error("undeclared host capability: {0}")]
    UndeclaredCapability(String),
    #[error("invalid wasm module: {0}")]
    InvalidModule(String),
    #[error("plugin not found: {0}")]
    PluginNotFound(String),
}
