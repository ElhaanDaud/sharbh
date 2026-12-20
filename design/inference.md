# Local-First Hybrid LLM Inference for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Date:** 2026-12-20
* **Status:** Proposed (`/egm-draft` Finalized — Ready for `/egm-review`)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [ADR-0006](../adr/0006-transport.md) | [ADR-0007](../adr/0007-sandbox.md) | [Agent Spec](../specs/agent.md) | [Kernel Spec](../specs/kernel.md) | [Verify Spec](../specs/verify.md) | [Design Index](./INDEX.md)

--------------------------------------------------------------------------------

## Overview

Sharbh currently depends on closed cloud LLM providers for default coding workflows. This design shifts Sharbh to a two-phase, hybrid local-first inference architecture sized for a 16 GB unified-memory developer laptop.

Fast triage (`Quick`), inline edit predictions (`Edit` / `Zeta2`-class), and private or offline tasks (`LocalPrivate`) run locally by default. Multi-file coding (`Standard`) offers a `/setup` choice between `Local-Only` and `Hybrid`. Complex architecture and long-horizon planning (`Deep`) stay explicit opt-in cloud fallbacks.

Phase 1 hardens open-source `Interop` local runtimes (`llama-server`, `Ollama`, and `mlx-lm`) behind strict airgap, streaming, and memory-lease boundaries. Phase 2 builds a `<25 MB`, `#![forbid(unsafe_code)]` pure-Rust control plane in `srx-llm` with `<1 ms` weight header inspection, immutable SHA-256 weight storage, and self-calibrating memory/throughput telemetry. Phase 2 also isolates `mistral.rs` and `llguidance` inside a separate `srx-llm-local` binary (`required-features = ["local-infer"]`, keeping the 44-crate workspace cap) and promotes it only after passing 16 GB parity gates against `llama-server` and `mlx-lm`. Typed prompt contracts, grammars, and workflows use Rust `#[derive(SrxContract)]`, a pure-Rust Schema-Aligned Parser (`SAP`), passive config, `srx-kernel::dag`, and deferred `v0.4.0` `WASI 0.3` instead of a custom programming language.

## The Problem

Four concrete defects block local-first execution in Sharbh today:

