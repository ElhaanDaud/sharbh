# Normative Specification: Compute, Cluster Burst, and Telemetry

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Phase:** /egm-draft (Normative Specification)
* **Standard:** ASD-STE100 Issue 9
* **Owned Crates:** `srx-remote`, `srx-cluster`, `srx-telemetry`
* **Frozen ADRs:** [ADR-0006 (`transport.md`)](../adr/transport.md), [ADR-0007 (`sandbox.md`)](../adr/sandbox.md)
* **Cross-References:** [Compute Feature Spec](../features/compute.md) | [Defaults](../features/defaults.md) | [Security](../features/security.md) | [Workloads](../features/workloads.md) | [Feature Matrix](../features/matrix.md) | [Sharbh Brief](../design/sharbh.md) | [Landscape Matrix](../design/landscape.md) | [Trinity Dossier](../design/trinity/README.md) | [`kagent`](../design/kagent/README.md) | [`kube-rs`](../design/kube-rs/README.md) | [`async-nats`](../design/async-nats/README.md) | [`spiffe-spire`](../design/spiffe-spire/README.md) | [`opentelemetry-genai`](../design/opentelemetry-genai/README.md) | [`duckdb`](../design/duckdb/README.md) | [`cedar-policy`](../design/cedar-policy/README.md) | [`opa`](../design/opa/README.md) | [`sigstore`](../design/sigstore/README.md) | [`dolt-doltgresql`](../design/dolt-doltgresql/README.md) | [`neon`](../design/neon/README.md) | [`argo-workflows-tekton`](../design/argo-workflows-tekton/README.md) | [`wasmcloud`](../design/wasmcloud/README.md) | [Workspace Rules](../AGENTS.md)

This document defines the normative contracts for `srx-remote`, `srx-cluster`, and `srx-telemetry`. All three crates follow Rust Edition `2024`, Cargo resolver `3`, stable `1.100.x`, and rolling MSRV `1.92.0+`. Sharbh keeps core code under `MIT` and allows only allowlisted Cargo licenses per [AGENTS.md](../AGENTS.md). No code, prompts, or schemas come from `trinity/`, `mycelium/`, `yantra/`, or `omo`.

---

## 1. Architecture and Boundaries

Sharbh runs local-first on a 16 GB laptop without Docker, Kubernetes, `NATS`, or `SPIRE`. Heavy multi-arch work routes through `srx-remote` (`srx compute`). Cluster burst runs strictly through lazy `srx-cluster`. All execution receipts and span buckets flow into `srx-telemetry` and `srx-audit.db`.

### 1.1 Crate Responsibilities and Footprint Budgets

| Crate | Binary / Role | Idle RSS Budget | Startup Trigger | Primary Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| `srx-remote` | `srx compute` library and worker | `0 MB` idle (lazy) | Operator command or routed DAG step | Route workloads across 5 target kinds, manage pools, stream artifacts, and emit receipts. |
| `srx-cluster` | Optional lazy worker binary | Under `50 MB` idle (never spawned offline) | Explicit `k8s` target or cluster burst | Implement 9 local-default traits over CNCF backends and export read-only `kagent` CRDs. |
| `srx-telemetry` | Adapter library and query worker | Under `20 MB` query worker | Span emit or `srx diag` query | Write rotating local JSONL, run embedded `duckdb` queries, and send opt-in `OTLP`. |

### 1.2 Three-Tier Compute and Telemetry Topology

```mermaid
flowchart TD
    Caller["srxd or srx compute CLI"] --> Resolver["Route Resolver (Tighten-Only Precedence)"]
    Resolver --> Local["Local Target (srx-sandbox, Zero-Config Default)"]
    Resolver --> Remote["srx-remote (SSH, TTL Cloud VMs, Eval Runners)"]
    Resolver --> Cluster["Lazy srx-cluster (Never Spawned Offline)"]
    Remote --> Opener["Isolated SSH or OS-Keyring Opener"]
    Opener --> Worker["Data Worker (Zero Agent Socket, Zero API Keys)"]
    Cluster --> Traits["9 Local-Default Traits (Opaque IDs)"]
    Traits --> Cncf["Optional kube-rs, async-nats, SPIFFE, Argo, Tekton"]
    Local --> Ledger["srx-audit.db Compute Receipts and Cache Ledger"]
    Worker --> Ledger
    Cluster --> Ledger
    Ledger --> Telemetry["srx-telemetry (JSONL, duckdb, Opt-In OTLP)"]
```

### 1.3 Compile-Time Crate Wall

Core crates never depend on Kubernetes, message-bus, or cluster-identity stacks. CI runs `cargo tree --no-default-features` and `cargo tree --all-features` on `srxd`, `srx-kernel`, `srx-proto`, and `srx-vcs`.

```mermaid
flowchart LR
    Core["Core Crates (srxd, srx-kernel, srx-proto, srx-vcs)"] --> Wall["CI cargo tree Crate Wall"]
    Wall -->|"Forbidden"| Blocked["kube, k8s-openapi, async-nats, spiffe, openssl-sys"]
    ClusterBin["srx-cluster Binary (Optional Feature Gate)"] --> Allowed["kube-rs, async-nats, spiffe, rustls"]
    Core -->|"UDS RPC + Opaque IDs"| ClusterBin
```

