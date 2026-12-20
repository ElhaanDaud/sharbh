# Local-First Hybrid LLM Inference for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Proposed (Stage 8 Zoom Out Findings Resolved)
* **Date:** 2026-12-20
* **Standard:** ASD-STE100 Issue 9

---

## Overview

Sharbh currently relies on closed cloud LLM providers for default coding workflows. This design shifts Sharbh to a hybrid local-first inference architecture sized for a 16 GiB unified-memory laptop.

Fast triage (`Quick`), inline edit predictions (`EditPredict`), and private tasks (`LocalPrivate`) run locally by default. Multi-file work (`Standard`) offers a `/setup` choice between `Local-Only` and `Hybrid`. Complex planning (`Deep`) stays an explicit opt-in cloud fallback.

Phase 1 delivers a minimal, verified baseline using open-source `Interop` runtimes (`llama-server`, `Ollama`, `mlx-lm`, and `vllm`) behind strict airgap, streaming, and memory-lease walls. It reuses existing Sharbh components: `LlmTransport`, `GrammarValidator`, `srx-sandbox`, `srx-kernel::lease`, `srxd::ResourceLeaseBroker`, `LinearSecretMatcher`, and `DeclassificationReceipt`.

Phase 2 builds an optional, crash-isolated `srx-llm-local` binary (`mistral.rs` + `llguidance`) inside `crates/srx-llm` to preserve the frozen 44-crate workspace cap. It enters default use only after passing 16 GiB parity gates against `llama-server` and `mlx-lm`. Typed contracts use `serde::DeserializeOwned`, `schemars::JsonSchema`, a blanket `SrxContract` trait, and existing `GrammarValidator` with engine grammar constraints. Sharbh does not build a custom Phase 3 agentic language.

## The Problem

Four defects block local-first inference in Sharbh today:

1. **Cloud dependence raises cost, latency, and egress risk:** Default agent loops route to remote APIs through `srx-proxy` ([adr/0006-transport.md](../adr/0006-transport.md)). High-frequency tasks add remote latency, recurring token spend, and needless source egress.
2. **Broken local transport and discovery stubs:** `LoopbackProxyTransport` ([crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs)) posts non-standard JSON, lacks SSE streaming and mid-token cancel, estimates token counts roughly (`len / 4`), and leaves `soft_unload()` empty. `LocalEndpointProbe` omits `mlx-lm` and connects over raw TCP without HTTP fingerprinting.
3. **Unenforced airgap and privacy walls:** In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` skips denial when `context.declassified` is true and covers only `Srx::Agent`, omitting `Srx::Worker`, `Srx::Plugin`, and `CallMcp`. `LocalEndpointProbe` marks every open loopback port safe for `AirgapLocal`, letting SSH tunnels or ambient daemons leak code.
4. **OOM and swap-thrash risk on 16 GiB laptops:** `VramLeaseGuard` ([crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs)) subtracts a fixed reserve from 16 GiB, leaving an unrealistic 10 GiB budget. On a 16 GiB laptop, OS (`4.0–5.5 GiB`), Sharbh (`~0.5 GiB`), `rust-analyzer` (`1.0–2.0 GiB`), and `cargo check` (`1.5–3.5 GiB`) consume `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. With a `2.5 GiB` spike reserve, active-build LLM memory must stay `<= 4.5 GiB`. Also, `VramLeaseGuard` bypasses `srxd`'s `ResourceLeaseBroker` ([crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs)).

## Goals

