# Local-First Hybrid LLM Inference for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Proposed (Stage 9 Implementation Readiness Resolved)
* **Date:** 2026-12-20
* **Standard:** ASD-STE100 Issue 9

---

## Overview

Sharbh currently relies on closed cloud LLM providers for default coding workflows. This design shifts Sharbh to a hybrid local-first inference architecture sized for a 16 GiB unified-memory laptop.

Fast triage (`Quick`), inline edit predictions (`EditPredict`), and private tasks (`LocalPrivate`) run locally by default. Multi-file work (`Standard`) offers a `/setup` choice between `Local-Only` and `Hybrid`. Complex planning (`Deep`) stays an explicit opt-in cloud fallback.

Phase 1 delivers a minimal baseline using open-source `Interop` runtimes (`llama-server`, `Ollama`, `mlx-lm`, and `vllm`) behind airgap, stream, and memory-lease walls. It reuses existing Sharbh components: `LlmTransport`, `GrammarValidator`, `srx-sandbox`, `srx-kernel::lease`, `srx_kernel::ResourceLeaseBroker` (hosted in `srxd`), `LinearSecretMatcher`, and `DeclassificationReceipt`.

Phase 2 builds an optional, crash-isolated `srx-llm-local` binary (`mistralrs-core` and `llguidance`) inside `crates/srx-llm` to preserve the frozen 44-crate workspace cap. It enters default use only after it passes 16 GiB parity gates compared to `llama-server` and `mlx-lm`. Typed contracts use `serde::DeserializeOwned`, `schemars::JsonSchema`, a blanket `SrxContract` trait, and `GrammarValidator` with engine grammar constraints. Sharbh does not build a custom Phase 3 agentic language.

## The Problem

Four defects block local-first inference in Sharbh today:

1. **Cloud dependence raises cost, latency, and egress risk:** Default agent loops route to remote APIs through `srx-proxy` ([adr/0006-transport.md](../adr/0006-transport.md)). High-frequency tasks add remote latency, recurring token spend, and needless source egress.
2. **Broken local transport and discovery stubs:** `LoopbackProxyTransport` ([crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs)) posts non-standard JSON, lacks SSE streaming and mid-token cancel, estimates token counts roughly (`len / 4`), and leaves `soft_unload()` empty. `LocalEndpointProbe` omits `mlx-lm` and connects over raw TCP without HTTP fingerprinting.
3. **Unenforced airgap and privacy walls:** In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` skips denial when `context.declassified` is true and covers only `Srx::Agent`, omitting `Srx::Worker`, `Srx::Plugin`, and `Srx::Action::"CallMcp"`. `LocalEndpointProbe` marks every open loopback port safe for `EgressTier::AirgapLocal`, letting SSH tunnels or ambient daemons leak code.
4. **OOM and swap-thrash risk on 16 GiB laptops:** `VramLeaseGuard` ([crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs)) subtracts a fixed reserve from 16 GiB, leaving an unrealistic 10 GiB budget. On a 16 GiB laptop, OS (`4.0–5.5 GiB`), Sharbh (`~0.5 GiB`), `rust-analyzer` (`1.0–2.0 GiB`), and `cargo check` (`1.5–3.5 GiB`) consume `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. With a `2.5 GiB` spike reserve, active-build LLM memory must stay `<= 4.5 GiB`. Also, `VramLeaseGuard` bypasses `srxd`'s `srx_kernel::ResourceLeaseBroker` ([crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs)).

## Goals

* **Local-first default routes:** Route `Quick`, `EditPredict`, and `LocalPrivate` to local engines by default. Offer `/setup` choice for `Standard` (`Local-Only` compared to `Hybrid`). Keep `Deep` cloud calls as opt-in fallback.
* **Complete airgap and fail-closed privacy:** Fix `baseline.cedar` `inv-5a` for all non-human principals and MCP calls with no `declassified` bypass. Allow only `SupervisedAirgap` workers under `EgressTier::AirgapLocal`. Block cloud egress for `ModelIntent::LocalPrivate` under every tier. Gate online escalation on `LinearSecretMatcher` block-on-match and signed `DeclassificationReceipt`.
* **16 GiB memory coexistence:** Enforce one heavy GPU model lease (`> 512 MiB`) under `srxd`. Allow CPU-only `srx-onnx` (`<= 120 MiB`) at `Nominal` pressure. Target `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (`1-minute rolling window`) over a 30-minute build soak, `soft_unload` p95 latency `<= 2 s` (grace timeout `2 s`), and `100%` reap `<= 5 s`.
* **Interactive latency and tool accuracy (16 GiB Apple Silicon, `>= 100 GB/s`):**
  * `EditPredict` (`<= 2K` context): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s` on the `3B–4B Q4` active-build default.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, decode `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
* **Minimal pure-Rust control plane and gated Phase 2 worker:** Keep `srx-llm` `< 25 MiB` RSS and `#![forbid(unsafe_code)]`. Reuse existing `LlmTransport`, `GrammarValidator`, `srx-sandbox`, and `srx-kernel::lease`. Keep the 44-crate cap with `srx-llm-local` as a feature-gated binary built in a separate target directory. Promote `srx-llm-local` only after it passes `cargo-deny` and reaches `>= 85%` tok/s, `<= 105%` peak RSS, `>= 99.5%` valid tool-call JSON, `>= 95%` semantic accuracy, and `0` OOMs compared to `llama-server` (and `mlx-lm` on Apple Silicon).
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
* `srxd` owns worker spawn, OS sandbox confinement, memory leases, and crash quarantine.
* Per-model read-only OS sandbox subpath confinement grants `WeightCasStore` access uniformly across macOS, Linux, and Windows.
* Phase 2 `srx-llm-local` starts with one full-duplex non-blocking anonymous `socketpair` (adding a second control channel only if cancel measurements exceed `50 ms`).

## Critical User Journeys (CUJs)

### CUJ 1: First-Run Local Bootstrap (Online and Airgapped Offline)

* **Given:** A developer installs Sharbh on a 16 GiB laptop with no local models. Case A is online. Case B is airgapped with a GGUF file on disk.
* **When:** The user runs `srx doctor --verify-local` (Case A) or `srx model import /path/to/model.gguf` (Case B), then sends a `Quick` prompt.
* **Then:**
  * Case A checks free RAM, reports local engines (`Ollama`, `mlx-lm`, `lm-studio`, `vllm`), or offers a SHA-256-pinned download with disk and RAM disclosure. It verifies the checksum on ingest into `WeightCasStore` and passes a smoke check.
  * Case B checks free disk and cache quota, hashes the GGUF once into `WeightCasStore` via atomic write and rename, confirms conservative 16 GiB fit, and serves the prompt offline.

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
  * If `srx-llm-local` crashes 5 times within 60 s, `srxd` quarantines its deterministic `WorkerId` via existing `srx-kernel::lease::apply_worker_crash`, records a redacted crash envelope, aborts in-flight streams cleanly, and falls back to `llama-server` only after confirming binary presence and GGUF compatibility.