### 1.4 Scope Exclusions

* `srx-remote` does not replace `srx-llm` inference routing or VRAM leases (see [Compute Feature Spec](../features/compute.md)).
* `srx-remote` does not perform silent architecture emulation via Rosetta, QEMU, or cross-OS containers.
* `srx-cluster` does not act as a writable GitOps source of truth; `.srx/` and Git remain authoritative.
* `srx-telemetry` does not capture prompts, tool arguments, or completion text by default.
* `srx-telemetry` does not enable `duckdb` feature `httpfs`; all remote fetches use `rustls` through the host egress proxy.

---

## 2. Normative Rust Traits and Data Types

All public crate types use `#[deny(unsafe_code)]`, `#[serde(deny_unknown_fields)]` on external config inputs, and opaque ID newtypes. Core traits contain zero `PathBuf`, `kube`, `k8s-openapi`, `async-nats`, or `spiffe` types.

### 2.1 `srx-remote` Core Types

```rust
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct TargetId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PoolId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LegId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LeaseId(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkloadClass {
    Build,
    Container,
    Test,
    Eval,
    Gpu,
    Dev,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    LinuxArm64,
    LinuxAmd64,
    DarwinArm64,
    WindowsAmd64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetKind {
    Local,
    Ssh,
    CloudVm,
    K8s,
    EvalRunner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CloudProvider {
    Ec2,
    Gce,
    Azure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfigLayer {
    LocalDefault,
    CommittedHead,
    UserGlobal,
    UserProject,
    SessionBind,
    Environment,
    CliFlag,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeRequest {
    pub request_id: String,
    pub idempotency_key: String,
    pub class: WorkloadClass,
    pub platforms: Vec<Platform>,
    pub selector: Option<String>,
    pub command: Vec<String>,
    pub workdir_digest: [u8; 32],
    pub transfer_caps: TransferCaps,
    pub wall_timeout: Duration,
    pub max_cost_usd_micros: Option<u64>,
    pub cache_namespace: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferCaps {
    pub max_upload_mib: u32,
    pub max_download_mib: u32,
    pub max_single_file_mib: u32,
    pub max_archive_entries: u32,
    pub max_path_depth: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatrixLeg {
    pub leg_id: LegId,
    pub parent_request_id: String,
    pub platform: Platform,
    pub resolved_target: TargetId,
    pub pool_id: Option<PoolId>,
    pub slot_index: Option<u16>,
    pub resolved_from: ConfigLayer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendCap {
    pub provider: CloudProvider,
    pub price_catalog_date: String,
    pub hourly_rate_usd_micros: u64,
    pub worst_case_total_usd_micros: u64,
    pub max_ttl: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitDisposition {
    Succeeded,
    WorkloadFailed { exit_code: i32 },
    AvailabilityHold { code: i32, reason: HoldReason },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldReason {
    TransportLost,
    FetchExpired,
    PoolSaturated,
    PlatformUnavailable,
    HostKeyMismatch,
    SpendCapHeld,
    QuotaExhausted,
    CloudProvisionTimeout,
    TransferCapExceeded,
    PolicyDenied,
}

impl ExitDisposition {
    /// Exit code 75 matches EX_TEMPFAIL for availability holds.
    pub const HOLD_EXIT_CODE: i32 = 75;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeReceipt {
    pub request_id: String,
    pub leg_id: LegId,
    pub target_id: TargetId,
    pub target_kind: TargetKind,
    pub platform: Platform,
    pub input_digest: [u8; 32],
    pub output_digest: Option<[u8; 32]>,
    pub disposition: ExitDisposition,
    pub cost_usd_micros: u64,
    pub duration_ms: u64,
    pub spans: SpanBucketTotals,
    pub cache_entries_touched: Vec<String>,
    pub stdout_bytes: u64,
    pub stderr_bytes: u64,
    pub prev_row_hash: [u8; 32],
}
```

### 2.2 `srx-remote` Route, Opener, and Cache Traits

```rust
use std::future::Future;

pub trait RouteResolver: Send + Sync {
    /// Splits multi-arch requests into independent native legs.
    /// Returns AvailabilityHold(PlatformUnavailable) when no native target exists.
    fn resolve(&self, req: &ComputeRequest) -> Result<Vec<MatrixLeg>, HoldReason>;
}

pub trait ConnectionOpener: Send + Sync {
    /// Opens a pinned private socket inside the isolated opener process.
    /// Implementations drop SSH_AUTH_SOCK handles before worker launch.
    fn open_session(
        &self,
        target: &TargetId,
        expected_fingerprint_sha256: &[u8; 32],
    ) -> impl Future<Output = Result<OpaqueSocketHandle, HoldReason>> + Send;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpaqueSocketHandle {
    pub handle_id: String,
    pub target_id: TargetId,
    pub expires_at_unix_ms: u64,
}

pub trait CacheLedger: Send + Sync {
    /// Records Sharbh-owned cache items for one target.
    fn record_entry(&self, target: &TargetId, key: &str, bytes: u64) -> Result<(), String>;

    /// Deletes only entries listed under Sharbh ownership on that target.
    fn prune_target(&self, target: &TargetId, max_bytes: u64) -> Result<u64, HoldReason>;
}

pub trait CloudReaper: Send + Sync {
    /// Reconciles expired or orphaned TTL cloud VMs for one provider.
    fn reap_expired(&self, provider: CloudProvider) -> impl Future<Output = Result<u32, HoldReason>> + Send;
}
```