* **Local-first default routes:** Route `Quick`, `EditPredict`, and `LocalPrivate` to local engines by default. Offer `/setup` choice for `Standard` (`Local-Only` vs. `Hybrid`). Keep `Deep` cloud calls as opt-in fallback.
* **Complete airgap and fail-closed privacy:** Fix `baseline.cedar` `inv-5a` for all non-human principals and MCP calls with no `declassified` bypass. Allow only `SupervisedAirgap` workers under `EgressTier::AirgapLocal`. Block cloud egress for `ModelIntent::LocalPrivate` under every tier. Gate online escalation on `LinearSecretMatcher` block-on-match and signed `DeclassificationReceipt`.
* **16 GiB memory coexistence:** Enforce one heavy GPU model lease (`> 512 MiB`) under `srxd::ResourceLeaseBroker`. Allow CPU-only `srx-onnx` (`<= 120 MiB`) at `Nominal` pressure. Target `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in over a 30-minute build soak, `soft_unload` p95 `<= 2 s`, and `100%` reap `<= 5 s`.
* **Interactive latency and tool accuracy (16 GiB Apple Silicon, `>= 100 GB/s`):**
  * `EditPredict` (`<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s` on the `3B–4B Q4` active-build default.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, decode `>= 20–25 tok/s`, valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
* **Minimal pure-Rust control plane and gated Phase 2 worker:** Keep `srx-llm` `< 25 MiB` RSS and `#![forbid(unsafe_code)]`. Reuse existing `LlmTransport`, `GrammarValidator`, `srx-sandbox`, and `srx-kernel::lease`. Keep the 44-crate cap with `srx-llm-local` as a feature-gated binary built in a separate target directory. Promote `srx-llm-local` only after it passes `cargo-deny` and reaches `>= 85%` tok/s and `<= 105%` peak RSS of `llama-server` / `mlx-lm`.
* **Bootstrap, telemetry, and rollback:** Ship `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.

## Non-Goals

* **No bespoke Phase 3 agentic language or compiler:** Sharbh does not build a custom DSL compiling to Rust or WASI.
* **No concurrent multi-model GPU residency on `<= 16 GiB` hosts:** Neural draft models wait for `>= 32 GiB` profiles. Phase 1 uses `llama-server`'s native lookup drafting.
* **No upfront speculative Phase 2 abstractions:** Custom JSON repair (`sap.rs`), `BAML` verdict flip, custom GGUF header parsing (`fit.rs`), `llmfit` dossier, custom AST drafting (`draft.rs`), Unix `SCM_RIGHTS` weight FDs, and thermal/battery backoff wait until Phase 1 measurements show a concrete gap.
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

* **Given:** A developer edits a multi-crate Rust workspace on a 16 GiB Apple Silicon laptop (`>= 100 GB/s`) with `rust-analyzer` active and the default `3B–4B Q4` model resident.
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
  * Approval mints a signed `DeclassificationReceipt` (with allowed file list and optional turn limit tracked in `srxd`'s session approval ledger keyed by `receipt_id`). Denial or non-interactive CI exits non-zero with zero cloud egress.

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
  * `srx-llm-local` becomes the default only after passing every gate (`>= 85%` tok/s, `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`, `>= 99.5%` valid tool JSON, `>= 95%` semantic accuracy, `0` OOMs).
  * If `srx-llm-local` crashes 5 times within `60 s`, `srxd` quarantines the stable logical engine ID via existing `srx-kernel::lease::apply_worker_crash`, records a redacted crash envelope, aborts in-flight streams cleanly, and falls back to `llama-server` only after confirming binary presence and GGUF compatibility.

---

## Technical Plan (Architecture)

### 1. Two-Plane Process Topology and Reuse

Sharbh keeps `srx-llm` as a `< 25 MiB`, `#![forbid(unsafe_code)]` router that depends only on `srx-proto` inside the workspace. `srx-agent` removes its direct Cargo dependency on `srx-llm` ([crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml)) and communicates over `srx-proto` IPC so Cargo feature unification never pulls GPU or `unsafe` crates into `srx-agent`, `srx-llm`, or `srxd`.

`srxd` remains the single control-plane authority and single database writer ([specs/kernel.md](../specs/kernel.md)). It already links `srx-policy`, `srx-sys`, `srx-kernel`, `srx-store`, and `srx-sandbox`, so `srxd` owns worker spawn/confinement, termination, 5-in-60s crash quarantine, secret scanning, and memory-lease arbitration. No duplicate supervisor crate logic lives inside `srx-llm`.

```mermaid
flowchart TD
    Agent["srx-agent (No Cargo dep on srx-llm)"] -->|"srx-proto UDS IPC"| Srxd["srxd Control Plane (Single DB Writer)"]
    Srxd --> Cedar["CedarPolicyEngine (inv-5a AirgapLocal)"]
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
        LocalBin["srx-llm-local (Phase 2: mistral.rs and llguidance)"]
    end
    Sbox -->|"Spawn and confine"| Sandbox
    Router -->|"Phase 1: UDS or isolated loopback"| SupLlama
    Router -->|"Phase 2: single async socketpair"| LocalBin
    Router -->|"Online only: loopback HTTP"| Disc["DiscoveredBestEffort (Ollama, mlx-lm, lm-studio, vllm)"]
    Router -->|"Deep or Approved Escalation"| Cloud["CloudTransport (feature-gated opencode-ai to srx-proxy)"]
```

This design reconciles the `< 50 MB` limit in [specs/agent.md](../specs/agent.md) and [specs/kernel.md](../specs/kernel.md) down to `< 25 MiB` for `srx-llm`, amends [adr/0006-transport.md](../adr/0006-transport.md) to cover the Phase 1 `Interop` bootstrap and feature-gated `cloud-transport`, and updates `specs/agent.md` to document streaming `LlmTransport::stream()`.

### 2. Security Boundaries and Routing Truth Table

#### 2.1 Complete `AirgapLocal` Policy Fix
In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` removes its `declassified` bypass, widens `principal` to all non-human principals (`Agent`, `Worker`, `Plugin`), and forbids MCP calls alongside outbound HTTP, A2A, secret injection, and plugin install when `egressTier` is `AirgapLocal`. Inside `srx-llm`, `AirgapLlmGate` enforces the same block for both `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate`.

#### 2.2 Runtime Security Classes
`LocalEndpointProbe` drops raw TCP safe tagging, scans both IPv4 and IPv6 loopback, and fingerprints ports over HTTP (disambiguating `llama-server` vs. `mlx-lm` on `:8080`):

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
| `Deep` | `InternetRelay` | Opt-in `CloudTransport` via `srx-proxy` | N/A | `StickyCredentialPool` cooldown / rotation |
| `Deep` | `LanVpnMesh` | Best local or approved LAN/VPN model | Context cap / queue | Fail closed; block public cloud |
| `Deep` | `AirgapLocal` | Best resident `SupervisedAirgap` model | Context cap / queue | Fail closed; zero cloud egress |

Every online local-to-cloud escalation runs `LinearSecretMatcher` inside `srxd` (keeping `cedar-policy` out of `srx-llm`). **Rule:** Any match blocks escalation and reports the match count; Sharbh never silently redacts and forwards context. The current baseline matches 18 literal prefixes ([crates/srx-policy/src/secrets.rs](../crates/srx-policy/src/secrets.rs)); expanding pattern coverage and category labels is tracked for pre-GA work.

Phase 1 reuses `DeclassificationReceipt` unchanged (`#[serde(deny_unknown_fields)]`). The receipt binds the canonical post-redaction digest, target provider/model, and expiration TTL; existing `TaskUsdCap` bounds spend. `srx-proxy` re-verifies the wire body digest before egress and marks the receipt consumed. Multi-turn allowed file lists and optional turn caps stay in `srxd`'s session approval ledger keyed by `receipt_id`. Every subsequent turn re-runs `LinearSecretMatcher` and verifies files remain within that allowed set, triggering a delta approval card on scope expansion. Non-interactive CI fails fast with non-zero exit unless pre-authorized.

