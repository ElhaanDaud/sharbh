# Local-First Hybrid LLM Inference for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Proposed (Stage 9 Re-Audit Round 2 Resolved)
* **Date:** 2026-12-21
* **Standard:** ASD-STE100 Issue 9

---

## Overview

Sharbh currently relies on closed cloud LLM providers for default coding workflows. This design shifts Sharbh to a hybrid local-first inference architecture sized for a 16 GiB unified-memory laptop.

Fast triage (`Quick`), inline edit predictions (`EditPredict`), and private tasks (`LocalPrivate`) run locally by default. Multi-file work (`Standard`) offers a `/setup` choice between `Local-Only` and `Hybrid`. Complex planning (`Deep`) stays an explicit opt-in cloud fallback.

Phase 1 delivers a minimal baseline using open-source `Interop` runtimes (`llama-server`, `Ollama`, `mlx-lm`, and `vllm`) behind airgap, stream, and memory-lease walls. It reuses current Sharbh components: `LlmTransport`, `GrammarValidator`, `srx-sandbox`, `srx-kernel::lease`, `srx_kernel::ResourceLeaseBroker` (hosted in `srxd`), `LinearSecretMatcher`, and `DeclassificationReceipt`.

Phase 2 builds an optional, crash-isolated `srx-llm-local` binary (`mistralrs-core` and `llguidance`) inside `crates/srx-llm` to preserve the frozen 44-crate workspace cap. It enters default use only after it passes 16 GiB parity gates compared to `llama-server` (and `mlx-lm` on Apple Silicon). Typed contracts use `serde::DeserializeOwned`, `schemars::JsonSchema`, a blanket `SrxContract` trait, and `GrammarValidator` with engine grammar constraints. Sharbh does not build a custom Phase 3 agentic language.

## The Problem

Four defects block local-first inference in Sharbh today:

1. **Cloud dependence raises cost, latency, and egress risk:** Default agent loops route to remote APIs through `srx-proxy` ([adr/0006-transport.md](../adr/0006-transport.md)). High-frequency tasks add remote latency, recurring token spend, and needless source egress.
2. **Broken local transport and discovery stubs:** `LoopbackProxyTransport` ([crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs)) posts non-standard JSON, lacks SSE streaming and mid-token cancel, estimates token counts roughly (`len / 4`), and leaves `soft_unload()` empty. `LocalEndpointProbe` omits `mlx-lm` and connects over raw TCP without HTTP fingerprinting.
3. **Unenforced airgap and privacy walls:** In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` skips denial when `context.declassified` is true and covers only `Srx::Agent`, omitting `Srx::Worker`, `Srx::Plugin`, and `Srx::Action::"CallMcp"`. `LocalEndpointProbe` marks every open loopback port safe for `EgressTier::AirgapLocal`, letting SSH tunnels or ambient daemons leak code.
4. **OOM and swap-thrash risk on 16 GiB laptops:** `VramLeaseGuard` ([crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs)) subtracts a fixed reserve from 16 GiB, leaving an unrealistic 10 GiB budget. On a 16 GiB laptop, OS (`4.0–5.5 GiB`), Sharbh (`~0.5 GiB`), `rust-analyzer` (`1.0–2.0 GiB`), and `cargo check` (`1.5–3.5 GiB`) consume `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. With a `2.5 GiB` spike reserve, active-build LLM memory must stay `<= 4.5 GiB`. Also, `VramLeaseGuard` bypasses `srxd`'s `srx_kernel::ResourceLeaseBroker` ([crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs)).

## Goals

* **Local-first default routes:** Route `Quick`, `EditPredict`, and `LocalPrivate` to local engines by default. Offer `/setup` choice for `Standard` (`Local-Only` compared to `Hybrid`). Keep `Deep` cloud calls as opt-in fallback.
* **Complete airgap and fail-closed privacy:** Fix `baseline.cedar` `inv-5a` for all non-human principals and MCP calls with no `declassified` bypass. Allow only `SupervisedAirgap` workers under `EgressTier::AirgapLocal`. Block cloud egress for `ModelIntent::LocalPrivate` under every tier. Gate online escalation on `LinearSecretMatcher` block-on-match and signed `DeclassificationReceipt`.
* **16 GiB memory coexistence:** Enforce one heavy GPU model lease (`> 512 MiB`) under `srxd`. Allow CPU-only `srx-onnx` (`<= 120 MiB`) at `Nominal` pressure. Target `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (`1-minute rolling window`) over a 30-minute build soak, `soft_unload` p95 latency `<= 2 s` (grace timeout `2 s`), and `100%` reaped `<= 5 s`.
* **Interactive latency and tool accuracy (16 GiB Apple Silicon, `>= 100 GB/s`):**
  * `EditPredict` (`<= 2K` context): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s` on the `3B–4B Q4` active-build default.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, decode `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
* **Minimal pure-Rust control plane and gated Phase 2 worker:** Keep `srx-llm` `< 25 MiB` RSS and `#![forbid(unsafe_code)]`. Reuse current `LlmTransport`, `GrammarValidator`, `srx-sandbox`, and `srx-kernel::lease`. Keep the 44-crate cap with `srx-llm-local` as a feature-gated binary built in a separate target directory. Promote `srx-llm-local` only after it passes `cargo-deny` and reaches `>= 85%` tok/s, `<= 105%` peak RSS, `>= 99.5%` valid tool-call JSON, `>= 95%` semantic accuracy, and `0` OOMs compared to `llama-server` (and `mlx-lm` on Apple Silicon).
* **Bootstrap, telemetry, and rollback:** Ship `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.

## Non-Goals

* **No bespoke Phase 3 agentic language or compiler:** Sharbh does not build a custom DSL compiling to Rust or WASI.
* **No concurrent multi-model GPU residency on `<= 16 GiB` hosts:** Neural draft models wait for `>= 32 GiB` profiles. Phase 1 uses `llama-server`'s native lookup drafting.
* **No upfront speculative Phase 2 abstractions:** Custom JSON repair (`sap.rs`), `BAML` verdict flip, custom GGUF header parser (`fit.rs`), `llmfit` dossier, custom AST drafter (`draft.rs`), Unix `SCM_RIGHTS` weight FDs, and thermal/battery backoff wait until Phase 1 measurements show a concrete gap.
* **No unmanaged loopback daemons under `AirgapLocal`:** Ambient `Ollama`, `mlx-lm`, `lm-studio`, or `vllm` servers never serve `EgressTier::AirgapLocal`.
* **No C/C++ FFI inside `srx-llm`:** `llama.cpp` stays out-of-process (`Interop`). Rust workers do not link `ggml` or `llama-cpp-2`.
* **No `Bucket N` hardware benchmarks in `VerifyLane::Lane0`:** Fast `< 200 ms` `cargo check` loops do not run live inference or memory soaks.

## Open Questions

None. Architecture boundaries are settled:
* One `LlmTransport` trait serves both local and cloud backends.
* `srxd` owns worker spawn (`srx-llm serve`, `llama-server`, and Phase 2 `srx-llm-local`), OS sandbox confinement, memory leases, PID-to-binary checks, and crash quarantine.
* Per-model read-only OS sandbox subpath confinement grants `WeightCasStore` access uniformly across macOS, Linux, and Windows.
* Phase 2 `srx-llm-local` uses safe inherited `stdin`/`stdout` framed pipes (no `FromRawFd` `unsafe`), adding a second control channel only if cancel measurements exceed `50 ms`.

## Critical User Journeys (CUJs)

### CUJ 1: First-Run Local Bootstrap (Online and Airgapped Offline)

* **Given:** A developer installs Sharbh on a 16 GiB laptop with no local models. Case A is online. Case B is airgapped with a GGUF file on disk.
* **When:** The user runs `srx doctor --verify-local` (Case A) or `srx model import /path/to/model.gguf` (Case B), then sends a `Quick` prompt.
* **Then:**
  * Case A checks free RAM, reports local engines (`Ollama`, `mlx-lm`, `lm-studio`, `vllm`), or offers a SHA-256-pinned download with disk and RAM disclosure. It verifies the checksum on ingest into `WeightCasStore` and passes a smoke check.
  * Case B checks free disk and cache quota, hashes the GGUF once into `WeightCasStore` with atomic write and rename, confirms conservative 16 GiB fit, and serves the prompt offline.

### CUJ 2: Inline `EditPredict` Alongside `cargo check` on 16 GiB Hardware

* **Given:** A developer edits a multi-crate Rust workspace on a 16 GiB Apple Silicon host (`>= 100 GB/s`) with `rust-analyzer` active and the default `3B–4B Q4` model resident.
* **When:** The user types rapidly while `cargo check` runs in a terminal pane (`OSC 133` build start).
* **Then:**
  * `EditPredict` uses lookup drafting and cancels or replaces any active foreground turn (`<= 50 ms`) to target `<= 250 ms` p95 TTFT.
  * `OSC 133` arms faster memory-pressure polling in `srxd`. If pressure reaches `Elevated`, `srxd` instructs `srx-llm` to erase idle KV state and reclaim purgeable worker buffers, showing a non-blocking notice instead of Jetsam kills or `>= 10 MiB/s` swap thrash.

### CUJ 3: Fail-Closed Local Stall and Online Cloud Escalation

* **Given:** A developer runs in online `Hybrid` mode (`EgressTier::InternetRelay`) and hits repeated verification failures on a multi-file task.
* **When:** `LoopThrashGuard` trips after local retries fail.
* **Then:**
  * Sharbh does not downgrade to a smaller quant for a capability stall and never sends code silently to a cloud API.
  * `srxd` runs `LinearSecretMatcher` over the candidate payload. Any match blocks escalation and displays the secret match count.
  * On a clean pass, Sharbh displays a `CloudEscalationCard` showing exact files, token count, canonical post-redaction `source_digest`, target provider/model, and TTL.
  * Approval mints a signed `DeclassificationReceipt` (with allowed file list and optional turn limit tracked in `srxd`'s session approval ledger keyed by `receipt_id`). Denial or non-interactive CI exits non-zero with no cloud egress.

### CUJ 4: Airgap Enforcement Against Ambient or Spoofed Loopback Ports

* **Given:** An operator sets `EgressTier::AirgapLocal` on a host with ambient `Ollama` and an SSH tunnel on localhost.
* **When:** An agent, worker, or plugin submits a `Quick` or `LocalPrivate` turn, or passes `context.declassified = true` to a cloud endpoint or MCP server.
* **Then:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) denies remote egress and MCP calls for all non-human principals regardless of `context.declassified`.
  * `srx-llm` ignores ambient daemons and spoofed localhost ports, routing only to a `srxd`-supervised `SupervisedAirgap` worker confined inside `srx-sandbox`.
  * If no verified local model or supervised worker exists, the turn fails closed with offline recovery steps.

### CUJ 5: Benchmark-Gated Phase 2 Promotion and Rollback

* **Given:** Phase 1 runs on supervised `llama-server`, and the operator enables Phase 2 (`srx-llm-local`) for evaluation.
* **When:** `srx bench --verify-16gb` runs alongside `cargo check`, or a GPU fault crashes `srx-llm-local`.
* **Then:**
  * `srx-llm-local` becomes the default only after passing every gate (`>= 85%` tok/s, `<= 105%` peak RSS compared to `llama-server` and `mlx-lm`, `>= 99.5%` valid tool-call JSON, `>= 95%` semantic accuracy, `0` OOMs).
  * If `srx-llm-local` crashes 5 times within 60 s, `srxd` quarantines its deterministic `WorkerId` through `srx-kernel::lease::apply_worker_crash`, records a redacted crash envelope, aborts in-flight streams, and falls back to `llama-server` only after confirming binary presence and GGUF magic bytes.

---

## Technical Plan (Architecture)

### 1. Two-Plane Process Topology and Reuse

Sharbh keeps `srx-llm` as a `< 25 MiB`, `#![forbid(unsafe_code)]` router that depends only on `srx-proto` inside the workspace (default build). `srx-agent` removes its direct Cargo dependency on `srx-llm` ([crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml)) and communicates over `srx-proto` IPC (`worker.sock` for large prompts) so Cargo feature unification never pulls GPU or `unsafe` crates into `srx-agent`, default `srx-llm`, or `srxd`.

`srxd` remains the single control-plane authority and single database writer ([specs/kernel.md](../specs/kernel.md)). It already links `srx-policy`, `srx-sys`, `srx-kernel`, `srx-store`, and `srx-sandbox`, so `srxd` owns worker spawn/confinement (through `srx-jail` on Linux and Seatbelt on macOS), termination, PID-to-binary checks, 5-crash-in-60-s quarantine, secret scanning, and memory-lease arbitration. `srxd` spawns `srx-llm serve` as a registered worker on `worker.sock` and forwards inference and local CLI RPCs to it.

