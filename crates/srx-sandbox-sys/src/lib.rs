#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Audited OS confinement, capability probe, and `pre_exec` leaf crate for `srx-sandbox`.

mod env;
mod memory;
#[cfg(feature = "pqc-compsig")]
pub mod pqc;
mod probe;
mod process;
#[cfg(feature = "proximity-os")]
pub mod proximity;
mod sbpl;

pub use env::{is_blocked_env_key, scrub_child_env};
pub use memory::{
    MappedWeightFile, apply_nocache_hint, available_memory_bytes, current_euid,
    flush_and_drop_page_cache, listener_pid_for_port, proc_pidpath, total_memory_bytes,
};
pub use probe::{
    HostRadioProbe, HostSandboxProbe, has_active_network_route_or_iface, probe_host_radio_advisory,
    probe_host_sandbox,
};
#[cfg(target_os = "linux")]
pub use probe::{has_active_non_loopback_iface, has_default_ipv4_route, has_default_ipv6_route};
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
    #[error("platform capability unavailable: {0}")]
    Unsupported(String),
}