---

## Technical Plan (Architecture)

### 1. Two-Plane Process Topology and Reuse

Sharbh keeps `srx-llm` as a `< 25 MiB`, `#![forbid(unsafe_code)]` router that depends only on `srx-proto` inside the workspace. `srx-agent` removes its direct Cargo dependency on `srx-llm` ([crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml)) and communicates over `srx-proto` IPC so Cargo feature unification never pulls GPU or `unsafe` crates into `srx-agent`, `srx-llm`, or `srxd`.

`srxd` remains the single control-plane authority and single database writer ([specs/kernel.md](../specs/kernel.md)). It already links `srx-policy`, `srx-sys`, `srx-kernel`, `srx-store`, and `srx-sandbox`, so `srxd` owns worker spawn/confinement, termination, 5-crash-in-60-s quarantine, secret scanning, and memory-lease arbitration. No duplicate supervisor logic lives inside `srx-llm`.

```mermaid
flowchart TD
    Agent["srx-agent (No Cargo dep on srx-llm)"] -->|"srx-proto UDS IPC"| Srxd["srxd Control Plane (Single DB Writer)"]
    Srxd --> Cedar["CedarPolicyEngine (inv-5a and inv-5)"]
    Srxd --> Secret["LinearSecretMatcher (block-on-match)"]
    Srxd --> Broker["ResourceLeaseBroker (Single Host Authority)"]
    Srxd --> Lease["srx-kernel lease quarantine (5 in 60s)"]
    Sys["srx-sys (forbid unsafe, Linux PSI)"] -->|"Safe pressure metrics"| Broker
    Sbox["srx-sandbox (facade over srx-sandbox-sys)"] -->|"macOS pressure, spawn, teardown"| Srxd
    Broker -->|"LeaseGrant / LeaseRevoke"| SrxLlm["srx-llm (under 25 MiB, forbid unsafe)"]
    SrxLlm --> Router["IntentRouter and LlmTransport"]
    SrxLlm --> Cas["WeightCasStore (0700 dir, 0400 files)"]
    subgraph Sandbox["srx-sandbox (Zero-Network Profile and Per-Model RO Subpath)"]
        SupLlama["SupervisedAirgap llama-server (Phase 1)"]
        LocalBin["srx-llm-local (Phase 2: mistralrs-core and llguidance)"]
    end
    Sbox -->|"Spawn and confine"| Sandbox
    Router -->|"Phase 1: UDS or isolated loopback"| SupLlama
    Router -->|"Phase 2: single async socketpair"| LocalBin
    Router -->|"Online only: loopback HTTP"| Disc["DiscoveredBestEffort (Ollama, mlx-lm, lm-studio, vllm)"]
    Router -->|"Deep or Approved Escalation"| Cloud["Cloud via hyper 1.x to srx-proxy (cloud-transport reserved)"]
```

This design reconciles the `< 50 MB` limit in [specs/agent.md](../specs/agent.md) and [specs/kernel.md](../specs/kernel.md) down to `< 25 MiB` for `srx-llm`, amends [adr/0006-transport.md](../adr/0006-transport.md) to cover Phase 1 `Interop` bootstrap and the reserved `cloud-transport` feature gate, and updates `specs/agent.md` to document streaming `LlmTransport::stream()`.

### 2. Security Boundaries and Routing Truth Table

#### 2.1 Complete `AirgapLocal` Policy Fix
In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` removes its `declassified` bypass, uses a `when`-clause disjunction over `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin`, and forbids `Srx::Action::"CallMcp"` alongside outbound HTTP, A2A, secret injection, and plugin install when `egressTier` is `AirgapLocal`. `inv-5-egress-require-approval` widens to the same non-human principal disjunction. Under `AirgapLocal`, `CallMcp` blocks stdio MCP servers as well; local tools execute as native Sharbh tools, and loopback `SupervisedAirgap` worker IPC never invokes `EgressHttp`. Inside `srx-llm`, `AirgapLlmGate` enforces the same block for both `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate`.

#### 2.2 Runtime Security Classes
`LocalEndpointProbe` drops raw TCP safe tagging, scans both IPv4 and IPv6 loopback, and fingerprints ports over HTTP (disambiguating `llama-server` and `mlx-lm` on `:8080`):

| Runtime Class | Engines | Transport and Isolation | Allowed in `AirgapLocal`? | Lifecycle Owner |
| :--- | :--- | :--- | :--- | :--- |
| **`SupervisedAirgap`** | `llama-server` (Phase 1), `srx-llm-local` (Phase 2) | Private UDS (when supported) or isolated loopback with ephemeral key (`llama-server`); single async `socketpair` (`srx-llm-local`); zero-network `srx-sandbox` | **Yes** (sole permitted class) | `srxd` via `srx-sandbox` and `srx-kernel::lease` |
| **`DiscoveredBestEffort`** | User `Ollama`, `mlx-lm`, `lm-studio`, `vllm` | Loopback HTTP after `< 150 ms` HTTP fingerprint and PID-to-binary check | **No** (hard-blocked) | Read-only discovery; rejects `:cloud` and auto-pull tags |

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

Phase 1 reuses `DeclassificationReceipt` unchanged (`#[serde(deny_unknown_fields)]`). The receipt binds the canonical post-redaction digest, target provider/model, and expiration TTL; existing `TaskUsdCap` bounds spend. `srx-proxy` re-verifies the raw wire body digest before egress and marks the receipt consumed. Multi-turn allowed file lists and optional turn caps stay in `srxd`'s in-memory session approval ledger keyed by `receipt_id` (cleared on daemon restart). Every subsequent turn re-runs `LinearSecretMatcher` and verifies files remain within that allowed set, triggering a delta approval card on scope expansion. Non-interactive CI fails fast with non-zero exit unless pre-authorized.

### 3. Single-Authority 16 GiB Unified-Memory Architecture

#### 3.1 `srx_kernel::ResourceLeaseBroker` and Pressure Signals
`srxd` implements `srx_kernel::ResourceLeaseBroker` over `resource_grants` ([crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs)), enforcing at most one active heavy GPU model lease (`> 512 MiB`) on `<= 16 GiB` hosts. CPU-only `srx-onnx` (`<= 120 MiB`) can co-reside at `Nominal` pressure.

Platform boundaries respect existing crate safety rules:
* `srx-sys` stays `#![forbid(unsafe_code)]` with no GPU crates, reading Linux memory pressure metrics in safe Rust.
* `srx-sandbox` exposes safe macOS available-memory and PID-to-binary helpers implemented inside existing `#![deny(unsafe_code)]` `srx-sandbox-sys` ([crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs)).
* Metal working-set headroom is reported only by Phase 2 `srx-llm-local` over IPC. `srxd` never links Metal.

