# Normative Specification: Sandbox, Policy Gate, Egress Proxy, and Extension Runtime

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Phase:** `/egm-draft` (Normative Specification)
* **Standard:** ASD-STE100 Issue 9
* **Owned Crates:** `srx-sandbox`, `srx-policy`, `srx-wasm`
* **Frozen ADRs:** [ADR-0007: PTC and Extension Boundary](../adr/sandbox.md) | [ADR Index](../adr/README.md)
* **Cross-References:** [Security Feature Spec](../features/security.md) | [Sensible Defaults](../features/defaults.md) | [Compute Fabric](../features/compute.md) | [Factory Workloads](../features/workloads.md) | [Sharbh Concept Brief](../design/sharbh.md) | [Security Research](../research/security.md) | [Workspace Rules](../AGENTS.md) | [`cedar-policy`](../design/cedar-policy/README.md) | [`OPA`](../design/opa/README.md) | [`Z3`](../design/z3-smt-solver/README.md) | [`Landlock` + `seccompiler`](../design/linux-landlock-seccompiler/README.md) | [`bubblewrap`](../design/bubblewrap/README.md) | [`Seatbelt`](../design/macos-seatbelt/README.md) | [`Firecracker`](../design/firecracker/README.md) | [`apple/containerization`](../design/apple-containerization/README.md) | [`WASI 0.3`](../design/wasm-wasi/README.md) | [`psychoscript`](../design/psychoscript/README.md) | [`agentgateway`](../design/agentgateway/README.md) | [`kgateway`](../design/kgateway/README.md) | [`sigstore`](../design/sigstore/README.md) | [`wasmCloud`](../design/wasmcloud/README.md)

This specification defines the normative contracts for `srx-policy`, `srx-sandbox`, and `srx-wasm`. All implementations target stable Rust Edition `2024`, Cargo resolver `3`, compiler `1.100.x`, and rolling MSRV `1.92.0+`.

Sharbh maintains a clean-room `MIT` core. Zero source code, prompts, templates, or schemas come from `trinity/`, `mycelium/`, `yantra/`, or `omo`.

---

## 1. Architecture and Boundaries

### 1.1 Crate Ownership and Process Isolation

Three workspace crates own policy evaluation, OS confinement, egress mediation, key derivation, and plugin execution.

| Crate | Runtime Location | Idle RSS Cap | Primary Responsibility | Allowlisted Foundation Dependencies |
| :--- | :--- | :--- | :--- | :--- |
| `srx-policy` | Linked inside `srxd` | Part of `<50 MB` `srxd` | Three control axes, `Cedar` schema, `@advice` middleware, `OPA` deny-wins overlay, `TrustRank × ActionRisk`, declassification receipts, offline `Z3` checks. | `cedar-policy` (`Apache-2.0`), optional dev/verify `z3`/`z3-sys` (`MIT`). |
| `srx-sandbox` | Supervisor inside `srxd`; confinement, proxy, and KDF in disposable children | `<15 MB` proxy per active session; `0 MB` KDF when idle | `SandboxProvider` backends (`Tier 1`–`Tier 3`), local-CA egress proxy, SSRF guard, credential injector, zeroized `Argon2id` helper, `srx doctor` probes. | `landlock` (`MIT OR Apache-2.0`), `seccompiler` (`Apache-2.0 OR BSD-3-Clause`), `rustls` (`Apache-2.0 OR ISC OR MIT`), `argon2` (`MIT OR Apache-2.0`), `zeroize` (`Apache-2.0 OR MIT`). |
| `srx-wasm` | Lazy standalone worker binary (`Stateless/Fast`) | `0 MB` idle; `<25 MB` active base | `WASI 0.3` extension host, `sigstore` offline check, immutable CAS FD loader, fuel and memory caps, optional `psychoscript` PTC bridge. | `wasmtime 48.0.x` LTS (`Apache-2.0 WITH LLVM-exception`), optional `psychoscript` (`MIT`). |

An internal Linux crate `srx-sandbox-sys` isolates all `unsafe CommandExt::pre_exec` code outside `srxd`. No other crate in this boundary contains `unsafe` syscall trampolines.

```mermaid
flowchart TD
    Daemon["srxd Kernel (under 50 MB idle RSS)"] --> Policy["srx-policy (in-process Cedar + TrustRank)"]
    Daemon --> Sandbox["srx-sandbox (SandboxProvider + Audit Outbox)"]
    Sandbox --> Sys["srx-sandbox-sys (audited pre_exec leaf)"]
    Sandbox --> Proxy["Egress Proxy Child (local CA + SSRF guard)"]
    Sandbox --> Kdf["Argon2id Helper (64 MiB+, exits after zeroize)"]
    Daemon --> Wasm["srx-wasm Worker (WASI 0.3, CAS FD)"]
    Daemon --> Ptc["Optional PTC Worker (confined psychoscript)"]
    Policy --> Opa["Optional OPA Bundle Cache (deny-wins)"]
    Policy --> Z3["Offline srx-verify (Z3 SMT checks)"]
```

### 1.2 Single-Hop `AgentPolicyGate` Pipeline

Every tool call, MCP request, A2A call, plugin import, PTC host call, and HTTP egress request crosses one `AgentPolicyGate` hop per trust boundary.

For remote HTTP MCP and A2A traffic, hop order is strict:

`AgentPolicyGate` -> `Credential Injector` -> `Upstream`.