### 2.3 `srx-cluster` Nine Local-Default Traits

Every trait below lives in a zero-K8s interface module. Opaque string IDs replace filesystem paths and Kubernetes objects.

```rust
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PrincipalId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SandboxId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChannelId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RunId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PolicyDecisionId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DigestId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BranchId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxDescriptor {
    pub os: String,
    pub arch: String,
    pub requires_gpu: bool,
    pub requires_metal_or_xcode: bool,
    pub max_memory_mib: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyVerdict {
    pub decision_id: PolicyDecisionId,
    pub cedar_allow: bool,
    pub cedar_forbid: bool,
    pub opa_allow: bool,
    pub require_approval: bool,
}

impl PolicyVerdict {
    /// Deny-wins composition preserves Cedar forbid invariants.
    pub fn effective_allow(&self) -> bool {
        self.cedar_allow && !self.cedar_forbid && self.opa_allow && !self.require_approval
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusEnvelope {
    pub idempotency_key: String,
    pub fence_token: u64,
    pub topic: String,
    pub payload_digest: [u8; 32],
    pub payload_bytes: Vec<u8>,
}

/// 1. Local peer credentials and tokens; SPIFFE SVID in cluster.
pub trait Principal: Send + Sync {
    fn identity(&self) -> &PrincipalId;
    fn verify_peer(&self, peer: &PrincipalId, token_digest: &[u8; 32]) -> Result<(), HoldReason>;
}

/// 2. Capability-checked sandbox; fails closed on platform mismatch.
pub trait SandboxProvider: Send + Sync {
    fn supports(&self, desc: &SandboxDescriptor) -> bool;
    fn allocate(&self, desc: &SandboxDescriptor) -> Result<SandboxId, HoldReason>;
    fn release(&self, id: &SandboxId) -> Result<(), HoldReason>;
}

/// 3. Ordered FD-passing local UDS IPC.
pub trait LocalIpcTransport: Send + Sync {
    fn send_frame(&self, ch: &ChannelId, frame: &[u8], fd_slot: Option<u32>) -> Result<(), HoldReason>;
    fn recv_frame(&self, ch: &ChannelId) -> Result<(Vec<u8>, Option<u32>), HoldReason>;
}

/// 4. Local in-process queue or async-nats JetStream with fencing.
pub trait ClusterEventBus: Send + Sync {
    fn publish(&self, env: &BusEnvelope) -> Result<u64, HoldReason>;
    fn ack(&self, topic: &str, seq: u64, fence_token: u64) -> Result<(), HoldReason>;
}

/// 5. SQLite WAL DAG locally; Argo or Tekton remotely.
pub trait WorkflowRunner: Send + Sync {
    fn submit(&self, dag_digest: &DigestId, params: &BTreeMap<String, String>) -> Result<RunId, HoldReason>;
    fn cancel(&self, run: &RunId) -> Result<(), HoldReason>;
    fn state(&self, run: &RunId) -> Result<String, HoldReason>;
}

/// 6. In-process cedar-policy locally; optional deny-wins OPA overlay.
pub trait PolicyEngine: Send + Sync {
    fn evaluate(&self, principal: &PrincipalId, action: &str, resource: &str) -> Result<PolicyVerdict, HoldReason>;
}

/// 7. Offline Ed25519 and sigstore bundles; opt-in keyless Fulcio/Rekor/TUF.
pub trait ArtifactSigner: Send + Sync {
    fn sign_digest(&self, digest: &DigestId) -> Result<Vec<u8>, HoldReason>;
    fn verify_bundle(&self, digest: &DigestId, bundle: &[u8]) -> Result<bool, HoldReason>;
}

/// 8. SQLite snapshot, Dolt/DoltgreSQL, or Neon.
pub trait DbBranchProvider: Send + Sync {
    fn create_branch(&self, base: &BranchId, name: &str) -> Result<BranchId, HoldReason>;
    fn delete_branch(&self, branch: &BranchId) -> Result<(), HoldReason>;
}

/// 9. Rotating local JSONL plus duckdb; opt-in OTLP.
pub trait TelemetrySink: Send + Sync {
    fn emit(&self, event: &AdeSpanEvent) -> Result<(), String>;
    fn dropped_spans_total(&self) -> u64;
}
```

### 2.4 `srx-telemetry` Event and Span Bucket Types