`16 GiB` budget and coexistence rules:
* **Budget:** OS (`4.0–5.5 GiB`) + Sharbh (`~0.5 GiB`) + `rust-analyzer` (`1.0–2.0 GiB`) + `cargo check` (`1.5–3.5 GiB`) = `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. Reserving a `2.5 GiB` spike margin caps active-build LLM memory at **`<= 4.5 GiB`** (`<= 6.5 GiB` idle).
* **Model default:** Active-build `16 GiB` hosts default to **`3B–4B Q4`**. Larger `7B Q4` models (`~4.5–5.5 GiB`) stay idle or opt-in (`<= 6.5 GiB`).
* **Scheduling:** In Phase 1, `llama-server` cancels or erases the active foreground turn when `EditPredict` arrives. In Phase 2, `srx-llm-local` partitions the resident model into two priority KV slots (`Slot 0` `<= 2K` for `EditPredict`, `Slot 1` `<= 8K–14K` for foreground work) with `<= 50 ms` token-boundary preemption.
* **Pressure and teardown:** `OSC 133` build start raises `srxd` pressure polling speed (`500 ms` to `50 ms`) instead of mutating `CARGO_BUILD_JOBS`. Workers reclaim memory internally (purgeable cache release on macOS in Phase 2, slot erase on `llama-server`, clean page drop for Linux CPU `mmap`). Graceful `soft_unload` uses a `2 s` grace timeout so unload plus forced termination and reap finish inside `5 s`.

#### 3.2 Conservative Phase 1 Sizing and `WeightCasStore`
* **Phase 1 sizing:** Phase 1 sizes models conservatively using `file_size_bytes * 1.25 + kv_estimate`, reserving `2.5 GiB` spike margin. No custom GGUF/safetensors header parser, `llmfit` dossier, or calibration cache is built until Phase 1 benchmarks demonstrate a sizing miss.
* **`WeightCasStore`:** `srx model import` checks free disk space and cache quota, verifies SHA-256 once on ingest, and writes atomically into an operator-owned read-only directory. Each `SupervisedAirgap` worker's OS sandbox grants read-only access solely to its assigned model directory, verified at spawn and load time (`< 5 ms` metadata check against the ingest sidecar, raising `WeightDigestMismatch` on mismatch). Unix `SCM_RIGHTS` FD passing is deferred.

### 4. Unified Transport, Worker IPC, and Cloud Fallback

* **One `LlmTransport` trait:** Sharbh updates the existing `LlmTransport` trait ([crates/srx-llm/src/types.rs](../crates/srx-llm/src/types.rs)) so `stream()` returns an incremental `mpsc` receiver of `Result<StreamChunk, LlmError>`, delivering final `LlmUsage` on the terminal chunk, with default methods for engine capabilities and KV stats. Sharbh does not create a parallel `LocalInferenceBackend` trait or `StreamEvent` enum.
* **Single HTTP stack:** `srx-llm` does not currently link `opencode-ai`. Phase 1 uses `HyperLocalClient` (`hyper 1.x`) for all local engines (`llama-server`, `Ollama`, `mlx-lm`, `lm-studio`, `vllm`) and loopback `srx-proxy` cloud calls, with true SSE streaming, `<= 50 ms` cancellation, native token counts, and real `soft_unload`. `Cargo.toml` reserves an empty `cloud-transport = []` feature gate for optional future `opencode-ai` linkage.
* **Phase 2 worker IPC:** `srx-llm` communicates with `srx-llm-local` over one full-duplex, non-blocking anonymous `socketpair` (`<= 16 MiB` frames, failing with `PromptTooLarge` above cap) with an async reader task inside the worker. A second priority control `socketpair` is added only if benchmarks prove head-of-line blocking exceeds `50 ms`.
* **Single-writer persistence:** `srx-llm` never links `srx-store` or `rusqlite`. It delegates credential pool quarantine sync and audit envelopes to `srxd` via RPC. Static API key `401` errors transition to `quarantined` (distinct from OAuth `auth_expired`).
* **Minimal shared protocol:** Worker-internal DTOs stay private to `srx-llm`. `srx-proto` receives only shared identity types (`AccountHandle`, `BlobDigest`, `CacheRetention`, `ModelIntent`, `TraceId`, `SpanId`) and RPC kind IDs. Pre-release `N-1` skew shims and config migration/restore CLIs defer to `v0.1.0` GA.
* **Daemon status command:** `srx-llm` exposes an internal `status --json` command invoked by the operator CLI `srx llm status --json`.

### 5. Contracts, Grammars, and Workflows (No Bespoke DSL)

* **Reuse existing `GrammarValidator`:** `crates/srx-llm/src/guard.rs` already validates `GrammarConstraint` payloads via `serde_json`. Sharbh pairs `serde::DeserializeOwned` + `schemars::JsonSchema` + a blanket `SrxContract` trait (inside `srx-agent`, with no proc-macro crate) with engine-native GBNF (`llama-server`) or `llguidance` (`srx-llm-local`). Decoding stays split-envelope: a capped reasoning prefix precedes the constrained tool-call payload delimiter, and `AgentPolicyGate` stays outside decoding.
* **Defer custom repair:** Writing a custom `SAP` JSON repair parser and flipping `design/baml/README.md` to `Supersede` are deferred until Phase 1 measurements show `GrammarValidator` plus engine grammars miss `>= 99.5%` valid tool-call JSON.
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
* **Cons:** Duplicates existing `GrammarValidator`, `llama-server --lookup`, simple `file_size * 1.25 + kv_estimate` sizing, and per-model read-only sandbox paths before Phase 1 shows any shortfall.
* **Disposition:** Deferred to Phase 2 conditional on Phase 1 benchmark gaps.

### Alternative G: Linking `llama.cpp` via C++ FFI (`llama-cpp-2`)
* **Pros:** Avoids loopback HTTP framing overhead.
* **Cons:** Breaks `#![forbid(unsafe_code)]`, pulls C++/GPU toolchains into Rust builds, and lets C++ faults abort `srx-llm` ([design/llama-cpp/README.md](./llama-cpp/README.md)).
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
| `file_size * 1.25 + kv_estimate` underestimates MoE/scratchpad RAM | OOM or swap spike on unusual architectures | Reserve `2.5 GiB` spike margin; keep `8K` initial cap; trigger `HeaderFitPredictor` only if Phase 1 hits sizing misses |
| Grammar masking latency or `< 99.5%` valid tool-call JSON | Higher TTFT or rejected tool calls | Track `grammar_mask_ms` and `GrammarRejected` in `compute_receipts.ext_jcs`; trigger `sap.rs` only if Phase 1 misses `99.5%` |
| Prompt injection against `3B–4B` local models | Unauthorized tool calls or exfiltration attempts | Keep `AgentPolicyGate`, `Cedar`, and `HashAnchoredEdit` outside decoding; deny `CallMcp` and egress under `AirgapLocal` |
| `WeightCasStore` disk exhaustion offline | Failed imports or low host disk space | Check free disk and quota before ingest; write atomically; fail closed without deleting active weights |
| Single `socketpair` head-of-line blocking on `16 MiB` prompt | Cancel latency exceeds `50 ms` | Run async reader loop in `srx-llm-local`; measure in `V-LLM-12` and add second control `socketpair` only if needed |
| `LinearSecretMatcher` 18-prefix baseline misses secrets | Secret leakage on approved online escalation | Block escalation on any match; document gap and track pre-GA expansion of linear patterns and category labels |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) forbids outbound HTTP, A2A, MCP, secret injection, and plugin install for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` under `EgressTier::AirgapLocal`, ignoring `context.declassified`.
  * `ModelIntent::LocalPrivate` blocks cloud escalation under every `EgressTier`.
  * `srx-llm` stays `#![forbid(unsafe_code)]`, calls `.no_auth()` on remote transports, and never reads provider secrets via `.from_env()`.
  * `SupervisedAirgap` workers run inside zero-network `srx-sandbox` profiles with per-model read-only directory confinement.
  * CI verifies no `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `hf-hub`, `rusqlite`, `srx-store`, `srx-sys`, `srx-sandbox`, or `wasmtime` in default `srx-agent` and `srx-llm` dependency graphs.
  * `LinearSecretMatcher` runs in `srxd` and blocks escalation on match; telemetry excludes raw prompt text.
* **Performance and Latency (16 GiB Apple Silicon, `>= 100 GB/s`, concurrent `cargo check` + `rust-analyzer`):**
  * `srx-llm` stays `< 25 MiB` idle RSS; `srxd` stays `< 50 MiB` idle RSS.
  * `WeightCasStore` load-time metadata check completes in `< 5 ms`.
  * `EditPredict` (`<= 2K` context, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s`.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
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
* [`mistral.rs` Dossier](./mistral-rs/README.md) | [`llama.cpp` Dossier](./llama-cpp/README.md) | [`Ollama` Dossier](./ollama/README.md) | [`BAML` Dossier](./baml/README.md)

