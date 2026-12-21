#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Single-writer SQLite WAL storage adapters for `srx-kernel.db` and `srx-audit.db`.

mod audit_db;
mod ddl;
mod kernel_db;
mod outbox;

pub use audit_db::{AuditStore, MAX_RECENT_AUDIT_EVENTS};
pub use ddl::{
    AUDIT_V1_DDL, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V1_USER_VERSION, KERNEL_V2_DDL,
    KERNEL_V2_SINGLE_HEAVY_GPU_INDEX_DDL,
};
pub use kernel_db::{HYPERPLAN_CAS_PIN_TTL_NS, KernelStore, PlanExecLinkRecord, ResourceGrantRow};
pub use outbox::SqliteOutboxRelay;
pub use srx_proto::{
    ComputeReceiptDto as ComputeReceiptRow, RouteDecisionDto as RouteDecisionEvent,
};
