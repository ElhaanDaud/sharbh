//! Three-state Offline FSM (`specs/compute.md` §2.5, `TC-22`).

use crate::types::{HOLD_EXIT_CODE, HoldReason};
use serde::{Deserialize, Serialize};

/// Closed network-availability states enforced by `srx-cluster`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClusterNetworkState {
    LocalFull,
    DegradedQueued,
    BlockedRequiresNetwork,
}

/// Non-blocking Offline FSM starting in `LocalFull` (`0 MB` remote processes spawned).
#[derive(Debug, Clone)]
pub struct ClusterOfflineFsm {
    state: ClusterNetworkState,
}

impl Default for ClusterOfflineFsm {
    fn default() -> Self {
        Self::new()
    }
}

impl ClusterOfflineFsm {
    pub const fn new() -> Self {
        Self {
            state: ClusterNetworkState::LocalFull,
        }
    }

    pub const fn state(&self) -> ClusterNetworkState {
        self.state
    }

    /// Attempts to authorize a remote cluster burst.
    /// Fails closed with `(HOLD_EXIT_CODE = 75, HoldReason)` when offline or not opted in.
    pub fn request_remote_burst(
        &mut self,
        network_up: bool,
        user_opt_in: bool,
    ) -> Result<(), (i32, HoldReason)> {
        if !network_up {
            self.state = ClusterNetworkState::BlockedRequiresNetwork;
            return Err((
                HOLD_EXIT_CODE,
                HoldReason::TransportLost("cluster network unavailable".to_owned()),
            ));
        }
        if !user_opt_in {
            self.state = ClusterNetworkState::BlockedRequiresNetwork;
            return Err((
                HOLD_EXIT_CODE,
                HoldReason::PlatformUnavailable("remote cluster burst requires opt-in".to_owned()),
            ));
        }
        self.state = ClusterNetworkState::DegradedQueued;
        Ok(())
    }

    /// Transitions back to `DegradedQueued` after a fresh network probe succeeds.
    pub fn restore_network_probe_ok(&mut self) {
        if self.state == ClusterNetworkState::BlockedRequiresNetwork {
            self.state = ClusterNetworkState::DegradedQueued;
        }
    }

    /// Returns to `LocalFull` when the operator selects local execution or cancels.
    pub fn select_local_or_cancel(&mut self) {
        self.state = ClusterNetworkState::LocalFull;
    }
}
