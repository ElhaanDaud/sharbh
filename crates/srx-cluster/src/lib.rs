#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardened `K8sJobTarget` scheduler, exact SPIFFE pinning, tenant cache partitioning,
//! 3-state Offline FSM, and fenced `ClusterEventBus` (`FF-114`, zero `kube`/`async-nats`/`spiffe`).

pub mod bus;
pub mod cache;
pub mod fsm;
pub mod k8s;
pub mod spiffe;
pub mod types;

pub use bus::FencedEventBus;
pub use cache::{CACHE_OWNER_MARKER, CachePartitionKey, TenantCacheStore, TenantId};
pub use fsm::{ClusterNetworkState, ClusterOfflineFsm};
pub use k8s::{
    ALLOWED_WASI_RUNTIME_CLASSES, HardenedK8sManifest, K8sJobSpec, K8sJobTarget,
    MAX_JOB_DEADLINE_SECONDS, MAX_WASI_BURST_FUEL_BUDGET, MAX_WASI_BURST_MEMORY_BYTES,
    WasiPluginBurstSpec,
};
pub use spiffe::{MAX_SPIFFE_ID_BYTES, SpiffeId, SpiffePinRegistry, SpiffePrincipal};
pub use srx_telemetry::TelemetrySink;
pub use types::{BusEnvelope, ClusterEventBus, HOLD_EXIT_CODE, HoldReason, Principal, PrincipalId};
