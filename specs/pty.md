# Normative Specification: `srx-pty` and `srx-oracle`

* **Author:** Sarvex (sarvex.jatasra@gmail.com)
* **Date:** 2026-12-19
* **Phase:** /egm-draft (Normative Specification)
* **Standard:** ASD-STE100 Issue 9
* **Owned Crates:** `srx-pty`, `srx-oracle`
* **Frozen ADRs:** [ADR-0005: VT Parser Backend](../adr/vt.md), [ADR-0007: PTC and Extension Boundary](../adr/sandbox.md)
* **Cross-References:** [ADR Index](../adr/README.md) | [Sharbh Concept Brief](../design/sharbh.md) | [Terminal Spec](../features/terminal.md) | [Verification Spec](../features/verification.md) | [Token Spec](../features/tokens.md) | [Security Spec](../features/security.md) | [Surfaces Spec](../features/surfaces.md) | [Alacritty Dossier](../design/alacritty/README.md) | [Ghostty Dossier](../design/ghostty/README.md) | [opencode-pty Dossier](../design/opencode-pty/README.md) | [Orca Dossier](../design/orca/README.md) | [Trinity Dossier](../design/trinity/README.md) | [Mycelium Dossier](../design/mycelium/README.md) | [Workspace Rules](../AGENTS.md)

This document defines normative contracts for `srx-pty` and `srx-oracle`. Both crates target Rust Edition `2024`, Cargo resolver `3`, stable toolchain `1.100.x`, and rolling MSRV `1.92.0+`.

All code, traits, schemas, and tests follow Sharbh clean-room `MIT` rules. Zero source code, prompts, templates, or schemas come from `trinity/`, `mycelium/`, `yantra/`, or `omo`. Dependencies stay inside the Cargo allowlist in [AGENTS.md](../AGENTS.md).

---

## 1. Architecture and Boundaries

### 1.1 `srx-pty`: Persistent Workspace-Group Terminal Multiplexer

`srx-pty` runs as one OS process per workspace group. It sits outside the `srxd` process group so daemon crashes keep interactive shells alive. Base RSS stays below `15 MB`. Cold start completes below `50 ms`.

Each terminal session owns three synchronous threads: one blocking reader, one blocking writer, and one VT actor. The VT actor owns the `Term` grid and all `VtBackend` state. No async Tokio task holds `FairMutex<Term>`, and zero locks cross `.await`.

```mermaid
flowchart LR
    Srxd["srxd Control Daemon"] -->|"UDS or Named Pipe (N-1 Skew)"| Ctl["srx-pty Control Loop (Async)"]
    Keyring["OS Keyring Secret"] -->|"Reconnect Proof"| Ctl
    Ctl -->|"Bounded Command Channel"| Actor["Sync VT Actor Thread (Per PTY)"]
    Reader["Sync PTY Reader Thread"] -->|"8 KiB or 1 ms Coalesced Chunks"| Actor
    Actor -->|"Ordered Write Queue (16 MiB Cap)"| Writer["Sync PTY Writer Thread"]
    Actor --> Vt["VtBackend Trait (alacritty_terminal)"]
    Actor --> Osc["4096-Byte Capped OSC Parser"]
    Reader --- OsPty["Unix PTY or Windows ConPTY"]
    Writer --- OsPty
    OsPty --- Child["Supervised Child Process Group"]
    Osc -->|"OSC 133 Blocks"| Cas["CAS Raw Store and Stage 2 Filter"]
    Osc -->|"OSC 7501 and 7577"| Srxd
    Actor -->|"10-15 Hz Snapshot"| A11y["AccessKit Double Buffer"]
```

Key boundaries for `srx-pty`:

* **Cardinality:** Spawn one `srx-pty` shim per workspace group. Multiple sessions and panes share that shim.
* **No daemon eviction:** The host lease broker never evicts `srx-pty` while any child PTY stays alive.
* **Separate sockets:** Bind one control socket per workspace group outside child mount and environment scopes. `Tier 3` children inherit zero control sockets or tokens.
* **Dual process modes:** Support interactive `pty` mode (Unix PTY or Windows ConPTY) and merged `pipe` mode (stdout and stderr to a file without TTY allocation).
* **Swappable VT core:** Default to pure-Rust `alacritty_terminal 0.26.x` (`Apache-2.0`) plus `vte 0.15.x`. Gate `libghostty-vt 1.0.2` (`MIT`) behind the non-default `ghostty-vt` Cargo feature per [ADR-0005](../adr/vt.md).
* **First-party fallback path:** If upstream crates stall or miss protocol needs, fork `Apache-2.0` `alacritty_terminal` with attribution or build clean-room `srx-vt`.
* **Platform support:** Run Unix PTY on macOS and Linux. Run ConPTY on Windows.

### 1.2 `srx-oracle`: Separate-Namespace Blind Holdout Barrier

`srx-oracle` grades agent outputs against hidden holdout checks. It runs inside its own OS mount namespace on local hosts. In cluster mode, it runs inside a separate Kubernetes namespace, service account, and object bucket. Idle RSS stays below `30 MB`.

`srx-oracle` owns `srx-oracle.db` as its exclusive single writer. `srx-agent` holds zero filesystem, socket, or database permissions to `srx-oracle.db` or holdout fixtures. Cross-boundary payloads pass only through typed `AuthorView` and `AuditorView` structs.