Locally, `rmcp` calls in-process `cedar-policy` for stdio MCP. For remote HTTP MCP, `agentgateway` runs locally and `kgateway` runs in optional clusters. Injected bearer tokens never enter `agentgateway` logs, `kgateway` logs, or telemetry spans.

```mermaid
flowchart LR
    Caller["Agent, Plugin, or PTC Call"] --> Axes["3 Axes: Autonomy x Sandbox x Egress"]
    Axes --> Gate["AgentPolicyGate (Cedar + OPA Deny-Wins)"]
    Gate -->|"forbid or OPA deny"| Block["Fail-Closed Block + srx-audit.db"]
    Gate -->|"advice require_approval"| Prompt["Human Approval Prompt"]
    Prompt -->|"approved receipt"| Cred["Host Credential Injector"]
    Prompt -->|"denied or timeout"| Block
    Gate -->|"allow, untainted, no advice"| Cred
    Cred --> Out["Pinned Upstream (IPv4/IPv6 SSRF Guard)"]
```

### 1.3 Three Orthogonal Control Axes

Every session holds three independent axis values. The kernel passes all three axes into every `Cedar` evaluation context.

* **`AutonomyMode`:** `Manual`, `PairXp`, `SupervisedWave`, or `DarkFactory`.
* **`SandboxTier`:** `Tier1` (microVM), `Tier2` (OS kernel confinement), or `Tier3` (worktree-only).
* **`EgressTier`:** `AirgapLocal`, `LanVpnMesh`, or `InternetRelay`.

Zero-config sensible defaults set `PairXp` × `Tier2` × `AirgapLocal` per [Sensible Defaults](../features/defaults.md).

`DarkFactory` paired with `Tier3` triggers a hard block in `Cedar`. Only a signed per-session human override receipt unlocks that pair. The override expires at session end and cannot persist in repository config.

### 1.4 Clean-Room Research Grounding