```mermaid
flowchart TD
    Agent["srx-agent (No Cargo dep on srx-llm)"] -->|"srx-proto worker.sock (large inline)"| Srxd["srxd Control Plane (Single DB Writer)"]
    Cli["srx CLI (client.sock and admin.sock)"] -->|"srx-proto UDS"| Srxd
    Srxd --> Cedar["CedarPolicyEngine (inv-5a and inv-5)"]
    Srxd --> Secret["LinearSecretMatcher (block-on-match)"]
    Srxd --> Broker["ResourceLeaseBroker (Single Host Authority)"]
    Srxd --> Lease["srx-kernel lease quarantine (5 in 60s)"]
    Sys["srx-sys (forbid unsafe, Linux PSI and TCP PID)"] -->|"Safe pressure and PID metrics"| Broker
    Sbox["srx-sandbox (facade over srx-sandbox-sys and srx-jail)"] -->|"macOS pressure, PID check, spawn, teardown"| Srxd
    Srxd <-->|"worker.sock: register, leases, forward RPCs"| SrxLlm["srx-llm serve (under 25 MiB, forbid unsafe)"]
    SrxLlm --> Router["IntentRouter and LlmTransport"]
    SrxLlm --> Cas["WeightCasStore (0700 dir, 0400 files)"]
    subgraph Sandbox["srx-sandbox (Zero-Network Profile and Per-Model RO Subpath)"]
        SupLlama["SupervisedAirgap llama-server (Phase 1)"]
        LocalBin["srx-llm-local (Phase 2: mistralrs-core and llguidance)"]
    end
    Sbox -->|"Spawn and confine"| Sandbox
    Router -->|"Phase 1: UDS or isolated loopback"| SupLlama
    Router -->|"Phase 2: safe inherited stdin/stdout pipes"| LocalBin
    Router -->|"Online only: loopback HTTP"| Disc["DiscoveredBestEffort (Ollama, mlx-lm, lm-studio, vllm)"]
    Router -->|"Deep or Approved Escalation"| Cloud["Cloud via hyper 1.x to srx-proxy (cloud-transport reserved)"]
```

This design reconciles the `< 50 MB` `srx-llm` limit in [specs/agent.md](../specs/agent.md) and [specs/kernel.md](../specs/kernel.md) down to `< 25 MiB` (keeping `srxd` at `< 50 MiB`), updates the `5 s` soft-unload note in `specs/agent.md` to `2 s`, amends [adr/0006-transport.md](../adr/0006-transport.md), and documents streaming `LlmTransport::stream()`.

### 2. Security Boundaries and Routing Truth Table

#### 2.1 Complete `AirgapLocal` Policy Fix
In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` removes its `declassified` bypass, uses a `when`-clause disjunction over `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin`, and forbids `Srx::Action::"CallMcp"` alongside outbound HTTP, A2A, secret injection, and plugin install when `egressTier` is `AirgapLocal`. `inv-5-egress-require-approval` widens to the same non-human principal disjunction (keeping its four egress actions; `CallMcp` approval continues under existing MCP policy rules). Under `AirgapLocal`, `CallMcp` blocks stdio MCP servers at `AgentPolicyGate` callers as well; local tools execute as native Sharbh tools, and loopback `SupervisedAirgap` worker IPC never invokes `EgressHttp`. Inside `srx-llm`, `AirgapLlmGate` enforces the same block for both `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate`.

#### 2.2 Runtime Security Classes
`LocalEndpointProbe` drops raw TCP safe tagging, scans both IPv4 and IPv6 loopback, and fingerprints ports over HTTP within `< 150 ms` (disambiguating `llama-server` and `mlx-lm` on `:8080`). `srxd` verifies candidate ports with OS PID-to-binary checks before permitting online `DiscoveredBestEffort` routing:

| Runtime Class | Engines | Transport and Isolation | Allowed in `AirgapLocal`? | Lifecycle Owner |
| :--- | :--- | :--- | :--- | :--- |
| **`SupervisedAirgap`** | `llama-server` (Phase 1), `srx-llm-local` (Phase 2) | Private UDS (when supported) or isolated loopback with ephemeral key (`llama-server`); safe inherited `stdin`/`stdout` pipes (`srx-llm-local`); zero-network `srx-sandbox` | **Yes** (sole permitted class) | `srxd` via `srx-sandbox` and `srx-kernel::lease` |
| **`DiscoveredBestEffort`** | User `Ollama`, `mlx-lm`, `lm-studio`, `vllm` | Loopback HTTP after `< 150 ms` HTTP fingerprint and `srxd` PID-to-binary check | **No** (hard-blocked) | Read-only discovery; rejects `:cloud` and auto-pull tags |

For `srxd`-spawned `llama-server` children using isolated loopback fallback, per-worker `srx-sandbox` network confinement plus an ephemeral per-launch API key prevent spoofing without an extra PID-to-port lookup.

#### 2.3 Deterministic Routing Truth Table
`EgressTier` variants match [crates/srx-proto/src/policy.rs](../crates/srx-proto/src/policy.rs): `AirgapLocal`, `LanVpnMesh`, and `InternetRelay`.

| `ModelIntent` | `EgressTier` | Primary Target | On Memory Pressure | On Capability / Grammar / Verification Stall |
| :--- | :--- | :--- | :--- | :--- |
| `EditPredict` | Any | Resident `3B–4B Q4` + lookup drafting | Trim context / pause during build | Cancel or abstain; never prompt for cloud |
| `Quick` | `AirgapLocal` | `SupervisedAirgap` | Context cap / queue | Fail closed with offline recovery hint |
| `Quick` | `LanVpnMesh` | Local or approved LAN/VPN endpoint | Context cap | Fail closed; block public cloud |
| `Quick` | `InternetRelay` | Local (`SupervisedAirgap` or `DiscoveredBestEffort`) | Context cap | `CloudEscalationCard` -> `DeclassificationReceipt` -> cloud |
| `LocalPrivate` | Any | `SupervisedAirgap` (local only) | Context cap / pause build | Fail closed; cloud escalation forbidden under every tier |
| `Standard` | `InternetRelay` | `/setup` (`Local-Only` vs. `Hybrid`) | Context cap (if local) | `Local-Only`: fail closed; `Hybrid`: `CloudEscalationCard` -> receipt |
| `Standard` | `LanVpnMesh` | Local or approved LAN/VPN endpoint | Context cap | Fail closed; block public cloud |
| `Verify` | `AirgapLocal` / `16 GiB` | Distinct model family if resident, else `Hold` | Queue or yield | Return `Hold` advisory; no silent self-verification |
| `Verify` | `InternetRelay` | Distinct provider family via `srx-proxy` | N/A | Requires `DeclassificationReceipt` |
| `Deep` | `InternetRelay` | Opt-in cloud via `srx-proxy` | N/A | `StickyCredentialPool` cooldown / rotation |
| `Deep` | `LanVpnMesh` | Best local or approved LAN/VPN model | Context cap / queue | Fail closed; block public cloud |
| `Deep` | `AirgapLocal` | Best resident `SupervisedAirgap` model | Context cap / queue | Fail closed; no cloud egress |

Every online local-to-cloud escalation runs `LinearSecretMatcher` inside `srxd` (keeping `cedar-policy` out of `srx-llm`). **Rule:** Any match blocks escalation and reports the match count; Sharbh never silently redacts and forwards context. The current baseline matches 18 literal prefixes ([crates/srx-policy/src/secrets.rs](../crates/srx-policy/src/secrets.rs)); expanding pattern coverage and category labels is tracked for pre-GA work.

Phase 1 reuses `DeclassificationReceipt` unchanged (`#[serde(deny_unknown_fields)]`) and delegates verification to `srx_policy::verify_declassification_receipt`. The receipt binds the canonical post-redaction digest, target provider/model, and expiration TTL (`now_ns < expires_ns`); existing `TaskUsdCap` bounds spend. `srx-proxy` extracts and verifies the receipt before stripping anti-spoof headers, confirms the raw wire body digest, and marks `receipt_id` consumed. Multi-turn allowed file lists and optional turn caps stay in `srxd`'s in-memory session approval ledger keyed by `receipt_id` (cleared on daemon restart). Every subsequent turn re-runs `LinearSecretMatcher` and verifies files remain within that allowed set, triggering a delta approval card on scope expansion. Non-interactive CI fails fast with non-zero exit unless pre-authorized.

### 3. Single-Authority 16 GiB Unified-Memory Architecture

#### 3.1 `srx_kernel::ResourceLeaseBroker` and Pressure Signals
`srxd` implements `srx_kernel::ResourceLeaseBroker` over `resource_grants` ([crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs)), enforcing at most one active or revoking heavy GPU model lease (`> 512 MiB`) on `<= 16 GiB` hosts. `srxd` sets `single_gpu_cap` server-side from host RAM. CPU-only `srx-onnx` (`<= 120 MiB`) can co-reside at `Nominal` pressure.

Platform boundaries respect existing crate safety rules:
* `srx-sys` stays `#![forbid(unsafe_code)]`, `serde`-free, with no GPU crates, reading Linux memory pressure metrics and `/proc` port-to-PID maps in safe Rust.
* `srx-sandbox` exposes safe macOS total/available memory, port-to-PID, PID-to-binary, and `MappedWeightFile` helpers implemented inside `#![deny(unsafe_code)]` `srx-sandbox-sys` ([crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs)).
* Metal working-set headroom is reported only by Phase 2 `srx-llm-local` over IPC. `srxd` never links Metal.

`16 GiB` budget and coexistence rules:
* **Budget:** OS (`4.0–5.5 GiB`) + Sharbh (`~0.5 GiB`) + `rust-analyzer` (`1.0–2.0 GiB`) + `cargo check` (`1.5–3.5 GiB`) = `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. Reserving a `2.5 GiB` spike margin caps active-build LLM memory at **`<= 4.5 GiB`** (`<= 6.5 GiB` idle).
* **Model default:** Active-build `16 GiB` hosts default to **`3B–4B Q4`**. Larger `7B Q4` models (`~4.5–5.5 GiB`) stay idle or opt-in (`<= 6.5 GiB`).
* **Scheduling:** In Phase 1, `llama-server` cancels or erases the active foreground turn when `EditPredict` arrives. In Phase 2, `srx-llm-local` partitions the resident model into two priority KV slots (`Slot 0` `<= 2K` for `EditPredict`, `Slot 1` `<= 8K–14K` for foreground work) with `<= 50 ms` token-boundary preemption.
* **Pressure and teardown:** `OSC 133` build start reduces `srxd`'s poll interval (`500 ms` to `50 ms`) instead of mutating `CARGO_BUILD_JOBS`. Workers reclaim memory internally (purgeable cache release on macOS in Phase 2, slot erase on `llama-server`, owned `MappedWeightFile` clean page drop). Graceful `soft_unload` uses a `2 s` grace timeout so unload plus forced termination and reap finish inside `5 s`.

#### 3.2 Conservative Phase 1 Sizing and `WeightCasStore`
* **Phase 1 sizing:** Phase 1 sizes models conservatively using `file_size_bytes * 1.25 + kv_estimate`, reserving `2.5 GiB` spike margin. No custom GGUF/safetensors header parser, `llmfit` dossier, or calibration cache is built until Phase 1 benchmarks demonstrate a sizing miss.
* **`WeightCasStore`:** `srx model import` checks free disk space and cache quota, verifies SHA-256 once on ingest, and writes atomically into an operator-owned read-only directory. Each `SupervisedAirgap` worker's OS sandbox grants read-only access solely to its assigned model directory, verified at spawn and load time (`< 5 ms` metadata check against `sidecar.json`, raising `WeightDigestMismatch` on mismatch). Unix `SCM_RIGHTS` FD passing is deferred.

### 4. Unified Transport, Worker IPC, and Cloud Fallback

* **One `LlmTransport` trait:** Sharbh updates the current `LlmTransport` trait ([crates/srx-llm/src/types.rs](../crates/srx-llm/src/types.rs)) so `stream()` returns an incremental `mpsc` receiver of `Result<StreamChunk, LlmError>`, delivering final `LlmUsage` on the terminal chunk, with default methods for engine capabilities and KV stats. Sharbh does not create a parallel `LocalInferenceBackend` trait or `StreamEvent` enum.
* **Single HTTP stack:** `srx-llm` does not currently link `opencode-ai`. Phase 1 uses `HyperLocalClient` (`hyper 1.x` over TCP or `TokioIo` UDS) for all local engines (`llama-server`, `Ollama`, `mlx-lm`, `lm-studio`, `vllm`) and loopback `srx-proxy` cloud calls, with true SSE streaming, `<= 50 ms` cancellation, native token counts, and HTTP-level `soft_unload`. `srxd` owns process `SIGTERM` and forced reap. `Cargo.toml` reserves an empty `cloud-transport = []` feature gate for optional future `opencode-ai` linkage.
* **Phase 2 worker IPC:** `srx-llm` communicates with `srx-llm-local` over safe inherited `stdin`/`stdout` pipes carrying `srx-proto` worker frames up to `MAX_WORKER_PROMPT_BYTES` (`16 MiB - 4 KiB`, failing with `PromptTooLarge` above cap) with an async reader task inside the worker. A second priority control channel is added only if benchmarks prove head-of-line blocking exceeds `50 ms`.
* **Single-writer persistence:** `srx-llm` never links `srx-store` or `rusqlite`. It communicates with `srxd` over `worker.sock` (`SocketPlane::Worker`) to register (`srx-llm serve`), sync credential pool quarantine state, and send audit envelopes (which `srxd` canonicalizes with `to_jcs()`). Static API key `401` errors transition to `Quarantined` (distinct from OAuth `AuthExpired`).
* **Minimal shared protocol:** All RPC wire DTOs and shared identity types (`AccountHandle`, `BlobDigest`, `CacheRetention`, `CacheMissReason`, `ModelIntent`, `TraceId`, `SpanId`) live in `#![no_std]` `srx-proto::llm` so `srx-llm`, `srx-agent`, `srx`, and `srxd` share one contract with no circular deps. Pre-release `N-1` skew shims and config migration/restore CLIs defer to `v0.1.0` GA.
* **Daemon status command:** `srx-llm status --json` queries `srxd` over `worker.sock` (`CMD_LLM_STATUS`) when running, or prints offline local-only status JSON when the daemon is absent. Operator CLI `srx llm status --json` calls `CMD_LLM_STATUS` over `client.sock`.