### 3. Single-Authority 16 GiB Unified-Memory Architecture

#### 3.1 `srxd::ResourceLeaseBroker` and Pressure Signals
`srxd` implements `ResourceLeaseBroker` over `resource_grants` ([crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs)), enforcing at most one active heavy GPU model lease (`> 512 MiB`) on `<= 16 GiB` hosts. CPU-only `srx-onnx` (`<= 120 MiB`) can co-reside at `Nominal` pressure.

Platform boundaries respect existing crate safety rules:
* `srx-sys` stays `#![forbid(unsafe_code)]` and zero-GPU, reading Linux memory pressure metrics in safe Rust.
* `srx-sandbox` exposes narrow macOS available-memory and PID-to-binary helpers implemented inside existing `#![deny(unsafe_code)]` `srx-sandbox-sys` ([crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs)).
* Metal working-set headroom is reported only by Phase 2 `srx-llm-local` over IPC. `srxd` never links Metal.

`16 GiB` budget and coexistence rules:
* **Budget:** OS (`4.0–5.5 GiB`) + Sharbh (`~0.5 GiB`) + `rust-analyzer` (`1.0–2.0 GiB`) + `cargo check` (`1.5–3.5 GiB`) = `7.0–11.5 GiB`, leaving `4.5–9.0 GiB` free. Reserving a `2.5 GiB` spike margin caps active-build LLM memory at **`<= 4.5 GiB`** (`<= 6.5 GiB` idle).
* **Model default:** Active-build `16 GiB` hosts default to **`3B–4B Q4`**. Larger `7B Q4` models (`~4.5–5.5 GiB`) stay idle or opt-in (`<= 6.5 GiB`).
* **Scheduling:** In Phase 1, `llama-server` cancels or erases the active foreground turn when `EditPredict` arrives. In Phase 2, `srx-llm-local` partitions the resident model into two priority KV slots (`Slot 0` `<= 2K` for `EditPredict`, `Slot 1` `<= 8K–14K` for foreground work) with `<= 50 ms` token-boundary preemption.
* **Pressure and teardown:** `OSC 133` build start raises `srxd` pressure polling speed instead of mutating `CARGO_BUILD_JOBS`. Workers reclaim memory internally (purgeable Metal buffers on macOS in Phase 2, slot erase on `llama-server`, clean page drop for Linux CPU `mmap`). Graceful `soft_unload` uses a `2 s` budget so unload plus forced termination and reap finish inside `5 s`.

#### 3.2 Conservative Phase 1 Sizing and `WeightCasStore`
* **Phase 1 sizing:** Phase 1 sizes models conservatively using `file_size_bytes * 1.25 + kv_estimate`, reserving `2.5 GiB` spike margin. No custom GGUF/safetensors header parser, `llmfit` dossier, or YAML calibration cache is built until Phase 1 benchmarks demonstrate a sizing miss.
* **`WeightCasStore`:** `srx model import` checks free disk space and cache quota, verifies SHA-256 once on ingest, and writes atomically into an operator-owned read-only directory. Each `SupervisedAirgap` worker's OS sandbox grants read-only access solely to its assigned model directory, verified at spawn and load time (`< 5 ms` metadata check against the ingest sidecar, raising `WeightDigestMismatch` on mismatch). Unix `SCM_RIGHTS` FD passing is deferred.

### 4. Unified Transport, Worker IPC, and Cloud Fallback

* **One `LlmTransport` trait:** Sharbh evolves the existing `LlmTransport` trait ([crates/srx-llm/src/types.rs](../crates/srx-llm/src/types.rs)) so `stream()` returns an incremental `mpsc` receiver of `Result<StreamChunk, LlmError>`, with optional default methods for engine capabilities and KV stats. Sharbh does not create a parallel `LocalInferenceBackend` trait or `StreamEvent` enum.
* **Single active HTTP stack:** `HyperLocalClient` (`hyper 1.x`) drives all local engines (`llama-server`, `Ollama`, `mlx-lm`, `lm-studio`, `vllm`) with true SSE streaming, `<= 50 ms` cancellation, native token counts, and real `soft_unload`. `opencode-ai` (`.no_auth()`) is feature-gated behind `cloud-transport` so local-only `srx-llm` builds link only `hyper`.
* **Phase 2 worker IPC:** `srx-llm` communicates with `srx-llm-local` over **one** full-duplex, non-blocking anonymous `socketpair` (`<= 16 MiB` frames, failing with `PromptTooLarge` above cap) with an async reader task inside the worker. A second priority control `socketpair` is added only if benchmarks prove head-of-line blocking exceeds `50 ms`.
* **Single-writer persistence:** `srx-llm` never links `srx-store` or `rusqlite`. It delegates credential pool quarantine sync and audit envelopes to `srxd` via RPC. Static API key `401` errors transition to `quarantined` (distinct from OAuth `auth_expired`).
* **Minimal shared protocol:** Worker-internal DTOs stay private to `srx-llm`. `srx-proto` receives only shared identifiers (`ModelIntent::EditPredict`, `TraceId`, `SpanId`, and new RPC kind IDs). Pre-release `N-1` skew shims and config migration/restore CLIs defer to `v0.1.0` GA.