1. **Cloud dependence breaks cost, latency, and privacy defaults:** Default agent loops expect remote provider APIs through `srx-proxy` ([adr/0006-transport.md](../adr/0006-transport.md)). High-frequency tasks such as inline edit prediction, file triage, and private repository analysis incur remote latency, recurring token spend, and unnecessary source egress.
2. **Broken local transport and supervision stubs:** [LoopbackProxyTransport](../crates/srx-llm/src/probe.rs#L108-L281) sends non-standard JSON to `/v1/complete`, lacks SSE streaming and mid-token cancellation, fabricates token counts (`len / 4`), and leaves `soft_unload()` as a no-op. [LocalEndpointProbe](../crates/srx-llm/src/probe.rs#L14-L103) omits `mlx-lm` and performs raw TCP connects without HTTP capability fingerprinting.
3. **Unenforced airgap and privacy boundaries:** In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar#L137-L166), `inv-5a-airgap-forbid-egress` allows requests with `context.declassified == true` to bypass `AirgapLocal`. In parallel, [LocalEndpointProbe](../crates/srx-llm/src/probe.rs#L75-L88) stamps every open loopback port as `airgap_local_safe: true`, letting SSH tunnels, local proxies, or ambient external daemons exfiltrate code under `AirgapLocal`.
4. **OOM and swap-thrash risk on 16 GB laptops:** [VramLeaseGuard](../crates/srx-llm/src/guard.rs#L13-L186) subtracts a fixed `6,144 MB` OS reserve from `16,384 MB`, leaving an unrealistic `10,240 MB` budget. Real 16 GB development load—OS/WindowServer (`4.0–5.5 GB`), Sharbh base (`~0.5 GB`), `rust-analyzer` (`1.0–2.0 GB`), and concurrent `cargo check` (`1.5–3.5 GB`)—leaves only `4.5–6.5 GB` safe headroom. In addition, `VramLeaseGuard` does not coordinate with `srxd`'s global [ResourceLeaseBroker](../crates/srx-kernel/src/broker.rs#L57-L71), creating split-brain memory contention.

## Goals

* **Local-first default routing:** Route `Quick`, `Edit` (`Zeta2`-class), and `LocalPrivate` intents to local engines by default, offer a `/setup` choice for `Standard` (`Local-Only` vs. `Hybrid`), and restrict `Deep` cloud calls to explicit opt-in fallback.
* **Unconditional airgap and fail-closed privacy:** Fix `baseline.cedar` `inv-5a` unconditionally, restrict `EgressTier::AirgapLocal` strictly to Sharbh-supervised OS-sandboxed engines (`SupervisedAirgap`), block cloud egress for `ModelIntent::LocalPrivate` under every `EgressTier`, and gate online cloud escalation on `LinearSecretMatcher` plus a task-scoped, file-pinned, USD-capped `DeclassificationReceipt`.
* **16 GB unified-memory coexistence without OOM or swap death:** Enforce single-model residency on `<= 16 GB` hosts under `srxd`'s single `ResourceLeaseBroker` (`0` OOM/Jetsam kills, `< 10 MB/s` sustained swap-in during a 30-minute concurrent `cargo check` + `rust-analyzer` soak, `soft_unload` p95 `<= 2 s`, `100%` reaped `<= 5 s`).
* **Interactive local latency and tool-call reliability:**
  * `Edit` (`Zeta2`, `<= 2K` ctx): p95 TTFT `<= 250 ms`, cancellation latency `<= 50 ms`, decode throughput `>= 30 tok/s`.
  * `Quick` / `LocalPrivate` (`<= 8K`–`16K` ctx): warm p95 TTFT `<= 1.5 s`, decode throughput `>= 20–25 tok/s`, valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic tool-call accuracy `>= 95%` against a versioned Sharbh holdout suite.
* **Self-calibrating pure-Rust control plane and benchmark-gated native worker:** Keep `srx-llm` `< 25 MB` RSS and `#![forbid(unsafe_code)]`, verify weights once via immutable `0700` SHA-256 CAS, size models via `< 1 ms` GGUF/safetensors header geometry plus live empirical calibration, and preserve the 44-crate workspace cap via a separate `srx-llm-local` `[[bin]]` (`required-features = ["local-infer"]`). Promote `srx-llm-local` (`mistral.rs` + `llguidance`) to default local engine only after passing `cargo-deny` audits and achieving `>= 85%` tok/s and `<= 105%` peak RSS of `llama-server` / `mlx-lm` on identical 16 GB hardware.
* **Pure-Rust contract layer without a bespoke language:** Supersede `BAML` (eliminating `$BAML_HOME/bridges` binary downloads) with Rust `#[derive(SrxContract)]` + `llguidance` + pure-Rust `SAP`, while keeping passive tighten-only configs, `srx-kernel::dag`, and `Cedar`.
* **Actionable bootstrap, observability, and rollback:** Provide `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, real per-turn latency/residency telemetry, local compute-second and token breakers, and a `[llm] engine = "interop"` rollback switch.

## Non-Goals

* **No custom Phase 3 agentic programming language or compiler:** Sharbh will not author or maintain a standalone agentic DSL compiling to Rust/WASI.
* **No concurrent multi-model or neural draft-model residency on `<= 16 GB` hosts:** Neural speculative draft models stay deferred to `>= 32 GB` profiles; 16 GB hosts use zero-VRAM buffer/AST n-gram lookup drafting only.
* **No hand-curated static local quantization catalog:** Sharbh will not maintain manual RAM/MoE tables across hundreds of GGUF or MLX variants.
* **No unmanaged loopback daemons under `AirgapLocal`:** Ambient `Ollama`, `mlx-lm`, or `lm-studio` servers never execute requests under `EgressTier::AirgapLocal`.
* **No C/C++ FFI linkage into `srx-llm`:** `llama.cpp` remains strictly out-of-process (`Interop`); Sharbh never links `ggml` or `llama-cpp-2` into Rust worker processes.
* **No `Bucket N` hardware benchmarks in `VerifyLane::Lane0`:** Synchronous `< 200 ms` `cargo check` loops never execute live model inference or multi-minute memory soaks.

## Open Questions

None. All open architecture questions were resolved prior to drafting the Technical Plan (dedicated `hyper 1.x` local HTTP/SSE/UDS client; chunked `<= 64 KiB` `srx-proto` frames with interleaved control frames for prompts `> 64 KiB` and `SCM_RIGHTS` FDs for CAS weights).

## Critical User Journeys (CUJs)

### CUJ 1: First-Run Local Bootstrap (Online and Airgapped Offline)

* **Given:** A developer installs Sharbh on a 16 GB laptop with no local models yet—either online (case A) or fully airgapped with a GGUF file on local storage (case B).
* **When:** The user runs `srx doctor --verify-local` (case A) or `srx model import /path/to/model.gguf` (case B), followed by a `Quick` prompt.
* **Then:**
  * In case A, `srx doctor` inspects hardware headroom, reports discovered engines (`Ollama`/`mlx-lm`) or offers a resumable download of a SHA-256-pinned default coding model with explicit disk and RAM disclosure, verifies checksum on ingest into the `0700` CAS directory, and passes a local smoke check.
  * In case B, `srx model import` hashes the GGUF once into the `0700` CAS store, reads GGUF header geometry in `< 1 ms`, confirms it fits within 16 GB headroom, and serves the `Quick` prompt offline with zero network calls.

### CUJ 2: Inline Edit Prediction (`Edit` / `Zeta2`) Alongside `cargo check` on 16 GB Hardware

* **Given:** A developer edits a 22-crate Rust workspace on a 16 GB Apple Silicon laptop with `rust-analyzer` active and one `7B–8B Q4` model resident.
* **When:** The user types rapidly in the editor while triggering `cargo check` in a terminal pane (`OSC 133` build start).
* **Then:**
  * Inline `Edit` predictions stream within `<= 250 ms` p95 TTFT using zero-VRAM buffer/AST n-gram lookup drafting and cancel within `<= 50 ms` on the next keystroke.
  * When `cargo check` spikes memory pressure, `srxd`'s `ResourceLeaseBroker` notifies `srx-llm` to compact or checkpoint idle KV cache (or shed clean `mmap` pages) and displays a non-blocking status notice instead of triggering macOS Jetsam OOM kills or `>= 10 MB/s` swap thrashing.

### CUJ 3: Fail-Closed Local Stall and Online Cloud Escalation

* **Given:** A developer runs in online `Hybrid` mode (`EgressTier::Standard`) and triggers a complex multi-file edit where the local model stalls on repeated verification failures (not memory pressure).
* **When:** `LoopThrashGuard` trips after local retries fail.
* **Then:**
  * Sharbh does not downgrade to a smaller local quant for a capability stall and does not silently send code to a cloud API.
  * Sharbh runs `LinearSecretMatcher` over the candidate payload, displays a `CloudEscalationCard` listing exact files, scrubbed token count, `body_sha256`, and target cloud model, and waits for approval.
  * If approved, Sharbh mints a task-scoped, file-pinned, USD-capped `DeclassificationReceipt` and executes the cloud turn through `srx-proxy`. If denied (or in non-interactive CI), Sharbh exits cleanly with a structured failure receipt and zero cloud egress.

### CUJ 4: Unconditional `AirgapLocal` Enforcement Against Ambient or Spoofed Loopback Ports

* **Given:** An operator sets `EgressTier::AirgapLocal` on a laptop that already has an unmanaged user `Ollama` daemon on `:11434` and an SSH tunnel listening on `127.0.0.1:8080`.
* **When:** An agent submits a `Quick` or `LocalPrivate` turn, or a caller passes `context.declassified = true` to a cloud endpoint.
* **Then:**
  * `baseline.cedar` (`inv-5a`) unconditionally forbids remote egress regardless of `context.declassified`.
  * `srx-llm` ignores both the unmanaged `Ollama` daemon and the spoofed `:8080` listener, routing exclusively to a Sharbh-supervised, OS-network-isolated worker (`SupervisedAirgap`) loaded from verified CAS FDs.
  * If no verified CAS weight or supervised worker is available, the turn fails closed with actionable offline recovery instructions (`srx model import`, context trim, or build pause).

### CUJ 5: Benchmark-Gated Phase 2 Promotion and Rollback

* **Given:** Phase 1 runs stably on supervised `llama-server`, and the operator enables Phase 2 (`srx-llm-local` backed by `mistral.rs` + `llguidance`) for evaluation.
* **When:** `srx bench --verify-16gb` runs on 16 GB hardware alongside `cargo check`, or `srx-llm-local` crashes repeatedly during a Metal/GPU driver fault.
* **Then:**
  * `srx-llm-local` becomes the default local backend only if it meets every numeric gate (`>= 85%` tok/s, `<= 105%` peak RSS vs. `llama-server`/`mlx-lm`, `>= 99.5%` valid tool-call JSON, `>= 95%` semantic accuracy, `0` OOMs).
  * If a GPU fault crashes `srx-llm-local` 5 times within 60 s (`srx-kernel::lease` quarantine), `srx-llm` stays alive (`< 25 MB` RSS), records a redacted crash envelope in `srx-audit.db`, and trips the circuit breaker back to supervised `llama-server` (`[llm] engine = "interop"`) without dropping session state.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

### 1. Two-Plane Process Topology and Crate Isolation

Sharbh splits local inference across a lean, memory-safe control plane (`srx-llm`, `< 25 MB` RSS, `#![forbid(unsafe_code)]`) and crash-isolated execution workers. `srx-agent` removes its direct Cargo dependency on `srx-llm` ([crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml#L27)) and communicates over `srx-proto` UDS IPC so Cargo feature unification never pulls GPU or `unsafe` dependencies into `srx-agent` or `srx-llm`.

To preserve the frozen 44-crate workspace cap ([specs/README.md](../specs/README.md)), `srx-llm-local` builds as a second `[[bin]]` inside `crates/srx-llm` gated by `required-features = ["local-infer"]` and compiled in its own Cargo invocation.

```mermaid
flowchart TD
    Agent["srx-agent (No Cargo dep on srx-llm)"] -->|"srx-proto UDS IPC"| Srxd["srxd Control Plane"]
    Srxd --> Cedar["CedarPolicyEngine (Unconditional AirgapLocal)"]
    Srxd --> Broker["ResourceLeaseBroker (Single Host Authority)"]
    Srxd -->|"LeaseGrant / LeaseRevoke (5s)"| SrxLlm["srx-llm (under 25 MB, forbid unsafe)"]
    Sys["srx-sys (MemoryPressureProbe)"] -->|"macOS memorystatus / Linux PSI"| Broker
    SrxLlm --> Router["IntentRouter + EscalationGate"]
    SrxLlm --> Fit["HeaderFitPredictor + Self-Calibration"]
    SrxLlm --> Cas["0700 Immutable SHA-256 Weight CAS"]
    SrxLlm --> Draft["BufferNgramDrafter (0 MB VRAM)"]
    Router -->|"Airgap and Phase 2: socketpair, 64 KiB chunks, weight FD"| LocalBin["srx-llm-local (mistral.rs + llguidance)"]
    Router -->|"Airgap & Phase 1: 0600 UDS via hyper 1.x"| SupLlama["SupervisedAirgap llama-server (--offline)"]
    Router -->|"Online Only: loopback TCP via hyper 1.x"| Disc["DiscoveredBestEffort (Ollama / mlx-lm)"]
    Router -->|"Opt-In Deep or Approved Escalation: .no_auth()"| Cloud["CloudTransport (opencode-ai to srx-proxy)"]
```

### 2. Security Boundaries, Routing Truth Table, and Airgap Enforcement

#### 2.1 Unconditional `AirgapLocal` Fix
In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar#L137-L150), `inv-5a-airgap-forbid-egress` removes `&& !context.declassified` so `EgressTier::AirgapLocal` forbids `EgressHttp`, `CallA2a`, `InjectSecret`, and `InstallPlugin` unconditionally. Inside `srx-llm`, [AirgapLlmGate](../crates/srx-llm/src/guard.rs#L19-L45) executes inside the router dispatch path and blocks remote transport for both `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate` regardless of `EgressTier`.

#### 2.2 Runtime Security Classes (`SupervisedAirgap` vs. `DiscoveredBestEffort`)
[LocalEndpointProbe](../crates/srx-llm/src/probe.rs#L14-L103) drops bare TCP `airgap_local_safe = true` tagging and splits local engines into two classes:

| Runtime Class | Engines | Transport & Auth | Allowed in `AirgapLocal`? | Lifecycle Ownership |
| :--- | :--- | :--- | :--- | :--- |
| **`SupervisedAirgap`** | `srx-llm-local` (Phase 2), `llama-server --offline --no-webui` (Phase 1) | Inherited anonymous `socketpair` (`srx-llm-local`) or `0600` UDS (`llama-server`); spawned inside `srx-sandbox` zero-network profile (Seatbelt / Landlock / netns) | **Yes** (sole permitted class) | Sharbh owns launch, `soft_unload`, crash quarantine (`5` in `60 s` via `srx-kernel::lease`), and teardown |
| **`DiscoveredBestEffort`** | User `Ollama` (`:11434`), `mlx-lm` (`:8080`), `lm-studio` (`:1234`) | Loopback HTTP/1.1 via `hyper 1.x` after `< 150 ms` HTTP capability handshake (`/v1/models`, `/api/tags`, `/health`) + OS PID/binary check | **No** (hard-blocked) | Read-only discovery; Sharbh queries `/api/ps` for memory accounting but never mutates user daemon config |

#### 2.3 Deterministic Routing and Escalation Truth Table

| `ModelIntent` | `EgressTier` | Primary Target | On Memory Pressure | On Capability / Grammar / Verification Stall |
| :--- | :--- | :--- | :--- | :--- |
| `EditPredict` (`Zeta2`) | Any | Local resident model + `BufferNgramDrafter` | Trim context / pause during `cargo check` (non-blocking notice) | Cancel / abstain cleanly; never prompt for cloud |
| `Quick` | `AirgapLocal` | `SupervisedAirgap` | Smaller local quant / context cap / queue until build ends | Fail closed with offline recovery hint (`srx model import`, context trim) |
| `Quick` | Online | Local (`SupervisedAirgap` or `DiscoveredBestEffort`) | Smaller local quant / context cap | Emit `CloudEscalationCard` -> `DeclassificationReceipt` -> opt-in cloud |
| `LocalPrivate` | Any | `SupervisedAirgap` (strictly local) | Smaller local quant / context cap / pause build | Fail closed; **cloud escalation forbidden under every `EgressTier`** |
| `Standard` | Online | `/setup` profile (`Local-Only` vs. `Hybrid`) | Smaller local quant / context cap (if local) | In `Local-Only`: fail closed; in `Hybrid`: `CloudEscalationCard` -> `DeclassificationReceipt` |
| `Deep` | Online | Opt-in `CloudTransport` (`opencode-ai` -> `srx-proxy`) | N/A | Standard `StickyCredentialPool` cooldown / rotation |
| `Deep` | `AirgapLocal` | `SupervisedAirgap` (best resident local model) | Context cap / queue | Fail closed; zero cloud egress |

Every online local-to-cloud escalation passes through `srx_policy::LinearSecretMatcher` ([srx-policy](../crates/srx-policy/src/lib.rs#L25)), renders a `CloudEscalationCard` with exact file paths, scrubbed token count, `body_sha256`, and target cloud model, and mints a task-scoped, file-list-pinned, USD-capped `DeclassificationReceipt` (`PolicyVerdict::RequireApproval`). Non-interactive sessions (CI, scripts, unattended background workers) fail fast with a non-zero exit code and zero cloud egress unless a pre-authorized receipt exists.

### 3. Single-Authority 16 GB Unified-Memory Architecture

#### 3.1 `srxd::ResourceLeaseBroker` and Live OS Pressure
`srxd` implements [ResourceLeaseBroker](../crates/srx-kernel/src/broker.rs#L57-L71) directly on `KernelStore` over the existing `resource_grants` table ([ddl.rs](../crates/srx-store/src/ddl.rs#L155-L165)) and adds four RPC commands (`CMD_LEASE_REQUEST = 0x0017`, `CMD_LEASE_RELEASE = 0x0018`, `CMD_LEASE_STATUS = 0x0019`, `CMD_PRESSURE_UPDATE = 0x001A`). `srx-sys` (the existing `#![deny(unsafe_code)]` FFI leaf) adds a `MemoryPressureProbe` trait reading macOS `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`, `os_proc_available_memory`, and Metal `recommendedMaxWorkingSetSize`, or Linux `/proc/pressure/memory`, `MemAvailable`, and cgroup v2 `memory.current`.

`srx-llm` acts strictly as a lease client and sizing estimator:
* **16 GB budget partition:** OS/WindowServer (`4.0–5.5 GB`) + Sharbh base (`~0.5 GB`) + `rust-analyzer` LSP (`1.0–2.0 GB`) + `cargo check` (`1.5–3.5 GB`) leave `4.5–6.5 GB` safe LLM headroom.
* **Single-model residency (`<= 16 GB`):** `srxd` permits at most one resident inference model lease (`weights + kv_cache + metal_scratch <= dynamic_headroom`), accepting both `Q4_0` and `Q8_0` KV quantization and forbidding runtime FP16 `ISQ` on `<= 16 GB` hosts.
* **Cooperative build coexistence:** When `srx-pty` detects an `OSC 133` build start (`cargo check` / `cargo test`), `srxd` signals `srx-llm` to compact or SSD-checkpoint idle KV prefix state, yields clean `mmap` weight pages via `madvise(MADV_DONTNEED)`, and can throttle `CARGO_BUILD_JOBS` while an active `Interactive` edit lease runs.
* **Typed residency errors:** Split [LlmError::InsufficientMemory](../crates/srx-llm/src/types.rs#L171) into distinct variants: `InsufficientMemory { required_mb, budget_mb }`, `UnsupportedKvQuant { quant }`, and `ResidencyHysteresisActive { retry_after_ms }`.

#### 3.2 `HeaderFitPredictor` and Offline Self-Calibration
Instead of a hand-curated static quantization table, `srx-llm` inspects local GGUF and safetensors headers in `< 1 ms` using bounded pure-Rust `Read + Seek` (`<= 16 MiB` header cap, `checked_*` arithmetic, zero `unsafe`, via `srx_sys::OsFs::read_capped_under`). It extracts tensor byte sizes, MoE `expert_count` / `expert_used_count`, and GQA KV geometry (`n_layers`, `n_kv_heads`, `head_dim`) to compute a conservative memory floor. Embedded GGUF Jinja2 `tokenizer.chat_template` strings are tagged `TrustRank::UntrustedExternal` and overridden by pinned templates when untrusted.

Every completed local run writes an observation sample keyed by `(model_sha256, ctx_len, kv_quant, backend_version, host_hw)` recording `predicted_vram_bytes`, `observed_peak_rss_bytes`, `ttft_ms`, and `decode_tok_per_s` into `srx-kernel.db`. Median/quantile filtering automatically calibrates runtime Metal/CUDA scratchpad overhead per laptop offline. Uncalibrated models start under a conservative context ceiling (`8K`) and expand after two clean runs confirm headroom.

#### 3.3 Immutable `0700` Weight CAS and Zero-VRAM Drafting
* **Weight CAS (`WeightCasStore`):** `srx model import` and resumable online pulls stream-verify SHA-256 once on ingest (64 KB buffer) into an operator-owned `0700` read-only (`0400` files) CAS directory (`O_NOFOLLOW`), write a verified header sidecar, and pass pre-opened `O_RDONLY` FDs via [UnixUdsTransport::send_frame](../crates/srx-proto/src/ipc.rs#L97-L112) to `srx-llm-local` (eliminating load-time 5 GB re-hashing and path TOCTOU races).
* **Zero-VRAM drafting (`BufferNgramDrafter`):** On `<= 16 GB` hosts, `EditPredict` (`Zeta2`) pairs the single resident coding model with open-buffer + `Tree-sitter` AST n-gram lookup speculation (`0 MB` extra VRAM). Neural draft-model routing stays gated to `>= 32 GB` profiles.

### 4. Transport, Worker IPC, and Wire Contracts

#### 4.1 Separate Local vs. Cloud Transport Traits
```rust
/// Incremental stream item emitted by both local and cloud backends.
pub enum StreamEvent {
    Delta { seq: u64, text: String },
    Completed { usage: LlmUsage },
}

/// First-party local engine contract (llama-server, Ollama, mlx-lm, srx-llm-local).
#[async_trait]
pub trait LocalInferenceBackend: Send + Sync + 'static {
    async fn capabilities(&self) -> Result<EngineCapabilities, LlmError>;
    async fn stream(
        &self,
        req: LocalInferenceRequest,
        cancel: CancelToken,
    ) -> Result<tokio::sync::mpsc::Receiver<Result<StreamEvent, LlmError>>, LlmError>;
    async fn soft_unload(&self, timeout_ms: u64) -> Result<(), LlmError>;
    async fn kv_stats(&self) -> Result<KvResidencyStats, LlmError>;
}
```

* **Phase 1 HTTP/SSE/UDS (`HyperLocalClient`):** One dedicated `hyper 1.x` + `http-body-util` client inside `srx-llm` drives `SupervisedAirgap` `llama-server` over `0600` UDS and `DiscoveredBestEffort` `Ollama`/`mlx-lm` over loopback TCP, parsing true SSE chunks, honoring `CancelToken` within `<= 50 ms` by dropping/aborting the request stream, reading real engine token counts (`prompt_eval_count`, `eval_count`, `cache_n`), and executing real `soft_unload` (`keep_alive: 0` for Ollama, slot release/`SIGTERM` for `llama-server`).
* **Phase 2 Worker IPC (`srx-llm` <-> `srx-llm-local`):** Communicates over an inherited anonymous `socketpair` using `srx-proto` framed `postcard` + `CRC32C`. Prompts `<= 64 KiB` travel inline; prompts `> 64 KiB` (up to `16 MiB` hard cap) travel as chunked `<= 64 KiB` sequenced frames (`StreamSeqTracker`) with high-priority `Cancel` and `LeaseRevoke` control frames interleaved at chunk boundaries. Multi-GB CAS weight files pass as `O_RDONLY` `OwnedIpcHandle` FDs via `SCM_RIGHTS`.
* **Cloud Fallback (`CloudTransport`):** `opencode-ai` (`.no_auth()`) routes opt-in `Deep` and approved escalations strictly through `srx-proxy`. [StickyCredentialPool](../crates/srx-llm/src/pool.rs#L37-L49) persists `QuarantineState` (including HTTP `402` billing blocks and static API key `401` quarantines) into `srx-store`'s `llm_accounts` and `llm_prefix_pins` tables and tracks `active_requests` via RAII guards.
* **Wire & Config Compatibility:** Extend `ModelIntent` (`EditPredict`) and `LlmRequest` (`TraceId`, `SpanId`, `draft_hints`) behind `PROTO_MINOR` bump (`1.1`) + `ExtTlvEntry` for `N-1` skew. Version `.srx/config.toml` (`schema_version = 1`), keep existing cloud-only profiles intact on upgrade, and expose `[llm] engine = "interop"` for instant rollback.

### 5. Pure-Rust Contract Layer (Superseding `BAML` and Bespoke Phase 3 DSL)

Sharbh eliminates both `baml-bridge` (native shared-library download risk) and any bespoke Phase 3 language compiler:
* **`#[derive(SrxContract)]` + `llguidance` + Pure-Rust `SAP`:** Typed Rust structs (`serde` + `schemars`) generate compile-time `GrammarConstraint` schemas passed directly to `llguidance` inside `srx-llm-local` and `llama-server`. Decoding runs **split-envelope**: a token-capped unconstrained reasoning prefix precedes the tool-call / `HashAnchoredEdit` delimiter, where `llguidance` logit masking engages (`AgentPolicyGate` stays outside decoding). For backends without CFG masking, a ~200-LOC pure-Rust `MIT` Schema-Aligned Parser (`SAP`) repairs minor framing glitches before strict `serde` deserialization.
* **Workflows & Policy:** Routing fallback ladders live in passive tighten-only config (`.srx/config.toml` + `ConfigLayer` lattice), authorization invariants stay in `Cedar` (`VerifyLane 1` `cvc5`), multi-step agent DAGs compile directly into [srx-kernel::dag](../crates/srx-kernel/src/dag.rs#L45-L86), and dynamic user plugins stay on the existing `v0.4.0` `srx-wasm` (`WASI 0.3`) roadmap.

### 6. Observability, Local Compute Breakers, and Bootstrap CLI

* **Telemetry & Tracing:** Propagate 128-bit `TraceId` and 64-bit `SpanId` across `srx-agent -> srxd -> srx-llm -> srx-llm-local`. Extend `LlmUsage` and `compute_receipts` (`ext_jcs`) with `ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s`, `kv_cache_bytes`, `kv_quant`, `grammar_mask_ms`, `engine_kind`, `model_sha256`, `route_decision_reason`, and `predicted_vs_observed_rss_delta`. Log `RouteDecisionEvent` and worker crash envelopes (redacted via `LinearSecretMatcher`, never logging prompt text) to `srx-audit.db`.
* **Local Compute Breakers:** Alongside USD spend caps, enforce `TaskComputeSecondsCap`, `TaskLocalTokenCap`, and thermal/battery `EditPredict` backoff so a stalling `$0` local model cannot spin laptop GPUs indefinitely.
* **Operator CLI:** Expose `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, and `srx bench --verify-16gb`.

--------------------------------------------------------------------------------

## Alternatives Considered

### Alternative A: Bespoke Phase 3 Agentic Programming Language (DSL Compiling to Rust/WASI)

* **Pros:** Unifies prompt templates, output schemas, routing policies, and multi-agent workflows inside one custom syntax.
* **Cons:** Requires building and maintaining a parser, typechecker, compiler, formatter, LSP, and debugger at `v0.1.0-alpha.2`; conflicts with [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`psychoscript` cut, `WASI 0.3` deferred to `v0.4.0`, zero `wasmtime` in `srxd`); local `7B–14B` models have zero pretraining coverage in a custom DSL; placing routing policies inside repo DSL files weakens `TrustedRepoHead` tighten-only security.
* **Reason for Rejection:** Rejected by author: Rust `#[derive(SrxContract)]`, pure-Rust `SAP`, `llguidance`, passive tighten-only config, `Cedar`, `srx-kernel::dag`, and deferred `v0.4.0` `WASI 0.3` provide every required guarantee with zero compiler tax.

### Alternative B: Dedicated 45th Workspace Crate for `srx-llm-local`

* **Pros:** Separates GPU and `mistral.rs` dependencies into an isolated `Cargo.toml` package.
* **Cons:** Breaks the frozen 44-crate conservation cap across [specs/README.md](../specs/README.md) and [features/freeze.md](../features/freeze.md) without adding OS isolation beyond a separate binary.
* **Reason for Rejection:** Rejected by author: decoupling `srx-agent -> srx-llm` and compiling `srx-llm-local` as a separate `[[bin]]` with `required-features = ["local-infer"]` preserves the 44-crate cap while delivering OS crash isolation and preventing Cargo feature unification.

### Alternative C: Neural Speculative Draft Models on 16 GB Hosts and Unconditional `mistral.rs` Promotion

* **Pros:** Neural draft models can accelerate greenfield generation on high-VRAM machines; promoting `mistral.rs` immediately simplifies Phase 2 rollout.
* **Cons:** Co-residing a `7B–8B Q4` model (`~6.4 GB`) with a `1.5B` neural draft (`~1.3 GB`) exceeds the `4.5–6.5 GB` safe headroom during concurrent `cargo check` and `rust-analyzer`, causing macOS Jetsam kills or swap thrashing. Unconditional `mistral.rs` promotion risks shipping slower Apple Silicon Metal performance than `llama-server` or `mlx-lm`.
* **Reason for Rejection:** Rejected by author: 16 GB hosts enforce single-model residency with zero-VRAM buffer/AST n-gram lookup drafting (deferring neural drafts to `>= 32 GB`), and `mistral.rs` promotion requires passing the `>= 85%` tok/s and `<= 105%` peak RSS parity gate.

### Alternative D: Allowing PID-Verified Ambient `Ollama` or `mlx-lm` Under `EgressTier::AirgapLocal`

* **Pros:** Reuses user-installed local model daemons offline without importing weights into Sharbh's CAS store.
* **Cons:** External user-run daemons sit outside Sharbh's OS network sandbox (`Seatbelt`/`Landlock`/netns), retain internet egress for model pulls or telemetry, and allocate multi-slot KV memory outside `srxd`'s `ResourceLeaseBroker`.
* **Reason for Rejection:** Rejected by author: `EgressTier::AirgapLocal` permits only Sharbh-supervised OS-sandboxed workers (`SupervisedAirgap`).

### Alternative E: Strict Per-Turn Cloud Escalation Prompts Only

* **Pros:** Limits each user consent event to one single request.
* **Cons:** Multi-step agent tasks repeatedly trigger blocking confirmation dialogs, causing approval fatigue and reflexive click-through behavior.
* **Reason for Rejection:** Rejected by author: online cloud escalation uses a `LinearSecretMatcher`-verified, task-scoped, file-list-pinned, USD-capped `DeclassificationReceipt`.

### Alternative F: Keeping `BAML` (`baml-bridge`) as `Foundation`

* **Pros:** Reuses an upstream schema-aligned prompt parser without writing local repair code.
* **Cons:** `baml-bridge` downloads a prebuilt platform shared library into `$BAML_HOME/bridges` ([design/baml/README.md](./baml/README.md)), complicating offline airgapped builds and non-Cargo SBOM auditing.
* **Reason for Rejection:** Rejected by author: flip `design/baml/README.md` to `Supersede` and use pure-Rust `#[derive(SrxContract)]` + `llguidance` + ~200-LOC pure-Rust `SAP`.

### Alternative G: Embedding `llama.cpp` via C++ FFI (`llama-cpp-2`) Inside `srx-llm`

* **Pros:** Eliminates localhost HTTP framing overhead between `srx-llm` and `llama.cpp`.
* **Cons:** Violates `#![forbid(unsafe_code)]`, pulls C++/CUDA/Vulkan toolchains into the Rust workspace, and allows C++ segfaults or aborts to kill the control plane ([design/llama-cpp/README.md](./llama-cpp/README.md)).
* **Reason for Rejection:** Rejected by author: keep `llama-server` strictly out-of-process over `0600` UDS.

### Alternative H: Static `VramLeaseGuard` Headroom and Hand-Curated Local Quantization Catalogs

* **Pros:** Avoids writing a GGUF/safetensors header parser or local calibration table.
* **Cons:** Fixed `OS_HEADROOM_MB` math ignores live `cargo check` and LSP pressure; manual quantization catalogs rot weekly and fail on MoE total-versus-active parameter sizing.
* **Reason for Rejection:** Rejected by author: replaced by `< 1 ms` pure-Rust GGUF/safetensors header geometry, single-authority `srxd::ResourceLeaseBroker` live OS pressure, and offline self-calibrating telemetry.

### Alternative I: Hybrid `opencode-ai` (TCP) Plus `hyper` (UDS/Control) Local HTTP Stack

* **Pros:** Reuses `opencode-ai`'s SSE decoder for OpenAI-compatible TCP local endpoints.
* **Cons:** Splits local inference across two HTTP stacks because `opencode-ai` lacks `0600` UDS transport and engine eviction endpoints (`/api/ps`, `keep_alive: 0`, `llama-server` slots), and couples local reliability to pre-1.0 `opencode-ai`.
* **Reason for Rejection:** Rejected by author: use one dedicated `hyper 1.x` HTTP/1.1 + SSE + UDS client inside `srx-llm` and scope `opencode-ai` strictly to `CloudTransport`.

### Alternative J: `SCM_RIGHTS` File/Memfd Handoff for All Prompts `> 64 KiB`

* **Pros:** Transfers arbitrarily large prompts or multimodal payloads in one metadata frame.
* **Cons:** macOS lacks Linux `memfd_create`, forcing unlinked temp-file staging under a `0700` runtime directory, extra Seatbelt write permissions, and Windows crash-cleanup risk for ordinary `64–256 KiB` text prompts.
* **Reason for Rejection:** Rejected by author: use pure-Rust chunked `<= 64 KiB` `srx-proto` frames with interleaved `Cancel`/`LeaseRevoke` control frames over the anonymous `socketpair` for text prompts, reserving `SCM_RIGHTS` FDs for multi-GB CAS weights and future multimodal blobs.

### Alternative K: Permanent `Interop`-Only (`llama-server` / `Ollama` / `mlx-lm`), Dropping `mistral.rs`

* **Pros:** Day-zero model architecture coverage and zero GPU kernel compile cost inside Sharbh.
* **Cons:** Requires external binary installation and provides looser cross-platform `llguidance` and slot-memory integration than a first-party worker.
* **Reason for Rejection:** Retained by author as the Phase 1 default baseline and Phase 2 exit-gate benchmark. If `srx-llm-local` (`mistral.rs`) fails the `>= 85%` tok/s or `<= 105%` peak RSS parity gate on 16 GB hardware, supervised `llama-server` stays the primary local backend.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security & Privacy:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) unconditionally forbids egress under `EgressTier::AirgapLocal` regardless of `context.declassified`.
  * `ModelIntent::LocalPrivate` never escalates to remote endpoints under any `EgressTier`.
  * `srx-llm` stays `#![forbid(unsafe_code)]`, calls `.no_auth()` on every remote transport, and never invokes `.from_env()` for provider secrets.
  * `SupervisedAirgap` workers run inside OS zero-network isolation (`Seatbelt` / `Landlock` / netns) and receive weights solely as `O_RDONLY` FDs from an operator-owned `0700` SHA-256 CAS store (`O_NOFOLLOW`).
  * `srx-llm-local` disables `mistral.rs`'s built-in Python/shell/web-search loop and runtime `hf-hub` downloads, and passes `cargo-deny` allowlist checks (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, zero `openssl-sys`).
  * Every cloud escalation preview, audit event, and crash envelope passes through `LinearSecretMatcher` (`K-INV-12`); prompt text is never written to telemetry by default.
* **Performance & Latency (16 GB Unified-Memory Baseline with Concurrent `cargo check` + `rust-analyzer`):**
  * `srx-llm` control plane stays `< 25 MB` idle RSS; `srxd` stays `< 50 MB` idle RSS.
  * `HeaderFitPredictor` parses GGUF/safetensors headers in `< 1 ms` (`<= 16 MiB` bounded read); `WeightCasStore` load-time check completes in `< 5 ms`.
  * `EditPredict` (`<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel latency `<= 50 ms`, decode `>= 30 tok/s`.
  * `Quick` / `LocalPrivate` (`<= 8K–16K` ctx): warm p95 TTFT `<= 1.5 s`, decode `>= 20–25 tok/s`, valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic tool-call accuracy `>= 95%`.
  * Residency: `0` OOM/Jetsam kills and `< 10 MB/s` sustained swap-in over a 30-minute soak; `soft_unload` p95 `<= 2 s`, `100%` hard-reaped `<= 5 s`.
  * Phase 2 promotion gate: `srx-llm-local` achieves `>= 85%` tok/s and `<= 105%` peak RSS of `llama-server` / `mlx-lm`.
* **Rollout, Backward Compatibility & Rollback:**
  * Wire additions (`ModelIntent::EditPredict`, `TraceId`/`SpanId`, `draft_hints`) bump `PROTO_MINOR` (`1.1`) and use `ExtTlvEntry` for `N-1` compatibility.
  * `.srx/config.toml` adds `schema_version = 1`; existing cloud-only profiles remain intact on upgrade (`srx config migrate --backup`), while clean installs default to local-first.
  * Instant rollback via `[llm] engine = "interop"` (`srx llm rollback --to-interop`) plus automatic 5-in-60s crash-loop quarantine (`srx-kernel::lease`) falling back from `srx-llm-local` to supervised `llama-server`.

### Additional Resources

* [ADR-0006: Transport and LLM Routing](../adr/0006-transport.md)
* [ADR-0007: Sandbox and WASI Roadmap](../adr/0007-sandbox.md)
* [Normative Agent Specification (`specs/agent.md`)](../specs/agent.md)
* [Normative Kernel Specification (`specs/kernel.md`)](../specs/kernel.md)
* [Normative Verification Specification (`specs/verify.md`)](../specs/verify.md)
* [`mistral.rs` Dossier](./mistral-rs/README.md) | [`llama.cpp` Dossier](./llama-cpp/README.md) | [`Ollama` Dossier](./ollama/README.md) | [`BAML` Dossier](./baml/README.md)

### Future Improvements

* **Neural speculative draft routing (`>= 32 GB` tier):** Enable dedicated `0.5B–1.5B` neural draft models alongside `14B–32B` target models when host unified memory or discrete VRAM exceeds `32 GB`.
* **LAN/Cluster pool burst (`Exo` / `vLLM`):** Extend `LocalInferenceBackend` to authenticated mTLS/SPIFFE LAN pools for `>= 70B` local team models without changing `srx-agent` contracts.
* **Multimodal `SCM_RIGHTS` FD blobs:** Reuse `WeightCasStore` FD passing for multi-MB screenshot/audio attachments once `srx-llm-local` enables multimodal pipelines.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

### Target Files to Create/Modify

#### 1. `design/llmfit/README.md` (Create)
* **Type / Scope:** Clean-Room Tool Dossier (`AGENTS.md` §2–3)
* **Proposed Changes:** Document `AlexsJones/llmfit` (`MIT`) with full surface audit, hardware/MoE/quantization sizing concepts, verified GitHub snapshot, and `Sharbh Verdict: Supersede` before normative specs adopt its sizing patterns.

#### 2. `design/baml/README.md`, `design/mistral-rs/README.md`, `design/landscape.md`, `design/INDEX.md` (Modify)
* **Type / Scope:** Architecture Dossiers and Landscape Registry
* **Proposed Changes:** Flip `design/baml/README.md` from `Foundation` to `Supersede` (pure-Rust `#[derive(SrxContract)]` + `SAP` + `llguidance`), add standardized ASD-STE100 doc headers, fix broken `ADR-0002`/`ADR-0004`/`FF-025` links in `design/mistral-rs/README.md` to `ADR-0006`/`ADR-0009`/`FF-038`, and register `design/llmfit/README.md` via `cargo xtask docs sync`.

#### 3. `adr/0006-transport.md`, `adr/0007-sandbox.md`, `adr/0009-local-inference.md`, `adr/README.md` (Modify / Create)
* **Type / Scope:** Architecture Decision Records
* **Proposed Changes:** Amend `adr/0006-transport.md` to scope `opencode-ai` strictly to `CloudTransport`, lock `srx-llm` at `< 25 MB` `#![forbid(unsafe_code)]`, and add a time-boxed Phase 1 `Interop` bootstrap clause. Clean up stale `psychoscript` consequences in `adr/0007-sandbox.md`. Create `adr/0009-local-inference.md` recording local-first hybrid routing, `srx-llm-local` `[[bin]]` 44-crate isolation, single-authority `srxd::ResourceLeaseBroker`, 16 GB residency/parity thresholds, and the rejection of a bespoke Phase 3 DSL. Register `ADR-0009` in `adr/README.md`.

#### 4. `specs/agent.md`, `specs/kernel.md`, `specs/proto.md`, `specs/README.md`, `features/freeze.md` (Modify)
* **Type / Scope:** Normative Specifications
* **Proposed Changes:** Reconcile `specs/agent.md` §2.3 with live `crates/srx-llm/src/types.rs`, add `LocalInferenceBackend`, `ModelIntent::EditPredict`, `CloudEscalationCard`, `schema_version = 1` `[llm]` config keys, and clarify zero-VRAM buffer/AST n-gram drafting vs. deferred neural speculative drafts. Split `srx-llm` out of the `IndexLlm` diagram node in `specs/README.md` and remove the solid `srx-agent -> srx-llm` Cargo edge. Document `CMD_LEASE_*` RPCs in `specs/kernel.md` and `PROTO_MINOR = 1` + `ExtTlvEntry` extensions in `specs/proto.md`.

#### 5. `crates/srx-policy/policies/baseline.cedar` and `crates/srx-policy/tests/` (Modify)
* **Type / Scope:** Authorization Policy and Unit Tests
* **Proposed Changes:** Remove `&& !context.declassified` from `inv-5a-airgap-forbid-egress` (`lines 137–150`) so `EgressTier::AirgapLocal` forbids egress unconditionally. Add regression tests asserting that `EgressTier::AirgapLocal` denies `EgressHttp`/`CallA2a`/`InjectSecret`/`InstallPlugin` even when `context.declassified == true`, and that `DeclassificationReceipt` requires `LinearSecretMatcher` clean-pass status.

#### 6. `Cargo.toml` and `deny.toml` (Modify)
* **Type / Scope:** Workspace Dependencies and License Policy
* **Proposed Changes:** Add `hyper` (`1.x`), `hyper-util`, and `http-body-util` (`MIT`) to `[workspace.dependencies]` for `HyperLocalClient`. Add optional `mistralrs-core`, `llguidance`, and `schemars` workspace entries gated strictly behind `srx-llm/local-infer` with `default-features = false` (zero `openssl-sys`, zero `hf-hub` runtime network features, built-in `mistral.rs` tools disabled). Verify license allowlist compliance in `deny.toml`.

#### 7. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/ids.rs`, `crates/srx-proto/src/codec.rs`, `crates/srx-proto/src/llm.rs` (Modify / Create)
* **Type / Scope:** `#![no_std]` Wire Contracts
* **Proposed Changes:** Bump `PROTO_MINOR` to `1` (`1.1`), add `TraceId(u128)` / `SpanId(u64)` in `ids.rs`, and create `llm.rs` hosting shared wire DTOs (`AccountHandle`, `BlobDigest`, `CacheRetention`, `ModelIntent` with `EditPredict`, `GrammarConstraint`, `LocalInferenceRequest`, `StreamEvent`, `LlmUsage`, `ChunkFrame`, `LeaseRevoke`, `LeaseRevokeAck`) so `srx-agent` and `srxd` communicate with `srx-llm` without a direct Cargo dependency on `srx-llm`. Keep `N-1` compatibility via `ExtTlvEntry`.

#### 8. `crates/srx-sys/src/memory.rs`, `crates/srx-sys/src/platform.rs`, `crates/srx-sys/src/lib.rs` (Create / Modify)
* **Type / Scope:** OS Platform Leaf (`#![deny(unsafe_code)]`)
* **Proposed Changes:** Create `memory.rs` defining `MemoryPressureProbe` (macOS `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`, `os_proc_available_memory`, Metal `recommendedMaxWorkingSetSize`; Linux `/proc/pressure/memory`, `MemAvailable`, cgroup v2 `memory.current`; Windows fallback) and clean-page `madvise(MADV_DONTNEED)` wrapper. Extend `LoopbackPortScanner` in `platform.rs` to verify peer PID/binary path on macOS (`libproc`) as well as Linux (`/proc/net/tcp`).

#### 9. `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs` (Modify)
* **Type / Scope:** SQLite WAL Persistence (`srx-kernel.db` and `srx-audit.db`)
* **Proposed Changes:** Add `llm_calibrations` `STRICT` table in `ddl.rs` keyed by `(model_sha256, ctx_len, kv_quant, backend_version, host_hw)` storing median RSS, TTFT, and decode tok/s. Implement `srx_kernel::ResourceLeaseBroker` on `KernelStore` over `resource_grants`. Add persistence helpers for `llm_accounts`, `llm_prefix_pins`, `llm_calibrations`, and redacted `RouteDecisionEvent` / worker crash envelopes in `audit_db.rs`.

#### 10. `crates/srx-kernel/src/config.rs`, `crates/srx-kernel/src/breaker.rs`, `crates/srxd/src/lib.rs` (Modify)
* **Type / Scope:** Kernel Config, Local Compute Breakers, and `srxd` Daemon RPCs
* **Proposed Changes:** Add `schema_version = 1` and `[llm]` routing/profile/rollback fields (`engine`, `standard_profile`, `weight_cache_quota_gb`) to `config.rs` under the tighten-only `ConfigLayer` lattice. Add `TaskComputeSecondsCap` and `TaskLocalTokenCap` in `breaker.rs`. Wire `CMD_LEASE_REQUEST` (`0x0017`), `CMD_LEASE_RELEASE` (`0x0018`), `CMD_LEASE_STATUS` (`0x0019`), and `CMD_PRESSURE_UPDATE` (`0x001A`) in `crates/srxd/src/lib.rs`, connecting `srx-pty` `OSC 133` build events to KV compaction/eviction and `LeaseRevoke { deadline_ms: 5000 }`.

#### 11. `crates/srx-llm/Cargo.toml`, `crates/srx-llm/src/types.rs`, `crates/srx-llm/src/guard.rs`, `crates/srx-llm/src/pool.rs`, `crates/srx-llm/src/catalog.rs` (Modify)
* **Type / Scope:** `srx-llm` Control Plane Core (`< 25 MB`, `#![forbid(unsafe_code)]`)
* **Proposed Changes:** Add `[[bin]] name = "srx-llm-local" path = "src/local_main.rs" required-features = ["local-infer"]` and `hyper 1.x` deps in `Cargo.toml`. Re-export wire DTOs from `srx-proto::llm`, update `LlmTransport::stream` to return `mpsc::Receiver<Result<StreamEvent, LlmError>>`, define `LocalInferenceBackend`, and split `LlmError` variants (`InsufficientMemory`, `UnsupportedKvQuant`, `ResidencyHysteresisActive`, `WeightDigestMismatch`, `CloudApprovalRequired`, `CloudApprovalDenied`, `EngineUnreachable`, `GrammarValidationFailed`). Update `AirgapLlmGate` to enforce both `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate`. Replace static `VramLeaseGuard` budget math with a lease client talking to `srxd::ResourceLeaseBroker` supporting `Q4_0`/`Q8_0` KV. Persist `StickyCredentialPool` quarantine into `srx-store`, fix `active_requests` RAII tracking, and distinguish static API key `401` (`Quarantined`) from OAuth `401` (`AuthExpired`).

#### 12. `crates/srx-llm/src/probe.rs`, `crates/srx-llm/src/http_local.rs`, `crates/srx-llm/src/supervisor.rs`, `crates/srx-llm/src/router.rs` (Modify / Create)
* **Type / Scope:** Phase 1 Local Engine Discovery, Supervision, HTTP/SSE/UDS Client, and Escalation Router
* **Proposed Changes:** Rewrite `probe.rs` to add `mlx-lm`, enforce `< 150 ms` HTTP capability fingerprinting (`/v1/models`, `/api/tags`, `/health`) + OS PID/binary checks, and classify endpoints strictly into `DiscoveredBestEffort` (forbidden under `AirgapLocal`). Create `http_local.rs` implementing `HyperLocalClient` (`hyper 1.x` over `0600` UDS and loopback TCP, real SSE streaming, `<= 50 ms` cancel abort, real token usage, real `soft_unload`). Create `supervisor.rs` managing `SupervisedAirgap` child processes (`llama-server --offline --no-webui` and `srx-llm-local`) inside `srx-sandbox` zero-network profiles with `srx-kernel::lease` 5-in-60s crash quarantine. Create `router.rs` implementing the deterministic `(ModelIntent, EgressTier, TrustRank, FailureKind)` truth table, `LinearSecretMatcher` preview, and `CloudEscalationCard` / `DeclassificationReceipt` gate.

#### 13. `crates/srx-llm/src/cas.rs`, `crates/srx-llm/src/fit.rs`, `crates/srx-llm/src/draft.rs`, `crates/srx-llm/src/local_ipc.rs`, `crates/srx-llm/src/local_main.rs`, `crates/srx-llm/src/main.rs` (Create / Modify)
* **Type / Scope:** Phase 2 Weight CAS, Header Fit Predictor, Buffer Drafting, and Crash-Isolated `srx-llm-local` Binary
* **Proposed Changes:** Create `cas.rs` (`WeightCasStore`: `0700` dir, `0400` immutable files, `O_NOFOLLOW`, 64 KB streaming SHA-256 on ingest, verified header sidecar, `O_RDONLY` FD opening). Create `fit.rs` (`HeaderFitPredictor`: pure-Rust `Read + Seek` GGUF/safetensors header parser `<= 16 MiB`, `checked_*` math, MoE/GQA KV sizing, untrusted chat-template tagging, offline median/quantile calibration). Create `draft.rs` (`BufferNgramDrafter`: zero-VRAM open-buffer + `Tree-sitter` AST n-gram hints). Create `local_ipc.rs` (anonymous `socketpair` framing: `<= 64 KiB` chunked frames with interleaved `Cancel`/`LeaseRevoke` + `SCM_RIGHTS` CAS weight FD handoff). Create `local_main.rs` (`srx-llm-local` entry point wrapping `mistral.rs` + split-envelope `llguidance`, built-in server tools disabled, zero runtime `hf-hub` calls). Update `main.rs` (`srx-llm status --json`) to report live pressure, grants, resident models, and calibration state.

#### 14. `crates/srx-agent/Cargo.toml`, `crates/srx-agent/src/contract.rs`, `crates/srx-agent/src/sap.rs`, `crates/srx-agent/src/runtime.rs`, `crates/srx-agent/src/types.rs` (Modify / Create)
* **Type / Scope:** Agent Crate Decoupling and Pure-Rust Contract Layer (Superseding `BAML` & Phase 3 DSL)
* **Proposed Changes:** Remove direct `srx-llm` dependency from `crates/srx-agent/Cargo.toml` and import wire DTOs from `srx-proto::llm` (also deduplicating `ByoExecutionTier`). Create `contract.rs` (`SrxContract` trait + schema generation to `GrammarConstraint` / split-envelope delimiter) and `sap.rs` (~200-LOC pure-Rust `MIT` Schema-Aligned Parser fallback). Wire `runtime.rs` to dispatch `Quick`, `EditPredict` (`Zeta2`), `LocalPrivate`, `Standard`, and `Deep` over `srx-proto` IPC to `srx-llm`, honoring `CloudEscalationCard` and `LoopThrashGuard`.

#### 15. `crates/srx/src/main.rs` and `crates/srx/src/report.rs` (Modify)
* **Type / Scope:** Operator CLI Surface
* **Proposed Changes:** Wire `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx config migrate --backup`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb` with actionable offline and airgap diagnostics.

#### 16. Verification and Test Suites (`crates/srx-llm/tests/`, `crates/srxd/tests/`, `crates/srx-agent/tests/`, `crates/srx-xtask/`) (Create / Modify)
* **Type / Scope:** Unit, Property, Replay, DST, Fuzz, and HIL Benchmark Tests
* **Proposed Changes:** Add deterministic `Lane0`/`Lane1` tests covering `baseline.cedar` unconditional `AirgapLocal`, spoofed loopback rejection, SSE streaming + `<= 50 ms` cancel, `HeaderFitPredictor` GGUF/safetensors fuzzing (`checked_*` overflow bounds), `WeightCasStore` `O_NOFOLLOW`/SHA-256 verification, `ResourceLeaseBroker` 16 GB contention DST, `StickyCredentialPool` persistence, and `SAP` recovery. Add `cargo xtask bench local-16gb` harness for `Lane2` HIL verification.

---

### Verification Plan

Verification strictly follows the `VerifyLane` and `Bucket D` / `Bucket N` separation in [specs/verify.md](../specs/verify.md):

* **Compilation, Crate Wall, and License Gates (`Lane0` / CI, `Bucket D`):**
  * `cargo check --workspace` (`< 200 ms` incremental edit budget; zero GPU crates pulled into default workspace).
  * `cargo tree -p srx-agent --all-features` and `cargo tree -p srx-llm --no-default-features` verifying zero `mistralrs`, `candle`, `openssl-sys`, `hf-hub`, or `wasmtime` contamination.
  * `cargo build -p srx-llm --bin srx-llm-local --features local-infer` (separate invocation) + `cargo deny check licenses bans sources`.
  * `cargo clippy --workspace --all-targets -- -D warnings` (enforcing `forbid(unsafe_code)`, `deny(unwrap_used)`, `deny(expect_used)`).
  * `cargo xtask docs check` and `cargo xtask flow agents check`.
* **Deterministic Unit, Property, Replay, and DST Gates (`Lane0` & `Lane1`, `Bucket D`):**
  * `cargo test -p srx-policy -p srx-proto -p srx-sys -p srx-store -p srx-kernel -p srxd -p srx-llm -p srx-agent`.
  * Fuzzing `HeaderFitPredictor` GGUF/safetensors parser against malformed headers (`<= 16 MiB` cap, zero panics).
  * Deterministic simulation (`V-LLM-01` through `V-LLM-14`): single-flight OAuth refresh, HTTP `402` persistent quarantine, `AirgapLocal` unconditional denial (including `declassified == true` and spoofed `:8080` listener), `LeaseRevoke` 5 s timeout escalation, `<= 64 KiB` chunked IPC with interleaved `Cancel`, and 5-in-60s `srx-llm-local` quarantine fallback to `Interop`.
* **Hardware-in-the-Loop 16 GB Soak and Parity Gates (`Lane2` / Release CI, `Bucket N` + Physical Residency):**
  * Run `cargo xtask bench local-16gb` (and user-facing `srx bench --verify-16gb`) on a 16 GB Apple Silicon baseline running concurrent `cargo check` + `rust-analyzer` + `srx-ui` for 30 minutes.
  * Required pass criteria:
    * `EditPredict` (`<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s`.
    * `Quick` / `LocalPrivate` (`<= 8K–16K` ctx): warm p95 TTFT `<= 1.5 s`, `>= 20–25 tok/s`, valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic tool-call accuracy `>= 95%` on the golden Sharbh tool corpus.
    * Residency: `0` OOM/Jetsam kills, `< 10 MB/s` sustained swap-in, `soft_unload` p95 `<= 2 s` (`100%` reaped `<= 5 s`).
    * Phase 2 promotion gate: `srx-llm-local` (`mistral.rs` + `llguidance`) achieves `>= 85%` tok/s and `<= 105%` peak RSS of supervised `llama-server` / `mlx-lm` on identical weights and hardware.

--------------------------------------------------------------------------------

*Drafted with EGM*