```mermaid
flowchart LR
    Agent["srx-agent (Author Lane)"] -->|"AuthorView Bundle (No Holdout Fields)"| Gate["srx-oracle Admission Gate"]
    subgraph Ns["Isolated Mount Namespace or K8s Namespace"]
        Gate --> Custody["O_RDONLY and O_NOFOLLOW Custody Hasher"]
        Custody --> OracleDb["srx-oracle.db (WAL, synchronous=FULL)"]
        OracleDb -->|"Pre-Execution Cap Decrement"| Runner["RO-Mount Holdout Probe Runner"]
        Runner --> PostHash["Post-Run Tree Hash (read_only_verified)"]
        PostHash --> ViewBuild["AuditorView Verdict Builder"]
    end
    ViewBuild -->|"AuditorView Only"| Agent
    OracleDb -->|"Idempotent Receipt Mirror"| AuditDb["srx-audit.db (Append-Only Chain)"]
```

Key boundaries for `srx-oracle`:

* **No shared direct channel:** Author processes and holdout evaluators never share writable files, environment variables, or raw logs.
* **Epistemic split:** Tag every check as `Bucket D` (deterministic byte, AST, crypto, or replay check) or `Bucket N` (probabilistic model check). `Bucket N` cannot override any `Bucket D` failure.
* **Explicit clock:** Require callers to supply `eval_utc` for time-sensitive checks. Do not read ambient wall clocks inside verifiers.
* **Two-halves liveness:** Every detector passes one clean control and one planted positive before it grades target artifacts. An inert detector returns `VerificationEnvelope::Error` with reason `DetectorInert`.
* **Zero secret inheritance:** Holdout runners start with a scrubbed environment, read-only target mounts, and zero network egress.

### 1.3 Crate Budget and Toolchain Baseline

| Crate | Cardinality | Base / Idle RSS | Cold Start | Default Unsafe Policy | Primary Dependencies |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `srx-pty` | 1 per workspace group | `< 15 MB` | `< 50 ms` | `#![deny(unsafe_code)]` (OS FFI leaf only) | `alacritty_terminal 0.26.x`, `vte 0.15.x`, `portable-pty 0.9.x`, `serde`, `sha2`, `hmac`, `subtle`, `zeroize` |
| `srx-oracle` | 1 per isolated namespace | `< 30 MB` | `< 120 ms` | `#![forbid(unsafe_code)]` | `rusqlite` (bundled SQLite), `serde`, `serde_json`, `sha2`, `thiserror`, `zeroize` |

Both crates reject `openssl-sys` and copyleft dependencies via `cargo-deny` and `cargo tree`. The optional `--features ghostty-vt` flag on `srx-pty` pulls Zig `0.17+` and C++ libraries (`simdutf`, Highway, Wuffs). CI audits those artifacts in the non-Cargo SBOM only when that feature builds.

---

## 2. Normative Rust Traits and Data Types

### 2.1 `srx-pty` Identifiers, Offsets, and Protocol Types

All wire and manifest types use typed newtypes so byte offsets, sequence numbers, and process IDs never mix silently.

```rust
use serde::{Deserialize, Serialize};

/// Opaque identifier for a workspace group (one srx-pty mux per group).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct WorkspaceGroupId(pub [u8; 16]);

/// Opaque identifier for a single PTY or pipe session.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct SessionId(pub [u8; 16]);

/// Monotonic per-session output sequence number (strictly increases per chunk).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct SeqId(pub u64);

/// Absolute UTF-8 byte offset inside raw session replay or text buffers.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct ByteOffset(pub u64);

/// Active VT backend kind recorded inside SessionManifest.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VtBackendKind {
    AlacrittyTerminal,
    LibghosttyVt,
}

/// Terminal dimensions in cells and optional pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridSize {
    pub cols: u16,
    pub rows: u16,
    pub cell_width_px: u16,
    pub cell_height_px: u16,
}

/// Authoritative exit status of the session child process.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ChildExitStatus {
    Running,
    Exited { code: i32 },
    Signaled { signal: i32 },
    ReapedOrphan { reason_code: u16 },
}

/// Wire protocol version pair for N-1 compatibility checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtoVersion {
    pub major: u16,
    pub minor: u16,
}
```

### 2.2 `VtBackend` Trait and Actor-Safe Snapshot Model

`VtBackend` is `Send` only for construction and move onto its owning actor thread. Once started, the actor thread owns `VtBackend` exclusively. No method returns borrowed references into the underlying grid or FFI handle.

```rust
/// Result of feeding one bounded slice of PTY bytes into the VT engine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseOutcome {
    pub bytes_consumed: usize,
    pub dirty_rows: Vec<u16>,
    pub sync_frame_active: bool,
    pub osc_events: Vec<OscEvent>,
    pub title_update: Option<String>,
    pub truncated_osc_count: u64,
}

/// Owned screen snapshot safe to send across threads and AccessKit buffers.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VtSnapshot {
    pub seq_id: SeqId,
    pub size: GridSize,
    pub cursor_col: u16,
    pub cursor_row: u16,
    pub alt_screen: bool,
    pub visible_lines: Vec<String>,
    pub truncated_before: Option<ByteOffset>,
}

/// Clean-room trait abstracting alacritty_terminal and optional libghostty-vt.
///
/// Implementations never perform blocking PTY writes or IPC inside callbacks.
/// Actor code never holds a Mutex or FairMutex across any async `.await`.
pub trait VtBackend: Send + 'static {
    fn kind(&self) -> VtBackendKind;

    /// Parses at most `max_bytes` from `input` within one parse slice.
    fn advance(&mut self, input: &[u8], max_bytes: usize) -> Result<ParseOutcome, PtyError>;

    /// Resizes the grid atomically with any OS PTY resize event.
    fn resize(&mut self, size: GridSize) -> Result<VtSnapshot, PtyError>;

    /// Emits an owned snapshot for client attach, handover, or AccessKit.
    fn snapshot(&self, seq_id: SeqId, max_bytes: usize) -> Result<VtSnapshot, PtyError>;

    /// Serializes bounded VT state for live shim binary handover (4 MiB cap).
    fn encode_handover(&self, max_bytes: usize) -> Result<Vec<u8>, PtyError>;

    /// Restores VT state from a handover blob produced by a compatible shim.
    fn restore_handover(&mut self, blob: &[u8]) -> Result<(), PtyError>;
}
```

