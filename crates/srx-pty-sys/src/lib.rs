#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Clean-room OS PTY, `flock` socket claim, and process-group supervision leaf crate.

mod batch;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use batch::validate_windows_batch_args;
use std::collections::BTreeMap;
#[cfg(unix)]
pub use unix::{
    MAX_MACOS_SUN_PATH_BYTES, PtyPair, SocketClaimGuard, SpawnedPty, claim_socket_lock,
    foreground_pgid, format_socket_path, instant_cancel_200ms, is_echo_enabled,
    open_pipe_log_nofollow, open_pty, resize_pty, spawn_pty, terminate_group,
};
#[cfg(windows)]
pub use windows::{
    SpawnedPty, create_conpty_handle, create_nested_kill_on_close_job, format_socket_path,
    spawn_pty,
};

/// Parameters to launch one interactive PTY child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnPtyRequest {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: BTreeMap<String, String>,
    pub cols: u16,
    pub rows: u16,
    pub cell_width_px: u16,
    pub cell_height_px: u16,
}

/// Error returned by `srx-pty-sys` OS primitives.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PtySysError {
    #[error("unsafe Windows batch argument rejected: {0}")]
    UnsafeBatchArgument(String),
    #[error("socket claim lock already held: {0}")]
    SocketClaimHeld(String),
    #[error("socket path exceeds OS limit: {0}")]
    SocketPathTooLong(String),
    #[error("symlink or non-regular file rejected: {0}")]
    SymlinkRejected(String),
    #[error("PTY system error: {0}")]
    Io(String),
}