## Future Improvements

* **Conditional Phase 2 enhancements (triggered only by Phase 1 benchmarks):**
  * `HeaderFitPredictor` (`fit.rs`), `design/llmfit/README.md`, and `$XDG_CACHE_HOME/sharbh/llm-calibration.json` (`serde_json`, no YAML crate) if `file_size * 1.25 + kv_estimate` misses headroom bounds.
  * Minimal `sap.rs` and `design/baml/README.md` flip to `Supersede` if `GrammarValidator` + engine grammars miss `>= 99.5%` valid tool-call JSON.
  * `BufferNgramDrafter` (or dedicated AST hint IPC from `srx-editor`) if `llama-server --lookup` misses `<= 250 ms` `EditPredict` TTFT.
  * Second priority control `socketpair` if single-`socketpair` cancel latency exceeds `50 ms` under `16 MiB` prompt load.
  * Unix `SCM_RIGHTS` single-file GGUF FD fast path if subpath confinement shows measurable overhead.
* **Platform and security extensions:**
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
  * Set the `srx-llm` memory limit to `< 25 MiB` with `#![forbid(unsafe_code)]`.
  * Document the `LlmTransport::stream()` update and reserve an empty `cloud-transport = []` feature gate.
  * Add a Phase 1 `Interop` bootstrap clause.
* [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`Modify`):
  * Remove references to cut `psychoscript`.
* `adr/0009-local-inference.md` (`Create`) and [adr/README.md](../adr/README.md) (`Modify`):
  * Record local-first routing, `srxd`-owned supervision, `srx_kernel::ResourceLeaseBroker` hosted in `srxd`, and the `3B–4B Q4` baseline.
  * Record Phase 2 deferral and rejection of a Phase 3 DSL.
  * Register `ADR-0009` in `adr/README.md`.
* [specs/agent.md](../specs/agent.md) (`Modify`):
  * Change `< 50 MB` to `< 25 MiB`.
  * Document `LlmTransport::stream()`, `ModelIntent::EditPredict`, `CloudEscalationCard`, and `schema_version = 1` `[llm]` keys.
* [specs/kernel.md](../specs/kernel.md) (`Modify`):
  * Change `< 50 MB` to `< 25 MiB`.
  * Document RPC commands `0x0017..=0x001D`.
* [specs/proto.md](../specs/proto.md) (`Modify`):
  * Document `srx_proto::llm` exports, `TraceId([u8; 16])`, `SpanId([u8; 8])`, `EXT_TAG_TRACE_CTX`, and `rpc_kind` `0x0017..=0x001D`.
* [features/freeze.md](../features/freeze.md) (`Modify`):
  * Note that the `srx-llm-local` binary target preserves the 44-crate cap.
* [crates/srx-policy/policies/baseline.cedar](../crates/srx-policy/policies/baseline.cedar) (`Modify`):
  * In `inv-5a-airgap-forbid-egress`, replace `principal is Srx::Agent` with `principal`.
  * Add `when { (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) && context.axes.egressTier == "AirgapLocal" }`.
  * Remove `&& !context.declassified`.
  * Add `Srx::Action::"CallMcp"` alongside `Srx::Action::"EgressHttp"`, `Srx::Action::"CallA2a"`, `Srx::Action::"InjectSecret"`, and `Srx::Action::"InstallPlugin"`.
  * Widen `inv-5-egress-require-approval` to the same `Agent | Worker | Plugin` `when` disjunction.
  * Block stdio MCP under `EgressTier::AirgapLocal`; native Sharbh tools stay enabled, and worker IPC skips `EgressHttp`.
* `crates/srx-policy/tests/airgap_egress.rs` (`Create`):
  * Assert `EgressTier::AirgapLocal` denies all five actions for `Agent`, `Worker`, and `Plugin` when `context.declassified == true`.
  * Assert `inv-5` requires approval for `Worker` and `Plugin` under `EgressTier::InternetRelay`.
* [Cargo.toml](../Cargo.toml) (`Modify`) and [deny.toml](../deny.toml) (`Modify` if needed):
  * Add `hyper = { version = "1.6", default-features = false, features = ["client", "http1"] }`.
  * Add `hyper-util = { version = "0.1", default-features = false, features = ["client", "client-legacy", "http1", "tokio"] }`.
  * Add `http-body-util = "0.1"`.
  * Add `schemars = { version = "0.8", default-features = false, features = ["derive"] }`.
  * Defer crates.io `mistralrs-core` and `llguidance` version pins to Phase 2 entry (`allow-git = []`).

### Phase 1B: Protocol, Platform Leaves, Sandbox, Proxy, and Store

**Checkpoint:** Run `cargo test -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-sandbox --features proxy -p srx-store`.

* [crates/srx-proto/src/version.rs](../crates/srx-proto/src/version.rs) (`Modify`):
  * Document the existing `srxd` reservation `0x0010..=0x0016` in `rpc_kind` comments.
  * Add constants `CMD_LEASE_REQUEST = 0x0017`, `CMD_LEASE_RELEASE = 0x0018`, `CMD_LEASE_STATUS = 0x0019`, `CMD_PRESSURE_UPDATE = 0x001A`, `CMD_LLM_POOL_SYNC = 0x001B`, `CMD_AUDIT_ENVELOPE = 0x001C`, and `CMD_BUILD_STATE = 0x001D`.
  * Add `pub const EXT_TAG_TRACE_CTX: u16 = 0x0001;`.
  * Reuse existing `MAX_FRAME_BYTES` (`16 * 1024 * 1024`).