### 5. Contracts, Grammars, and Workflows (No Bespoke DSL)

* **Reuse existing `GrammarValidator`:** `crates/srx-llm/src/guard.rs` already validates `GrammarConstraint` payloads via `serde_json`. Sharbh pairs `serde::DeserializeOwned` + `schemars::JsonSchema` + a blanket `SrxContract` trait (inside `srx-agent`, zero proc-macro crate) with engine-native GBNF (`llama-server`) or `llguidance` (`srx-llm-local`). Decoding stays split-envelope: a capped reasoning prefix precedes the constrained tool-call payload, and `AgentPolicyGate` stays outside decoding.
* **Defer custom repair:** Writing a custom `SAP` JSON repair parser and flipping `design/baml/README.md` to `Supersede` are deferred until Phase 1 measurements show `GrammarValidator` plus engine grammars miss `>= 99.5%` valid tool-call JSON.
* **Workflows and policy:** Fallback ladders stay in passive tighten-only `.srx/config.toml`. Authorization stays in `Cedar` (`VerifyLane 1` `cvc5`). Agent DAGs compile into [srx-kernel::dag](../crates/srx-kernel/src/dag.rs). Dynamic plugins stay on the `v0.4.0` `WASI 0.3` roadmap.

### 6. Observability, Local Guards, and Operator CLI

Sharbh propagates 128-bit `TraceId` and 64-bit `SpanId` across `srx-agent -> srxd -> srx-llm`. Audit envelopes travel to `srxd` without raw prompt text. Rapid `EditPredict` telemetry batches in memory (`5 s` or `50` events) to avoid per-keystroke WAL `fsync` stalls.

| Telemetry Group | Destination | Purpose |
| :--- | :--- | :--- |
| Latency and throughput (`ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s`) | `compute_receipts` | End-to-end SLI tracking |
| Residency (`kv_cache_bytes`, `kv_quant`, `slot_id`, `grammar_mask_ms`) | `compute_receipts` | Memory and mask overhead |
| Routing and faults (`engine_kind`, `model_sha256`, `route_decision_reason`) | `srx-audit.db` | Airgap and crash audit trail |

* **Local runaway guards:** Phase 1 keeps the frozen 5-value `breaker_events` constraint and maps `$0` local runaway loops to `AttemptCap`, `LoopThrashGuard`, and per-turn timeouts.
* **Operator CLI:** `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.

---

## Alternatives Considered

### Alternative A: Bespoke Phase 3 Agentic Programming Language
* **Pros:** Unifies prompts, schemas, routing, and workflows in one syntax.
* **Cons:** Adds compiler, typechecker, LSP, and debugger maintenance at `v0.1.0-alpha.2`. Conflicts with [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`psychoscript` cut, `WASI 0.3` deferred). Small local models lack pretraining in custom DSLs.
* **Disposition:** Rejected. Blanket `SrxContract`, `GrammarValidator`, engine grammars, passive config, `Cedar`, and `srx-kernel::dag` cover these needs with zero compiler cost.

### Alternative B: Dedicated 45th Workspace Crate for `srx-llm-local`
* **Pros:** Separates GPU and `mistral.rs` dependencies into a separate package.
* **Cons:** Breaks the frozen 44-crate cap in [specs/README.md](../specs/README.md) and [features/freeze.md](../features/freeze.md) without adding OS isolation beyond a separate binary.
* **Disposition:** Rejected. Compiling `srx-llm-local` as a feature-gated `[[bin]]` inside `crates/srx-llm` preserves the 44-crate cap and isolates build features.

### Alternative C: Neural Draft Models and `7B Q4` Active-Build Default on 16 GiB
* **Pros:** Neural drafting speeds greenfield text on high-VRAM hosts; `7B` models score higher on hard edits.
* **Cons:** `7B Q4` (`~4.5–5.5 GiB`) already exceeds the `<= 4.5 GiB` active-build working set before adding a `1.3 GiB` neural draft model, risking Jetsam kills and swap thrash.
* **Disposition:** Rejected. `<= 16 GiB` active-build profiles default to `3B–4B Q4` plus `llama-server` lookup drafting; `7B Q4` stays idle/opt-in and neural drafts defer to `>= 32 GiB`.

### Alternative D: Ambient `Ollama` or `mlx-lm` Under `EgressTier::AirgapLocal`
* **Pros:** Reuses installed daemons offline without weight import.
* **Cons:** Ambient daemons run outside `srx-sandbox`, retain internet access for pulls or `:cloud` tags, and allocate memory outside `srxd::ResourceLeaseBroker`.
* **Disposition:** Rejected. `EgressTier::AirgapLocal` allows only `SupervisedAirgap` workers.

### Alternative E: Parallel `LocalInferenceBackend` Trait and Dual Active HTTP Stacks
* **Pros:** Keeps local engine capabilities completely separate from cloud trait methods.
* **Cons:** Duplicates `LlmTransport` / `StreamChunk` mock hierarchies and doubles HTTP pooling/cancellation code inside `< 25 MiB` `srx-llm`.
* **Disposition:** Rejected. Evolve `LlmTransport` directly and feature-gate `opencode-ai` behind `cloud-transport`.

### Alternative F: Building `sap.rs`, `fit.rs`, `draft.rs`, and `SCM_RIGHTS` Up Front
* **Pros:** Delivers custom JSON repair, exact header sizing, AST lookup hints, and FD-based weight loading from day one.
* **Cons:** Duplicates existing `GrammarValidator`, `llama-server --lookup`, simple `file_size * 1.25` sizing, and per-model read-only sandbox paths before Phase 1 shows any shortfall.
* **Disposition:** Deferred to Phase 2 conditional on Phase 1 benchmark gaps.

### Alternative G: Linking `llama.cpp` via C++ FFI (`llama-cpp-2`)
* **Pros:** Avoids loopback HTTP framing overhead.
* **Cons:** Breaks `#![forbid(unsafe_code)]`, pulls C++/GPU toolchains into Rust builds, and lets C++ faults abort `srx-llm` ([design/llama-cpp/README.md](./llama-cpp/README.md)).
* **Disposition:** Rejected. `llama-server` remains out-of-process (`Interop`).