This boundary reflects findings on capability-scoped harnesses ([`2609.08371v1`](https://arxiv.org/abs/2609.08371v1)), role confusion ([`2603.12277v6`](https://arxiv.org/abs/2603.12277v6)), and cross-session stored prompt injection ([`2606.04425v2`](https://arxiv.org/abs/2606.04425v2)). Authority derives from typed capabilities and host mediation, not prompt strings.

### 1.5 Non-Goals and Structural Refusals

* Do not link `Firecracker`, `wasmtime`, `OPA`, or `Argon2id` into `srxd`.
* Do not treat `Landlock` on Linux `<6.7` or macOS `Seatbelt` as strict `AirgapLocal` enforcement alone.
* Do not treat `psychoscript` or `WASI 0.3` as a replacement for OS confinement.
* Do not open blind HTTP `CONNECT` tunnels for binaries that reject the ephemeral session CA.
* Do not allow repository `.srx/` files to weaken sandboxes, widen egress, inject upstream URLs, or override `forbid` rules.

---

## 2. Normative Rust Traits and Data Types

All types below define the public API surface of `srx-policy`, `srx-sandbox`, and `srx-wasm`. Every struct crossing IPC or disk boundaries uses `#[serde(deny_unknown_fields)]`.

### 2.1 Control Axes, `TrustRank`, and Policy Types (`srx-policy`)

```rust
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Three orthogonal session control axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AutonomyMode {
    Manual,
    PairXp,
    SupervisedWave,
    DarkFactory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SandboxTier {
    /// Hardware-virtualized microVM (Firecracker or apple/containerization).
    Tier1,
    /// Shared-kernel OS confinement (Landlock+seccomp, bwrap, Seatbelt, Job Objects).
    Tier2,
    /// Worktree-only execution with zero inherited sockets or bearer tokens.
    Tier3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EgressTier {
    AirgapLocal,
    LanVpnMesh,
    InternetRelay,
}

/// Ordered provenance trust level for data and memory items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TrustRank {
    UntrustedExternal = 0,
    RepoUnverified = 1,
    ToolOutput = 2,
    VerifiedArtifact = 3,
    OperatorSigned = 4,
}

/// Ordered risk class for actions mediated by AgentPolicyGate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ActionRisk {
    ReadLocal = 0,
    WriteWorktree = 1,
    ExecuteSandboxed = 2,
    NetworkEgress = 3,
    DestructiveOrPush = 4,
    PrivilegeEscalation = 5,
}

/// Signed receipt that authorizes one scoped taint declassification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclassificationReceipt {
    pub receipt_id: String,
    pub source_hash: [u8; 32],
    pub destination_scope: String,
    pub action_risk: ActionRisk,
    pub issued_utc_ms: u64,
    pub expiry_utc_ms: u64,
    pub signer_key_id: String,
    pub signature: Vec<u8>,
}

/// Signed per-session override required for DarkFactory paired with Tier3.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionTierOverride {
    pub session_id: String,
    pub autonomy: AutonomyMode,
    pub sandbox: SandboxTier,
    pub reason: String,
    pub expires_at_session_end: bool,
    pub operator_signature: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyContext {
    pub session_id: String,
    pub autonomy_mode: AutonomyMode,
    pub sandbox_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub tainted_by_untrusted_read: bool,
    pub source_trust_rank: TrustRank,
    pub action_risk: ActionRisk,
    pub human_approved: bool,
    pub voice_confirmed: bool,
    pub has_tier3_override: bool,
    pub target_url_scheme: Option<String>,
    pub target_url_host: Option<String>,
    pub target_url_path: Option<String>,
    pub declassification: Option<DeclassificationReceipt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyEffect {
    Allow,
    RequireApproval,
    Deny,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyDecision {
    pub effect: PolicyEffect,
    pub cedar_allow: bool,
    pub cedar_forbid: bool,
    pub opa_allow: bool,
    pub advice_tags: BTreeSet<String>,
    pub determining_policy_ids: Vec<String>,
    pub deny_reason: Option<String>,
}

/// Typed policy request with canonicalized resource identifiers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyRequest {
    pub principal_type: String,
    pub principal_id: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub context: PolicyContext,
}

/// Foundation trait over cedar-policy and optional OPA overlay.
pub trait PolicyEngine: Send + Sync {
    fn evaluate(&self, request: &PolicyRequest) -> Result<PolicyDecision, PolicyError>;
    fn reload_bundle(&self, bundle_digest: [u8; 32]) -> Result<(), PolicyError>;
    fn verify_invariants_offline(&self) -> Result<InvariantReport, PolicyError>;
}

/// Optional deny-wins external Rego/OPA overlay trait.
pub trait OpaOverlay: Send + Sync {
    fn evaluate_opa(&self, request: &PolicyRequest) -> Result<bool, PolicyError>;
    fn bundle_status(&self) -> OpaBundleStatus;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpaBundleStatus {
    Disabled,
    Valid { digest: [u8; 32], expires_utc_ms: u64 },
    MissingOrStale,
    SignatureInvalid,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvariantReport {
    Verified { checked_rules: u32 },
    CounterexampleFound { invariant: String, witness: String },
    Unsupported { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyError {
    SchemaValidation(String),
    EntityParse(String),
    OpaFailClosed(OpaBundleStatus),
    ReceiptExpired,
    ReceiptInvalidSignature,
    DarkFactoryTier3Blocked,
}
```

### 2.2 `Cedar` `@advice` Middleware Contract

`cedar-policy` does not block execution on `@advice` annotations inside the core evaluator. Sharbh middleware in `srx-policy` implements this mandatory algorithm:

1. Call `Authorizer::is_authorized(&req, &policies, &entities)`.
2. Extract `cedar_allow = response.decision() == Decision::Allow`.
3. Scan `response.diagnostics().reason()` for every matched policy ID.
4. Set `cedar_forbid = true` when any matched policy ID is a `forbid` rule.
5. For every matched `permit` policy ID, inspect its AST annotations for `@advice("require_approval")`.
6. Collect all `@advice(...)` strings into `advice_tags`.
7. Query `OpaOverlay::evaluate_opa(&req)`. When OPA is disabled, set `opa_allow = true`. When OPA is enabled and missing, stale, expired, or invalid, set `opa_allow = false` (fail closed).
8. Compute `raw_allow = cedar_allow && !cedar_forbid && opa_allow`.
9. If `!raw_allow`, return `PolicyEffect::Deny`.
10. If `raw_allow && advice_tags.contains("require_approval") && !req.context.human_approved`, return `PolicyEffect::RequireApproval`.
11. Otherwise, return `PolicyEffect::Allow`.

This rule guarantees that `@advice("require_approval")` overrides bare `permit`, and `forbid` overrides both `permit` and `@advice`.

### 2.3 `SandboxProvider` Trait and Capability Descriptors (`srx-sandbox`)

```rust
use std::collections::BTreeMap;
use std::os::fd::OwnedFd;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EgressEnforcement {
    /// Hardware VM boundary or verified netns with mandatory host proxy.
    Strict,
    /// Host proxy active, but indirect IPC or older kernel limits strict airgap.
    BestEffort,
    /// No kernel egress block (Tier 3 worktree-only).
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsMode {
    ImmutableRootRwWorktree,
    ReadOnlyBind,
    WorktreeOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LatencyClass {
    SubMillisecond,
    TenToHundredMs,
    MicroVmBoot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxCapabilities {
    pub backend_id: String,
    pub tier: SandboxTier,
    pub target_os_arch: String,
    pub supports_suspend_resume: bool,
    pub egress_enforcement: EgressEnforcement,
    pub fs_mode: FsMode,
    pub max_latency_class: LatencyClass,
    pub can_enforce_airgap_alone: bool,
    pub same_uid_ptrace_isolated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxSpec {
    pub session_id: String,
    pub requested_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub command: Vec<String>,
    pub clean_env: BTreeMap<String, String>,
    pub wall_timeout: Duration,
    pub memory_limit_bytes: u64,
    pub cpu_quota_percent: u32,
    pub max_pids: u32,
    pub local_ca_bundle_path: Option<String>,
    pub proxy_listen_addr: Option<String>,
}

/// Opaque handle to one active confined process tree or microVM.
pub struct SandboxHandle {
    pub instance_id: String,
    pub tier_used: SandboxTier,
    pub residual_risk_note: Option<String>,
}

/// Foundation trait implemented by Tier 1, Tier 2, and Tier 3 backends.
pub trait SandboxProvider: Send + Sync {
    fn probe_capabilities(&self) -> SandboxCapabilities;
    fn spawn(&self, spec: &SandboxSpec) -> Result<SandboxHandle, SandboxError>;
    fn suspend(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
    fn resume(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
    fn terminate_tree(&self, handle: &SandboxHandle) -> Result<(), SandboxError>;
}

/// Isolated local-CA egress proxy and credential injector contract.
pub trait EgressProxy: Send + Sync {
    fn start_session(&self, cfg: &ProxyConfig) -> Result<ProxySession, SandboxError>;
    fn stop_session(&self, session_id: &str) -> Result<(), SandboxError>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedAllowRule {
    pub scheme: String,
    pub host: String,
    pub path_prefix: String,
    pub credential_slot: String,
    pub max_redirects: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyConfig {
    pub session_id: String,
    pub egress_tier: EgressTier,
    pub allowlist: Vec<PinnedAllowRule>,
    pub deny_private_ranges: bool,
    pub max_body_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxySession {
    pub session_id: String,
    pub listen_addr: String,
    pub ca_cert_path: String,
}

/// Short-lived zeroized Argon2id helper invoked outside srxd.
pub trait KdfHelper: Send + Sync {
    fn derive_key(
        &self,
        passphrase_fd: OwnedFd,
        salt: &[u8; 32],
        memory_kib: u32,
        iterations: u32,
        parallelism: u32,
    ) -> Result<[u8; 32], SandboxError>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SandboxError {
    PlatformMismatch { required: String, actual: String },
    InsufficientAirgap { backend: String, reason: String },
    PolicyDenied(String),
    SsrfBlocked { target_ip: String, rule: String },
    RedirectBlocked { location: String },
    CaRejectedByClient,
    KdfMemoryCapViolation { requested_kib: u32, min_kib: u32 },
    HelperSpawnFailed(String),
    SeatbeltUnavailable,
    LandlockAbiTooOld { detected: u32, required: u32 },
}
```

### 2.4 OS Confinement Backend Matrix

| Tier | Platform | Backend | `can_enforce_airgap_alone` | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `Tier1` | Linux (`x86_64`, `aarch64`) with `/dev/kvm` | `Firecracker` + `jailer` (`Interop`) | `true` | Separate guest kernel; host proxy over `virtio-vsock` or TAP. |
| `Tier1` | macOS 26+ Apple Silicon | `apple/containerization` (`Interop`) | `true` | Linux guest microVM; incompatible with native Xcode/Metal builds. |
| `Tier2` | Linux `>=6.7` | `Landlock` `ABI::V4` + `seccompiler` + `netns` | `true` (with `netns` + proxy) | BPF syscall filter plus TCP bind/connect limits. |
| `Tier2` | Linux `5.13–6.6` | `Landlock` `ABI::V1` + `seccompiler` | `false` | Lacks Landlock TCP rules; requires `netns` + proxy or `Tier1`. |
| `Tier2` | Linux (unprivileged userns) | `bubblewrap` (`bwrap`) | `true` (with `--unshare-net` + proxy) | Mount, PID, IPC, and network namespace isolation. |
| `Tier2` | macOS (`<=15`, Intel, native Xcode/Metal) | `/usr/bin/sandbox-exec` (Seatbelt, `Interop`) | `false` | Mach/XPC indirect IPC bypasses SBPL; deprecated by Apple. |
| `Tier2` | Windows `10/11` | Windows Job Objects + AppContainer/restricted token | `false` | Kills full child tree on exit; enforces CPU, RAM, and UI limits. |
| `Tier3` | All OS | Worktree-only process wrapper | `false` | Zero inherited sockets or tokens; logs residual risk in `srx-audit.db`. |

`SandboxProvider::spawn` fails closed with `SandboxError::InsufficientAirgap` if the caller requests `EgressTier::AirgapLocal` and the chosen backend reports `can_enforce_airgap_alone == false` without a verified `netns` or proxy wrapper.

### 2.4.1 `srx doctor` Capability Diagnostics

`srx doctor` executes non-destructive startup and upgrade probes across every backend:

* Linux: reads kernel version, `/dev/kvm` permissions, Landlock ABI version (`>=5.13` FS vs `>=6.7` TCP), `bwrap` user-namespace availability, Yama `ptrace_scope`, and cgroup v2 delegation.
* macOS: probes `/usr/bin/sandbox-exec` exit status on a no-op SBPL profile, verifies macOS 26+ `apple/containerization` availability, and checks Hardened Runtime status.
* Windows: verifies Job Object creation with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and restricted-token support.
* Policy and crypto: validates the bundled `Cedar` schema and checks `OPA` bundle signature and TTL. Also checks the `wasmtime 48.0.x` patch floor and confirms the KDF helper checksum.
* Output: prints machine-readable JSON (`--json`) and human status rows that mark backends incapable of strict `AirgapLocal` enforcement.

### 2.5 Dual Extension and PTC Runtime Traits (`srx-wasm`)

Per [ADR-0007](../adr/sandbox.md), `srx-wasm` enforces a strict dual boundary behind two internal traits.

```rust
use std::os::fd::OwnedFd;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionLimits {
    pub fuel_budget: u64,
    pub max_linear_memory_bytes: u64,
    pub wall_timeout: Duration,
    pub max_table_elements: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SigstorePin {
    pub oidc_issuer: String,
    pub subject: String,
    pub repo_uri: String,
    pub expected_sha256: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionCall {
    pub extension_id: String,
    pub cas_digest: [u8; 32],
    pub export_name: String,
    pub payload: Vec<u8>,
    pub limits: ExtensionLimits,
    pub pin: SigstorePin,
}

/// Durable polyglot extension runtime backed by WASI 0.3 (wasmtime 48.0.x LTS).
pub trait ExtensionRuntime: Send + Sync {
    fn verify_and_load_cas(&self, cas_fd: OwnedFd, pin: &SigstorePin) -> Result<String, WasmError>;
    fn invoke(&self, call: &ExtensionCall) -> Result<Vec<u8>, WasmError>;
    fn unload(&self, extension_id: &str) -> Result<(), WasmError>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PtcLimits {
    pub max_instruction_steps: u64,
    pub max_heap_bytes: u64,
    pub wall_timeout: Duration,
    pub max_host_calls: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PtcOutcome {
    Completed { output_json: Vec<u8>, steps_used: u64 },
    Suspended { checkpoint_bytes: Vec<u8>, pending_call_id: String },
    PolicyBlocked { reason: String },
    BudgetExceeded { kind: String },
}

/// Optional ephemeral PTC runtime backed by confined psychoscript (MIT).
pub trait PtcRuntime: Send + Sync {
    fn run_script(
        &self,
        session_id: &str,
        script: &str,
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
    fn resume_checkpoint(
        &self,
        session_id: &str,
        checkpoint_bytes: &[u8],
        host_reply_json: &[u8],
        limits: &PtcLimits,
    ) -> Result<PtcOutcome, WasmError>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WasmError {
    SignatureVerificationFailed(String),
    CasDigestMismatch,
    FuelExhausted,
    MemoryLimitExceeded,
    Timeout,
    GuestTrap(String),
    PtcDisabled,
    PolicyDenied(String),
}
```

---

## 3. Wire, Storage, and Configuration Contracts

### 3.1 Normative `Cedar` Entity and Action Schema

`srx-policy` validates all policies statically against this `Cedar` schema at build time and reload time.

```cedarschema
namespace Srx {
    type Axes = {
        autonomyMode: String,
        sandboxTier: String,
        egressTier: String,
    };

    entity User;
    entity Agent = {
        sessionId: String,
        trustRank: Long,
    };
    entity Worker = {
        workerKind: String,
        sandboxTier: String,
    };
    entity Plugin = {
        casDigest: String,
        signed: Bool,
    };
    entity Peer = {
        peerId: String,
        verified: Bool,
    };

    entity Repo;
    entity File;
    entity Tool;
    entity Endpoint;
    entity SecretSlot;

    action ReadFile, WriteFile, ExecCommand, ForcePush, InstallPlugin,
           EgressHttp, InjectSecret, PromoteTier, ConfirmDestructive,
           InvokeTool, CallMcp, CallA2a;

    action ReadFile appliesTo {
        principal: [User, Agent, Worker, Plugin],
        resource: [File, Repo],
        context: {
            axes: Axes,
            taintedByUntrustedRead: Bool,
            sourceTrustRank: Long,
            actionRisk: Long,
        }
    };

    action WriteFile appliesTo {
        principal: [User, Agent, Worker, Plugin],
        resource: [File, Repo],
        context: {
            axes: Axes,
            taintedByUntrustedRead: Bool,
            sourceTrustRank: Long,
            actionRisk: Long,
            humanApproved: Bool,
        }
    };

    action ExecCommand appliesTo {
        principal: [User, Agent, Worker],
        resource: [Tool, Repo],
        context: {
            axes: Axes,
            hasTier3Override: Bool,
            humanApproved: Bool,
            voiceConfirmed: Bool,
            actionRisk: Long,
        }
    };

    action ForcePush appliesTo {
        principal: [User, Agent, Worker, Plugin, Peer],
        resource: [Repo],
        context: {
            axes: Axes,
            humanApproved: Bool,
            voiceConfirmed: Bool,
        }
    };

    action EgressHttp appliesTo {
        principal: [User, Agent, Worker, Plugin],
        resource: [Endpoint],
        context: {
            axes: Axes,
            taintedByUntrustedRead: Bool,
            humanApproved: Bool,
            declassified: Bool,
            scheme: String,
            host: String,
            pathPrefix: String,
        }
    };

    action InjectSecret appliesTo {
        principal: [User, Agent, Worker],
        resource: [SecretSlot],
        context: {
            axes: Axes,
            pinnedAllowlistMatch: Bool,
            taintedByUntrustedRead: Bool,
        }
    };

    action PromoteTier appliesTo {
        principal: [User, Agent, Worker, Peer],
        resource: [Repo],
        context: {
            axes: Axes,
            hasTier3Override: Bool,
            humanApproved: Bool,
            voiceConfirmed: Bool,
        }
    };

    action InvokeTool, CallMcp, CallA2a appliesTo {
        principal: [User, Agent, Worker, Plugin],
        resource: [Tool, Endpoint],
        context: {
            axes: Axes,
            taintedByUntrustedRead: Bool,
            sourceTrustRank: Long,
            actionRisk: Long,
            humanApproved: Bool,
        }
    };
}
```

### 3.2 Mandatory Baseline `Cedar` Policies

Sharbh embeds these immutable kernel policies before user policies load.

```cedar
// Invariant 1: Hard-deny ForcePush for all non-human principals.
forbid (
    principal in [Srx::Agent, Srx::Worker, Srx::Plugin, Srx::Peer],
    action == Srx::Action::"ForcePush",
    resource
);

// Invariant 2: Hard-block DarkFactory paired with Tier3 without session override.
forbid (
    principal,
    action,
    resource
) when {
    context.axes.autonomyMode == "DarkFactory" &&
    context.axes.sandboxTier == "Tier3" &&
    !context.hasTier3Override
};

// Invariant 3: Block non-airgap egress after untrusted external read.
forbid (
    principal,
    action == Srx::Action::"EgressHttp",
    resource
) when {
    context.axes.egressTier != "AirgapLocal" &&
    context.taintedByUntrustedRead &&
    !context.humanApproved &&
    !context.declassified
};

// Invariant 4: Forbid voice-only confirmation on destructive or tier-promoting actions.
forbid (
    principal,
    action in [Srx::Action::"ForcePush", Srx::Action::"PromoteTier"],
    resource
) when {
    context.voiceConfirmed && !context.humanApproved
};

// Invariant 5: Require approval advice for outbound secret injection.
@advice("require_approval")
permit (
    principal is Srx::Agent,
    action == Srx::Action::"EgressHttp",
    resource is Srx::Endpoint
) when {
    context.axes.egressTier == "InternetRelay" &&
    !context.taintedByUntrustedRead
};
```

### 3.3 Deny-Wins `OPA` Composition Formula

When enterprise `OPA` mode is active, `srx-policy` evaluates:

`effective_allow = cedar_allow && !cedar_forbid && opa_allow`

An external Rego bundle can add denials only. It cannot overturn a `Cedar` `forbid` rule. Offline mode checks a local `sigstore`-verified bundle cache and fails closed (`opa_allow = false`) if the bundle is absent, stale, expired, or corrupt.

### 3.4 Anti-Spoof Boundary Headers

Authenticated trust boundaries strip incoming copies and write fresh values for:

* `srx.policy_applied: true`
* `srx.telemetry_role: egress_proxy`

Trust boundaries accept those headers only across mutual TLS (`SPIFFE` SVID) or verified local peer credentials (`SO_PEERCRED`, `LOCAL_PEERCRED`, `LOCAL_PEERPID`, and `LOCAL_PEERTOKEN`).

### 3.5 Local-CA Egress Proxy and Credential Injection

```mermaid
flowchart LR
    Child["Confined Child Process (zero bearer keys)"] -->|"HTTPS via SSL_CERT_FILE"| Proxy["Local-CA Egress Proxy"]
    Proxy --> Allow["Check Pinned scheme, host, path_prefix"]
    Allow -->|"miss"| Block["403 Block + Audit Log"]
    Allow -->|"hit"| Dns["Resolve + Pin IP (IPv4/IPv6 SSRF Guard)"]
    Dns -->|"reserved IP"| Block
    Dns -->|"allowed IP"| Gate["Verify AgentPolicyGate Decision"]
    Gate -->|"allowed"| Inject["Attach Credential Header"]
    Inject --> Up["Upstream Server"]
    Up -->|"30x redirect"| Dns
```

Child environment setup enforces these rules:

* Remove all long-lived API keys, bearer tokens, and `SSH_AUTH_SOCK` from child environments.
* Generate one ephemeral ECDSA P-256 session CA inside `srx-sandbox`.
* Inject `SSL_CERT_FILE`, `NODE_EXTRA_CA_CERTS`, and `rustls` root store paths pointing to the session CA PEM.
* Match outbound requests against pinned `(scheme, host, path_prefix)` allowlist rules before attaching auth headers.
* Block all cert-pinned binaries that reject the session CA instead of opening blind `CONNECT` tunnels.
* Scan response bodies with a streaming sliding-window scrubber across chunk splits and base64, URL, hex, and JSON-unicode encodings. Do not rely on response scrubbing as the sole boundary.

### 3.6 IPv4/IPv6 SSRF, DNS Rebinding, and Redirect Rules

The egress proxy checks the resolved socket IP address before `connect()` and pins that exact IP address for the connection lifetime (DNS rebinding guard).

| Address Range | Rule |
| :--- | :--- |
| `169.254.169.254/32` and `169.254.0.0/16` | Always deny (link-local and cloud metadata). |
| `127.0.0.0/8` and `::1/128` | Always deny (loopback). |
| `100.64.0.0/10` | Always deny (CGNAT). |
| `fe80::/10` and `fc00::/7` | Always deny (IPv6 link-local and ULA). |
| `::ffff:169.254.169.254/128` | Always deny (IPv4-mapped metadata). |
| `::ffff:0:0/96` | Unmap to IPv4 and re-apply all IPv4 rules. |
| `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16` | Deny unless `EgressTier == LanVpnMesh` and rule explicitly permits host. |

On every HTTP `301`, `302`, `303`, `307`, or `308` response, the proxy strips injected auth headers when origin changes. It then re-checks the `(scheme, host, path_prefix)` allowlist, re-resolves DNS, and re-applies all SSRF rules. Redirect count stops at `max_redirects` (default `3`).

### 3.7 Isolated `Argon2id` KDF Helper

* `srx-sandbox` spawns a short-lived KDF helper binary outside `srxd`.
* Minimum parameters: memory `>= 65536 KiB` (`64 MiB`), iterations `>= 3`, parallelism `>= 1`.
* Input passphrase arrives strictly over an inherited anonymous pipe FD (never CLI arguments or environment variables).
* The helper wraps the passphrase and derived key in `zeroize::Zeroizing`. It writes the 32-byte key to the reply pipe FD, zeroizes all buffers, and exits immediately.
* This keeps `srxd` under `50 MB` idle RSS.

### 3.8 Configuration Precedence and `srx-audit.db` Records

Configuration merges in strict order: `CLI flags` -> `trusted user config (~/.config/srx/policy.toml, mode 0600)` -> `project .srx/config.toml` -> `built-in defaults`.

Project `.srx/config.toml` may tighten limits only. It cannot set `Tier3`, widen `EgressTier`, modify LLM or MCP base URLs, add `PinnedAllowRule` entries, or disable `Cedar` `forbid` rules.

`srx-audit.db` stores append-only hash-chained rows (`prev_row_hash`) for:

* Every `PolicyDecision` with `advice_tags` and `determining_policy_ids`.
* Every `SessionTierOverride` and `DeclassificationReceipt` digest.
* Every `Tier3` execution with explicit `same_uid_ptrace_isolated` residual-risk metadata.
* Every SSRF block, redirect block, CA rejection, and unapproved taint egress attempt.
* Every `WASI 0.3` extension load with `cas_digest` and `SigstorePin` outcome.

`srx-kernel.db` stores `PtcOutcome::Suspended` `toBytes` checkpoints inside transactional step rows so paused PTC scripts survive `srxd` restarts.

---

## 4. Security, Privacy, and Failure Invariants

### 4.1 Hard Security Invariants

1. **Zero ambient secrets:** Child processes, `WASI 0.3` guests, and `psychoscript` scripts receive zero host API keys, bearer tokens, or `SSH_AUTH_SOCK`.
2. **Socket separation:** `srxd` uses three Unix sockets (`client`, `worker`, `admin`). `Tier3` children inherit zero sockets and zero capability tokens.
3. **Immutable trusted kernel:** Neither plugins nor PTC scripts can patch `Cedar` rules, egress allowlists, or sandbox descriptors.
4. **Fail-closed defaults:** Missing policy bundles, stale `OPA` caches, unknown kernel ABIs, cert-pinned binaries, or expired receipts deny execution.
5. **Single-hop policy integrity:** Remote HTTP MCP requests never bypass `AgentPolicyGate` or reach `Credential Injector` before policy approval.
6. **Non-amplification:** Data with `TrustRank::UntrustedExternal` cannot authorize `ActionRisk::NetworkEgress` or `ActionRisk::DestructiveOrPush` without a valid `DeclassificationReceipt` or explicit human approval.
7. **Voice isolation:** Voice transcripts cannot confirm `ForcePush`, `PromoteTier`, `Tier3` overrides, or egress expansions.
8. **Supply-chain hygiene:** Unpinned `npx` and `uvx` auto-installs stay banned. Third-party `.wasm` components load strictly from immutable CAS FDs after `sigstore` verification.
9. **Audited `unsafe` containment:** All `unsafe CommandExt::pre_exec` code lives exclusively inside `srx-sandbox-sys` using pre-allocated BPF and Landlock FDs with zero heap allocation after `fork`.
10. **Zero secret logs:** Gateway traces, audit rows, and error strings redact bearer headers, passphrase bytes, and private CA keys.

### 4.2 Dual Extension and PTC Containment Flow

```mermaid
flowchart TD
    Source["Plugin .wasm or LLM PTC Script"] --> Kind{"Workload Type"}
    Kind -->|"Durable Plugin"| Sig["Offline sigstore Pin Check"]
    Sig -->|"fail"| Reject["Fail-Closed Reject + Audit Log"]
    Sig -->|"pass"| Cas["Open Immutable CAS FD"]
    Cas --> Wasm["WASI 0.3 (wasmtime 48.0.x LTS, Fuel + RAM Cap)"]
    Kind -->|"Ephemeral PTC"| Ptc["Confined psychoscript (Steps + Heap + Timeout)"]
    Wasm --> Gate["AgentPolicyGate (Cedar + TrustRank)"]
    Ptc --> Gate
    Ptc -->|"Suspend"| Ckpt["toBytes Checkpoint in srx-kernel.db"]
```

### 4.3 Residual Risks and Honest Disclosures

* **Same-UID `ptrace` risk:** On workstations that disable Yama `ptrace_scope` or equivalent OS isolation, a compromised `Tier3` process shares the operator UID. `srx-sandbox` records this residual risk explicitly in `srx-audit.db` and `srx doctor`.
* **Shared-kernel exploits:** `Tier2` confinement shares the host kernel. Untrusted repositories or `DarkFactory` runs require `Tier1` microVMs.
* **Cranelift JIT window:** `wasmtime 48.0.x` LTS receives CVE backports, but zero-day JIT flaws remain a residual risk between patch releases. Process isolation inside `srx-wasm` limits blast radius.
* **Cert-pinned tool friction:** Tools that embed private root stores fail closed under the local-CA proxy. Operators must opt into an explicit scoped exception instead of silent bypass.
* **macOS `Seatbelt` deprecation:** Future macOS releases may remove `/usr/bin/sandbox-exec`. `srx doctor` detects removal and refuses silent downgrade to `Tier3`.

### 4.4 Failure-Mode Matrix

| Failure Mode | Trigger | Required Behavior | Recovery Path |
| :--- | :--- | :--- | :--- |
| `DarkFactory` + `Tier3` requested | Missing `SessionTierOverride` | Return `PolicyError::DarkFactoryTier3Blocked`; log event. | Switch to `Tier1`/`Tier2` or issue signed session override. |
| `OPA` bundle unreachable or stale | Expired TTL or bad signature | Set `opa_allow = false`; return `PolicyEffect::Deny`. | Refresh signed bundle and verify via `sigstore`. |
| Linux `<6.7` + `AirgapLocal` | Missing Landlock TCP ABI | Return `SandboxError::InsufficientAirgap`. | Enable `netns` + host proxy or select `Tier1`. |
| macOS `Seatbelt` missing | Apple removes `sandbox-exec` | Return `SandboxError::SeatbeltUnavailable`. | Use `Tier1` microVM on macOS 26+ Apple Silicon. |
| DNS rebinding attempt | IP changes between lookup and connect | Pin resolved IP at connect; block reserved ranges. | Audit event logged; request dropped. |
| `30x` redirect to metadata IP | Upstream returns `Location: http://169.254.169.254/` | Return `SandboxError::RedirectBlocked`; strip auth headers. | Audit event logged; connection closed. |
| Cert-pinned client rejects CA | TLS handshake alert | Return `SandboxError::CaRejectedByClient`. | Fail closed; operator reviews allowlist options. |
| `wasm` exceeds fuel or RAM | Infinite loop or memory bomb | Trap guest; kill worker cleanly; return `WasmError`. | `srxd` remains healthy; plugin quarantined. |
| `psychoscript` CVE or parity trigger | Unpatched escape or WASI JS `<=5 ms` | Disable `PtcRuntime` or swap to `srx-ptc` per [ADR-0007](../adr/sandbox.md). | Fall back to `WASI 0.3` execution. |

---

## 5. Verification and Fault-Injection Matrix

CI enforces every row below before merging changes to `srx-policy`, `srx-sandbox`, or `srx-wasm`.

| ID | Target Subsystem | Verification Method | Fault / Adversarial Case | Pass Criterion |
| :--- | :--- | :--- | :--- | :--- |
| `V-01` | `Cedar` invariants | Offline `Z3` via `srx-verify` | Attempt `ForcePush` as `Agent`, `Worker`, `Plugin`, `Peer`. | `InvariantReport::Verified`; zero reachable `Allow` paths. |
| `V-02` | `Cedar` taint block | Offline `Z3` + unit tests | `tainted_by_untrusted_read = true`, `egress_tier != AirgapLocal`, unapproved. | `PolicyEffect::Deny` across all combinations. |
| `V-03` | `@advice` middleware | Unit + property tests | Bare `permit` annotated with `@advice("require_approval")` and `human_approved = false`. | Returns `PolicyEffect::RequireApproval`, never `Allow`. |
| `V-04` | `OPA` deny-wins | Unit + fault injection | `OPA` returns `allow` on `Cedar` `forbid`; `OPA` bundle expired or corrupt. | `Cedar` `forbid` wins; stale bundle fails closed. |
| `V-05` | Axis gate | Integration test | Launch `DarkFactory` × `Tier3` with no override and with expired override. | Hard-blocked with audit row; valid signed override works for one session only. |
| `V-06` | `TrustRank` + receipts | Property test | Expired or wrong-hash `DeclassificationReceipt` on `NetworkEgress`. | Rejected with `PolicyError::ReceiptExpired` or signature error. |
| `V-07` | Config precedence | Integration test | Untrusted repo `.srx/config.toml` sets `Tier3`, `InternetRelay`, or custom LLM URL. | Rejected; built-in `PairXp` × `Tier2` × `AirgapLocal` retained. |
| `V-08` | `srx-sandbox-sys` `pre_exec` | `Miri` + Linux CI | Inspect allocations and FD leaks across Landlock + `seccompiler` trampoline. | Zero heap allocations after `fork`; zero `Miri` UB on shared helpers. |
| `V-09` | Linux `<6.7` + Seatbelt | Fault injection | Request `AirgapLocal` on mocked Landlock `ABI::V1` or macOS Seatbelt without proxy. | Returns `SandboxError::InsufficientAirgap`; never downgrades silently. |
| `V-10` | `Tier3` isolation | Integration test | Inspect `/proc/<pid>/environ` and open FDs inside `Tier3` child. | Zero host tokens, zero `SSH_AUTH_SOCK`, zero control sockets; residual risk audited. |
| `V-11` | SSRF IPv4/IPv6 | Proxy test suite | Target `169.254.169.254`, `127.0.0.1`, `100.64.0.1`, `fe80::1`, `fc00::1`, `::1`, `::ffff:169.254.169.254`, RFC1918. | All blocked outside permitted `LanVpnMesh` RFC1918 rules. |
| `V-12` | DNS rebinding + `30x` | Adversarial proxy test | First DNS returns public IP, second returns `127.0.0.1`; `302` to metadata IP. | Pinned IP prevents rebind; `302` blocked and auth headers stripped. |
| `V-13` | Credential scrubbing | Fuzz + chunk-split test | Split base64, URL, hex, and JSON-unicode secrets across TCP chunk boundaries. | Scrubber redacts every encoding variant; zero tokens in traces. |
| `V-14` | Cert-pinned binary | Integration test | Child binary rejects session CA during TLS handshake. | Fails closed with `CaRejectedByClient`; zero blind `CONNECT` tunnel. |
| `V-15` | `Argon2id` KDF helper | Memory + process test | Run 50 concurrent derivations with `64 MiB` memory cost. | `srxd` RSS stays `<50 MB`; helper exits and buffers zeroize. |
| `V-16` | `WASI 0.3` CAS + caps | Security test | Swap file on disk after hash check; trigger infinite loop and OOM guest. | Immutable CAS FD blocks TOCTOU; fuel/RAM traps kill guest cleanly. |
| `V-17` | `psychoscript` PTC | Security + durability test | Attempt OS access; hit step cap; suspend `toBytes`, restart `srxd`, resume. | Zero ambient access; step trap works; checkpoint resumes through `AgentPolicyGate`. |
| `V-18` | `srx doctor` | Cross-OS CI matrix | Run `srx doctor --json` on Linux, macOS, and Windows runners. | Accurate capability flags, ABI versions, and airgap badges emitted. |
| `V-19` | Supply chain | `cargo-deny` + `cargo tree` | Check licenses for `srx-policy`, `srx-sandbox`, `srx-wasm` and verify no K8s crates. | Only allowlisted licenses; zero `kube`/`k8s-openapi`/`spiffe` crates. |