```rust
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpanBucket {
    Llm,
    RemoteCompute,
    Queue,
    HumanWait,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpanBucketTotals {
    pub llm_ms: u64,
    pub remote_compute_ms: u64,
    pub queue_ms: u64,
    pub human_wait_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdeSpanEvent {
    pub schema_version: u16,
    pub trace_id: [u8; 16],
    pub span_id: [u8; 8],
    pub parent_span_id: Option<[u8; 8]>,
    pub bucket: SpanBucket,
    pub operation_name: String,
    pub provider_name: Option<String>,
    pub request_model: Option<String>,
    pub response_model: Option<String>,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub start_unix_ns: u64,
    pub end_unix_ns: u64,
    pub target_id: Option<String>,
    pub platform: Option<String>,
    pub policy_applied: bool,
    pub error_type: Option<String>,
    pub attrs: BTreeMap<String, String>,
}
```

### 2.5 `srx-cluster` Offline State Machine

`srx-cluster` never blocks offline local work. It tracks network availability with three closed states.

```mermaid
flowchart LR
    LocalFull["Local-Full (Offline, 0 MB srx-cluster)"] -->|"Network Up + User Opt-In"| Degraded["Degraded-Queued (Buffered OTLP, Queued Bursts)"]
    Degraded -->|"Cluster Healthy + Valid Auth"| LocalFull
    Degraded -->|"Burst Requires Remote Target"| Blocked["Blocked-Requires-Network (Typed Hold Exit 75)"]
    LocalFull -->|"Explicit K8s or Cloud Action Offline"| Blocked
    Blocked -->|"Operator Selects Local or Cancels"| LocalFull
    Blocked -->|"Network Restored + Fresh Probe"| Degraded
```

| State | Allowed Work | Forbidden Work | Exit Code on Denied Step |
| :--- | :--- | :--- | :--- |
| `Local-Full` | All 9 local traits, local `srx compute`, JSONL, `duckdb`, offline Ed25519 | Live `k8s`, cloud VM launch, keyless `sigstore`, remote `OTLP` | `75` (`HoldReason::PlatformUnavailable`) |
| `Degraded-Queued` | Local traits plus bounded OTLP ring buffer and queued burst intents | Unconfirmed paid launches, stale `OPA` beyond cached TTL | `75` (`HoldReason::TransportLost`) |
| `Blocked-Requires-Network` | Status reads, queue cancel, local reroute, diagnostic export | Remote execution until probe passes or operator cancels | `75` (`HoldReason::TransportLost`) |

---

## 3. Wire, Storage, and Configuration Contracts

### 3.1 Precedence Order and Tighten-Only Rules

`RouteResolver` evaluates seven layers from lowest to highest priority. Higher layers may only tighten limits from lower layers.

```mermaid
flowchart LR
    L1["1. local (Built-In Default)"] --> L2["2. Committed Git HEAD (.srx/compute.toml)"]
    L2 --> L3["3. User Global (0600 ~/.config/srx/compute.toml)"]
    L3 --> L4["4. User Project (0600 Override)"]
    L4 --> L5["5. Session Bind"]
    L5 --> L6["6. Environment"]
    L6 --> L7["7. CLI Flag"]
```

| Rule | Committed `HEAD` (`.srx/compute.toml`) | User Config (`0600`) | CLI / Env / Session |
| :--- | :--- | :--- | :--- |
| Shared targets | Allowed when committed at `HEAD` | Allowed | Select existing target ID only |
| Personal `@targets` | Rejected | Allowed (`0600` required) | Select existing `@target` only |
| Spend cap / TTL | May lower cap or TTL | Sets personal ceiling | May lower only |
| Host-key pin | Required for `ssh` | Required for `ssh` | Cannot disable pin check |
| Agent forwarding | Forbidden | Forbidden | Forbidden |
| Dirty working tree | Ignored and rejected with warning | Not applicable | Not applicable |

### 3.2 Committed-HEAD and Personal `@targets` TOML Schema

```toml
# Committed at Git HEAD: .srx/compute.toml (shared repo policy, tighten-only)
schema_version = 1

[defaults]
fallback = "local"
allow_emulation = false
require_pinned_host_keys = true

[routes]
build = "local"
container = "local"
test = "local"
eval = "local"
gpu = "local"
dev = "local"

[transfer_caps]
max_upload_mib = 256
max_download_mib = 512
max_single_file_mib = 128
max_archive_entries = 50000
max_path_depth = 32
```

```toml
# Owner-only (mode 0600): ~/.config/srx/compute.toml
schema_version = 1

[targets."@arm-box"]
kind = "ssh"
host = "arm-build.internal"
port = 22
user = "builder"
platform = "linux/arm64"
classes = ["build", "container", "test"]
host_key_sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
slots = 4
cache_root = "/var/cache/srx-compute"
auth_source = "os-keyring" # "os-keyring" or "ssh-auth-sock-opener"

[targets."@amd-ec2"]
kind = "cloud_vm"
provider = "ec2"
region = "us-west-2"
instance_type = "c7i.4xlarge"
platform = "linux/amd64"
classes = ["build", "container", "test", "eval"]
slots = 2
price_catalog_date = "2026-12-01"
hourly_rate_usd_micros = 680000
max_ttl_secs = 3600
max_run_usd_micros = 1000000

[pools."@dual"]
members = ["@arm-box", "@amd-ec2"]
affinity = "sticky-workspace-slot"
spillover = true
backoff_base_ms = 250
backoff_max_ms = 15000
jitter = "full"
```