### 2.3 Bounded `OSC 133`, `OSC 7501`, and `OSC 7577` Types

The `OSC` parser runs as a pure-Rust state machine capped at `4,096` payload bytes per sequence. Any sequence that exceeds `4,096` bytes aborts capture, discards bytes until `BEL` or `ST`, and increments `truncated_osc_count`.

```rust
/// Hard byte cap for one OSC payload (enforced before UTF-8 validation).
pub const MAX_OSC_PAYLOAD_BYTES: usize = 4_096;

/// Semantic prompt and command boundary markers per OSC 133.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mark", rename_all = "snake_case")]
pub enum Osc133Mark {
    PromptStart,
    CommandStart,
    CommandExecuted,
    CommandFinished { exit_code: Option<i32> },
}

/// Agent lifecycle status emitted via OSC 7501.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Running,
    WaitingApproval,
    WaitingInput,
    Blocked,
    Completed,
    Failed,
}

/// Parsed, length-capped OSC event emitted by the VT actor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OscEvent {
    Prompt133 {
        seq_id: SeqId,
        mark: Osc133Mark,
        command_offset: ByteOffset,
    },
    Status7501 {
        seq_id: SeqId,
        state: AgentState,
        detail: Option<String>,
    },
    Resume7577 {
        seq_id: SeqId,
        token_verified: bool,
        resume_id: String,
    },
}
```

`OSC 7577` resume hints take effect only when an HMAC token bound to the active session matches (`token_verified == true`). Unauthenticated `OSC 7577` sequences are dropped and counted inside diagnostic metrics.

### 2.4 `SessionManifest`, `HandoverFrame`, and `FencedWrite`

`SessionManifest` serves daemon-restart reconnect when `srx-pty` stays alive. `HandoverFrame` serves live `srx-pty` binary upgrade when a new shim replaces an old shim.

```rust
/// Hard cap for each PTY handover snapshot blob.
pub const MAX_HANDOVER_BLOB_BYTES: usize = 4 * 1024 * 1024;

/// Metadata record returned by srx-pty during srxd restart reconnect.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionManifest {
    pub session_id: SessionId,
    pub workspace_group_id: WorkspaceGroupId,
    pub shim_pid: u32,
    pub ctl_sock: String,
    pub vt_backend: VtBackendKind,
    pub last_seq_id: SeqId,
    pub child_exit_status: ChildExitStatus,
    pub proto_version: ProtoVersion,
}

/// Live shim binary upgrade payload sent during prepareHandover.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoverFrame {
    pub session_id: SessionId,
    pub proto_version: ProtoVersion,
    pub last_seq_id: SeqId,
    pub grid_size: GridSize,
    pub vt_state_len: u32,
    pub vt_state_sha256: [u8; 32],
    pub pending_output_tail: Vec<u8>,
}

/// Foreground-pgid fenced write request (CMD_FENCED_WRITE).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FencedWriteRequest {
    pub session_id: SessionId,
    pub expected_fg_pgid: u32,
    pub expected_seq_id: SeqId,
    pub idempotency_key: [u8; 16],
    pub payload: Vec<u8>,
}

/// Outcome of a CMD_FENCED_WRITE operation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum FencedWriteOutcome {
    Written { bytes: usize },
    FenceMismatch { actual_fg_pgid: u32, actual_seq_id: SeqId },
    SessionClosed { exit_status: ChildExitStatus },
    BackpressureLimit,
}
```

### 2.5 `srx-pty` Supervision and Control Traits

```rust
/// Trait for platform-specific PTY creation and supervised child reaping.
pub trait PtySupervisor: Send + Sync + 'static {
    /// Verifies that the control socket path passes APFS/POSIX link() probes.
    fn probe_socket_link(&self, dir_fd: &OwnedDirRef) -> Result<(), PtyError>;

    /// Reaps the full child process group with zero surviving orphans.
    fn terminate_group(&self, session_id: SessionId, grace_ms: u64) -> Result<ChildExitStatus, PtyError>;

    /// Reads the deepest foreground process group ID attached to the PTY.
    fn foreground_pgid(&self, session_id: SessionId) -> Result<u32, PtyError>;
}

/// Opaque directory handle opened without symlink traversal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnedDirRef {
    pub dev: u64,
    pub ino: u64,
}

/// Structured error codes returned across srx-pty IPC.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum PtyError {
    #[error("protocol major mismatch: daemon={daemon:?}, shim={shim:?}")]
    ProtocolMajorMismatch { daemon: ProtoVersion, shim: ProtoVersion },
    #[error("protocol minor skew exceeds N-1 window: daemon={daemon:?}, shim={shim:?}")]
    ProtocolSkewRejected { daemon: ProtoVersion, shim: ProtoVersion },
    #[error("reconnect secret authentication failed")]
    ReconnectAuthFailed,
    #[error("handover payload exceeds 4 MiB cap: {bytes} bytes")]
    HandoverTooLarge { bytes: usize },
    #[error("APFS or POSIX socket link probe failed: {reason}")]
    SocketLinkUnsupported { reason: String },
    #[error("VT backend error: {reason}")]
    VtFailure { reason: String },
    #[error("PTY session not found")]
    SessionNotFound,
    #[error("controller lease required for write or resize")]
    ObserverReadOnly,
}
```