* [crates/srx-proto/src/ids.rs](../crates/srx-proto/src/ids.rs) (`Modify`):
  * Add `TraceId(pub [u8; 16])` and `SpanId(pub [u8; 8])` with `Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize`.
  * Keep `srx_proto::LeaseId([u8; 16])` distinct from `srx_kernel::LeaseId(Uuid)`.
  * Reuse existing `Sha256Digest`.
* `crates/srx-proto/src/llm.rs` (`Create`) and [crates/srx-proto/src/lib.rs](../crates/srx-proto/src/lib.rs) (`Modify`):
  * Move `#![no_std]`-compatible `AccountHandle`, `BlobDigest`, `CacheRetention`, and `ModelIntent` (`#[repr(u8)]`: `Quick = 0`, `Standard = 1`, `Deep = 2`, `Verify = 3`, `LocalPrivate = 4`, `EditPredict = 5`) into `llm.rs`.
  * Keep worker-internal DTOs inside `srx-llm`.
  * Export `pub mod llm; pub use llm::*;` in `crates/srx-proto/src/lib.rs`.
* `crates/srx-sys/src/memory.rs` (`Create`) and [crates/srx-sys/src/lib.rs](../crates/srx-sys/src/lib.rs) (`Modify`):
  * Keep `#![forbid(unsafe_code)]` with no GPU crates.
  * Define `MemoryPressureSample { available_bytes: u64, total_bytes: u64, psi_some_avg10_bps: u16, cgroup_current_bytes: Option<u64> }`.
  * Define `MemoryPressureProbe::sample(&self) -> Result<MemoryPressureSample, SysError>`.
  * On Linux, read cgroup v2 `memory.current`/`memory.max` when bounded, else `/proc/meminfo` `MemAvailable`, plus `/proc/pressure/memory`.
  * Classify `Critical` if `available_bytes < 1_536 MiB` or `psi_some_avg10_bps >= 2_500`.
  * Classify `Elevated` if `available_bytes < 3_072 MiB` or `psi_some_avg10_bps >= 500`, else `Nominal`.
  * Reuse existing `LoopbackPortScanner` in `crates/srx-sys/src/platform.rs`.
* `crates/srx-sandbox-sys/Cargo.toml` (`Modify`), `crates/srx-sandbox-sys/src/memory.rs` (`Create`), `crates/srx-sandbox-sys/src/sbpl.rs` (`Modify`), `crates/srx-sandbox-sys/src/process.rs` (`Modify`), and [crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs) (`Modify`):
  * Keep `#![deny(unsafe_code)]`.
  * In `memory.rs`, add macOS `os_proc_available_memory` and `proc_pidpath` (`libproc`) wrappers and `reclaim_clean_pages(ptr, len)`.
  * Map `reclaim_clean_pages` to `MADV_FREE_REUSABLE` on macOS and `MADV_DONTNEED` on Linux; reuse `probe::has_cgroup_v2`.
  * Add `allow_loopback_bind: bool`, `allow_unix_socket_dir: Option<String>`, and `extra_fds: Vec<i32>` (Unix) to `SbplConfig` and `JailPlan`.
  * In `sbpl.rs`, emit `(allow network-bind (local tcp "localhost:*"))` and `(allow network-inbound (local tcp "localhost:*"))` when `allow_loopback_bind` is true.
  * In `sbpl.rs`, emit `(allow network* (local unix))` and `(allow file-write* (subpath socket_dir))` when `allow_unix_socket_dir` is set.
  * In `process.rs`, add Linux `AccessNet::BindTcp`, call `apply_linux_jail_in_current_process` in `pre_exec` under feature `jail`, and preserve `extra_fds` across `exec`.
* [crates/srx-sandbox/src/lib.rs](../crates/srx-sandbox/src/lib.rs) (`Modify`) and `crates/srx-sandbox/src/provider.rs` (`Modify`):
  * Re-export `spawn_confined_process`, `terminate_process_group`, `ChildProcessHandle`, `JailPlan`, `reclaim_clean_pages`, and macOS memory/PID wrappers from `lib.rs`.
  * Add `terminate_tree_with_grace(handle, grace: Duration)` in `provider.rs` (use `2 s` grace for LLM workers).
* `crates/srx-sandbox/src/proxy_server.rs` (`Modify`) and `crates/srx-sandbox/src/bin/srx_proxy.rs` (`Modify`):
  * Add `verify_declassification_receipt(headers, body_bytes, pubkey, consumed_store, now_ns)`.
  * Read base64url JCS `DeclassificationReceipt` from `X-Srx-Declassification-Receipt` and strip the header before upstream dispatch.
  * Verify Ed25519 signature, check `now_ns <= expires_ns`, match `destination_scope`, and check `BLAKE3` (`ContentDigest`) of the raw wire body against `source_digest`.
  * Record `receipt_id` in `Mutex<BTreeMap<Uuid, i64>>`, evict expired IDs, and return HTTP `403` (`SandboxError::PolicyDenied`) on mismatch or replay.
  * Update `srx_proxy.rs` to bind `127.0.0.1:0` using `hyper 1.x` `current_thread` runtime and accept `--receipt-pubkey-hex`.
* [crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs) (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), and `crates/srx-store/src/audit_db.rs` (`Modify`):
  * Bump `KERNEL_V1_USER_VERSION` to `KERNEL_SCHEMA_VERSION = 2`.
  * In `kernel_db.rs`, run fresh `KERNEL_V2_DDL` on `user_version == 0`, transactional `v1 -> v2` `ALTER TABLE` migration on `user_version == 1`, and return an error on `user_version > 2`.
  * Add to `resource_grants`: `pid INTEGER NULL CHECK (pid IS NULL OR pid > 0)`, `state TEXT NOT NULL DEFAULT 'Active' CHECK (state IN ('Active','Revoking','Released'))`, and `single_gpu_cap INTEGER NOT NULL DEFAULT 1 CHECK (single_gpu_cap IN (0, 1))`.
  * Add partial index: `CREATE UNIQUE INDEX idx_resource_grants_single_heavy_gpu ON resource_grants(state) WHERE single_gpu_cap = 1 AND gpu_vram_bytes > 536870912 AND state IN ('Active','Revoking');` (`> 16 GiB` hosts set `single_gpu_cap = 0`).
  * Add to `llm_accounts`: `reason_code TEXT NULL`, `consecutive_faults INTEGER NOT NULL DEFAULT 0 CHECK (consecutive_faults >= 0)`, `retry_wall_ms INTEGER NOT NULL DEFAULT 0 CHECK (retry_wall_ms >= 0)`, and `weight INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1)` (weighted selection factor).
  * Keep the 5-value `breaker_events.kind` `CHECK` constraint unchanged.
  * Implement `srx_kernel::ResourceLeaseBroker` (including `list_active_grants`) on `KernelStore`.
  * In `audit_db.rs`, add `append_route_decision` (`AuditCategory::PolicyDecision`) and `append_worker_crash` (`AuditCategory::WorkerHealth`) into `audit_events` using `to_jcs()`.
  * Store `ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s`, `kv_cache_bytes`, `kv_quant`, `slot_id`, and `grammar_mask_ms` in `compute_receipts.ext_jcs`.