### 5. Contracts, Grammars, and Workflows (No Bespoke DSL)

* **Reuse existing `GrammarValidator`:** `crates/srx-llm/src/guard.rs` already validates `GrammarConstraint` payloads via `serde_json`. Sharbh pairs `serde::DeserializeOwned` + `schemars::JsonSchema` + a blanket `SrxContract` trait (inside `srx-agent`, with no proc-macro crate) with engine-native GBNF (`llama-server`) or `llguidance` (`srx-llm-local`). Decoding stays split-envelope: a capped reasoning prefix precedes the constrained tool-call payload delimiter, and `AgentPolicyGate` stays outside decoding.
* **Defer custom repair:** Writing a custom `SAP` JSON repair parser and flipping `dossiers/baml/README.md` to `Supersede` are deferred until Phase 1 measurements show `GrammarValidator` plus engine grammars miss `>= 99.5%` valid tool-call JSON.
* **Workflows and policy:** Fallback ladders stay in passive tighten-only `.srx/config.toml` (`schema_version = 1`). Authorization stays in `Cedar` (`VerifyLane::Lane1` `cvc5`). Agent DAGs compile into [srx-kernel::dag](../crates/srx-kernel/src/dag.rs). Dynamic plugins stay on the `v0.4.0` `WASI 0.3` roadmap.

### 6. Observability, Local Guards, and Operator CLI

Sharbh propagates 128-bit `TraceId` and 64-bit `SpanId` across `srx-agent -> srxd -> srx-llm`. Audit envelopes travel to `srxd` without raw prompt text. Rapid `EditPredict` telemetry batches in memory (`5 s` or `50` events) to avoid per-keystroke WAL `fsync` stalls.

| Telemetry Group | Destination | Purpose |
| :--- | :--- | :--- |
| Latency and throughput (`ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s`) | `compute_receipts.ext_jcs` | End-to-end SLI tracking |
| Residency (`kv_cache_bytes`, `kv_quant`, `slot_id`, `grammar_mask_ms`) | `compute_receipts.ext_jcs` | Memory and mask overhead |
| Routing and faults (`engine_kind`, `model_sha256`, `route_decision_reason`) | `audit_events` (`PolicyDecision` / `WorkerHealth`) | Airgap and crash audit trail |

* **Local runaway guards:** Phase 1 keeps the frozen 5-value `breaker_events` constraint and maps `$0` local runaway loops to `AttemptCap`, `LoopThrashGuard`, and per-turn timeouts.
* **Operator CLI:** `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.

---

## Alternatives Considered

### Alternative A: Bespoke Phase 3 Agentic Programming Language
* **Pros:** Unifies prompts, schemas, routing, and workflows in one syntax.
* **Cons:** Adds compiler, typechecker, LSP, and debugger maintenance at `v0.1.0-alpha.2`. Conflicts with [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`psychoscript` cut, `WASI 0.3` deferred). Small local models lack pretraining in custom DSLs.
* **Disposition:** Rejected. Blanket `SrxContract`, `GrammarValidator`, engine grammars, passive config, `Cedar`, and `srx-kernel::dag` cover these needs with no compiler cost.

### Alternative B: Dedicated 45th Workspace Crate for `srx-llm-local`
* **Pros:** Separates GPU and `mistralrs-core` dependencies into a separate package.
* **Cons:** Breaks the frozen 44-crate cap in [specs/README.md](../specs/README.md) and [features/freeze.md](../features/freeze.md) without adding OS isolation beyond a separate binary.
* **Disposition:** Rejected. Compiling `srx-llm-local` as a feature-gated `[[bin]]` inside `crates/srx-llm` preserves the 44-crate cap and isolates build features.

### Alternative C: Neural Draft Models and `7B Q4` Active-Build Default on 16 GiB
* **Pros:** Neural drafting speeds greenfield text on high-VRAM hosts; `7B` models score higher on hard edits.
* **Cons:** `7B Q4` (`~4.5–5.5 GiB`) already exceeds the `<= 4.5 GiB` active-build working set before adding a `1.3 GiB` neural draft model, risking Jetsam kills and swap thrash.
* **Disposition:** Rejected. `<= 16 GiB` active-build profiles default to `3B–4B Q4` plus `llama-server` lookup drafting; `7B Q4` stays idle/opt-in and neural drafts defer to `>= 32 GiB`.

### Alternative D: Ambient `Ollama` or `mlx-lm` Under `EgressTier::AirgapLocal`
* **Pros:** Reuses installed daemons offline without weight import.
* **Cons:** Ambient daemons run outside `srx-sandbox`, retain internet access for pulls or `:cloud` tags, and allocate memory outside `srx_kernel::ResourceLeaseBroker`.
* **Disposition:** Rejected. `EgressTier::AirgapLocal` allows only `SupervisedAirgap` workers.

### Alternative E: Parallel `LocalInferenceBackend` Trait and Dual Active HTTP Stacks
* **Pros:** Keeps local engine capabilities completely separate from cloud trait methods.
* **Cons:** Duplicates `LlmTransport` / `StreamChunk` mock hierarchies and doubles HTTP pooling/cancellation code inside `< 25 MiB` `srx-llm`.
* **Disposition:** Rejected. Update `LlmTransport` directly, use `hyper 1.x` for Phase 1, and reserve an empty `cloud-transport = []` feature gate for optional future `opencode-ai` linkage.

### Alternative F: Building `sap.rs`, `fit.rs`, `draft.rs`, and `SCM_RIGHTS` Up Front
* **Pros:** Delivers custom JSON repair, exact header sizing, AST lookup hints, and FD-based weight loading from day one.
* **Cons:** Duplicates existing `GrammarValidator`, `llama-server --lookup`, simple `file_size_bytes * 1.25 + kv_estimate` sizing, and per-model read-only sandbox paths before Phase 1 shows any shortfall.
* **Disposition:** Deferred to Phase 2 conditional on Phase 1 benchmark gaps.

### Alternative G: Linking `llama.cpp` via C++ FFI (`llama-cpp-2`)
* **Pros:** Avoids loopback HTTP framing overhead.
* **Cons:** Breaks `#![forbid(unsafe_code)]`, pulls C++/GPU toolchains into Rust builds, and lets C++ faults abort `srx-llm` ([dossiers/llama-cpp/README.md](../dossiers/llama-cpp/README.md)).
* **Disposition:** Rejected. `llama-server` remains out-of-process (`Interop`).

### Retained Baseline Option
* **Supervised `Interop` (`llama-server` / `Ollama` / `mlx-lm` / `vllm`) without `mistralrs-core`:**
  * **Pros:** Day-one model coverage and no GPU compile cost inside Sharbh.
  * **Cons:** Needs external binaries and offers looser slot control than a native worker.
  * **Disposition:** Retained as the Phase 1 baseline and Phase 2 exit-gate benchmark. If `srx-llm-local` misses `>= 85%` tok/s or `<= 105%` peak RSS compared to `llama-server` (and `mlx-lm` on Apple Silicon), supervised `llama-server` remains default.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| `mistralrs-core` Apple Silicon Metal maturity or compile bloat | Slower decode than `llama-server`/`mlx-lm`; slow builds | Isolate `srx-llm-local` behind `local-infer` feature and separate target directory; retain `llama-server` until parity gates pass |
| `file_size_bytes * 1.25 + kv_estimate` underestimates MoE/scratchpad RAM | OOM or swap spike on unusual architectures | Reserve `2.5 GiB` spike margin; keep `8K` initial cap; trigger `HeaderFitPredictor` only if Phase 1 hits sizing misses |
| Grammar masking latency or `< 99.5%` valid tool-call JSON | Higher TTFT or rejected tool calls | Track `grammar_mask_ms` and `GrammarRejected` in `compute_receipts.ext_jcs`; trigger `sap.rs` only if Phase 1 misses `99.5%` |
| Prompt injection against `3B–4B` local models | Unauthorized tool calls or exfiltration attempts | Keep `AgentPolicyGate`, `Cedar`, and `HashAnchoredEdit` outside decoding; deny `CallMcp` and egress under `AirgapLocal` |
| `WeightCasStore` disk exhaustion offline | Failed imports or low host disk space | Check free disk and quota before ingest; write atomically; fail closed without deleting active weights |
| Single `stdin`/`stdout` pipe head-of-line blocking on `16 MiB` prompt | Cancel latency exceeds `50 ms` | Run async reader loop in `srx-llm-local`; measure in `T-INF-12` and add second control channel only if needed |
| `LinearSecretMatcher` 18-prefix baseline misses secrets | Secret leakage on approved online escalation | Block escalation on any match; document gap and track pre-GA expansion of linear patterns and category labels |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) forbids outbound HTTP, A2A, MCP, secret injection, and plugin install for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` under `EgressTier::AirgapLocal`, ignoring `context.declassified`.
  * `ModelIntent::LocalPrivate` blocks cloud escalation under every `EgressTier`.
  * `srx-llm` stays `#![forbid(unsafe_code)]`, calls `.no_auth()` on remote transports, and never reads provider secrets via `.from_env()`.
  * `SupervisedAirgap` workers run inside zero-network `srx-sandbox` profiles with per-model read-only directory confinement.
  * CI verifies no `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `hf-hub`, `rusqlite`, `srx-store`, `srx-sys`, `srx-sandbox`, or `wasmtime` in default `srx-agent` and default `srx-llm` dependency graphs (optional `srx-sandbox` enters `srx-llm` only under `--features local-infer`).
  * `LinearSecretMatcher` runs in `srxd` and blocks escalation on match; telemetry excludes raw prompt text.
* **Performance and Latency (16 GiB Apple Silicon, `>= 100 GB/s`, concurrent `cargo check` + `rust-analyzer`):**
  * `srx-llm` stays `< 25 MiB` idle RSS; `srxd` stays `< 50 MiB` idle RSS.
  * `WeightCasStore` load-time metadata check completes in `< 5 ms`.
  * `EditPredict` (`<= 2K` context, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s`.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
  * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (`1-minute rolling window`, 30-min soak), `soft_unload` p95 latency `<= 2 s` (grace timeout `2 s`), `100%` reaped `<= 5 s`.
  * Phase 2 promotion gate: `>= 85%` tok/s, `<= 105%` peak RSS, `>= 99.5%` valid tool-call JSON, `>= 95%` semantic accuracy, and `0` OOMs compared to `llama-server` (and `mlx-lm` on Apple Silicon).
* **Rollout and Rollback:**
  * Clean installs default to local-first (`3B–4B Q4` active-build profile); cloud-only opt-in remains selectable in `/setup`.
  * `[llm] engine = "interop"` (`srx llm rollback --to-interop`) restores `llama-server` after checking binary availability and GGUF magic bytes. Crash-loop quarantine (`5` crashes in `60 s`) uses deterministic `WorkerId` constants, resettable with `srx llm reset-quarantine`.

## Additional Resources