### 2.6 `srx-oracle` Information Barrier, Custody, and Envelope Types

`AuthorView` and `AuditorView` are separate structs. Both carry `#[serde(deny_unknown_fields)]`. Neither struct can deserialize fields from the other view. `AuditorView` omits holdout paths, assertion bodies, expected values, and research notes at compile time.

```rust
/// Explicit UTC timestamp passed into deterministic verifiers (RFC 3339).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EvalUtc(pub String);

/// SHA-256 digest of canonical bundle or tree content.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Sha256Digest(pub [u8; 32]);

/// SHA-384 digest for descriptor-pinned file custody records.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Sha384Digest(pub [u8; 48]);

/// Epistemic check class separating deterministic and probabilistic lanes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckBucket {
    /// Deterministic byte, AST, crypto, or replay oracle.
    BucketD,
    /// Probabilistic model or heuristic check (cannot override BucketD).
    BucketN,
}

/// Author-submitted view sent across the barrier into srx-oracle.
///
/// Rejects unknown fields so injected holdout overrides fail immediately.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorView {
    pub run_id: [u8; 16],
    pub task_id: String,
    pub candidate_bundle_sha256: Sha256Digest,
    pub candidate_tree_sha384: Sha384Digest,
    pub eval_utc: EvalUtc,
    pub requested_suite_id: String,
}

/// Public verdict view returned from srx-oracle to srx-agent.
///
/// Physically omits holdout paths, raw stdout/stderr, and assertion source.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditorView {
    pub run_id: [u8; 16],
    pub receipt_id: [u8; 16],
    pub suite_id: String,
    pub bucket: CheckBucket,
    pub envelope: VerificationEnvelope,
    pub read_only_verified: bool,
    pub probes_remaining: u32,
    pub pre_tree_sha384: Sha384Digest,
    pub post_tree_sha384: Sha384Digest,
}

/// Normative 8-variant verification result envelope.
///
/// Unknown, TimedOut, Unsupported, and Error never convert to Verified.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VerificationEnvelope {
    Verified,
    BoundedVerified { bound: u64 },
    CounterexampleFound,
    Violated,
    Unknown { reason: String },
    TimedOut,
    Unsupported,
    Error { code: String },
}

/// Descriptor-pinned file custody record built with O_RDONLY | O_NOFOLLOW.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustodyEntry {
    pub rel_path: String,
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime_ns: i64,
    pub sha384: Sha384Digest,
}

/// Immutable receipt mirrored idempotently from srx-oracle.db to srx-audit.db.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OracleReceipt {
    pub receipt_id: [u8; 16],
    pub run_id: [u8; 16],
    pub suite_id: String,
    pub pre_tree_sha384: Sha384Digest,
    pub post_tree_sha384: Sha384Digest,
    pub read_only_verified: bool,
    pub bucket: CheckBucket,
    pub envelope: VerificationEnvelope,
    pub probes_consumed_total: u32,
    pub probes_remaining: u32,
    pub eval_utc: EvalUtc,
}

/// Core trait implemented by srx-oracle inside its isolated namespace.
pub trait OracleBarrier: Send + Sync + 'static {
    /// Verifies bundle custody, decrements probe cap, runs RO probe, returns AuditorView.
    fn evaluate(&self, view: AuthorView) -> Result<AuditorView, OracleError>;

    /// Lists unmirrored receipts for idempotent replication to srx-audit.db.
    fn pending_receipts(&self, limit: usize) -> Result<Vec<OracleReceipt>, OracleError>;

    /// Marks receipts mirrored after srx-audit.db commits the row chain.
    fn ack_receipts(&self, receipt_ids: &[[u8; 16]]) -> Result<(), OracleError>;
}

/// Structured error codes returned by srx-oracle.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum OracleError {
    #[error("probe budget exhausted for suite {suite_id}")]
    ProbeBudgetExhausted { suite_id: String },
    #[error("symlink or non-regular file rejected during custody walk: {rel_path}")]
    CustodySymlinkRejected { rel_path: String },
    #[error("target tree mutated during read-only probe")]
    ReadOnlyViolation,
    #[error("unknown or extra field rejected by barrier schema")]
    BarrierSchemaViolation,
    #[error("two-halves detector self-test failed: {detector_id}")]
    DetectorInert { detector_id: String },
    #[error("namespace isolation check failed: {reason}")]
    IsolationCheckFailed { reason: String },
}
```

---

## 3. Wire, Storage, and Configuration Contracts

### 3.1 `srx-pty` Protocol Version Skew and Reconnect Contract

Every connection between `srxd` and `srx-pty` begins with a length-prefixed handshake frame. That frame holds `ProtoVersion`, `WorkspaceGroupId`, and an HMAC-SHA256 reconnect proof.