### Phase 1C: Kernel Broker, Config, and `srxd` Daemon Supervision

**Checkpoint:** Run `cargo test -p srx-kernel -p srxd`.

* [crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs) (`Modify`):
  * Add `pub pid: Option<u32>` and `pub single_gpu_cap: bool` to `ResourceRequest`.
  * Add `pub pid: Option<u32>` and `pub state: LeaseState` (`Active | Revoking | Released`) to `ResourceGrant`.
  * Add `fn list_active_grants(&self, now_ns: i64) -> Result<Vec<ResourceGrant>, KernelError>` to `ResourceLeaseBroker`.
* [crates/srx-kernel/src/config.rs](../crates/srx-kernel/src/config.rs) (`Modify`):
  * Keep `ConfigResolver::resolve()` unchanged.
  * Add `LlmConfig { schema_version: u32, engine: LlmEngineMode, standard_profile: StandardProfile, weight_cache_quota_gib: u32 }`.
  * Define `LlmEngineMode` (`Interop | LocalInfer`), `StandardProfile` (`LocalOnly | Hybrid`), and defaults (`1`, `Interop`, `LocalOnly`, `16`).
  * Add `ConfigResolver::resolve_llm(...) -> Result<LlmConfig, KernelError>` and reject `schema_version != 1`.
  * Under `repo_tighten_only == true`, deny `LocalOnly -> Hybrid`, larger `weight_cache_quota_gib`, or `engine` changes.
  * Parse JSON keys (`schema_version`, `llm.engine`, `llm.standard_profile`, `llm.weight_cache_quota_gib`) and add a `toml_to_jcs` converter for `.srx/config.toml`.
* `crates/srxd/src/sup.rs` (`Create`):
  * Define deterministic 16-byte `WorkerId` constants `WORKER_ID_LLM_LOCAL` and `WORKER_ID_LLAMA_SERVER`.
  * Expose `SupHandle` (`mpsc::Sender<SupCmd>`) for non-blocking dispatch from synchronous `DaemonRuntime::handle_rpc`.
  * On `CMD_SHUTDOWN`, drain workers with `2 s` grace timeout and `5 s` total reap deadline.
  * Spawn workers with `srx_sandbox::spawn_confined_process` and stop workers with `srx_sandbox::terminate_process_group`.
  * Record crashes via `srx_kernel::lease::apply_worker_crash` (5 crashes in 60 s) keyed to the deterministic `WorkerId`.
  * Check `llama-server` binary presence and `b"GGUF"` 4-byte magic plus `.gguf` suffix before fallback.
  * Run `llama-server --help` to detect `AF_UNIX` support; bind inside a `0700` directory with `umask(0o177)`.
  * If `AF_UNIX` is unavailable, bind `127.0.0.1:0` with a 256-bit `--api-key-file`.
  * Run `LinearSecretMatcher` in `srxd`.
  * Store `allowed_file_paths` and optional `max_turns` in an in-memory TTL-bounded `Mutex<BTreeMap<Uuid, ApprovalSession>>` (cleared on restart).
  * Batch `EditPredict` telemetry in memory (`5 s` or `50` events).
  * Raise pressure polling from `500 ms` to `50 ms` on `CMD_BUILD_STATE` `Active`; revert on `Idle` or `300 s` timeout.
* [crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs) (`Modify`):
  * Own `SupHandle` inside `DaemonRuntime`.
  * Decode `EXT_TAG_TRACE_CTX` (`0x0001`) from `RpcEnvelope.ext_bytes`.
  * Register RPC handlers for `0x0017..=0x001D` using the table below (all structs carry `#[serde(deny_unknown_fields)]`):

| RPC Kind | ID | `SocketPlane` ACL | Request Body | Response Body |
| :--- | :--- | :--- | :--- | :--- |
| `CMD_LEASE_REQUEST` | `0x0017` | `Worker`, `Admin` | `ResourceRequest` | `Option<ResourceGrant>` |
| `CMD_LEASE_RELEASE` | `0x0018` | `Worker`, `Admin` | `{ grant_id: Uuid }` | `{ released: bool }` |
| `CMD_LEASE_STATUS` | `0x0019` | `Client`, `Worker`, `Admin` | `{}` | `{ grants: Vec<ResourceGrant>, pressure: PressureLevel }` |
| `CMD_PRESSURE_UPDATE` | `0x001A` | `Worker`, `Admin` | `MemoryPressureSample` | `{ level: PressureLevel, revoke: Vec<WorkerId> }` |
| `CMD_LLM_POOL_SYNC` | `0x001B` | `Worker`, `Admin` | `{ account_id: [u8; 16], status: String, reason_code: Option<String>, consecutive_faults: u8, retry_wall_ms: u64 }` | `{ ok: bool }` |
| `CMD_AUDIT_ENVELOPE` | `0x001C` | `Worker`, `Admin` | `{ category: String, payload_jcs: String }` | `{ seq: u64 }` |
| `CMD_BUILD_STATE` | `0x001D` | `Client`, `Worker` | `{ state: String }` (`"Active"` / `"Idle"`) | `{ poll_interval_ms: u64 }` |

### Phase 1D: `srx-llm`, `srx-agent` Decoupling, and `srx` CLI

**Checkpoint:** Run `cargo check --workspace` and `cargo test -p srx-llm -p srx-agent -p srx`.

* [crates/srx-llm/Cargo.toml](../crates/srx-llm/Cargo.toml) (`Modify`):
  * Limit workspace dependencies to `srx-proto` (no `srx-store`, `rusqlite`, `srx-sys`, `srx-sandbox`, or `tree-sitter`).
  * Add `hyper`, `hyper-util`, and `http-body-util`.
  * Reserve empty `cloud-transport = []` feature gate.