* [ADR-0006: Agent Runtime and LLM Transport](../adr/0006-transport.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [Normative Agent Specification (`specs/agent.md`)](../specs/agent.md)
* [Normative Kernel Specification (`specs/kernel.md`)](../specs/kernel.md)
* [Normative Verification Specification (`specs/verify.md`)](../specs/verify.md)
* [`mistral.rs` Dossier](../dossiers/mistral-rs/README.md) | [`llama.cpp` Dossier](../dossiers/llama-cpp/README.md) | [`Ollama` Dossier](../dossiers/ollama/README.md) | [`BAML` Dossier](../dossiers/baml/README.md)

## Future Improvements

* **Conditional Phase 2 enhancements (triggered only by Phase 1 benchmarks):**
  * `HeaderFitPredictor` (`fit.rs`), `dossiers/llmfit/README.md`, and `$XDG_CACHE_HOME/sharbh/llm-calibration.json` (`serde_json`, no YAML crate) if `file_size_bytes * 1.25 + kv_estimate` misses headroom bounds.
  * Minimal `sap.rs` and `dossiers/baml/README.md` flip to `Supersede` if `GrammarValidator` + engine grammars miss `>= 99.5%` valid tool-call JSON.
  * `BufferNgramDrafter` (or dedicated AST hint IPC from `srx-editor`) if `llama-server --lookup` misses `<= 250 ms` `EditPredict` TTFT.
  * Second priority control channel if `stdin`/`stdout` pipe cancel latency exceeds `50 ms` under `16 MiB` prompt load.
  * Unix `SCM_RIGHTS` single-file GGUF FD fast path if subpath confinement shows measurable overhead.
* **Platform and security extensions:**
  * Outbound TLS forwarding connector (`hyper-rustls`) inside `srx-proxy` for remote internet cloud upstreams (Phase 1 `srx-proxy` supports loopback HTTP/1.1 forwarding).
  * Expanded `LinearSecretMatcher` corpus (`AIza`, JWT `eyJ`, DB URIs, `.env` assignments) with category labels before GA.
  * Thermal and battery `EditPredict` backoff once an OS probe contract lands in `srx-sys` / `srx-sandbox`.
  * Dedicated `TaskComputeSecondsCap` and `TaskLocalTokenCap` DDL columns in a future `schema_version` migration.
  * `PROTO_MINOR = 1.1` `ExtTlvEntry` skew shims and `srx config migrate/restore` CLI at `v0.1.0` GA.
  * Neural speculative draft routing (`>= 32 GiB` tier) and mTLS LAN/cluster pool burst (`Exo` / `vllm`).

---

## Detailed Implementation Plan

### Phase 1A: ADRs, Specifications, Policy, and Workspace Manifests

**Checkpoint:** Run `cargo check -p srx-policy`, `cargo test -p srx-policy`, and `cargo xtask docs check`.

* [adr/0006-transport.md](../adr/0006-transport.md) (`Modify`):
  * Set the `srx-llm` idle RSS limit to `< 25 MiB` with `#![forbid(unsafe_code)]`.
  * Document the `LlmTransport::stream()` update and the reserved empty `cloud-transport = []` feature gate.
  * Add a Phase 1 `Interop` bootstrap clause.
* [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`Modify`):
  * Remove references to cut `psychoscript`.
* `adr/0009-local-inference.md` (`Create`) and [adr/README.md](../adr/README.md) (`Modify`):
  * Include required `AGENTS.md` Section 4 header fields (`Author`, `Version`, `Status`, `Standard: ASD-STE100 Issue 9`).
  * Record local-first routing, `srxd`-owned supervision, `srx_kernel::ResourceLeaseBroker` in `srxd`, and the `3B–4B Q4` active-build default.
  * Record Phase 2 deferral and rejection of a Phase 3 DSL.
  * Register `ADR-0009` in `adr/README.md`.
* [specs/agent.md](../specs/agent.md) (`Modify`):
  * Change the `srx-llm` idle RSS limit from `< 50 MB` to `< 25 MiB`.
  * Change the `soft_unload` grace timeout note on line 182 from `5 s` to `2 s`.
  * Document `LlmTransport::stream()`, `ModelIntent::EditPredict`, `CloudEscalationCard`, and `schema_version = 1` `[llm]` keys.
* [specs/kernel.md](../specs/kernel.md) (`Modify`):
  * Change the `srx-llm` idle RSS limit from `< 50 MB` to `< 25 MiB`. Keep `srxd` at `< 50 MiB`.
  * Document RPC commands `0x0017..=0x002A`.
* [specs/proto.md](../specs/proto.md) (`Modify`):
  * Document `srx_proto::llm` DTOs, `TraceId([u8; 16])`, `SpanId([u8; 8])`, `EXT_TAG_TRACE_CTX`, `encode_worker_frame`, and `rpc_kind` `0x0017..=0x002A`.
* [features/freeze.md](../features/freeze.md) (`Modify`):
  * Note that the `srx-llm-local` binary target preserves the 44-crate cap.
* [crates/srx-policy/policies/baseline.cedar](../crates/srx-policy/policies/baseline.cedar) (`Modify`):
  * In `inv-5a-airgap-forbid-egress`, replace `principal is Srx::Agent` with `principal`.
  * Add `when { (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) && context.axes.egressTier == "AirgapLocal" }`.
  * Remove `&& !context.declassified`.
  * Add `Srx::Action::"CallMcp"` alongside `Srx::Action::"EgressHttp"`, `Srx::Action::"CallA2a"`, `Srx::Action::"InjectSecret"`, and `Srx::Action::"InstallPlugin"`.
  * In `inv-5-egress-require-approval`, replace `principal is Srx::Agent` with `principal`.
  * Add the same `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` `when` disjunction (keep the four egress actions; exclude `CallMcp`).
  * Record the normative rule that future `srx-mcp` / `AgentPolicyGate` callers block stdio MCP under `EgressTier::AirgapLocal`. Native Sharbh tools stay enabled. Worker IPC skips `EgressHttp`.
* [crates/srx-policy/tests/policy.rs](../crates/srx-policy/tests/policy.rs) (`Modify`):
  * Invert the assertion on lines 452–455 so `EgressHttp` in `EgressTier::AirgapLocal` with a valid receipt returns `Forbid`.
* `crates/srx-policy/tests/airgap_egress.rs` (`Create`):
  * Assert `EgressTier::AirgapLocal` denies all five actions for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` when `context.declassified == true`.
  * Assert `inv-5-egress-require-approval` requires approval for `Srx::Worker` and `Srx::Plugin` under `EgressTier::InternetRelay`.
* [Cargo.toml](../Cargo.toml) (`Modify`) and [deny.toml](../deny.toml) (`Modify` if needed):
  * Add `bytes = "1"`.
  * Add `hyper = { version = "1.6", default-features = false, features = ["client", "server", "http1"] }`.
  * Add `hyper-util = { version = "0.1", default-features = false, features = ["client", "client-legacy", "server", "http1", "tokio"] }`.
  * Add `http-body-util = "0.1"`.
  * Add `schemars = { version = "0.8", default-features = false, features = ["derive"] }`.
  * Keep `allow-git = []` in `deny.toml`. Defer crates.io `mistralrs-core` and `llguidance` version pins to Phase 2 entry.

### Phase 1B: Protocol, Platform Leaves, Sandbox, Proxy, and Store

**Checkpoint:** Run `cargo test -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-store`. Then run `cargo test -p srx-sandbox --features proxy`.

* [crates/srx-proto/src/version.rs](../crates/srx-proto/src/version.rs) (`Modify`):
  * Document the current `srxd` reservation `0x0010..=0x0016` in `rpc_kind` comments.
  * Add `CMD_LEASE_REQUEST = 0x0017`, `CMD_LEASE_RELEASE = 0x0018`, `CMD_LEASE_STATUS = 0x0019`, and `CMD_PRESSURE_UPDATE = 0x001A`.
  * Add `CMD_LLM_POOL_SYNC = 0x001B`, `CMD_AUDIT_ENVELOPE = 0x001C`, and `CMD_BUILD_STATE = 0x001D`.
  * Add `CMD_LLM_INFER = 0x001E`, `CMD_LLM_STATUS = 0x001F`, `CMD_LLM_ROUTE_EXPLAIN = 0x0020`, and `CMD_LLM_MODEL_IMPORT = 0x0021`.
  * Add `CMD_LLM_RESET_QUARANTINE = 0x0022`, `CMD_LLM_ROLLBACK = 0x0023`, `CMD_LLM_DOCTOR_LOCAL = 0x0024`, and `CMD_LLM_REGISTER = 0x0025`.
  * Add Phase 2 worker IDs: `CMD_WORKER_INFER = 0x0026`, `CMD_WORKER_CANCEL = 0x0027`, `CMD_WORKER_LEASE_REVOKE = 0x0028`, `CMD_WORKER_HEADROOM = 0x0029`, and `CMD_WORKER_LOAD = 0x002A`.
  * Add `pub const EXT_TAG_TRACE_CTX: u16 = 0x0001;` (`flags = 0`, 24 raw bytes: `TraceId(16)` then `SpanId(8)`).
  * Add `pub const MAX_WORKER_PROMPT_BYTES: usize = MAX_FRAME_BYTES - 4096;`.
  * Add `FrameFlags::WORKER_LARGE_INLINE` (`1 << 7`) for private worker frames.
* [crates/srx-proto/src/codec.rs](../crates/srx-proto/src/codec.rs) (`Modify`):
  * Update the doc comment on line 21 to mention `WORKER_LARGE_INLINE`.
  * Add `encode_worker_frame`, `decode_worker_frame`, and `decode_worker_frame_header` to allow payloads up to `MAX_FRAME_BYTES` when the frame sets `FrameFlags::WORKER_LARGE_INLINE` and `plane == SocketPlane::Worker`.
  * Reject `FrameFlags::WORKER_LARGE_INLINE` whenever `plane != SocketPlane::Worker` in `encode_frame` and `decode_frame_header`.
  * Keep the `64 KiB` `INLINE_PAYLOAD_CAP` enforced on all `Client` and `Admin` frames.
* [crates/srx-proto/src/ids.rs](../crates/srx-proto/src/ids.rs) (`Modify`):
  * Add `TraceId(pub [u8; 16])` and `SpanId(pub [u8; 8])` with `Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize`.
  * Keep `srx_proto::LeaseId([u8; 16])` distinct from `srx_kernel::LeaseId(Uuid)`. Reuse `Sha256Digest`.
* `crates/srx-proto/src/llm.rs` (`Create`) and [crates/srx-proto/src/lib.rs](../crates/srx-proto/src/lib.rs) (`Modify`):
  * Move `#![no_std]`-compatible `AccountHandle(pub String)` (redacted `Debug`) and `BlobDigest(pub ContentDigest)` (`Ord`/`PartialOrd` through `core::cmp::Ordering`, redacted `Debug`).
  * Move `CacheRetention`, `CacheMissReason` (`#[repr(u8)]` + `serde_repr`), and `ModelIntent` (`#[repr(u8)]` + `serde_repr`: `Quick = 0`, `Standard = 1`, `Deep = 2`, `Verify = 3`, `LocalPrivate = 4`, `EditPredict = 5`).
  * Define `PressureLevel` (`#[repr(u8)]`: `Nominal = 0`, `Elevated = 1`, `Critical = 2`), `LeaseState` (`Active`, `Revoking`, `Released`), `LlmEngineMode` (`Interop`, `LocalInfer` with `#[serde(rename_all = "snake_case")]`), and `StandardProfile` (`LocalOnly`, `Hybrid` with `#[serde(rename_all = "snake_case")]`).
  * Define `MemoryPressureSample { available_bytes: u64, total_bytes: u64, psi_some_avg10_bps: u16, cgroup_current_bytes: Option<u64> }`.
  * Define `ResourceRequestDto { holder_id: [u8; 16], task_id: Option<[u8; 16]>, priority: u8, cpu_rss_bytes: u64, gpu_vram_bytes: u64, codec_slots: u32, ttl_ns: i64, parent_grant_id: Option<[u8; 16]>, enqueued_ns: i64, pid: Option<u32>, single_gpu_cap: bool }`.
  * Define `ResourceGrantDto { grant_id: [u8; 16], holder_id: [u8; 16], effective_priority: u8, cpu_rss_bytes: u64, gpu_vram_bytes: u64, codec_slots: u32, parent_grant_id: Option<[u8; 16]>, expires_ns: i64, soft_unload_sent_ns: Option<i64>, granted_ns: i64, pid: Option<u32>, state: LeaseState }`.
  * Define `LlmUsage { input_tokens: u32, cached_input_tokens: u32, output_tokens: u32, cache_miss_reason: Option<CacheMissReason>, estimated_usd_micros: u64 }` and `StreamChunk { seq: u64, text_delta: String, done: bool, usage: Option<LlmUsage> }`.
  * Define all `#[serde(deny_unknown_fields)]` RPC structs:
    * `LlmInferRequest { req_id: u64, session: [u8; 16], intent: ModelIntent, model_id: String, prompt: String, max_tokens: u32, grammar_json: Option<String>, egress_tier: EgressTier }`
    * `LlmInferChunk { req_id: u64, chunk: StreamChunk }`
    * `LlmStatusResponse { mode: String, local_infer: bool, active_engine: Option<String>, resident_model_sha256: Option<String>, pressure_level: PressureLevel, active_grants: u32 }`
    * `RouteExplainRequest { intent: ModelIntent, egress_tier: EgressTier }` and `RouteExplainResponse { decision: String, reason: String }`
    * `ModelImportRequest { source_path: String }` and `ModelImportResponse { sha256: String, bytes: u64, estimated_mib: u32 }`
    * `ResetQuarantineRequest { worker_id: Option<[u8; 16]>, account_id: Option<[u8; 16]> }`
    * `RollbackRequest { target: LlmEngineMode }`
    * `DoctorLocalResponse { total_mib: u64, available_mib: u64, discovered_engines: Vec<String>, cas_model_count: u32 }`
  * Add `pub mod llm; pub use llm::*;` in `crates/srx-proto/src/lib.rs`.
* `crates/srx-sys/src/memory.rs` (`Create`) and [crates/srx-sys/src/lib.rs](../crates/srx-sys/src/lib.rs) (`Modify`):
  * Keep `#![forbid(unsafe_code)]`, no `serde`, and no GPU crates.
  * Define `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct RawMemorySample { available_bytes: u64, total_bytes: u64, psi_some_avg10_bps: u16, cgroup_current_bytes: Option<u64> }`.
  * Define trait `MemoryPressureProbe { fn sample(&self) -> Result<RawMemorySample, SysError>; }`.
  * On Linux, read cgroup v2 `memory.current`/`memory.max` when bounded, else `/proc/meminfo` `MemAvailable`, plus `/proc/pressure/memory` (`psi_some_avg10_bps = 0` if PSI is absent).
  * Add Linux `pub fn total_memory_bytes() -> Result<u64, SysError>` and `pub fn listener_pid_for_port(port: u16) -> Option<u32>` (scan `/proc/net/tcp` and `/proc/net/tcp6` socket inode, then `/proc/<pid>/fd/*`, then `/proc/<pid>/exe`).
  * Return `Err(SysError::Unsupported)` (or `None` for port lookup) on macOS and Windows.
  * Note: current `LoopbackPortScanner` in `crates/srx-sys/src/platform.rs` scans only IPv4 Linux `/proc/net/tcp` without PIDs. Do not use it for IPv6 `::1` or PID lookup.
* `crates/srx-sandbox-sys/src/memory.rs` (`Create`), `crates/srx-sandbox-sys/src/probe.rs` (`Modify`), `crates/srx-sandbox-sys/src/sbpl.rs` (`Modify`), `crates/srx-sandbox-sys/src/process.rs` (`Modify`), and [crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs) (`Modify`):
  * Add no external crate to `crates/srx-sandbox-sys/Cargo.toml`; macOS uses the current `libc` workspace dependency. Keep `#![deny(unsafe_code)]`.
  * In `probe.rs`, export `pub fn has_cgroup_v2() -> bool;` (`#[cfg(target_os = "linux")]`, returning `false` on other OSes; `probe_linux` reuses it).
  * In `memory.rs`, add macOS `total_memory_bytes()` (`sysctl HW_MEMSIZE`), `os_proc_available_memory()`, `proc_pidpath()`, and `listener_pid_for_port(port: u16) -> Option<u32>` (`proc_pidlistpids` + `proc_pidfdinfo`/`PROC_PIDFDSOCKETINFO`).
  * In `memory.rs`, add safe owned `MappedWeightFile::open_readonly(path)` with `mmap(PROT_READ, MAP_PRIVATE)` and `munmap` on `Drop`. Implement `reclaim_clean_pages(&self)` with `MADV_FREE_REUSABLE` on macOS and `MADV_DONTNEED` on Linux.
  * Add `allow_loopback_bind: bool`, `allow_unix_socket_dir: Option<String>`, `restrict_socket_umask: bool`, and `stdio_piped: bool` to `SbplConfig` (first three fields) and `JailPlan` (all four fields).
  * In `sbpl.rs`, inside `if cfg.deny_network`, emit `(deny network*)` before allow rules (last-match-wins).
  * Emit `(allow network-bind (local tcp "localhost:*"))` and `(allow network-inbound (local tcp "localhost:*"))` when `allow_loopback_bind` is true.
  * When `allow_unix_socket_dir` is `Some(dir)`, escape it with `escape_sbpl_string` and `expand_canonical_variants`. Emit `(allow network* (local unix))` and `(allow file-read* file-write* (subpath socket_dir))`.
  * In `process.rs:80`, forward `allow_loopback_bind`, `allow_unix_socket_dir`, and `restrict_socket_umask` into `SbplConfig`.
  * When `stdio_piped` is true, set `Stdio::piped()` for `stdin`, `stdout`, and `stderr`. Add `take_stdin()`, `take_stdout()`, and `take_stderr()` on `ChildProcessHandle`.
  * In `process.rs`, add Linux `NetPort::new(0, AccessNet::BindTcp)` for `allow_loopback_bind` and a `PathBeneath` RW rule (`AccessFs::from_all(abi)`) for `allow_unix_socket_dir`. Call `apply_linux_jail_in_current_process` only from single-threaded `srx-jail`, never from `pre_exec`.
  * In `process.rs`, apply async-signal-safe `libc::umask(0o177)` inside child `pre_exec` when `restrict_socket_umask` is true.
  * Export `MappedWeightFile`, macOS helpers, and `pub mod probe;` from `lib.rs`.
* [crates/srx-sandbox/Cargo.toml](../crates/srx-sandbox/Cargo.toml) (`Modify`):
  * Add optional `bytes.workspace = true`, `hyper.workspace = true`, `hyper-util.workspace = true`, and `http-body-util.workspace = true` under `proxy = [...]`.
* [crates/srx-sandbox/src/lib.rs](../crates/srx-sandbox/src/lib.rs) (`Modify`), `crates/srx-sandbox/src/provider.rs` (`Modify`), and [crates/srx-sandbox/src/bin/srx_jail.rs](../crates/srx-sandbox/src/bin/srx_jail.rs) (`Modify`):
  * Re-export `spawn_confined_process`, `terminate_process_group`, `ChildProcessHandle`, `JailPlan`, `MappedWeightFile`, and macOS memory/PID helpers from `lib.rs`.
  * Update the `JailPlan` literal on line 216 of `provider.rs`. Add `pub fn terminate_tree_with_grace(&self, handle: &SandboxHandle, grace: Duration) -> Result<(), SandboxError>`. Delegate `terminate_tree` (200 ms) to it.
  * Update the `JailPlan` literal on line 33 of `srx_jail.rs`. Add repeatable `--read-only-mount <path>` (wired into both `JailPlan` and `SandboxSpec`), `--allow-loopback-bind`, `--allow-unix-socket-dir <path>`, and `--restrict-socket-umask`.
* `crates/srx-sandbox/src/proxy_server.rs` (`Modify`) and `crates/srx-sandbox/src/bin/srx_proxy.rs` (`Modify`):
  * Add inline pure-Rust RFC 4648 base64url and hex decoders (no new dependency).
  * Define `#[derive(Deserialize)] pub struct ProxyRunConfig { pub proxy: ProxyConfig, pub upstream_base_url: String }`.
  * Extract base64url-encoded JSON `X-Srx-Declassification-Receipt` before calling `validate_proxy_request` (which calls `strip_anti_spoof_headers`).
  * Set `expected_scope = format!("{scheme}://{host}{path}")`.
  * Add `verify_proxy_receipt(headers, body_bytes, pubkey, expected_scope, consumed_store, now_ns)`. Decode the receipt JSON, and compute the `BLAKE3` `ContentDigest` of the raw wire body. Delegate verification to `srx_policy::verify_declassification_receipt` (`now_ns < expires_ns`).
  * Store each consumed `receipt_id: [u8; 16]` in `Mutex<BTreeMap<[u8; 16], i64>>` and evict expired entries. Return HTTP `403` (`SandboxError::PolicyDenied`) on mismatch or replay.
  * In `srx_proxy.rs`, require `--receipt-pubkey-hex <64-hex>` and `--config-json <path>`; fail closed if either flag is absent.
  * Scope Phase 1 `srx-proxy` server forwarding to loopback HTTP/1.1 (`upstream_base_url`, keeping `build_rustls_client_config()`). Bind `127.0.0.1:0` on a `hyper 1.x` `current_thread` runtime. Replace line 31 output with `{"listen_addr":"127.0.0.1:<port>"}` and flush.
* [crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs) (`Modify`), [crates/srx-store/src/lib.rs](../crates/srx-store/src/lib.rs) (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and [crates/srx-store/tests/store.rs](../crates/srx-store/tests/store.rs) (`Modify`):
  * Keep `KERNEL_V1_DDL` and `KERNEL_V1_USER_VERSION = 1` exported for migration tests. Add `KERNEL_V2_DDL` and `KERNEL_SCHEMA_VERSION = 2`, and re-export them from `lib.rs`.
  * Add `KernelStore::open_at(path, now_ns)` (and delegate `open(path)` to `SystemTime::now()`).
  * In `kernel_db.rs`, run `KERNEL_V2_DDL` when `user_version == 0`. Run transactional `v1 -> v2` `ALTER TABLE` migration when `user_version == 1`. Return an error when `user_version > 2`.
  * Add to `resource_grants`: `granted_ns INTEGER NOT NULL DEFAULT 0`, `pid INTEGER NULL CHECK (pid IS NULL OR pid > 0)`, `state TEXT NOT NULL DEFAULT 'Active' CHECK (state IN ('Active','Revoking','Released'))`, and `single_gpu_cap INTEGER NOT NULL DEFAULT 1 CHECK (single_gpu_cap IN (0, 1))`.
  * During `v1 -> v2` backfill, set `granted_ns = now_ns`, mark `expires_ns <= now_ns` rows `'Released'`, and mark active rows with `soft_unload_sent_ns IS NOT NULL` as `'Revoking'`. If multiple heavy GPU rows remain active, keep the newest `expires_ns` active and mark older rows `'Released'`.
  * Create index on constant `(single_gpu_cap)`: `CREATE UNIQUE INDEX idx_resource_grants_single_heavy_gpu ON resource_grants(single_gpu_cap) WHERE single_gpu_cap = 1 AND gpu_vram_bytes > 536870912 AND state IN ('Active','Revoking');`.
  * Add to `llm_accounts`: `reason_code TEXT NULL`, `consecutive_faults INTEGER NOT NULL DEFAULT 0 CHECK (consecutive_faults >= 0)`, `retry_wall_ms INTEGER NOT NULL DEFAULT 0 CHECK (retry_wall_ms >= 0)`, and `weight INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1)`.
  * Keep the 5-value `breaker_events.kind` `CHECK` constraint unchanged.
  * Add `KernelStore::set_host_budget_bytes(&self, usable_bytes: u64)`. Implement `srx_kernel::ResourceLeaseBroker` on `KernelStore`:
    * `request_slot`: check `active_cpu + active_gpu + req_cpu + req_gpu <= host_budget_bytes` and `single_gpu_cap` conflict (`Ok(None)` on conflict); insert `'Active'` grant with `granted_ns = now_ns`.
    * `release_slot`: `UPDATE resource_grants SET state = 'Released'` (idempotent).
    * `update_pressure`: on `Elevated`, mark `Batch` grants `'Revoking'`; on `Critical`, mark `Batch` and `Foreground` grants `'Revoking'`; return affected `WorkerId`s.
    * `reclaim_expired_donations`: mark `expires_ns <= now_ns` rows `'Released'` and return row count.
    * `promote_aged_batch`: promote `'Active'` `Batch` rows with `now_ns - granted_ns >= 30_000_000_000` to `Foreground`.
    * `list_active_grants`: return all rows where `state IN ('Active','Revoking')`.
  * Add `KernelStore::sync_llm_account(account_id, provider, handle_label, auth_kind, status, reason_code, consecutive_faults, retry_wall_ms, weight, now_ns) -> Result<(), KernelError>` (`INSERT ... ON CONFLICT(account_id) DO UPDATE`).
  * In `srx-store/src/audit_db.rs`, define `RouteDecisionEvent { trace_id: [u8; 16], span_id: [u8; 8], intent: String, egress_tier: String, engine_kind: String, model_sha256: Option<String>, reason: String }` and `ComputeReceiptRow { receipt_id: [u8; 16], idempotency_key: [u8; 16], request_digest: [u8; 32], change_id: [u8; 16], target_id: String, input_digest: [u8; 32], duration_ms: u64, llm_ms: u64, cost_micro_usd: u64, ext_jcs: String, created_ns: i64 }` (filling non-LLM `NOT NULL` columns with `class = "llm"`, `target_kind = "engine"`, `leg_id = "primary"`, `platform_os`, `platform_arch`, and `0` for other timing columns).
  * Add `append_route_decision(&self, actor: &str, event: &RouteDecisionEvent, now_ns: i64) -> Result<u64, KernelError>` (`AuditCategory::PolicyDecision`).
  * Add `append_worker_crash(&self, actor: &str, worker_id: WorkerId, reason: &str, now_ns: i64) -> Result<u64, KernelError>` (`AuditCategory::WorkerHealth`).
  * Add `append_compute_receipt(&self, row: &ComputeReceiptRow) -> Result<(), KernelError>` writing `ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s`, `kv_cache_bytes`, `kv_quant`, `slot_id`, and `grammar_mask_ms` in `ext_jcs`.
  * Update `crates/srx-store/tests/store.rs:33` assertion to `assert_eq!(kernel.user_version(), Ok(2));`.

### Phase 1C: Kernel Broker, Config, and `srxd` Daemon Supervision

**Checkpoint:** Run `cargo test -p srx-kernel -p srxd`.

* [crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs) (`Modify`):
  * Delete the local `PressureLevel` enum and re-export `PressureLevel` and `LeaseState` from `srx_proto`.
  * Add `pub fn classify_pressure(sample: &MemoryPressureSample) -> PressureLevel`. Return `Critical` if `available_bytes < 1536 MiB` or `psi_some_avg10_bps >= 2500` (25%). Return `Elevated` if `available_bytes < 3072 MiB` or `psi_some_avg10_bps >= 500` (5%). Otherwise return `Nominal`.
  * Add `pub pid: Option<u32>` and `pub single_gpu_cap: bool` to `ResourceRequest`.
  * Add `pub pid: Option<u32>`, `pub granted_ns: i64`, and `pub state: LeaseState` to `ResourceGrant`.
  * Add `fn list_active_grants(&self, now_ns: i64) -> Result<Vec<ResourceGrant>, KernelError>` to `ResourceLeaseBroker`.
* [crates/srx-kernel/src/config.rs](../crates/srx-kernel/src/config.rs) (`Modify`):
  * Keep `ConfigResolver::resolve()` unchanged.
  * Add `#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] #[serde(deny_unknown_fields)] pub struct LlmConfig { pub schema_version: u32, pub engine: LlmEngineMode, pub standard_profile: StandardProfile, pub weight_cache_quota_gib: u32, pub llama_server_path: Option<String> }` (defaults: `1`, `Interop`, `LocalOnly`, `16`, `None`).
  * Add default trait method `resolve_llm(&self, org_mdm_jcs: Option<&str>, cli_jcs: Option<&str>, trusted_repo_head_jcs: Option<&str>, user_global_jcs: Option<&str>, repo_trusted: bool) -> Result<LlmConfig, KernelError>`.
  * Return `KernelError::ConfigWeakenDenied("unsupported schema_version")` when `schema_version != 1`.
  * Under `repo_tighten_only == true`, deny `local_only -> hybrid`, larger `weight_cache_quota_gib`, or `engine` / `llama_server_path` changes.
  * Add `pub fn toml_to_jcs(raw_toml: &str) -> Result<String, KernelError>` to flatten nested `[llm]` TOML keys to dotted JSON keys (`llm.engine`, `llm.standard_profile`, `llm.weight_cache_quota_gib`, `llm.llama_server_path`, `schema_version`).
* [crates/srxd/Cargo.toml](../crates/srxd/Cargo.toml) (`Modify`):
  * Add `"io-util"` to `tokio` features.
* `crates/srxd/src/sup.rs` (`Create`):
  * Define fixed constants `WORKER_ID_LLM_LOCAL: WorkerId = WorkerId(uuid!("01940000-0000-7000-8000-000000000001"))` and `WORKER_ID_LLAMA_SERVER: WorkerId = WorkerId(uuid!("01940000-0000-7000-8000-000000000002"))`.
  * Define `SupCmd`: `SpawnLlmServe`, `SpawnLlama { model_path: String, reply: oneshot::Sender<Result<String, String>> }`, `SpawnLlmLocal { model_path: String, reply: oneshot::Sender<Result<(), String>> }`, `StopWorker { worker_id: WorkerId }`, `SoftUnload { worker_id: WorkerId, grace_ms: u64 }`, `BuildState { active: bool }`, `VerifyPortBinary { port: u16, reply: oneshot::Sender<Option<String>> }`, and `Shutdown`.
  * Expose `SupHandle { tx: mpsc::Sender<SupCmd> }` (bounded `64`). Start the supervisor thread inside `DaemonRuntime::open` with a dedicated single-thread Tokio runtime so sync callers succeed.
  * On `Shutdown`, call `terminate_tree_with_grace` with `2 s` grace and `5 s` total reap deadline.
  * Spawn `srx-llm serve --worker-sock <worker_sock>` (sibling of `current_exe()` or `PATH`) and register it when it sends `CMD_LLM_REGISTER`.
  * On Linux, locate sibling `srx-jail` binary (else `PATH`) and launch workers with `--read-only-mount`, `--allow-loopback-bind` or `--allow-unix-socket-dir`, and `--restrict-socket-umask`. On macOS, launch with `srx_sandbox::spawn_confined_process` (`stdio_piped = true`).
  * Record crashes with `srx_kernel::lease::apply_worker_crash` (5 crashes in 60 s) keyed to the deterministic `WorkerId`.
  * Find `llama-server` from `LlmConfig.llama_server_path` or `PATH`. Check the 4-byte `b"GGUF"` magic and `.gguf` suffix before fallback.
  * Run `llama-server --help` and check for `"--socket"` or `"unix"`. If supported, bind inside `state_dir/run/` (`0700`) with child `restrict_socket_umask = true`.
  * Otherwise bind `127.0.0.1:0` with an ephemeral `state_dir/run/llama.key` (`0600`, 16 random bytes from `/dev/urandom` on Unix encoded as 32 hex chars, passed with `--api-key-file`). Read the bound port from piped stderr `"listening on http://127.0.0.1:<port>"`.
  * Pass `--lookup` and `--cache-type-k q4_0` launch flags to `llama-server` for `EditPredict`.
  * Implement `VerifyPortBinary` with `srx_sys::listener_pid_for_port` (Linux) or `srx_sandbox::listener_pid_for_port` + `proc_pidpath` (macOS).
  * Run `LinearSecretMatcher` in `srxd`. Store `ApprovalSession { allowed_file_paths: Vec<String>, max_turns: Option<u32>, expires_ns: i64 }` in `Mutex<BTreeMap<[u8; 16], ApprovalSession>>` (default TTL `900 s`; `srxd` clears it on restart).
  * Batch `EditPredict` telemetry in memory (`5 s` or `50` events) and flush to `AuditStore::append_compute_receipt`.
  * Refcount `CMD_BUILD_STATE`. Reduce the poll interval from `500 ms` to `50 ms` while count `> 0`, and restore `500 ms` at count `0` or after `300 s`.
* [crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs) (`Modify`) and `crates/srxd/src/main.rs` (`Modify`):
  * Load user config from `$XDG_CONFIG_HOME/sharbh/config.toml` and repo config from `.srx/config.toml`.
  * Add `worker_sock: PathBuf` (`state_dir/worker.sock`, `0600`, `SocketPlane::Worker`) alongside `client.sock` and `admin.sock`.
  * Store `SupHandle` inside `DaemonRuntime`. Set `single_gpu_cap` server-side from host RAM (`<= 16 GiB => true`) on `CMD_LEASE_REQUEST`.
  * Decode `EXT_TAG_TRACE_CTX` (`0x0001`) from `RpcEnvelope.ext_bytes` and attach `(TraceId, SpanId)` to audit payloads.
  * On `CMD_LLM_ROLLBACK`, update runtime state and persist `engine = "interop"` in `$XDG_CONFIG_HOME/sharbh/config.toml`.
  * In `srxd/src/main.rs`, accept UDS connections over `client.sock`, `worker.sock`, and `admin.sock`, run `DaemonRuntime::handshake`, forward `0x001E..=0x0021` and `0x0024` to the registered `srx-llm serve` peer on `worker.sock` (streaming `LlmInferChunk` frames with `FrameFlags::RESPONSE` / `ERROR` and matching `seq_id`), and send `SupCmd::Shutdown` on `ctrl_c()`.
  * Register RPC handlers for `0x0017..=0x0025` (all structs use `#[serde(deny_unknown_fields)]`):

| RPC Kind | ID | `SocketPlane` ACL | Request Body | Response Body |
| :--- | :--- | :--- | :--- | :--- |
| `CMD_LEASE_REQUEST` | `0x0017` | `Worker`, `Admin` | `ResourceRequestDto` | `Option<ResourceGrantDto>` |
| `CMD_LEASE_RELEASE` | `0x0018` | `Worker`, `Admin` | `{ grant_id: [u8; 16] }` | `{ released: bool }` |
| `CMD_LEASE_STATUS` | `0x0019` | `Client`, `Worker`, `Admin` | `{}` | `{ grants: Vec<ResourceGrantDto>, pressure: PressureLevel }` |
| `CMD_PRESSURE_UPDATE` | `0x001A` | `Worker`, `Admin` | `MemoryPressureSample` | `{ level: PressureLevel, revoke: Vec<[u8; 16]> }` |
| `CMD_LLM_POOL_SYNC` | `0x001B` | `Worker`, `Admin` | `{ account_id: [u8; 16], provider: String, handle_label: String, auth_kind: String, status: String, reason_code: Option<String>, consecutive_faults: u8, retry_wall_ms: u64, weight: u32 }` (`status` in `healthy\|cooldown\|auth_expired\|quarantined`) | `{ ok: bool }` |
| `CMD_AUDIT_ENVELOPE` | `0x001C` | `Worker`, `Admin` | `{ category: String, payload_json: String }` (`category` in `PolicyDecision\|WorkerHealth`; `srxd` sets `actor = "srx-llm"` and runs `to_jcs()`) | `{ seq: u64 }` |
| `CMD_BUILD_STATE` | `0x001D` | `Client`, `Worker`, `Admin` | `{ state: String }` (`"Active"` / `"Idle"`) | `{ poll_interval_ms: u64 }` |
| `CMD_LLM_INFER` | `0x001E` | `Worker` | `LlmInferRequest` | Stream of `LlmInferChunk` |
| `CMD_LLM_STATUS` | `0x001F` | `Client`, `Worker`, `Admin` | `{}` | `LlmStatusResponse` |
| `CMD_LLM_ROUTE_EXPLAIN` | `0x0020` | `Client`, `Admin` | `RouteExplainRequest` | `RouteExplainResponse` |
| `CMD_LLM_MODEL_IMPORT` | `0x0021` | `Client`, `Admin` | `ModelImportRequest` | `ModelImportResponse` |
| `CMD_LLM_RESET_QUARANTINE` | `0x0022` | `Admin` | `ResetQuarantineRequest` | `{ reset: bool }` |
| `CMD_LLM_ROLLBACK` | `0x0023` | `Admin` | `RollbackRequest` | `{ active_engine: String }` |
| `CMD_LLM_DOCTOR_LOCAL` | `0x0024` | `Client`, `Admin` | `{}` | `DoctorLocalResponse` |
| `CMD_LLM_REGISTER` | `0x0025` | `Worker` | `{ pid: u32, version: String }` | `{ ok: bool }` |

### Phase 1D: `srx-llm`, `srx-agent` Decoupling, and `srx` CLI

**Checkpoint:** Run `cargo check --workspace` and `cargo test -p srx-llm -p srx-agent -p srx`.

* [crates/srx-llm/Cargo.toml](../crates/srx-llm/Cargo.toml) (`Modify`):
  * Limit workspace dependencies to `srx-proto`. Exclude `srx-store`, `rusqlite`, `srx-sys`, `srx-sandbox` (default build), and `tree-sitter`.
  * Add `bytes.workspace = true`, `hyper = { workspace = true, features = ["client", "http1"] }`, `hyper-util = { workspace = true, features = ["client", "client-legacy", "http1", "tokio"] }`, and `http-body-util.workspace = true`.
  * Add `rustix.workspace = true` under `[target.'cfg(unix)'.dependencies]`.
  * Reserve empty `cloud-transport = []` feature gate.
* [crates/srx-llm/src/types.rs](../crates/srx-llm/src/types.rs) (`Modify`) and [crates/srx-llm/src/lib.rs](../crates/srx-llm/src/lib.rs) (`Modify`):
  * Delete local `AccountHandle`, `BlobDigest`, `CacheRetention`, `CacheMissReason`, `ModelIntent`, `LlmUsage`, and `StreamChunk`; re-export them from `srx_proto`.
  * Remove `OS_HEADROOM_MB` and `LoopbackProxyTransport` re-exports from `lib.rs`.
  * Define `RuntimeClass { SupervisedAirgap, DiscoveredBestEffort }`.
  * Define `EngineCapabilities { supports_sse: bool, supports_grammar: bool, supports_lookup: bool, max_ctx_tokens: u32 }`.
  * Define `KvResidencyStats { kv_cache_bytes: u64, kv_quant: String, slot_id: u8 }`.
  * Define `LocalInferenceRequest { model_label: String, prompt: String, max_tokens: u32, grammar: GrammarConstraint, intent: ModelIntent, cancel: CancelToken }`.
  * Define `WorkerInferReq { req_id: u64, model_label: String, prompt: String, max_tokens: u32, grammar: GrammarConstraint, intent: ModelIntent }` (serializable, no `CancelToken`).
  * Define `LeaseRevoke { grant_id: [u8; 16], grace_ms: u64 }` and `LeaseRevokeAck { grant_id: [u8; 16], released: bool }`.
  * Update `LlmTransport::stream()` to `async fn stream(&self, account: &AccountHandle, req: LlmRequest, cancel: CancelToken) -> Result<tokio::sync::mpsc::Receiver<Result<StreamChunk, LlmError>>, LlmError>` (capacity `64`).
  * Add default methods `capabilities(&self) -> Result<EngineCapabilities, LlmError>` and `kv_stats(&self) -> Result<Option<KvResidencyStats>, LlmError>`.
  * Keep `LlmError::InsufficientMemory { required_mb: u32, budget_mb: u32 }` (MiB semantics).
  * Add `UnsupportedKvQuant { quant: String }`, `ResidencyHysteresisActive { retry_after_ms: u64 }`, `PromptTooLarge { bytes: usize, cap_bytes: usize }`, and `WeightDigestMismatch { expected: String, actual: String }`.
  * Add `AuthKind { StaticApiKey, OAuth }` and `AccountLeaseGuard { handle: AccountHandle, active_counter: Arc<AtomicU32> }` (`Drop` decrements counter; expose `pub fn handle(&self) -> &AccountHandle`).
  * Update `CredentialPool::select()` to return `Result<AccountLeaseGuard, LlmError>`.
  * Export `pub mod http; pub mod router; pub mod cas; pub mod client; pub mod ipc;` in `lib.rs`.
* [crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs) (`Modify`):
  * Change `DEFAULT_SOFT_UNLOAD_MS` from `5_000` to `2_000`. Update the doc comment on line 145 (`5 s` -> `2 s`).
  * Replace `last_transition_ms: Option<u64>` with `last_transition_ns: Option<i64>`.
  * Update `VramLeaseGuard::admit_model(&mut self, req: &ModelResidencyRequest, available_mib: u32, now_ns: i64)` to subtract the `2560 MiB` (`2.5 GiB`) spike reserve from `available_mib`.
  * Widen `guard.rs:170` to accept `Q8_0` and `Q4_0` (case-insensitive). Return `UnsupportedKvQuant` on other values.
  * Scale `hysteresis_ms` by `1_000_000` when comparing `now_ns - prev`; return `ResidencyHysteresisActive { retry_after_ms: remaining_ns.div_ceil(1_000_000) }`.
  * Keep `&self` on `AirgapLlmGate::check_remote_allowed(&self, intent: ModelIntent, class: Option<RuntimeClass>) -> Result<(), LlmError>`.
  * Block `EgressTier::AirgapLocal`, `ModelIntent::LocalPrivate`, and non-`Some(RuntimeClass::SupervisedAirgap)` under `self.egress_tier == EgressTier::AirgapLocal`.
* [crates/srx-llm/src/pool.rs](../crates/srx-llm/src/pool.rs) (`Modify`):
  * Define `PoolSyncUpdate { account_id: [u8; 16], provider: String, handle_label: String, auth_kind: AuthKind, status: QuarantineState, reason_code: Option<String>, consecutive_faults: u8, retry_wall_ms: u64, weight: u32 }`. Derive `account_id = sha256(handle.0)[..16]`.
  * Define trait `PoolSyncSink: Send + Sync { fn sync_account(&self, row: PoolSyncUpdate); }` with optional setter on `StickyCredentialPool`.
  * Add `auth_kind: AuthKind` to `AccountSlot` and change `active_requests: u32` to `Arc<AtomicU32>` (update `LeastLoaded` comparison).
  * Add `add_account_with_kind`. Default `add_account` to `AuthKind::OAuth`.
  * In `select()`, call `active_counter.fetch_add(1, Ordering::SeqCst)` and return `AccountLeaseGuard`.
  * On HTTP `401` for `AuthKind::StaticApiKey`, set `QuarantineState::Quarantined { reason_code: 401 }`.
  * Invoke `PoolSyncSink` on HTTP `401`, `402`, `403`, and `429`/`529` quarantine transitions.
* [crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs) (`Modify`):
  * Delete `LoopbackProxyTransport`.
  * Keep port `8080` once in `DEFAULT_PROBE_PORTS` (disambiguate `llama-server` and `mlx-lm` over HTTP inside one probe task). Include `ollama` (`11434`), `lm-studio` (`1234`), and `vllm` (`8000`).
  * Scan both `127.0.0.1` and `[::1]` (bracketed in `Host` header) within the shared `MAX_PROBE_BUDGET_MS = 150` timeout budget.
  * Fingerprint each port over HTTP:
    * `11434`: `GET /api/tags`. Inspect `models[].name` and `remote_host`; reject `:cloud` and auto-pull tags.
    * `8080`: `GET /health` that returns `{ "status": ... }` matches `llama-server`. Otherwise, `GET /v1/models` with `data[].owned_by == "mlx-lm"` matches `mlx-lm`.
    * `1234`: `GET /v1/models` matches `lm-studio`.
    * `8000`: `GET /v1/models` matches `vllm`.
  * Replace `airgap_local_safe: bool` with `runtime_class: RuntimeClass` (`DiscoveredBestEffort`).
* `crates/srx-llm/src/client.rs` (`Create`):
  * Implement an async UDS client that connects to `srxd` `worker.sock` (`SocketPlane::Worker`) for `CMD_LLM_REGISTER`, `CMD_LEASE_*`, `CMD_LLM_POOL_SYNC`, `CMD_AUDIT_ENVELOPE`, `CMD_LLM_STATUS`, and forwarded `0x001E..=0x0021, 0x0024` commands.
* `crates/srx-llm/src/http.rs` (`Create`):
  * Define `EngineKind { LlamaServer, Ollama, MlxLm, LmStudio, Vllm, Proxy }` and `HyperLocalClient { base_url: String, uds_path: Option<PathBuf>, kind: EngineKind, active_model: Option<String>, api_key: Option<String>, slot_id: u8 }` (default `slot_id = 0`).
  * Reject non-loopback `base_url` values in `HyperLocalClient::new` with `LlmError::NonLoopbackRejected`.
  * Use `tokio::net::UnixStream` + `hyper_util::rt::TokioIo` + `hyper::client::conn::http1::handshake` when `uds_path` is `Some`.
  * Implement `LlmTransport` (`complete`, `stream`, `soft_unload`) with SSE parsing, `<= 50 ms` cancel, `GrammarConstraint` mapping (`format` for `Ollama`, `grammar`/`response_format` for OpenAI), and native token counts (`prompt_eval_count`/`eval_count` for `Ollama` `/api/chat`; `usage` for OpenAI `/v1/chat/completions`).
  * For `Ollama` `soft_unload`, send `POST /api/chat` with `{ "model": active_model, "keep_alive": 0 }`.
  * For `llama-server` `soft_unload`, send `POST /slots/{slot_id}?action=erase` (process `SIGTERM` stays in `srxd::sup`).
* `crates/srx-llm/src/router.rs` (`Create`):
  * Define `RouteDecision { Local(RuntimeClass, EngineKind), LanVpn(String), CloudProxy, Hold(String), Deny(String) }`.
  * Define `pub fn select_route(intent: ModelIntent, tier: EgressTier, has_distinct_local: bool, has_lan_endpoint: bool, profile: StandardProfile) -> RouteDecision`.
  * Define `RouterState { active_fg_cancel: Option<CancelToken> }` to cancel or erase the active foreground turn when `EditPredict` arrives.
* `crates/srx-llm/src/cas.rs` (`Create`):
  * Define `WeightSidecar { sha256: String, dev: u64, ino: u64, byte_size: u64, mtime_ns: i64 }`. Store it as `<weights>/<sha256_hex>/sidecar.json` with `serde_json` to avoid a YAML crate.
  * Store weights at `<weights>/<sha256_hex>/model.gguf` under `$XDG_DATA_HOME/sharbh/weights/` (fallback: `~/.local/share/sharbh/weights/` on Linux, `~/Library/Application Support/sharbh/weights/` on macOS, `%LOCALAPPDATA%\sharbh\weights\` on Windows).
  * Check free disk space (`rustix::fs::statvfs` on Unix; require `>= file_size_bytes + 2 GiB`) and `weight_cache_quota_gib` before ingest; return `LlmError::InsufficientMemory` on quota breach.
  * Hash with a `64 KiB` SHA-256 buffer. Write to a temporary file and call `fsync`. Rename the file into a `0700` directory with mode `0400` (`rustix::fs::openat` with `OFlags::NOFOLLOW` on Unix; `std::fs` on Windows).
  * At load time (`< 5 ms`), verify `(dev, ino, byte_size, mtime_ns)` against `sidecar.json` (on non-Unix, verify `byte_size` and `mtime_ns`). Return `WeightDigestMismatch` on mismatch or symlink.
  * Estimate memory as `file_size_bytes.saturating_mul(5).div_ceil(4) + kv_estimate`, where `kv_estimate = ctx_tokens.div_ceil(1024) * 64 MiB`.
* [crates/srx-llm/src/main.rs](../crates/srx-llm/src/main.rs) (`Modify`):
  * Update `probe` display line to print `engine.host`, `engine.port`, `engine.latency_ms`, and `engine.runtime_class`.
  * Add `serve --worker-sock <path>` mode to connect to `srxd`, register with `CMD_LLM_REGISTER`, and dispatch forwarded `0x001E..=0x0021, 0x0024` RPCs.
  * Keep plain `srx-llm status` output. Add `status --json` to query `worker.sock` (`CMD_LLM_STATUS`). When `srxd` is absent, return offline JSON `{ mode, local_infer, active_engine: null, resident_model_sha256: null, pressure_level: "Unknown", active_grants: 0 }`.
* [crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml) (`Modify`):
  * Remove `srx-llm` dependency. Add `schemars.workspace = true`. Add `tokio` features `"net"` and `"io-util"`.
* [crates/srx-agent/src/types.rs](../crates/srx-agent/src/types.rs) (`Modify`) and [crates/srx-agent/src/lib.rs](../crates/srx-agent/src/lib.rs) (`Modify`):
  * Replace `srx_llm` import with `pub use srx_proto::{AccountHandle, BlobDigest, CacheRetention, ModelIntent};` and re-export `ModelIntent` in `lib.rs`.
* `crates/srx-agent/src/contract.rs` (`Create`), `crates/srx-agent/src/ipc.rs` (`Create`), and [crates/srx-agent/src/runtime.rs](../crates/srx-agent/src/runtime.rs) (`Modify`):
  * In `contract.rs`, define `ContractError { MissingDelimiter, DuplicateDelimiter, InvalidJson(String) }`.
  * Define `pub trait SrxContract: DeserializeOwned + JsonSchema { fn json_schema_str() -> String; }` and its blanket implementation.
  * Add `pub const TOOL_ENVELOPE_DELIM: &str = "<<<SRX_TOOL_JSON>>>";` and `pub fn split_tool_envelope(raw: &str) -> Result<(&str, &str), ContractError>` to reject absent or duplicate delimiters.
  * In `ipc.rs`, resolve `worker.sock` with the same `state_dir` rule as `srxd/src/main.rs:59-67`. Implement an async `tokio::net::UnixStream` client that sends `CMD_LLM_INFER` frames with `FrameFlags::WORKER_LARGE_INLINE`.
  * In `runtime.rs`, add `pub async fn dispatch_intent(client: &AgentIpcClient, intent: ModelIntent, req: LlmInferRequest) -> Result<tokio::sync::mpsc::Receiver<Result<LlmInferChunk, AgentError>>, AgentError>`.
* [crates/srx/src/main.rs](../crates/srx/src/main.rs) (`Modify`):
  * Keep `srx` free of `srx-llm` and `tokio` dependencies (use blocking `srx_proto::UnixUdsTransport`; `serde_json` is already declared in `crates/srx/Cargo.toml`).
  * Send `0x001F..=0x0021` and `0x0024` over `client.sock`; send `0x0022` and `0x0023` over `admin.sock`.
  * Register `srx doctor --verify-local`, `srx model import <path>`, `srx route explain --intent <quick|standard|deep|verify|local-private|edit-predict> --egress <airgap-local|lan-vpn-mesh|internet-relay>`, `srx llm status --json`, `srx llm reset-quarantine (--worker <id> | --account <id>)`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.
  * `srx bench --verify-16gb` invokes `cargo xtask bench local-16gb` inside the repo and exits `1` with guidance outside it.
  * Exit codes: `0` (pass), `1` (runtime error), `2` (policy or airgap block), or `3` (memory or fit failure).

### Phase 2: Native Worker (`srx-llm-local`, Gated on Phase 1 Baseline)

**Checkpoint:**
* Run `cargo build -p srx-llm --bin srx-llm-local --features local-infer --target-dir target/local-infer`.
* Run `cargo test -p srx-llm --features local-infer --target-dir target/local-infer`.
* Run `cargo deny check --manifest-path crates/srx-llm/Cargo.toml --features local-infer`.

* [crates/srx-llm/Cargo.toml](../crates/srx-llm/Cargo.toml) (`Modify`) and [crates/srx-llm/src/lib.rs](../crates/srx-llm/src/lib.rs) (`Modify`):
  * Add `[[bin]] name = "srx-llm-local" path = "src/local.rs" required-features = ["local-infer"]`.
  * Add optional `srx-sandbox = { workspace = true, optional = true }` and `"dep:srx-sandbox"` to `local-infer` (default `srx-llm` builds exclude it).
  * Pin crates.io `mistralrs-core` and `llguidance` at Phase 2 entry (`default-features = false`, built-in tools feature off, no `hf-hub`).
  * Keep zero `local-infer` `cfg` attributes in `lib.rs` (`pub mod ipc;` is declared unconditionally).
* `crates/srx-llm/src/ipc.rs` (`Create`):
  * Frame bidirectional messages over safe inherited `stdin` (parent to worker) and `stdout` (worker to parent) pipes with `srx_proto::encode_worker_frame` and `decode_worker_frame` using `rpc_kind` `0x0026..=0x002A`.
  * Cap payloads at `MAX_WORKER_PROMPT_BYTES` (`16 MiB - 4 KiB`) and return `PromptTooLarge` above that cap.
  * Define `WorkerRequest` (`Load { model_path: String }`, `Infer { req: WorkerInferReq }`, `Cancel { req_id: u64 }`, `LeaseRevoke { revoke: LeaseRevoke }`) and `WorkerEvent` (`Chunk { req_id: u64, chunk: StreamChunk }`, `Error { req_id: u64, message: String }`, `LeaseRevokeAck { ack: LeaseRevokeAck }`, `HeadroomReport { metal_recommended_mib: u32, used_mib: u32 }`).
  * Run an async reader task so large payloads do not block `Cancel` or `LeaseRevoke`.
* `crates/srx-llm/src/local.rs` (`Create`):
  * Keep `#![forbid(unsafe_code)]`. Reclaim clean CPU `mmap` pages with `srx_sandbox::MappedWeightFile::reclaim_clean_pages` when pressure reaches `Elevated`.
  * Wrap `mistralrs-core` with split-envelope `llguidance` (`<<<SRX_TOOL_JSON>>>`).
  * Partition two priority KV slots (`Slot 0` `<= 2K`, `Slot 1` `<= 8K–14K`, `<= 50 ms` token-boundary preemption).
  * Report Metal working-set headroom over `WorkerEvent::HeadroomReport`.

### Exact Test Files and Deterministic Verification Matrix

* `crates/srx-policy/tests/airgap_egress.rs` (`Create`)
* [crates/srx-policy/tests/policy.rs](../crates/srx-policy/tests/policy.rs) (`Modify`)
* `crates/srx-sandbox/tests/proxy_receipt.rs` (`Create`)
* `crates/srx-store/tests/lease_migration.rs` (`Create`)
* [crates/srx-store/tests/store.rs](../crates/srx-store/tests/store.rs) (`Modify`)
* `crates/srxd/tests/llm_sup_dst.rs` (`Create`)
* [crates/srx-llm/tests/llm.rs](../crates/srx-llm/tests/llm.rs) (`Modify` — update 6 current call sites for `LlmTransport::stream`, `CredentialPool::select`, `AirgapLlmGate`, `runtime_class`, `LoopbackProxyTransport` removal, `available_mib` on `admit_model`, `ResidencyHysteresisActive` on line 218, and the `7B Q4` budget)
* `crates/srx-llm/tests/local_router_dst.rs` (`Create` — Phase 1D)
* `crates/srx-llm/tests/ipc_dst.rs` (`Create` — Phase 2, `#![cfg(feature = "local-infer")]`)
* `crates/srx-agent/tests/contract_dispatch.rs` (`Create`)
* `crates/srx-xtask/src/bench.rs` (`Create` — flags `--duration-secs <u64>`, `--corpus <path>` with synthetic fallback; samples swap-in from `vm_stat` on macOS and `/proc/vmstat` on Linux; writes JSON report and exits `0` on pass or `1` on breach), [crates/srx-xtask/src/lib.rs](../crates/srx-xtask/src/lib.rs) (`Modify`: add `pub mod bench;`), and `crates/srx-xtask/src/main.rs` (`Modify`: dispatch `bench local-16gb`). `Cargo.toml` excludes `srx-xtask` from the workspace root.

| ID | Test File | Test Function | Input / Scenario | Pass Assertion |
| :--- | :--- | :--- | :--- | :--- |
| `T-INF-01` | `crates/srx-llm/tests/local_router_dst.rs` | `oauth_single_flight_refresh` | 8 concurrent expired OAuth requests | Exactly 1 refresh runs; `AccountLeaseGuard` active count returns to `0` |
| `T-INF-02` | `crates/srx-llm/tests/local_router_dst.rs` | `http_402_billing_quarantine` | Provider returns HTTP `402` | Account enters `Quarantined` state; `PoolSyncSink` fires |
| `T-INF-03` | `crates/srx-llm/tests/local_router_dst.rs` | `static_key_401_and_oauth_401` | Static key and OAuth return HTTP `401` | Static key enters `Quarantined { reason_code: 401 }`; OAuth enters `AuthExpired` |
| `T-INF-04` | `crates/srx-policy/tests/airgap_egress.rs` | `inv_5a_denies_all_non_human_airgap` | `Srx::Agent`, `Srx::Worker`, `Srx::Plugin` + 5 actions + `context.declassified == true`; also `inv-5` under `InternetRelay` | Cedar denies all 15 `AirgapLocal` cases; `inv-5` requires approval |
| `T-INF-05` | `crates/srx-llm/tests/local_router_dst.rs` | `rejects_spoofed_8080_and_ollama_cloud` | Mock `:8080` non-`llama-server` and `Ollama` `/api/tags` `:cloud` entry | `:8080` rejected for `AirgapLocal`; `:cloud` tag rejected |
| `T-INF-06` | `crates/srxd/tests/llm_sup_dst.rs` | `secret_matcher_blocks_escalation` | Payload with 2 baseline secret prefixes | Escalation blocked; reports `match_count = 2` |
| `T-INF-07` | `crates/srx-sandbox/tests/proxy_receipt.rs` | `proxy_verifies_digest_and_blocks_replay` | Valid receipt, tampered body, expired TTL, replayed `receipt_id` | First passes; tamper, expiry, and replay return HTTP `403` |
| `T-INF-08` | `crates/srx-llm/tests/local_router_dst.rs` | `cas_rejects_symlink_and_modified_sidecar` | Symlinked GGUF and altered `mtime_ns` | Returns `WeightDigestMismatch` |
| `T-INF-09` | `crates/srx-store/tests/lease_migration.rs` | `v1_to_v2_single_heavy_gpu_index` | Pre-populated `v1` DB opened with `open_at`; insert `('Active','Active')`, `('Active','Revoking')` heavy GPU grants, plus `<= 120 MiB` CPU | Migration succeeds; both heavy GPU conflicts fail `UNIQUE`; CPU succeeds |
| `T-INF-10` | `crates/srxd/tests/llm_sup_dst.rs` | `soft_unload_2s_and_reap_5s` | Unresponsive worker ignores `SIGTERM` | Grace expires at `2 s`; `srxd` reaps process `<= 5 s` |
| `T-INF-11` | `crates/srxd/tests/llm_sup_dst.rs` | `quarantine_5_in_60s_fallback` | 5 crashes in 60 s with `llama-server` and valid GGUF | `WORKER_ID_LLM_LOCAL` enters quarantine; runtime falls back to `llama-server` |
| `T-INF-12` | `crates/srx-llm/tests/ipc_dst.rs` | `pipe_cancel_under_max_prompt` | `MAX_WORKER_PROMPT_BYTES` prompt + mid-stream `Cancel` | Cancel `<= 50 ms`; records whether Phase 2 needs a second channel |
| `T-INF-13` | `crates/srx-llm/tests/ipc_dst.rs` | `prompt_too_large_above_cap` | `MAX_WORKER_PROMPT_BYTES + 1` bytes | Returns `LlmError::PromptTooLarge` |
| `T-INF-14` | `crates/srx-llm/tests/local_router_dst.rs` | `lan_vpn_and_verify_hold` | `Quick` under `LanVpnMesh`; `Verify` with one resident model on a 16 GiB host | Blocks public cloud; `Verify` returns `Hold` |
| `T-INF-15` | `crates/srx-llm/tests/local_router_dst.rs` | `edit_predict_cancels_foreground` | Active `Quick` stream when `EditPredict` arrives | Foreground stream cancels `<= 50 ms` |
| `T-INF-16` | `crates/srx-agent/tests/contract_dispatch.rs` | `blanket_contract_split_envelope` | Struct that implements `DeserializeOwned + JsonSchema`; absent or duplicate delimiter | Valid case splits at `<<<SRX_TOOL_JSON>>>`; invalid returns `ContractError` |
| `T-INF-17` | `crates/srxd/tests/llm_sup_dst.rs` | `build_state_refcount_and_trace_tlv` | Two concurrent `Active` then `Idle` calls; `EXT_TAG_TRACE_CTX` frame | Poll interval stays at `50 ms` until refcount `0` (or `300 s`); trace decoded |
| `T-INF-18` | `crates/srx-llm/tests/local_router_dst.rs` | `http_sse_unload_and_vram_errors` | Mock `Ollama` SSE + `keep_alive: 0`; `llama-server` slot erase; unsupported KV quant and hysteresis | Parses native usage; returns `UnsupportedKvQuant` and `ResidencyHysteresisActive` |
| `T-INF-19` | `crates/srx-kernel/src/config.rs` unit test | `pressure_thresholds_and_toml_jcs` | Boundary `MemoryPressureSample` values (in `broker.rs` test) and repo-tighten TOML | Classifies `Nominal`/`Elevated`/`Critical`; denies `local_only -> hybrid` |
| `T-INF-20` | `crates/srx/src/main.rs` unit test | `cli_exit_codes` | Pass, runtime error, airgap block, fit failure | Returns exit codes `0`, `1`, `2`, `3` |

---

### Verification Plan

Verification follows `VerifyLane` and `Bucket D` / `Bucket N` rules in [specs/verify.md](../specs/verify.md):

* **Compilation, Crate Wall, and License Gates (`VerifyLane::Lane0` / CI, `Bucket D`):**
  * Run `cargo check --workspace` (target `< 200 ms` incremental budget; no GPU crates in default graph). Do not run `cargo check --workspace --all-features` or `cargo test --workspace --all-features`; both commands pull `local-infer` into the default `target/` directory.
  * Run `cargo tree -p srx-agent --all-features`, `cargo tree -p srx-llm`, and `cargo tree -p srx-llm --no-default-features`. Verify that no output contains `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `hf-hub`, `rusqlite`, `srx-store`, `srx-sys`, `srx-sandbox`, or `wasmtime`.
  * Run `cargo deny check licenses bans sources`.
  * Run `cargo clippy --workspace --all-targets -- -D warnings`.
  * Run `cargo xtask docs check` and `cargo xtask flow agents check`.
  * *(Phase 2 only)* Run `cargo build -p srx-llm --bin srx-llm-local --features local-infer --target-dir target/local-infer`.
  * *(Phase 2 only)* Run `cargo test -p srx-llm --features local-infer --target-dir target/local-infer`.
  * *(Phase 2 only)* Run `cargo deny check --manifest-path crates/srx-llm/Cargo.toml --features local-infer`.
* **Deterministic Unit, Property, Replay, and DST Gates (`VerifyLane::Lane0` and `VerifyLane::Lane1`, `Bucket D`):**
  * Run `cargo test -p srx-policy -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-store -p srx-kernel -p srxd -p srx-llm -p srx-agent -p srx`.
  * Run `cargo test -p srx-sandbox --features proxy`.
  * Run all 20 deterministic tests (`T-INF-01` through `T-INF-20`) listed above.
* **Hardware-in-the-Loop 16 GiB Soak and Parity Gates (`VerifyLane::Lane2` / Release CI, `Bucket N`):**
  * Run `srx bench --verify-16gb` on a 16 GiB Apple Silicon host (`>= 100 GB/s`). Run it for 30 minutes with concurrent `cargo check` and `rust-analyzer`. (`cargo xtask bench local-16gb` implements this command.)
  * Pass criteria:
    * `EditPredict` (`<= 2K` context, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s`.
    * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, decode `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
    * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (`1-minute rolling window`), `soft_unload` p95 latency `<= 2 s` (grace timeout `2 s`), `100%` reaped `<= 5 s`.
    * *(Phase 2 gate)* `srx-llm-local` must meet all criteria above. It must also reach `>= 85%` decode tok/s and `<= 105%` peak RSS compared to `llama-server` (and `mlx-lm` on Apple Silicon).