| Condition | Required Behavior |
| :--- | :--- |
| `daemon.major == shim.major` and `daemon.minor == shim.minor` | Accept connection immediately. |
| `daemon.major == shim.major` and `abs(daemon.minor - shim.minor) == 1` | Accept in `N-1` compatibility mode. Ignore unknown optional trailing fields in non-barrier frames only. |
| `daemon.major == shim.major` and `abs(daemon.minor - shim.minor) >= 2` | Reject with `ProtocolSkewRejected`. Never apply silent `N-2` fallback. |
| `daemon.major != shim.major` | Reject with `ProtocolMajorMismatch`. Prompt the user to drain or restart the workspace group. |

The daemon-to-shim reconnect secret lives in the OS keyring (`Keychain` on macOS, `Secret Service` / kernel keyring on Linux, `DPAPI` / Credential Manager on Windows). It stays separate from ephemeral client and worker capability tokens. On `srxd` restart, the new `srxd` loads the secret and opens the shim socket. It signs a fresh nonce challenge and verifies peer credentials before it reads `SessionManifest`.

### 3.2 `SessionManifest` Reconnect vs `prepareHandover` Binary Upgrade

Sharbh separates daemon restart recovery from shim binary upgrade into two distinct state machines.

```mermaid
flowchart TD
    Event["Lifecycle Event"] --> Branch{"Event Kind"}
    Branch -->|"srxd Restart (Same srx-pty PID)"| Reconnect["Load OS-Keyring Reconnect Secret"]
    Reconnect --> Challenge["HMAC Nonce Challenge and Peer Cred Check"]
    Challenge --> Manifest["Read SessionManifest List"]
    Manifest --> Resume["Replay Missing Bytes Since last_seq_id"]

    Branch -->|"srx-pty Binary Upgrade"| Spawn["Spawn New srx-pty Binary in Group"]
    Spawn --> Freeze["CMD_FENCED_WRITE Freeze on Old Shim"]
    Freeze --> Swap["prepareHandover (Max 4 MiB Blob per PTY)"]
    Swap --> Verify["Verify vt_state_sha256 and ProtoVersion"]
    Verify -->|"Pass"| Cutover["Atomic Socket Rename and Adopt PTY FDs"]
    Verify -->|"Fail"| Rollback["Unfreeze Old Shim and Kill New Shim"]
```

Wire command opcodes on the `srx-pty` control channel:

| Opcode | Name | Direction | Max Payload | Guarantee |
| :--- | :--- | :--- | :--- | :--- |
| `0x01` | `CMD_HELLO` | `srxd -> srx-pty` | `4 KiB` | Verifies `ProtoVersion`, peer credentials, and keyring HMAC proof. |
| `0x02` | `CMD_LIST_MANIFESTS` | `srxd -> srx-pty` | `1 MiB` resp | Returns one `SessionManifest` per active or exited-unreaped session. |
| `0x03` | `CMD_ATTACH` | `srxd -> srx-pty` | `8 MiB` frame | Promotes at most one controller; replays output after `last_seq_id`. |
| `0x04` | `CMD_FENCED_WRITE` | `srxd -> srx-pty` | `1 MiB` | Writes bytes only if `actual_fg_pgid` and `actual_seq_id` match expected values. |
| `0x05` | `CMD_PREPARE_HANDOVER` | `srxd -> srx-pty` | `4 MiB` / PTY | Freezes writes, flushes tail, emits `HandoverFrame` and `SCM_RIGHTS` PTY FD. |
| `0x06` | `CMD_COMMIT_HANDOVER` | `srxd -> srx-pty` | `4 KiB` | Transfers ownership after new shim validates `vt_state_sha256`. |
| `0x07` | `CMD_ABORT_HANDOVER` | `srxd -> srx-pty` | `4 KiB` | Unfreezes old shim and preserves active sessions on upgrade failure. |
| `0x08` | `CMD_RESIZE` | `srxd -> srx-pty` | `1 KiB` | Runs OS PTY resize and `VtBackend::resize` as one atomic actor command. |
| `0x09` | `CMD_KILL_GROUP` | `srxd -> srx-pty` | `1 KiB` | Terminates the full supervised child process group with grace timeout. |

Payloads larger than `64 KiB` use `memfd_create` (`F_SEAL_SHRINK | F_SEAL_GROW`) on Linux or `shm_open` with immediate `shm_unlink` on macOS, passed via `SCM_RIGHTS`. On Windows, large payloads use anonymous shared memory sections inside a restricted Named Pipe session.

### 3.3 Lockless Socket Claim and APFS `link()` Probe

Before `srx-pty` binds its canonical socket path, it runs a startup probe for Unix socket hard-link semantics on the target filesystem:

1. Create a temporary directory inside the owner-only (`0700`) runtime folder.
2. Bind a probe Unix socket named `.probe-<random>`.
3. Call `link(".probe-<random>", ".probe-link-<random>")`.
4. Verify both paths resolve to the same inode (`st_dev`, `st_ino`) and unlink both paths.

If the filesystem returns `ENOTSUP`, `EOPNOTSUPP`, `EINVAL`, or an inode mismatch, `srx-pty` returns `SocketLinkUnsupported`. It then falls back to an exclusive `flock(LOCK_EX | LOCK_NB)` guard file. When the probe succeeds, `srx-pty` runs a lockless claim. It binds private `.p<hex>` and calls exclusive `link()` to the target path. On `EEXIST`, it proves the incumbent dead via `connect()`, then calls atomic `rename()`.