### 3.3 Pool Spillover and Matrix Leg Algorithm

1. Split `req.platforms` into one `MatrixLeg` per requested platform.
2. Filter pool members to exact native `Platform` and `WorkloadClass` match.
3. Refuse silent emulation; emit `HoldReason::PlatformUnavailable` if no member matches.
4. Compute deterministic affinity slot from `(workdir_digest, cache_namespace, platform)`.
5. Assign the preferred healthy slot if free capacity exists.
6. Spill over to the next healthy native member when the preferred slot is full.
7. Apply full-jitter exponential backoff between `backoff_base_ms` and `backoff_max_ms` during transient saturation.
8. Return `HoldReason::PoolSaturated` (`exit 75`) after retry deadline expiry.

### 3.4 Isolated SSH Opener and Worker Protocol

1. `srx-remote` spawns a short-lived opener with `SSH_AUTH_SOCK` or OS-keyring access.
2. The opener checks `host_key_sha256` against the server public key in constant time.
3. On mismatch, the opener aborts with `HoldReason::HostKeyMismatch` and logs an audit event.
4. On match, the opener creates a private `0600` control socket inside a `0700` runtime directory.
5. The opener closes its agent connection and exits before the data worker launches.
6. The data worker receives only the private control socket descriptor and an empty secret environment.
7. Verify zero `SSH_AUTH_SOCK`, zero agent forwarding flags, and zero host API keys exist inside worker env.

### 3.5 CLI Surface Contract (`srx compute`)

| Command | Offline Safe | Behavior |
| :--- | :--- | :--- |
| `srx compute status` | Yes | Print resolved routes, slot states, active leases, and offline state. |
| `srx compute probe <target>` | No | Validate pinned host key, native platform, free disk, and cache marker. |
| `srx compute up <target>` | No | Provision TTL and spend-capped cloud VM with owner lease tags. |
| `srx compute down <target>` | No | Terminate target VM and reconcile lease ledger entry. |
| `srx compute connect <target>` | No | Open pinned control socket through the isolated opener. |
| `srx compute disconnect <target>` | Yes | Close private control socket and remove runtime directory. |
| `srx compute run --class <c> --platform <p> -- <cmd>` | Only on `local` | Execute workload, stream output to disk, and emit `ComputeReceipt`. |
| `srx compute reap` | No | Invoke `CloudReaper` to terminate orphaned expired VMs. |
| `srx compute cache prune --target <t> --max-bytes <n>` | No | Delete only Sharbh-owned ledger entries on target `t`. |

### 3.6 `srx-audit.db` Compute Receipts and Cache Ledger Tables

The single audit-writer task in `srxd` writes these append-only tables. It attaches `BEFORE UPDATE` and `BEFORE DELETE` abort triggers to `compute_receipts`.

```sql
CREATE TABLE compute_receipts (
    seq               INTEGER PRIMARY KEY AUTOINCREMENT,
    request_id        TEXT NOT NULL,
    leg_id            TEXT NOT NULL UNIQUE,
    idempotency_key   TEXT NOT NULL,
    target_id         TEXT NOT NULL,
    target_kind       TEXT NOT NULL,
    platform          TEXT NOT NULL,
    workload_class    TEXT NOT NULL,
    input_digest      BLOB NOT NULL,
    output_digest     BLOB,
    disposition       TEXT NOT NULL,
    exit_code         INTEGER NOT NULL,
    hold_reason       TEXT,
    cost_usd_micros   INTEGER NOT NULL,
    duration_ms       INTEGER NOT NULL,
    llm_ms            INTEGER NOT NULL,
    remote_compute_ms INTEGER NOT NULL,
    queue_ms          INTEGER NOT NULL,
    human_wait_ms     INTEGER NOT NULL,
    stdout_bytes      INTEGER NOT NULL,
    stderr_bytes      INTEGER NOT NULL,
    created_unix_ms   INTEGER NOT NULL,
    prev_row_hash     BLOB NOT NULL,
    row_hash          BLOB NOT NULL
);

CREATE TABLE cache_ledger (
    target_id         TEXT NOT NULL,
    cache_key         TEXT NOT NULL,
    owner_marker      TEXT NOT NULL CHECK (owner_marker = 'srx-compute-v1'),
    bytes             INTEGER NOT NULL,
    last_used_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (target_id, cache_key)
);

CREATE TABLE cloud_leases (
    lease_id          TEXT PRIMARY KEY,
    provider          TEXT NOT NULL,
    instance_id       TEXT NOT NULL,
    region            TEXT NOT NULL,
    started_unix_ms   INTEGER NOT NULL,
    expires_unix_ms   INTEGER NOT NULL,
    spend_cap_micros  INTEGER NOT NULL,
    state             TEXT NOT NULL CHECK (state IN ('active', 'reaping', 'terminated'))
);
```

