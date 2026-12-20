//! Git-native `plan/` Markdown + Mermaid project management contracts.

use crate::{ContentDigest, Sha256Digest};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Immutable UUIDv7 identifier for Git-native `plan/` items (distinct from execution `TaskId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(transparent)]
pub struct PlanItemId(pub [u8; 16]);

/// Wire enums `PlanKind`, `PlanStatus`, and `PlanPriority` encode as `u8` via `serde_repr`.
/// `srx-kernel` maps lowercase TOML strings to these enums through an internal TOML DTO.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanKind {
    Epic = 1,
    Task = 2,
    Bug = 3,
    Chore = 4,
}

/// Coarse durable status stored inside `plan/` item metadata.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanStatus {
    Backlog = 0,
    Todo = 1,
    InProgress = 2,
    InReview = 3,
    Blocked = 4,
    Done = 5,
    Cancelled = 6,
}

/// Priority level stored inside `plan/` item metadata.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanPriority {
    P0 = 0,
    P1 = 1,
    P2 = 2,
    P3 = 3,
}

/// Lightweight metadata summary kept in `srxd` RAM without task body bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanItemSummary {
    pub schema_version: u16,
    pub id: PlanItemId,
    pub key: String,
    pub kind: PlanKind,
    pub title: String,
    pub git_status: PlanStatus,
    pub priority: PlanPriority,
    pub epic: Option<String>,
    pub depends_on: Vec<String>,
    pub labels: Vec<String>,
    pub frontmatter_sha256: Sha256Digest,
    pub content_blake3: ContentDigest,
}

/// Dependency edge between two resolved `plan/` items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanEdge {
    pub from: PlanItemId,
    pub to: PlanItemId,
    pub cycle_conflict: bool,
}

/// Quarantine diagnostic for malformed files, unresolved edges, or dependency cycles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanDiagnostic {
    pub key_or_path: String,
    pub code: String,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

/// Closed mutable scalar fields for `PlanOp::SetScalarField`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanScalarField {
    Title = 1,
    Status = 2,
    Priority = 3,
    Epic = 4,
    Labels = 5,
}

/// Structured mutation or proposal emitted by CLI, UI, or read-only `Plan` agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PlanOp {
    CreateTask {
        id: PlanItemId,
        key: String,
        kind: PlanKind,
        title: String,
    },
    SetScalarField {
        id: PlanItemId,
        field: PlanScalarField,
        value_json: String,
    },
    AddDep {
        id: PlanItemId,
        blocker: PlanItemId,
    },
    RemoveDep {
        id: PlanItemId,
        blocker: PlanItemId,
    },
    PatchBody {
        id: PlanItemId,
        body_diff: String,
    },
}

/// Compare-and-swap plan mutation request guarded by full-file BLAKE3 digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanMutateRequest {
    pub expected_blake3: ContentDigest,
    pub op: PlanOp,
}

/// Diagnostic payload emitted when disk frontmatter or body drifts from an active lease.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanOverlayMismatch {
    pub plan_item_id: PlanItemId,
    pub expected_frontmatter_sha256: Sha256Digest,
    pub expected_content_blake3: ContentDigest,
    pub actual_content_blake3: ContentDigest,
}

/// Derived UI badge separating durable Git status from ephemeral runtime overlay state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectivePlanBadge {
    pub id: PlanItemId,
    pub git_status: PlanStatus,
    pub live_overlay_state: Option<String>,
    pub overlay_mismatch: bool,
}