### 3.4 Backpressure, Batching, and Supervision Defaults

| Parameter | Normative Default | Enforcement Rule |
| :--- | :--- | :--- |
| Reader batch window | `8 KiB` or `1 ms` | Flush immediately before any non-output event (`OSC`, resize, exit). |
| Foreground VT parse slice | `2 ms` | Yield back to control queue after `2 ms` or `64 KiB`, whichever occurs first. |
| `FlowControl` high / low water | `100 KB` / `5 KB` | Pause PTY reads above `100 KB` unread; resume below `5 KB`. |
| Write queue cap per PTY | `16 MiB` | Return `BackpressureLimit` to controllers when full. |
| Slow observer disconnect | `4 MiB` buffered | Disconnect stalled read-only observers; never block the controller or child. |
| `OSC` payload hard cap | `4,096` bytes | Abort capture on overflow; discard to `BEL` or `ST`; count truncation. |
| `AccessKit` snapshot rate | `10-15 Hz` | Double-buffer snapshots on `OSC 133` or `OSC 7501` boundaries; suppress spinners. |
| `read_rows` response cap | `1 MiB` JSON | Bound payload inside the `8 MiB` transport frame limit. |
| Child group grace timeout | `3,000 ms` | Send `SIGTERM` (or console break), wait `3,000 ms`, then force-kill group. |
| Restart backoff ladder | `200 ms -> 2 s -> 10 s -> 30 s` | Quarantine unstable shim helper after `5` crashes in `60 s`. |

Platform child supervision guarantees zero orphaned descendants:

* **Linux:** Place each session inside a dedicated cgroup v2 leaf, set `PR_SET_PDEATHSIG(SIGKILL)` on direct children, and write `1` to `cgroup.kill` on group teardown.
* **macOS:** Track PIDs with `kqueue` (`EVFILT_PROC`, `NOTE_EXIT`, `NOTE_TRACK`), isolate process groups with `setpgid(0, 0)`, and send negative-PGID signals on teardown.
* **Windows:** Attach each ConPTY child to a Job Object configured with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.

### 3.5 `srx-oracle.db` Storage Schema and Pre-Execution Decrement

`srx-oracle` opens `srx-oracle.db` with `PRAGMA journal_mode = WAL;`, `PRAGMA synchronous = FULL;`, `PRAGMA foreign_keys = ON;`, and an exclusive startup lock. File permissions are `0600` owned by the oracle UID inside its isolated mount namespace.

```sql
CREATE TABLE probe_budgets (
    suite_id            TEXT PRIMARY KEY,
    max_probes          INTEGER NOT NULL CHECK (max_probes >= 0),
    probes_consumed     INTEGER NOT NULL CHECK (probes_consumed >= 0 AND probes_consumed <= max_probes),
    updated_utc         TEXT NOT NULL
) STRICT;

CREATE TABLE probe_executions (
    receipt_id              BLOB PRIMARY KEY CHECK (length(receipt_id) = 16),
    run_id                  BLOB NOT NULL CHECK (length(run_id) = 16),
    suite_id                TEXT NOT NULL REFERENCES probe_budgets(suite_id),
    candidate_bundle_sha256 BLOB NOT NULL CHECK (length(candidate_bundle_sha256) = 32),
    pre_tree_sha384         BLOB NOT NULL CHECK (length(pre_tree_sha384) = 48),
    post_tree_sha384        BLOB,
    read_only_verified      INTEGER NOT NULL DEFAULT 0 CHECK (read_only_verified IN (0, 1)),
    bucket                  TEXT NOT NULL CHECK (bucket IN ('bucket_d', 'bucket_n')),
    envelope_json           TEXT,
    status                  TEXT NOT NULL CHECK (status IN ('reserved', 'completed', 'crashed')),
    eval_utc                TEXT NOT NULL,
    mirrored_to_audit       INTEGER NOT NULL DEFAULT 0 CHECK (mirrored_to_audit IN (0, 1))
) STRICT;

CREATE TABLE detector_liveness (
    detector_id         TEXT PRIMARY KEY,
    detector_version    TEXT NOT NULL,
    clean_control_ok    INTEGER NOT NULL CHECK (clean_control_ok IN (0, 1)),
    planted_positive_ok INTEGER NOT NULL CHECK (planted_positive_ok IN (0, 1)),
    checked_utc         TEXT NOT NULL
) STRICT;
```

```mermaid
flowchart LR
    Req["AuthorView Request"] --> Check["Verify Schema and Liveness"]
    Check --> Hash1["O_RDONLY and O_NOFOLLOW Pre-Tree Hash"]
    Hash1 --> Dec["BEGIN IMMEDIATE: Decrement Budget and Insert 'reserved'"]
    Dec --> Commit["COMMIT WAL (synchronous=FULL)"]
    Commit --> Run["Run Probe on RO Mount (Zero Egress)"]
    Run --> Hash2["Post-Tree Hash and Compare"]
    Hash2 --> Fin["UPDATE Row to 'completed' with Envelope"]
    Fin --> Ret["Return AuditorView Only"]
    Fin --> Mirror["Idempotent Mirror to srx-audit.db"]
```

If `srx-oracle` crashes after `COMMIT` and before probe completion, the `reserved` row stays committed. Startup recovery marks stale `reserved` rows as `crashed` with `envelope = Error { code: "OracleCrash" }`. It never refunds the consumed probe.