* [crates/srx-llm/src/types.rs](../crates/srx-llm/src/types.rs) (`Modify`) and `crates/srx-llm/src/lib.rs` (`Modify`):
  * Delete local `AccountHandle`, `BlobDigest`, `CacheRetention`, and `ModelIntent` definitions; re-export them from `srx_proto`.
  * Add `pub usage: Option<LlmUsage>` to `StreamChunk`.
  * Update `LlmTransport::stream()` to return `Result<mpsc::Receiver<Result<StreamChunk, LlmError>>, LlmError>` (channel capacity `64`).
  * Add default methods `capabilities(&self) -> Result<EngineCapabilities, LlmError>` and `kv_stats(&self) -> Result<Option<KvResidencyStats>, LlmError>`.
  * Keep `LlmError::InsufficientMemory { required_mb: u32, budget_mb: u32 }` (MiB semantics).
  * Add `UnsupportedKvQuant { quant: String }`, `ResidencyHysteresisActive { retry_after_ms: u64 }`, `PromptTooLarge { bytes: usize, cap_bytes: usize }`, and `WeightDigestMismatch { expected: String, actual: String }`.
  * Add `AuthKind { StaticApiKey, OAuth }` and `AccountLeaseGuard` (`Arc<AtomicU32>` decremented on `Drop`).
  * Update `CredentialPool::select()` to return `Result<AccountLeaseGuard, LlmError>`.
  * Keep `LocalInferenceRequest`, `LeaseRevoke`, `LeaseRevokeAck`, and `RuntimeClass` in `types.rs`; export `http`, `router`, and `cas` in `lib.rs`.
* [crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs) (`Modify`):
  * Change `DEFAULT_SOFT_UNLOAD_MS` from `5_000` to `2_000`; update doc comments on lines 8 and 145.
  * Replace fixed `OS_HEADROOM_MB = 6_144` with dynamic `available_mib` from `srxd` minus `2_560 MiB`.
  * Return `UnsupportedKvQuant` and `ResidencyHysteresisActive` at the KV-quant and hysteresis checks (instead of `InsufficientMemory`).
  * Extend `AirgapLlmGate::check_remote_allowed(tier, intent, class)` to block `EgressTier::AirgapLocal`, `ModelIntent::LocalPrivate`, and non-`SupervisedAirgap` under `AirgapLocal`.
* [crates/srx-llm/src/pool.rs](../crates/srx-llm/src/pool.rs) (`Modify`):
  * Add `auth_kind: AuthKind` to `AccountSlot` and add `add_account_with_kind` (defaulting `add_account` to `AuthKind::OAuth`).
  * Return `AccountLeaseGuard` from `select()`.
  * Transition static API key HTTP `401` to `QuarantineState::Quarantined` and sync state via `CMD_LLM_POOL_SYNC`.
* [crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs) (`Modify`):
  * Delete `LoopbackProxyTransport`.
  * Add `mlx-lm` (`8080`) alongside `ollama`, `llama-server`, `lm-studio`, and `vllm`.
  * Scan both `127.0.0.1` and `::1`.
  * Disambiguate port `8080`: `GET /health` returning `{ "status": ... }` matches `llama-server`; `GET /v1/models` with `owned_by == "mlx-lm"` matches `mlx-lm`.
  * Reject `Ollama` `:cloud` and auto-pull tags.
  * Replace `airgap_local_safe: bool` with `runtime_class: RuntimeClass` (`DiscoveredBestEffort`).
* `crates/srx-llm/src/http.rs` (`Create`):
  * Implement `HyperLocalClient` on `hyper 1.x` with SSE streaming, `<= 50 ms` cancel, and native token counts.
  * For `Ollama` `soft_unload`, send `keep_alive: 0`.
  * For `llama-server` `soft_unload`, call `POST /slots/{id}?action=erase` then send `SIGTERM`.
  * Support `llama-server --lookup` flags for `EditPredict`.
* `crates/srx-llm/src/router.rs` (`Create`):
  * Implement the Section 2.3 routing table.
  * Cancel or erase the active foreground turn when `EditPredict` arrives.
* `crates/srx-llm/src/cas.rs` (`Create`):
  * Store verified weights under `$XDG_DATA_HOME/sharbh/weights/` with `sidecar.json`.
  * Preflight free disk (`>= file_size + 2 GiB`) and `weight_cache_quota_gib`.
  * Hash with a `64 KiB` SHA-256 streaming buffer; write atomically via temp file, `fsync`, and rename into `0700` directory / `0400` files (`O_NOFOLLOW`).
  * At load time (`< 5 ms`), verify `(dev, ino, byte_size, mtime_ns)` against `sidecar.json`.
  * Estimate memory as `file_size * 1.25 + kv_estimate`, where `kv_estimate = (ctx_tokens / 1024) * 64 MiB`.
* `crates/srx-llm/src/main.rs` (`Modify`):
  * Implement internal daemon `status --json` (invoked by `srx llm status --json`) returning `{ mode, local_infer, active_engine, resident_model_sha256, pressure_level, active_grants }`.
* [crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml) (`Modify`):
  * Remove `srx-llm` dependency and add `schemars`.
* [crates/srx-agent/src/types.rs](../crates/srx-agent/src/types.rs) (`Modify`), `crates/srx-agent/src/lib.rs` (`Modify`), `crates/srx-agent/src/cas.rs` (`Modify`), and `crates/srx-agent/src/prompt.rs` (`Modify`):
  * Replace `srx_llm` imports with `srx_proto::{AccountHandle, BlobDigest, CacheRetention, ModelIntent}`.
* `crates/srx-agent/src/contract.rs` (`Create`), `crates/srx-agent/src/ipc.rs` (`Create`), and `crates/srx-agent/src/runtime.rs` (`Modify`):
  * In `contract.rs`, define `pub trait SrxContract: DeserializeOwned + JsonSchema { fn json_schema_str() -> String; }` and delimiter `<<<SRX_TOOL_JSON>>>`.
  * In `ipc.rs`, implement the `srx-proto` UDS client to `srxd`.
  * In `runtime.rs`, dispatch all six `ModelIntent` variants over `srx-proto`.
* `crates/srx/Cargo.toml` (`Modify`) and [crates/srx/src/main.rs](../crates/srx/src/main.rs) (`Modify`):
  * Keep `srx` free of `srx-llm` linkage; communicate with `srxd` over `srx-proto` UDS IPC.
  * Register `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb` (delegating to `cargo xtask bench local-16gb`).
  * Return exit code `0` (pass), `2` (policy or airgap block), `3` (memory or fit failure), or `1` (runtime error).

### Phase 2: Native Worker (`srx-llm-local`, Gated on Phase 1 Baseline)

* [crates/srx-llm/Cargo.toml](../crates/srx-llm/Cargo.toml) (`Modify`) and `crates/srx-llm/src/lib.rs` (`Modify`):
  * Add `[[bin]] name = "srx-llm-local" path = "src/local.rs" required-features = ["local-infer"]`.
  * Keep zero `local-infer` `cfg` attributes in `lib.rs`.
  * Pin crates.io `mistralrs-core` and `llguidance` at Phase 2 entry (`default-features = false`, built-in tools feature off, no `hf-hub`).
* `crates/srx-llm/src/ipc.rs` (`Create`):
  * Open one full-duplex non-blocking Unix `socketpair` via safe `std::os::unix::net::UnixStream::pair()` passed in `SRX_LLM_IPC_FD`.
  * Encode frames with `srx_proto::encode_frame` capped at `srx_proto::MAX_FRAME_BYTES` (`16 MiB`); emit `PromptTooLarge` above cap.
  * Define `WorkerMsg` variants: `Infer`, `Cancel`, `LeaseRevoke`, and `HeadroomReport`.
  * Run an async reader task so `Cancel` and `LeaseRevoke` execute immediately.
