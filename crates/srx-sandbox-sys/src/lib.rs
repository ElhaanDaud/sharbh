#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Audited OS confinement, capability probe, and `pre_exec` leaf crate for `srx-sandbox`.

mod env;
mod probe;
mod process;
mod sbpl;

pub use env::{is_blocked_env_key, scrub_child_env};
pub use probe::{HostSandboxProbe, probe_host_sandbox};
#[cfg(all(target_os = "linux", feature = "jail"))]
pub use process::apply_linux_jail_in_current_process;
pub use process::{
    ChildProcessHandle, JailPlan, spawn_confined_process, terminate_process_group,
    validate_windows_batch_args,
};
pub use sbpl::{SbplConfig, generate_sbpl_profile};

/// Error returned by `srx-sandbox-sys` confinement primitives.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SandboxSysError {
    #[error("sandbox command list is empty")]
    EmptyCommand,
    #[error("unsafe Windows batch argument rejected: {0}")]
    UnsafeBatchArgument(String),
    #[error("confined process spawn failed: {0}")]
    SpawnFailed(String),
    #[error("Linux jail setup failed: {0}")]
    JailFailed(String),
}