### 3.6 `O_RDONLY | O_NOFOLLOW` Custody and `read_only_verified`

Every file read for custody checks and target setup follows four mandatory steps:

1. Open each directory segment with `openat(..., O_RDONLY | O_DIRECTORY | O_NOFOLLOW)`. Reject Windows reparse points.
2. Open each leaf file with `O_RDONLY | O_NOFOLLOW`.
3. Call `fstat(fd)` and verify `S_ISREG(st_mode)`. Reject FIFOs, sockets, device nodes, and symlinks with `CustodySymlinkRejected`.
4. Stream file contents in `64 KiB` chunks through `SHA-384`. Record `(rel_path, dev, ino, size, mtime_ns, sha384)`.

Before probe execution, `srx-oracle` hashes the staged candidate tree into `pre_tree_sha384`. It mounts the tree read-only inside the probe namespace (`MS_RDONLY | MS_NOSUID | MS_NODEV | MS_NOEXEC`). After probe exit, it hashes the tree again into `post_tree_sha384`. It reuses cached entries only when `(dev, ino, size, mtime_ns)` and mount flags match. It sets `read_only_verified = true` only when `pre_tree_sha384 == post_tree_sha384` and mount flags match.

### 3.7 Configuration Surface (`.srx/pty.toml` and `.srx/oracle.toml`)

Untrusted repository files may tighten caps only. They may never raise probe budgets, weaken `O_NOFOLLOW` custody, bypass the keyring secret, or enable `libghostty-vt` FFI unexpectedly.

```toml
# .srx/pty.toml (tighten-only repo overrides)
[vt]
backend = "alacritty_terminal" # optional "libghostty_vt" requires user-global opt-in
osc_max_bytes = 4096           # repo may lower; cannot exceed 4096
parse_slice_ms = 2             # repo may lower; cannot exceed 2

[flow]
high_water_bytes = 102400      # 100 KB
low_water_bytes = 5120         # 5 KB
write_queue_bytes = 16777216   # 16 MiB max

[supervision]
group_grace_ms = 3000          # repo may lower; max 10000
```

```toml
# .srx/oracle.toml (user-global or operator-owned; repo cannot raise caps)
[isolation]
require_separate_mount_ns = true
require_zero_egress = true
verify_read_only_tree = true

[budget]
default_suite_max_probes = 8
mirror_batch_size = 32
```

---

## 4. Security, Privacy, and Failure Invariants

1. **Same-UID reconnect defense:** Never rely on `SO_PEERCRED` or `LOCAL_PEERCRED` alone to authorize daemon reconnect. Combine OS peer checks (`LOCAL_PEERCRED`, `LOCAL_PEERPID`, `LOCAL_PEERTOKEN` on macOS; `SO_PEERCRED` on Linux) with the OS-keyring-sealed HMAC reconnect secret.
2. **Zero secret leakage to PTY children:** Start `pipe` mode processes with only the explicit `env` map. Never inject daemon tokens, reconnect secrets, or bearer API keys into `pty` or `pipe` child environments.
3. **Zero `FairMutex` across `.await`:** CI enforces Clippy `await_holding_lock = "deny"` across `srx-pty`. Dedicated sync actor threads isolate `alacritty_terminal` and `libghostty-vt` handles from Tokio executors.
4. **Bounded parser memory:** Cap every `OSC` payload at `4,096` bytes before allocation or UTF-8 decode. Run `cargo-fuzz` over `OSC 133`, `OSC 7501`, `OSC 7577`, and handover blobs.
5. **Token-guarded `OSC 7577`:** Ignore `OSC 7577` resume hints that lack a valid session-scoped HMAC proof. Log counts and drop untrusted payload text.
6. **Zero silent protocol downgrade:** Reject `N-2` or older minor skew and any major mismatch. Never auto-restart a workspace group without user notice.
7. **Symlink and reparse rejection:** Reject symlinks, hard-link races, FIFOs, and Windows reparse points on `pipe` output paths, handover blobs, and `srx-oracle` custody walks.
8. **Zero orphan descendants:** Reap every descendant process via cgroup v2 (`cgroup.kill`), macOS `kqueue`, or Windows Job Objects. Record unconfirmed exits as `ChildExitStatus::ReapedOrphan` inside audit logs.
9. **Physical barrier enforcement:** `srx-oracle` rejects unknown JSON keys via `#[serde(deny_unknown_fields)]`. `AuditorView` cannot carry holdout paths, raw stdout, or assertion internals.
10. **Crash-safe probe budgets:** Commit `probes_consumed + 1` in `srx-oracle.db` (`WAL`, `synchronous=FULL`) before probe launch. Crashes, timeouts, and kills never refund probe budget.
11. **Fail-closed `VerificationEnvelope`:** Map `Unknown`, `TimedOut`, `Unsupported`, and `Error` to non-verified states. Never convert them to `Verified` or retry with unchanged hashes.
12. **Read-only double defense:** Pair OS read-only mounts and zero-egress network namespaces with `pre_tree_sha384 == post_tree_sha384` checks. Flag any mismatch as `ReadOnlyViolation` and emit an alert to `srx-audit.db`.
13. **Zero ambient secrets in `srx-oracle`:** Scrub environment variables and mount zero host credential files inside probe runners.
14. **Deterministic `Bucket D` precedence:** Reject any merge or release gate if a `Bucket D` check fails, even if all `Bucket N` checks return `Verified`.