* `crates/srx-llm/src/local.rs` (`Create`):
  * Keep `#![forbid(unsafe_code)]`; delegate CPU `mmap` page reclaim to `srx_sandbox::reclaim_clean_pages` when needed.
  * Wrap `mistralrs-core` with split-envelope `llguidance` (`<<<SRX_TOOL_JSON>>>`).
  * Partition dual priority KV slots (`Slot 0` `<= 2K`, `Slot 1` `<= 8K–14K`, `<= 50 ms` token-boundary preemption).
  * Report Metal working-set headroom over `WorkerMsg::HeadroomReport`.

### Exact Test Files and Deterministic Verification Matrix

* `crates/srx-policy/tests/airgap_egress.rs` (`Create`)
* `crates/srx-sandbox/tests/proxy_receipt.rs` (`Create`)
* `crates/srx-store/tests/lease_migration.rs` (`Create`)
* `crates/srxd/tests/llm_sup_dst.rs` (`Create`)
* `crates/srx-llm/tests/local_router_dst.rs` (`Create`)
* `crates/srx-agent/tests/contract_dispatch.rs` (`Create`)
* `crates/srx-xtask/src/bench.rs` (`Create`) and `crates/srx-xtask/src/main.rs` (`Modify`) — note `srx-xtask` is excluded from the workspace root at [Cargo.toml](../Cargo.toml).

| ID | Test File | Test Function | Input / Scenario | Pass Assertion |
| :--- | :--- | :--- | :--- | :--- |
| `V-LLM-01` | `crates/srx-llm/tests/local_router_dst.rs` | `oauth_single_flight_refresh` | 8 concurrent expired OAuth requests | Exactly 1 refresh executes; `AccountLeaseGuard` returns to `0` |
| `V-LLM-02` | `crates/srx-llm/tests/local_router_dst.rs` | `http_402_billing_quarantine` | Provider returns HTTP `402` | Account quarantines and syncs via `CMD_LLM_POOL_SYNC` |
| `V-LLM-03` | `crates/srx-llm/tests/local_router_dst.rs` | `static_key_401_vs_oauth_401` | Static key vs OAuth returns HTTP `401` | Static key enters `Quarantined`; OAuth enters `AuthExpired` |
| `V-LLM-04` | `crates/srx-policy/tests/airgap_egress.rs` | `inv_5a_denies_all_non_human_airgap` | `Agent`/`Worker`/`Plugin` + 5 actions + `declassified = true` | Cedar denies all 15 combinations |
| `V-LLM-05` | `crates/srx-llm/tests/local_router_dst.rs` | `rejects_spoofed_8080_and_ollama_cloud` | Mock `:8080` non-`llama-server` and `Ollama` `:cloud` tag | Port `8080` rejected for `AirgapLocal`; `:cloud` blocked |
| `V-LLM-06` | `crates/srxd/tests/llm_sup_dst.rs` | `secret_matcher_blocks_escalation` | Payload contains 2 baseline secret prefixes | Escalation blocked; reports `match_count = 2` |
| `V-LLM-07` | `crates/srx-sandbox/tests/proxy_receipt.rs` | `proxy_verifies_digest_and_blocks_replay` | Valid receipt, tampered body, and replayed `receipt_id` | First passes; tamper and replay return HTTP `403` |
| `V-LLM-08` | `crates/srx-llm/tests/local_router_dst.rs` | `cas_rejects_symlink_and_modified_sidecar` | Symlinked GGUF and altered `mtime_ns` | Fails with `WeightDigestMismatch` in `< 5 ms` |
| `V-LLM-09` | `crates/srx-store/tests/lease_migration.rs` | `v1_to_v2_single_heavy_gpu_index` | Two `> 512 MiB` grants with `single_gpu_cap = 1` | Second insert fails `UNIQUE`; `<= 120 MiB` CPU succeeds |
| `V-LLM-10` | `crates/srxd/tests/llm_sup_dst.rs` | `soft_unload_2s_and_reap_5s` | Hung worker ignores `SIGTERM` | Grace expires at `2 s`; process reaped `<= 5 s` |
| `V-LLM-11` | `crates/srxd/tests/llm_sup_dst.rs` | `quarantine_5_in_60s_fallback` | 5 crashes in 60 s with `llama-server` + valid GGUF | `WORKER_ID_LLM_LOCAL` quarantines; falls back cleanly |
| `V-LLM-12` | `crates/srx-llm/tests/local_router_dst.rs` | `single_socketpair_cancel_under_16mib` | `16 MiB` prompt + mid-stream `Cancel` | Cancel `<= 50 ms`; records if second channel needed |
| `V-LLM-13` | `crates/srx-llm/tests/local_router_dst.rs` | `prompt_too_large_above_16mib` | `16 MiB + 1` byte prompt | Returns `LlmError::PromptTooLarge` |
| `V-LLM-14` | `crates/srx-llm/tests/local_router_dst.rs` | `lan_vpn_and_verify_hold` | `Quick` under `LanVpnMesh`; `Verify` on single 16 GiB model | Blocks public cloud; `Verify` returns `Hold` |
| `V-LLM-15` | `crates/srx-llm/tests/local_router_dst.rs` | `edit_predict_cancels_foreground` | Active `Quick` stream when `EditPredict` arrives | Foreground stream cancels `<= 50 ms` |
| `V-LLM-16` | `crates/srx-agent/tests/contract_dispatch.rs` | `blanket_contract_split_envelope` | Struct implementing `DeserializeOwned + JsonSchema` | Generates valid schema with `<<<SRX_TOOL_JSON>>>` delimiter |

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
  * Run `cargo test -p srx-policy -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-sandbox --features proxy -p srx-store -p srx-kernel -p srxd -p srx-llm -p srx-agent -p srx`.
  * Execute all 16 deterministic tests (`V-LLM-01` through `V-LLM-16`) listed above.
* **Hardware-in-the-Loop 16 GiB Soak and Parity Gates (`VerifyLane::Lane2` / Release CI, `Bucket N`):**
  * Run `srx bench --verify-16gb` (implemented by `cargo xtask bench local-16gb`) on a 16 GiB Apple Silicon host (`>= 100 GB/s`) with concurrent `cargo check` and `rust-analyzer` for 30 minutes.
  * Pass criteria:
    * `EditPredict` (`<= 2K` context, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s`.
    * `Quick` / `LocalPrivate` (`<= 8K–14K` context): warm p95 TTFT `<= 1.5 s`, decode `>= 20 tok/s` (target `25 tok/s`), valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
    * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (`1-minute rolling window`), `soft_unload` p95 latency `<= 2 s` (grace timeout `2 s`), `100%` reaped `<= 5 s`.
    * *(Phase 2 gate)* `srx-llm-local` must satisfy all criteria above and reach `>= 85%` decode tok/s and `<= 105%` peak RSS compared to `llama-server` (and `mlx-lm` on Apple Silicon).