### Retained Baseline Option
* **Supervised `Interop` (`llama-server` / `Ollama` / `mlx-lm` / `vllm`) without `mistral.rs`:**
  * **Pros:** Day-one model coverage and zero GPU compile cost inside Sharbh.
  * **Cons:** Needs external binaries and offers looser slot control than a native worker.
  * **Disposition:** Retained as the Phase 1 baseline and Phase 2 exit-gate benchmark. If `srx-llm-local` misses `>= 85%` tok/s or `<= 105%` peak RSS on 16 GiB hardware, supervised `llama-server` remains default.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| `mistral.rs` Apple Silicon Metal maturity or compile bloat | Slower decode than `llama-server`/`mlx-lm`; slow builds | Isolate `srx-llm-local` behind `local-infer` feature and separate target dir; retain `llama-server` until parity gates pass |
| `file_size * 1.25 + kv_estimate` underestimates MoE/scratchpad RAM | OOM or swap spike on unusual architectures | Reserve `2.5 GiB` spike margin; keep `8K` initial cap; trigger `HeaderFitPredictor` only if Phase 1 hits sizing misses |
| Grammar masking latency or `< 99.5%` valid tool JSON | Higher TTFT or rejected tool calls | Track `grammar_mask_ms` and `GrammarRejected` in `compute_receipts`; trigger `sap.rs` only if Phase 1 misses `99.5%` |
| Prompt injection against `3B–4B` local models | Unauthorized tool calls or exfiltration attempts | Keep `AgentPolicyGate`, `Cedar`, and `HashAnchoredEdit` outside decoding; deny MCP and egress under `AirgapLocal` |
| `WeightCasStore` disk exhaustion offline | Failed imports or low host disk space | Check free disk and quota before ingest; write atomically; fail closed without deleting active weights |
| Single `socketpair` head-of-line blocking on `16 MiB` prompt | Cancel latency exceeds `50 ms` | Run async reader loop in `srx-llm-local`; measure in `V-LLM-*` and add second control `socketpair` only if needed |
| `LinearSecretMatcher` 18-prefix baseline misses secrets | Secret leakage on approved online escalation | Block escalation on any match; document gap and track pre-GA expansion of linear patterns and category labels |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) forbids outbound HTTP, A2A, MCP, secret injection, and plugin install for `Agent`, `Worker`, and `Plugin` under `EgressTier::AirgapLocal`, ignoring `context.declassified`.
  * `ModelIntent::LocalPrivate` blocks cloud escalation under every `EgressTier`.
  * `srx-llm` stays `#![forbid(unsafe_code)]`, calls `.no_auth()` on remote transports, and never reads provider secrets via `.from_env()`.
  * `SupervisedAirgap` workers run inside zero-network `srx-sandbox` profiles with per-model read-only directory confinement.
  * CI verifies zero `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `rusqlite`, or `wasmtime` in default `srx-agent` and `srx-llm` dependency graphs.
  * `LinearSecretMatcher` runs in `srxd` and blocks escalation on match; telemetry excludes raw prompt text.
* **Performance and Latency (16 GiB Apple Silicon, `>= 100 GB/s`, concurrent `cargo check` + `rust-analyzer`):**
  * `srx-llm` stays `< 25 MiB` idle RSS; `srxd` stays `< 50 MiB` idle RSS.
  * `WeightCasStore` load-time metadata check completes in `< 5 ms`.
  * `EditPredict` (`<= 2K` ctx, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s`.
  * `Quick` / `LocalPrivate` (`<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, `>= 20–25 tok/s`, valid tool JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
  * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (30-min soak), `soft_unload` grace `2 s`, `100%` reaped `<= 5 s`.
  * Phase 2 promotion gate: `>= 85%` tok/s and `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`.
* **Rollout and Rollback:**
  * Clean installs default to local-first (`3B–4B Q4` active-build profile); cloud-only opt-in remains selectable in `/setup`.
  * `[llm] engine = "interop"` (`srx llm rollback --to-interop`) restores `llama-server` after checking binary availability and GGUF compatibility. Crash-loop quarantine (`5` in `60 s`) uses stable logical engine ID `srx-llm-local`, resettable with `srx llm reset-quarantine`.

## Additional Resources

* [ADR-0006: Agent Runtime and LLM Transport](../adr/0006-transport.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [Normative Agent Specification (`specs/agent.md`)](../specs/agent.md)
* [Normative Kernel Specification (`specs/kernel.md`)](../specs/kernel.md)
* [Normative Verification Specification (`specs/verify.md`)](../specs/verify.md)
* [`mistral.rs` Dossier](./mistral-rs/README.md) | [`llama.cpp` Dossier](./llama-cpp/README.md) | [`Ollama` Dossier](./ollama/README.md) | [`BAML` Dossier](./baml/README.md)

## Future Improvements

* **Conditional Phase 2 enhancements (triggered only by Phase 1 benchmarks):**
  * `HeaderFitPredictor` (`fit.rs`), `design/llmfit/README.md`, and `$XDG_CACHE_HOME/sharbh/llm-calibration.json` (`serde_json`, zero YAML crate) if `file_size * 1.25 + kv_estimate` misses headroom bounds.
  * Minimal `sap.rs` and `design/baml/README.md` flip to `Supersede` if `GrammarValidator` + engine grammars miss `>= 99.5%` valid tool JSON.
  * `BufferNgramDrafter` (or dedicated AST hint IPC from `srx-editor`) if `llama-server --lookup` misses `<= 250 ms` `EditPredict` TTFT.
  * Second priority control `socketpair` if single-`socketpair` cancel latency exceeds `50 ms` under `16 MiB` prompt load.
  * Unix `SCM_RIGHTS` single-file GGUF FD fast path if subpath confinement shows measurable overhead.
* **Platform and security extensions:**
  * Expanded `LinearSecretMatcher` corpus (`AIza`, JWT `eyJ`, DB URIs, `.env` assignments) with category labels before GA.
  * Thermal and battery `EditPredict` backoff once an OS probe contract lands in `srx-sys` / `srx-sandbox`.
  * Dedicated `TaskComputeSecondsCap` and `TaskLocalTokenCap` DDL columns in a future `schema_ver` migration.
  * `PROTO_MINOR = 1.1` `ExtTlvEntry` skew shims and `srx config migrate/restore` CLI at `v0.1.0` GA.
  * Neural speculative draft routing (`>= 32 GiB` tier) and mTLS LAN/cluster pool burst (`Exo` / `vllm`).

---

## Detailed Implementation Plan

### Phase 1 Target Files (Minimal Verified Baseline)

#### 1. `adr/0006-transport.md`, `adr/0007-sandbox.md`, `adr/0009-local-inference.md`, `adr/README.md`
* **Proposed Changes:** Amend `adr/0006-transport.md` to scope `opencode-ai` behind `cloud-transport`, document `LlmTransport::stream()` evolution, lock `srx-llm` at `< 25 MiB` `#![forbid(unsafe_code)]`, and add a Phase 1 `Interop` bootstrap clause. Clean stale `psychoscript` text in `adr/0007-sandbox.md`. Create `adr/0009-local-inference.md` covering local-first routing, `srxd`-owned supervision, `srxd::ResourceLeaseBroker`, `3B–4B Q4` 16 GiB baseline, conditional Phase 2 deferral, and rejection of a Phase 3 DSL. Register `ADR-0009` in `adr/README.md`.

#### 2. `specs/agent.md`, `specs/kernel.md`, `specs/proto.md`, `specs/README.md`, `features/freeze.md`
* **Proposed Changes:** Reconcile `specs/agent.md` `< 50 MB` limit to `< 25 MiB`, document `LlmTransport::stream()`, `ModelIntent::EditPredict`, `CloudEscalationCard`, and `schema_version = 1` `[llm]` config keys. Remove the solid `srx-agent -> srx-llm` Cargo edge in `specs/README.md`. Document `CMD_LEASE_*`, `CMD_LLM_POOL_SYNC`, and `CMD_AUDIT_ENVELOPE` in `specs/kernel.md`.

#### 3. `crates/srx-policy/policies/baseline.cedar` and `crates/srx-policy/tests/`
* **Proposed Changes:** Remove `&& !context.declassified` from `inv-5a-airgap-forbid-egress`, widen `principal` to `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin`, and add `Srx::Action::"CallMcp"` beside `EgressHttp`, `CallA2a`, `InjectSecret`, and `InstallPlugin`. Add regression tests asserting denial under `AirgapLocal` even when `context.declassified == true`.

#### 4. `Cargo.toml` and `deny.toml`
* **Proposed Changes:** Add `hyper` (`1.x`), `hyper-util`, and `http-body-util` (`MIT`) to `[workspace.dependencies]`. Add `schemars` for `srx-agent`. Keep optional `mistralrs-core` and `llguidance` entries gated strictly behind `srx-llm/local-infer` (`default-features = false`, zero `openssl-sys`, `aws-lc-rs`, `native-tls`, `hf-hub`, built-in tools disabled). Verify license allowlist in `deny.toml`.

#### 5. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/ids.rs`, `crates/srx-proto/src/llm.rs`
* **Proposed Changes:** Reserve `rpc_kind` IDs `0x0017..=0x001C`: `CMD_LEASE_REQUEST` (`0x0017`), `CMD_LEASE_RELEASE` (`0x0018`), `CMD_LEASE_STATUS` (`0x0019`), `CMD_PRESSURE_UPDATE` (`0x001A`), `CMD_LLM_POOL_SYNC` (`0x001B`), and `CMD_AUDIT_ENVELOPE` (`0x001C`). Add `TraceId(u128)` and `SpanId(u64)` in `ids.rs`. Add `ModelIntent::EditPredict` only in `llm.rs` (keeping worker-internal DTOs inside `srx-llm`).

#### 6. `crates/srx-sys/src/memory.rs`, `crates/srx-sandbox-sys/src/memory.rs`, `crates/srx-sandbox/src/lib.rs`
* **Proposed Changes:** Keep `srx-sys` `#![forbid(unsafe_code)]` and zero-GPU; add safe Linux `/proc/pressure/memory`, `/proc/meminfo`, and cgroup v2 `memory.current` probes plus a `MemoryPressureProbe` trait. Place minimal macOS `os_proc_available_memory` and `libproc` PID-to-binary FFI inside `#![deny(unsafe_code)]` `srx-sandbox-sys` and re-export safe wrappers from the `srx-sandbox` facade so `srxd` keeps its existing `srx-sandbox` edge.

#### 7. `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs`
* **Proposed Changes:** Add `pid`, `state`, and a partial `UNIQUE` index for a single heavy `GpuVramBytes` (`> 512 MiB`) lease on `resource_grants`. Add migration columns (`reason_code`, `consecutive_faults`, `retry_wall_ms`, `weight`) to `llm_accounts`. Keep the frozen 5-value `breaker_events.kind` `CHECK` constraint. Implement `srx_kernel::ResourceLeaseBroker` on `KernelStore`. Add batched `RouteDecisionEvent` and crash-envelope helpers in `audit_db.rs`.

#### 8. `crates/srx-kernel/src/config.rs`, `crates/srxd/src/lib.rs`, `crates/srxd/src/llm_sup.rs`
* **Proposed Changes:** Add `schema_version = 1` and `[llm]` config fields (`engine`, `standard_profile`, `weight_cache_quota_gb`) under the tighten-only `ConfigLayer` lattice. In `srxd`, wire `0x0017..=0x001C`, implement `llm_sup.rs` reusing `srx_sandbox::spawn_confined_process` / `terminate_process_group` and `srx_kernel::lease::apply_worker_crash` (5-in-60s quarantine keyed to stable engine ID `srx-llm-local`, pre-checking `llama-server` binary and GGUF compatibility before fallback, probing `llama-server --help` for `AF_UNIX` in `0700` dir with `umask(0o177)` vs. ephemeral `127.0.0.1:0` with 256-bit `--api-key-file`), run `LinearSecretMatcher` in `srxd`, maintain the session approval ledger (`allowed_file_paths`, optional `max_turns`) keyed by `receipt_id`, batch `EditPredict` telemetry (`5 s` / `50` events), and raise pressure polling (`500 ms -> 50 ms`) on `OSC 133` build start.

#### 9. `crates/srx-llm/Cargo.toml`, `crates/srx-llm/src/types.rs`, `crates/srx-llm/src/guard.rs`, `crates/srx-llm/src/pool.rs`
* **Proposed Changes:** Keep `srx-llm` depending only on `srx-proto` inside the workspace (zero `srx-store`, `rusqlite`, `srx-sys`, `srx-sandbox`, or `tree-sitter`). Add `hyper 1.x`, `hyper-util`, and `http-body-util`. Feature-gate `opencode-ai` behind `cloud-transport`. Evolve `LlmTransport::stream()` to return `mpsc::Receiver<Result<StreamChunk, LlmError>>` with default-impl `capabilities()` and `kv_stats()`. Keep worker-internal DTOs (`LocalInferenceRequest`, `LeaseRevoke`, `LeaseRevokeAck`) inside `types.rs`. Add `InsufficientMemory { required_mib, budget_mib }`, `UnsupportedKvQuant`, `ResidencyHysteresisActive`, `PromptTooLarge`, and `WeightDigestMismatch` to `LlmError`. Enforce `AirgapLocal` and `LocalPrivate` in `AirgapLlmGate`. Lower `DEFAULT_SOFT_UNLOAD_MS` from `5_000` to `2_000` ms. Sync `StickyCredentialPool` over `CMD_LLM_POOL_SYNC`, add RAII guard in `CredentialPool::select()`, and mark static API key `401` as `quarantined`.

#### 10. `crates/srx-llm/src/probe.rs`, `crates/srx-llm/src/http_local.rs`, `crates/srx-llm/src/router.rs`, `crates/srx-llm/src/cas.rs`, `crates/srx-llm/src/main.rs`
* **Proposed Changes:** Rewrite `probe.rs` to scan `127.0.0.1` and `::1`, fingerprint `llama-server` vs. `mlx-lm` on `:8080`, include `vllm` (`:8000`) and `lm-studio` (`:1234`), block Ollama `:cloud` / auto-pull tags, and tag ambient servers `DiscoveredBestEffort`. Build `http_local.rs` (`HyperLocalClient`: `hyper 1.x`, SSE, `<= 50 ms` cancel, native token usage, `keep_alive: 0` / `POST /slots/{id}?action=erase` + `SIGTERM`, `llama-server --lookup` support). Build `router.rs` implementing Table 2.3 (canceling/erasing foreground turn on `EditPredict`). Build `cas.rs` (disk-free/quota preflight, `64 KiB` SHA-256 ingest, atomic temp-write-fsync-rename to `0700`/`0400`, `O_NOFOLLOW`, `< 5 ms` `(dev, ino, byte_size, mtime_ns)` sidecar check, conservative `file_size * 1.25 + kv_estimate` sizing). Update `main.rs` (`srx-llm status --json`).

#### 11. `crates/srx-agent/Cargo.toml`, `crates/srx-agent/src/contract.rs`, `crates/srx-agent/src/runtime.rs`
* **Proposed Changes:** Remove direct `srx-llm` dependency from `crates/srx-agent/Cargo.toml`, add `schemars`, and use `srx-proto` IPC. Create `contract.rs` (blanket `SrxContract` over `DeserializeOwned + JsonSchema`, optional `macro_rules! impl_srx_contract!`, split-envelope delimiter feeding existing `GrammarValidator` and engine grammars). Wire `runtime.rs` to dispatch `Quick`, `EditPredict`, `LocalPrivate`, `Standard`, `Verify`, and `Deep`.

#### 12. `crates/srx/src/main.rs` and `crates/srx/src/report.rs`
* **Proposed Changes:** Wire `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, and `srx bench --verify-16gb`.

### Phase 2 Target Files (Gated on Phase 1 Baseline)

#### 13. `crates/srx-llm/src/local_ipc.rs` and `crates/srx-llm/src/local_main.rs`
* **Proposed Changes:** Add `[[bin]] name = "srx-llm-local" path = "src/local_main.rs" required-features = ["local-infer"]` (zero `local-infer` cfg in `lib.rs`). Use one full-duplex non-blocking anonymous `socketpair` (`<= 16 MiB` frames, async reader task) with `PromptTooLarge` above cap. Wrap `mistral.rs` + split-envelope `llguidance`, dual priority KV slots (`Slot 0` `<= 2K`, `Slot 1` `<= 8K–14K`, `<= 50 ms` token-boundary preemption), worker-internal `MTLPurgeableState::Volatile` / `MADV_FREE_REUSABLE` / `MADV_DONTNEED`, Metal headroom IPC, built-in tools disabled, and zero runtime `hf-hub`.

#### 14. Verification and Test Suites (`crates/srx-llm/tests/`, `crates/srxd/tests/`, `crates/srx-agent/tests/`, `crates/srx-xtask/`)
* **Proposed Changes:** Add `Lane0`/`Lane1` tests covering widened `inv-5a`, `LanVpnMesh` and `Verify` routing, `LinearSecretMatcher` block-on-match, `srx-proxy` `source_digest` re-check, `srxd` session ledger scoping, `WeightCasStore` sidecar/TOCTOU checks, `ResourceLeaseBroker` single-GPU partial `UNIQUE` index, `2,000 ms` `soft_unload` + `5,000 ms` reap, and `srx-kernel::lease::apply_worker_crash` quarantine fallback. Add `cargo xtask bench local-16gb` for `Lane2` HIL verification.

---

### Verification Plan

Verification follows `VerifyLane` and `Bucket D` / `Bucket N` rules in [specs/verify.md](../specs/verify.md):

* **Compilation, Crate Wall, and License Gates (`Lane0` / CI, `Bucket D`):**
  * `cargo check --workspace` (`< 200 ms` incremental budget; zero GPU crates in default graph). Note: avoid `cargo check/test --workspace --all-features`, which would pull `local-infer` into the default `target/` dir.
  * `cargo tree -p srx-agent --all-features` and `cargo tree -p srx-llm --no-default-features` verifying zero `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `hf-hub`, `rusqlite`, `srx-store`, `srx-sys`, `srx-sandbox`, or `wasmtime`.
  * `cargo build -p srx-llm --bin srx-llm-local --features local-infer --target-dir target/local-infer` and `cargo test -p srx-llm --features local-infer --target-dir target/local-infer`.
  * `cargo deny check licenses bans sources`.
  * `cargo clippy --workspace --all-targets -- -D warnings`.
  * `cargo xtask docs check` and `cargo xtask flow agents check`.
* **Deterministic Unit, Property, Replay, and DST Gates (`Lane0` and `Lane1`, `Bucket D`):**
  * `cargo test -p srx-policy -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-sandbox -p srx-store -p srx-kernel -p srxd -p srx-llm -p srx-agent`.
  * Deterministic simulation (`V-LLM-01` through `V-LLM-16`): widened `inv-5a` (`Agent`/`Worker`/`Plugin` + `CallMcp`, `declassified == true`), spoofed `:8080` rejection, `Ollama` `:cloud` rejection, `LinearSecretMatcher` block-on-match (`match_count`), `srx-proxy` `source_digest` verification, single-`socketpair` `<= 50 ms` cancel under `16 MiB` prompt load (flagging if a second control channel is needed), `2,000 ms` `soft_unload` + `5,000 ms` reap, and `5`-in-`60 s` stable-ID quarantine fallback.
* **Hardware-in-the-Loop 16 GiB Soak and Parity Gates (`Lane2` / Release CI, `Bucket N`):**
  * Run `srx bench --verify-16gb` (`cargo xtask bench local-16gb`) on a 16 GiB Apple Silicon SKU (`>= 100 GB/s`) with concurrent `cargo check` + `rust-analyzer` for 30 minutes.
  * Pass criteria:
    * `EditPredict` (`<= 2K` ctx, `3B–4B Q4` default): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s`.
    * `Quick` / `LocalPrivate` (`<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, `>= 20–25 tok/s`, valid tool JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
    * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in, `soft_unload` p95 `<= 2 s`, `100%` reaped `<= 5 s`.
    * Phase 2 gate: `srx-llm-local` hits `>= 85%` tok/s and `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`.

---

*Drafted with EGM*