### 3.7 One-Way `.srx/` to `kagent` CRD Export

`srx-cluster` compiles `.srx/` plus committed Git `HEAD` one-way into read-only `kagent` CRD YAML files.

* Include `metadata.annotations["srx.dev/source-commit"]` and `metadata.annotations["srx.dev/read-only"] = "true"`.
* Embed pinned tool digests, `Cedar` deny-wins policy hashes, and offline `sigstore` bundle digests.
* Reject any cluster-side write back into `.srx/` or Git history.
* Include no bearer secrets, SSH keys, or personal `@targets` inside exported manifests.

### 3.8 `srx-telemetry` Storage, `duckdb`, and `semconv-genai-dev` Mapping

#### Local Rotating JSONL and Backpressure

* Write JSONL records to `${XDG_STATE_HOME}/srx/telemetry/spans-<YYYYMMDD>-<seq>.jsonl`.
* Rotate at `32 MiB` per file and retain at most `8` files (`256 MiB` hard cap).
* Use a bounded non-blocking channel (`4096` events). Drop new spans on overflow and increment `dropped_spans_total`.
* Surface `dropped_spans_total` in `srx diag top` and `srx compute status`.

#### Embedded `duckdb` Query Isolation

* Query rotated JSONL or Parquet files read-only inside an isolated query worker (`srx-telemetry`).
* Do not link `bundled` `duckdb` inside `srxd`. Prefer verified system or prebuilt `libduckdb`; gate `bundled` behind an opt-in Cargo feature.
* Disable `httpfs` unconditionally so C++ OpenSSL linkage does not collide with `rustls`.

#### Opt-In `OTLP` Mapping (`semconv-genai-dev`)

`opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants. Only `srx-telemetry` maps `AdeSpanEvent` fields to explicit string `KeyValue` pairs pinned to `semconv-genai-dev` (`v1.42.0`, June 2026).

| `AdeSpanEvent` Field | `semconv-genai-dev` Attribute Key | Default Export |
| :--- | :--- | :--- |
| `operation_name` | `gen_ai.operation.name` | Exported when OTLP opted in |
| `provider_name` | `gen_ai.provider.name` | Exported when OTLP opted in |
| `request_model` | `gen_ai.request.model` | Exported when OTLP opted in |
| `response_model` | `gen_ai.response.model` | Exported when OTLP opted in |
| `input_tokens` | `gen_ai.usage.input_tokens` | Exported when OTLP opted in |
| `output_tokens` | `gen_ai.usage.output_tokens` | Exported when OTLP opted in |
| `bucket` | `srx.span.bucket` (`llm`, `remote_compute`, `queue`, `human_wait`) | Exported when OTLP opted in |
| `target_id` | `srx.compute.target_id` | Exported (opaque ID only) |
| `platform` | `srx.compute.platform` | Exported when OTLP opted in |
| `policy_applied` | `ade.policy_applied` (`true` at authenticated hop only) | Stripped and set at trust edge |
| `error_type` | `error.type` | Exported when OTLP opted in |
| Prompt / completion text | Omitted by default | OFF (requires explicit consent) |

`srx-telemetry` ignores ambient `OTEL_EXPORTER_OTLP_*` environment variables unless user config sets `telemetry.otlp.enabled = true`.

---

## 4. Security, Privacy, and Failure Invariants

| ID | Invariant | Enforcement Mechanism | Failure Response |
| :--- | :--- | :--- | :--- |
| `CMP-01` | Zero silent cloud spend | Built-in default routes every class to `local`; cloud VMs need explicit `hourly_rate_usd_micros`, `max_ttl`, and `max_run_usd_micros`. | Fail closed with `HoldReason::SpendCapHeld` (`exit 75`). |
| `CMP-02` | Zero silent emulation | `RouteResolver` matches exact `Platform` values (`linux/arm64`, `linux/amd64`, `darwin/arm64`, `windows/amd64`). | Fail closed with `HoldReason::PlatformUnavailable` (`exit 75`). |
| `CMP-03` | Committed-HEAD repo policy | Load `.srx/compute.toml` strictly from Git `HEAD` object database; ignore index and working tree edits. | Reject dirty policy overrides and log warning in `srx-audit.db`. |
| `CMP-04` | Owner-only personal config | Check Unix mode equals `0600`, owner UID matches caller, and path contains no symlinks. | Refuse load and print exact mode violation. |
| `CMP-05` | Tighten-only precedence | Project and lower-trust layers can only lower caps, TTLs, and target allowlists. | Reject any widening field with `HoldReason::PolicyDenied`. |
| `CMP-06` | Zero agent forwarding to workers | Isolated opener consumes `SSH_AUTH_SOCK` or OS keyring and exits before worker launch. | Abort launch if `SSH_AUTH_SOCK` appears in worker env. |
| `CMP-07` | Pinned SSH host keys | Constant-time SHA-256 fingerprint match against configured `host_key_sha256`; no TOFU fallback. | Abort with `HoldReason::HostKeyMismatch` (`exit 75`). |
| `CMP-08` | Bounded transfers and anti-bomb | Enforce `max_upload_mib`, `max_download_mib`, `max_single_file_mib`, `max_archive_entries`, and `max_path_depth`; reject symlinks, hardlinks, devices, and `..` paths. | Abort transfer with `HoldReason::TransferCapExceeded` (`exit 75`). |
| `CMP-09` | Bounded daemon memory | Stream logs and artifact bundles directly to disk with fixed `64 KiB` buffers; never buffer whole archives in `srxd` RAM. | Keep `srxd` under `50 MB` idle RSS. |
| `CMP-10` | Safe cache pruning | Delete remote files only when listed in `cache_ledger` with `owner_marker = 'srx-compute-v1'`. | Leave unmarked host directories untouched. |
| `CMP-11` | Typed hold vs failure split | Return `exit 75` and `HoldReason` for infrastructure loss, expiry, saturation, or policy denial. | Never report transport loss as a build or test failure. |
| `CMP-12` | Orphan VM reclamation | Every cloud VM carries a `lease_id` and `expires_unix_ms` tag; `CloudReaper` runs on startup and `srx compute reap`. | Reap expired VMs idempotently and record `terminated` state. |
| `CMP-13` | Zero K8s crate leak | CI checks `cargo tree --no-default-features` and `--all-features` on core crates. | Fail CI if `kube`, `k8s-openapi`, `async-nats`, `spiffe`, or `openssl-sys` appears. |
| `CMP-14` | Platform-safe cluster burst | `SandboxProvider::supports` checks OS, arch, GPU, and Metal/Xcode flags before burst. | Refuse macOS Xcode/Metal bursts to Linux pods (`exit 75`). |
| `CMP-15` | Deny-wins policy parity | `PolicyVerdict::effective_allow` enforces `cedar_allow && !cedar_forbid && opa_allow && !require_approval`. | Fail closed on unreachable `OPA` beyond signed cached TTL. |
| `CMP-16` | One-way GitOps export | `kagent` export reads `.srx/` and Git `HEAD` only; emits read-only CRD annotations. | Refuse reverse sync from cluster CRDs to local Git. |
| `CMP-17` | Scrubbed opt-in telemetry | Run deterministic secret and PII scrubbing before JSONL write or OTLP export; ignore ambient `OTEL_EXPORTER_OTLP_*`. | Drop tainted text fields and increment redaction counters. |
| `CMP-18` | Anti-spoof span markers | Strip untrusted `ade.policy_applied` and `ade.telemetry_role` headers at ingress; set only at authenticated boundaries. | Reject spoofed policy flags inside collector and proxy. |
| `CMP-19` | Non-blocking telemetry loss | Drop spans on full `4096`-item channel instead of blocking DAG execution. | Increment `dropped_spans_total` and surface in `srx diag top`. |

### 4.1 Active-Span Accounting Rules

Every DAG step partitions wall time across four mutually exclusive `SpanBucket` counters:

* `llm`: duration from outbound model request dispatch until final token byte arrival.
* `remote_compute`: duration of command execution or artifact transfer on a remote target.
* `queue`: wait duration for pool slots, backoff jitter, or rate-limit lease release.
* `human_wait`: duration blocked on `@advice("require_approval")` or operator prompts.

The sum `llm_ms + remote_compute_ms + queue_ms + human_wait_ms` cannot exceed step `duration_ms` plus `1 ms` clock tolerance.

### 4.2 Allowed Dependency and License Wall

| Crate / Dependency | License | Allowed Crate Scope | Notes |
| :--- | :--- | :--- | :--- |
| `tokio` | `MIT` | `srx-remote`, `srx-cluster`, `srx-telemetry` | Async runtime with `rustls` TLS only. |
| `rustls` (`0.23.x`) | `Apache-2.0 OR ISC OR MIT` | Workspace-wide | CI blocks `openssl-sys`. |
| `duckdb` | `MIT` | `srx-telemetry` query worker only | `httpfs` disabled; `bundled` feature-gated. |
| `cedar-policy` | `Apache-2.0` | `srx-cluster` local `PolicyEngine` | Deny-wins plus `@advice` check. |
| `kube` / `k8s-openapi` | `Apache-2.0` | `srx-cluster` binary only | Blocked from core crates by `cargo tree`. |
| `async-nats` | `Apache-2.0` | `srx-cluster` binary only | JetStream fencing with `idempotency_key`. |
| `spiffe` | `Apache-2.0` | `srx-cluster` binary only | Cluster SVID identity edge only. |
| `opentelemetry` / `opentelemetry-otlp` | `Apache-2.0` | `srx-telemetry` opt-in feature | Mapped via `semconv-genai-dev` string keys. |

---

## 5. Verification and Fault-Injection Matrix

All tests run automatically in CI with zero live cloud credentials required. Remote transports and cloud APIs use deterministic fault-injection fakes.

| Test ID | Target Invariant | Injection / Stimulus | Expected Result |
| :--- | :--- | :--- | :--- |
| `TC-01` | `CMP-01` | Empty `HOME`, no `.srx/`, run `srx compute status` and `srx compute run --class build`. | Resolves to `local`; zero network calls; zero cloud launch. |
| `TC-02` | `CMP-02` | Request `linux/amd64` with only a `darwin/arm64` target configured. | Fails with `exit 75` and `HoldReason::PlatformUnavailable`; zero emulation. |
| `TC-03` | `CMP-02` | Request matrix `[linux/arm64, linux/amd64]` on pool `@dual`. | Emits two independent `MatrixLeg` records and two `compute_receipts` rows. |
| `TC-04` | `CMP-03` | Modify `.srx/compute.toml` in working tree without commit. | Loader reads Git `HEAD` only; dirty override ignored and audited. |
| `TC-05` | `CMP-04` | Set `~/.config/srx/compute.toml` mode to `0644` or symlink. | Refuses config load with explicit mode error before parsing. |
| `TC-06` | `CMP-05` | Project file raises `max_ttl` or disables `require_pinned_host_keys`. | Fails with `HoldReason::PolicyDenied`; stricter lower value stays active. |
| `TC-07` | `CMP-06` | Populate `SSH_AUTH_SOCK` and dummy API key in parent; launch SSH worker. | Opener closes agent handle; worker env contains zero agent socket or key. |
| `TC-08` | `CMP-07` | Present mismatched Ed25519 host key from SSH test server. | Aborts before transfer with `exit 75` and `HoldReason::HostKeyMismatch`. |
| `TC-09` | `CMP-08` | Feed archive containing `../escape`, symlink, or `max_archive_entries + 1`. | Rejects stream with `exit 75` and `HoldReason::TransferCapExceeded`. |
| `TC-10` | `CMP-09` | Stream a `512 MiB` stdout log from fake remote worker. | File lands on disk intact; `srxd` RSS stays under `50 MB`. |
| `TC-11` | `CMP-10` | Plant unmarked directory inside `cache_root`; run `srx compute cache prune`. | Deletes ledger-owned keys only; unmarked host directory remains untouched. |
| `TC-12` | `CMP-11` | Drop TCP socket mid-command and compare against remote `exit 1`. | Dropped socket returns `exit 75` (`TransportLost`); remote `exit 1` returns `WorkloadFailed { exit_code: 1 }`. |
| `TC-13` | `CMP-12` | Crash process with active `cloud_leases` row past `expires_unix_ms`. | Restart triggers `CloudReaper`; fake VM terminates and lease moves to `terminated`. |
| `TC-14` | `CMP-01` | Run pool `@dual` with `@arm-box` saturated at `slots = 4`. | Spills over to `@amd-ec2` with jittered backoff; returns `PoolSaturated` (`exit 75`) after deadline. |
| `TC-15` | `CMP-13` | Run `cargo tree --no-default-features` and `--all-features` on core crates. | Zero `kube`, `k8s-openapi`, `async-nats`, `spiffe`, or `openssl-sys` nodes. |
| `TC-16` | `CMP-14` | Submit `requires_metal_or_xcode = true` descriptor to Linux K8s `SandboxProvider`. | Fails closed with `HoldReason::PlatformUnavailable` (`exit 75`). |
| `TC-17` | `CMP-15` | Set `cedar_allow = true`, `opa_allow = false` (and unreachable `OPA` past TTL). | `effective_allow()` returns `false` in both cases. |
| `TC-18` | `CMP-16` | Export `.srx/` to `kagent` YAML; attempt reverse import from mutated CRD. | Export carries `read-only` annotation and zero secrets; reverse import refused. |
| `TC-19` | `CMP-17` | Set ambient `OTEL_EXPORTER_OTLP_ENDPOINT` without opt-in; emit span with fake secret. | Zero OTLP egress; local JSONL omits prompt text and scrubs secret. |
| `TC-20` | `CMP-19` | Flood `srx-telemetry` channel with `10000` spans and paused disk sink. | Caller never blocks; `dropped_spans_total` matches dropped count. |
| `TC-21` | `CMP-19` | Query `8` rotated `32 MiB` JSONL files with embedded `duckdb` worker. | Aggregated `SpanBucketTotals` match `srx-audit.db` sums within `1 ms`; zero OpenSSL symbols linked. |
| `TC-22` | Offline FSM | Run `srx-cluster` trait suite with network disabled. | `Local-Full` stays `0 MB` spawned; remote burst transitions to `Blocked-Requires-Network` (`exit 75`). |

### 5.1 Property-Based and Determinism Targets

* Run `proptest` on `RouteResolver` precedence merge logic to prove no lower-trust input widens caps or disables host-key pin checks.
* Run `proptest` on `SpanBucketTotals` calculation to prove bucket sums remain monotonic and bounded by `duration_ms + 1`.
* Run deterministic simulation tests on pool spillover, jitter bounds, and `CloudReaper` idempotency across repeated crash restarts.
* Verify `compute_receipts` `prev_row_hash` chain integrity and abort-trigger enforcement against simulated `UPDATE` and `DELETE` calls.