---

## 5. Verification and Fault-Injection Matrix

| ID | Target | Test / Fault-Injection Scenario | Expected Pass Criterion | Lane |
| :--- | :--- | :--- | :--- | :--- |
| `PTY-01` | `srx-pty` | Kill (`SIGKILL`) and restart `srxd` while `10` interactive shells emit output. | Zero dropped bytes; exact `last_seq_id` resume; RSS stays `< 15 MB` base. | `Tier 1` |
| `PTY-02` | `srx-pty` | Rogue same-UID process connects to `srx-pty` socket without keyring secret. | Connection rejected with `ReconnectAuthFailed`; zero manifest data leaked. | `Tier 1` |
| `PTY-03` | `srx-pty` | Connect daemons at `N`, `N-1`, `N-2` minor versions and `M+1` major version. | `N` and `N-1` succeed; `N-2` emits `ProtocolSkewRejected`; `M+1` emits `ProtocolMajorMismatch`. | `Tier 0` |
| `PTY-04` | `srx-pty` | Live binary upgrade via `prepareHandover` with fault injection during `vt_state_sha256` check. | Corrupt blob triggers `CMD_ABORT_HANDOVER`; old shim stays alive with zero session loss. | `Tier 1` |
| `PTY-05` | `srx-pty` | Race `CMD_FENCED_WRITE` against a foreground editor launch that changes `fg_pgid`. | Returns `FenceMismatch`; zero keystrokes leak into the wrong process. | `Tier 1` |
| `PTY-06` | `srx-pty` | Run APFS `link()` probe on APFS, ext4, tmpfs, and mock `ENOTSUP` filesystem. | Valid FS uses lockless claim; `ENOTSUP` falls back cleanly to `flock`. | `Tier 1` |
| `PTY-07` | `srx-pty` | Replay `100 MB` flood stdout with `10-15 Hz` `AccessKit` reader attached. | `FlowControl` throttles cleanly; UI frame lag stays bounded; zero deadlock or `FairMutex` stall. | `Tier 1` |
| `PTY-08` | `srx-pty` | Fuzz `OSC 133`, `OSC 7501`, `OSC 7577`, and `HandoverFrame` with `100 KB` invalid inputs. | Zero panics; all `OSC` payloads cap at `4,096` bytes; bad `OSC 7577` tokens drop. | `Tier 2` |
| `PTY-09` | `srx-pty` | Spawn double-forked grandchildren on Linux, macOS, and Windows ConPTY, then kill session. | Zero active descendants after `3,000 ms` grace (cgroup v2, `kqueue`, Job Object). | `Tier 1` |
| `PTY-10` | `srx-pty` | Check both `alacritty_terminal` default and `--features ghostty-vt` builds via `VtBackend` suite. | Identical `VtSnapshot` and handover round-trip invariants; zero Zig in default build. | `Tier 2` |
| `PTY-11` | `srx-pty` | Run `proptest` on `resize` interleaved with output and client attach. | Atomic post-resize checkpoint always precedes subsequent bytes; zero grid desync. | `Tier 1` |
| `ORC-01` | `srx-oracle` | Attempt to open `srx-oracle.db` and holdout fixtures from `srx-agent` namespace. | Kernel returns `EACCES` or `ENOENT`; zero bytes read. | `Tier 1` |
| `ORC-02` | `srx-oracle` | Send `AuthorView` JSON with extra field `max_probes: 999`. | Rejected with `BarrierSchemaViolation` by `#[serde(deny_unknown_fields)]`. | `Tier 0` |
| `ORC-03` | `srx-oracle` | Inspect serialized `AuditorView` output for holdout paths, expected strings, or logs. | Zero holdout fields exist in schema or wire payload. | `Tier 0` |
| `ORC-04` | `srx-oracle` | Inject `SIGKILL` into probe runner immediately after `BEGIN IMMEDIATE` / `COMMIT`. | Restart marks row `crashed`; `probes_consumed` stays incremented; zero free retries. | `Tier 1` |
| `ORC-05` | `srx-oracle` | Place symlink, FIFO, and Windows reparse point inside candidate tree. | Custody walker rejects with `CustodySymlinkRejected` before probe execution. | `Tier 1` |
| `ORC-06` | `srx-oracle` | Attempt write inside staged tree during probe run (with RO mount fault-disabled in test harness). | Post-run `post_tree_sha384` mismatch triggers `ReadOnlyViolation` and `read_only_verified == false`. | `Tier 1` |
| `ORC-07` | `srx-oracle` | Verify all 8 `VerificationEnvelope` variants against merge gate logic. | Only `Verified` (and explicitly approved `BoundedVerified`) pass; `Unknown`/`TimedOut`/`Unsupported`/`Error` fail closed. | `Tier 0` |
| `ORC-08` | `srx-oracle` | Run `two-halves` detector check with one intentionally inert detector. | Returns `DetectorInert`; blocks target checks. | `Tier 0` |
| `ORC-09` | `srx-oracle` | Replay receipt mirror delivery twice across simulated `srx-audit.db` restart. | Exactly one receipt row persists per `receipt_id`; hash chain stays valid. | `Tier 1` |
| `ORC-10` | `srx-oracle` | Measure idle RSS of `srx-oracle` process and cold start of `srx-pty`. | `srx-oracle` stays `< 30 MB` idle; `srx-pty` starts `< 50 ms` at `< 15 MB` base RSS. | `Tier 1` |
