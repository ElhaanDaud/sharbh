#![forbid(unsafe_code)]

//! Headless `wasm32`-clean compute-mesh UI state types for `srx-ui` and `Prangri` (`design/mesh.md`).
//!
//! Keeps `iroh` and all network transport dependencies out of UI crates.

use serde::{Deserialize, Serialize};
use srx_proto::{HoldReason, MeshTrustTier};

/// Compact paired peer badge rendered across desktop, TUI, web, and `Prangri` surfaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshPeerBadge {
    pub peer_short_id: String,
    pub trust_tier: MeshTrustTier,
    pub online: bool,
    pub active_device: Option<String>,
}

/// Read-only mesh status banner model driven by `srxd` RPC snapshots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshBannerState {
    pub enabled: bool,
    pub paused_until_ns: Option<i64>,
    pub hold_reason: Option<HoldReason>,
    pub peers: Vec<MeshPeerBadge>,
}

/// Headless UI intents emitted by mesh controls and preemption prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshUiIntent {
    EnableMesh,
    PauseDonor { duration_secs: u64 },
    RetryOnMesh,
    RunLocalFallback,
    CancelHold,
}
