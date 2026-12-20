# Local-First Hybrid LLM Inference for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Proposed (Stage 7 Critic Findings Resolved)
* **Date:** 2026-12-20
* **Standard:** ASD-STE100 Issue 9

---

## Overview

Sharbh currently depends on closed cloud LLM providers for default agent tasks. This design shifts Sharbh to a two-phase, hybrid local-first inference architecture sized for a 16 GiB unified-memory laptop.

Fast triage (`Quick`), inline edit predictions (`EditPredict` / `Zeta2`-class), and private tasks (`LocalPrivate`) run locally by default. Multi-file work (`Standard`) offers a `/setup` choice between `Local-Only` and `Hybrid`. Complex planning (`Deep`) stays an explicit opt-in cloud fallback.

Phase 1 hardens open-source `Interop` runtimes (`llama-server`, `Ollama`, `mlx-lm`, and `vllm`) behind airgap, stream, and memory-lease walls. Phase 2 builds a `< 25 MiB`, `#![forbid(unsafe_code)]` pure-Rust control plane in `srx-llm`. It adds `< 1 ms` weight header analysis, immutable SHA-256 weight storage, and offline memory calibration. Phase 2 isolates `mistral.rs` and `llguidance` inside a separate `srx-llm-local` binary (`required-features = ["local-infer"]`). This keeps the frozen 44-crate workspace cap. Promotion occurs only after `srx-llm-local` passes 16 GiB parity gates against `llama-server` and `mlx-lm`. Typed contracts use `serde::DeserializeOwned`, `schemars::JsonSchema`, a blanket `SrxContract` trait, `llguidance`, and a pure-Rust Schema-Aligned Parser (`SAP`). Workflows use passive config, `srx-kernel::dag`, and deferred `v0.4.0` `WASI 0.3`. Sharbh does not build a custom agentic language.

## The Problem

Four concrete defects block local-first execution in Sharbh today:

1. **Cloud dependence raises cost, latency, and egress risk:** Default agent loops route to remote APIs through `srx-proxy` ([adr/0006-transport.md](../adr/0006-transport.md)). High-frequency tasks cause remote latency, token spend, and needless code egress.
2. **Broken local transport and discovery stubs:** `LoopbackProxyTransport` ([crates/srx-llm/src/probe.rs](../crates/srx-llm/src/probe.rs)) posts non-standard JSON to `/v1/complete`. It lacks SSE streaming, mid-token cancel, and real token counts (`len / 4`). Its `soft_unload()` performs nothing. `LocalEndpointProbe` omits `mlx-lm` and connects over raw TCP with no HTTP fingerprint.
3. **Unenforced airgap and privacy walls:** In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` skips denial when `context.declassified` is true. It also checks only `Srx::Agent`, omitting `Srx::Worker`, `Srx::Plugin`, and `CallMcp`. `LocalEndpointProbe` marks every open loopback port `airgap_local_safe: true`. SSH tunnels or ambient daemons can exfiltrate code under `AirgapLocal`.
4. **OOM and swap-thrash risk on 16 GiB laptops:** `VramLeaseGuard` ([crates/srx-llm/src/guard.rs](../crates/srx-llm/src/guard.rs)) subtracts a fixed `6,144 MiB` reserve from `16,384 MiB`. That leaves an unrealistic `10,240 MiB` budget. On a 16 GiB laptop, OS (`4.0–5.5 GiB`), Sharbh (`~0.5 GiB`), `rust-analyzer` (`1.0–2.0 GiB`), and `cargo check` (`1.5–3.5 GiB`) consume `7.0–11.5 GiB`. Free memory drops to `4.5–9.0 GiB`. With a `2.5 GiB` spike reserve, active LLM working set must stay `<= 4.5 GiB`. Also, `VramLeaseGuard` bypasses `srxd`'s `ResourceLeaseBroker` ([crates/srx-kernel/src/broker.rs](../crates/srx-kernel/src/broker.rs)).

## Goals

* **Local-first default routes:** Route `Quick`, `EditPredict`, and `LocalPrivate` to local engines by default. Offer `/setup` choice for `Standard` (`Local-Only` vs. `Hybrid`). Keep `Deep` cloud calls as opt-in fallback.
* **Complete airgap and fail-closed privacy:** Fix `baseline.cedar` `inv-5a` for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin`, plus `CallMcp`, without a `declassified` bypass. Permit only `SupervisedAirgap` workers under `EgressTier::AirgapLocal`. Block cloud egress for `ModelIntent::LocalPrivate` under every `EgressTier`. Gate online escalation on `LinearSecretMatcher` block-on-match and signed `DeclassificationReceipt`.
* **16 GiB memory coexistence:** Enforce one heavy GPU model lease (`> 512 MiB` `GpuVramBytes`) under `srxd::ResourceLeaseBroker`. Allow CPU-only `srx-onnx` (`<= 120 MiB`) at `Nominal` pressure. Target `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in over a 30-minute build soak, `soft_unload` p95 `<= 2 s`, and `100%` reap `<= 5 s`.
* **Interactive latency and tool accuracy (16 GiB Apple Silicon, `>= 100 GB/s` SKU):**
  * `EditPredict` (`Slot 0`, `<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, decode `>= 30 tok/s` (`3B–4B Q4`) or `>= 15–20 tok/s` (`7B–8B Q4`).
  * `Quick` / `LocalPrivate` (`Slot 1`, `<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, decode `>= 20–25 tok/s`, valid tool-call JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%` on the Sharbh holdout corpus.
* **Pure-Rust control plane and gated worker:** Keep `srx-llm` `< 25 MiB` RSS and `#![forbid(unsafe_code)]`. Store verified weights in an immutable `0700` SHA-256 `WeightCasStore`. Size models with `< 1 ms` header geometry and offline calibration. Keep the 44-crate cap with a separate `srx-llm-local` `[[bin]]` (`required-features = ["local-infer"]`). Promote `srx-llm-local` after `cargo-deny` passes and it hits `>= 85%` tok/s and `<= 105%` peak RSS of `llama-server` / `mlx-lm`.
* **Pure-Rust contracts without a DSL:** Supersede `BAML` (remove `$BAML_HOME/bridges` binary downloads). Use `serde::DeserializeOwned`, `schemars::JsonSchema`, blanket `SrxContract`, `llguidance`, and fail-closed `SAP`.
* **Bootstrap, telemetry, and rollback:** Ship `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm reset-quarantine`, `srx config migrate --backup`, `srx config restore <backup>`, and `[llm] engine = "interop"` rollback.

## Non-Goals

* **No bespoke Phase 3 language or compiler:** Sharbh does not build a custom agentic DSL that compiles to Rust or WASI.
* **No concurrent multi-model GPU residency on `<= 16 GiB` hosts:** Neural draft models wait for `>= 32 GiB` profiles. `16 GiB` hosts use zero-VRAM buffer/AST n-gram lookup drafting.
* **No static quantization catalog:** Sharbh does not maintain manual RAM or MoE tables for hundreds of GGUF or MLX files.
* **No unmanaged loopback daemons under `AirgapLocal`:** Ambient `Ollama`, `mlx-lm`, `lm-studio`, or `vllm` servers do not serve `EgressTier::AirgapLocal`.
* **No C/C++ FFI inside `srx-llm`:** `llama.cpp` stays out-of-process (`Interop`). Rust workers do not link `ggml` or `llama-cpp-2`.
* **No `Bucket N` model benchmarks in `VerifyLane::Lane0`:** Fast `< 200 ms` `cargo check` loops do not execute model inference or memory soaks.

## Open Questions

None. Transport, worker IPC, weight confinement, and contract decisions are settled:
* One dedicated `hyper 1.x` local HTTP/SSE/UDS client lives inside `srx-llm`.
* `srx-llm` talks to `srx-llm-local` over dual inherited anonymous `socketpair`s (non-blocking data channel up to `16 MiB` plus a dedicated priority control channel for `Cancel` and `LeaseRevoke`).
* Per-model read-only OS sandbox subpath confinement grants `WeightCasStore` access, with optional Unix `SCM_RIGHTS` FD passing for single-file GGUF.

## Critical User Journeys (CUJs)

### CUJ 1: First-Run Local Bootstrap (Online and Airgapped Offline)

* **Given:** A developer installs Sharbh on a 16 GiB laptop without local weights. Case A is online. Case B is airgapped with a GGUF file on disk.
* **When:** The user runs `srx doctor --verify-local` (Case A) or `srx model import /path/to/model.gguf` (Case B), then sends a `Quick` prompt.
* **Then:**
  * Case A checks free RAM, reports local engines (`Ollama`, `mlx-lm`, `lm-studio`, `vllm`), or offers a SHA-256-pinned download with disk and RAM disclosure. It verifies checksum on ingest into `WeightCasStore` and passes a smoke test.
  * Case B checks free disk and quota, hashes the GGUF once into `WeightCasStore` via atomic temp-write, `fsync`, and rename, reads header geometry in `< 1 ms`, confirms 16 GiB fit, and serves the prompt offline.

### CUJ 2: Inline `EditPredict` Alongside `cargo check` on 16 GiB Hardware

* **Given:** A developer edits a 22-crate Rust workspace on a 16 GiB Apple Silicon laptop (`>= 100 GB/s`) with `rust-analyzer` active and one resident coding model (`3B–4B Q4` default, or `7B Q4` with `4K–8K` `Q4_0` KV).
* **When:** The user types rapidly while `cargo check` runs in a terminal pane (`OSC 133` build start).
* **Then:**
  * `EditPredict` runs in priority `Slot 0` (`<= 2K` ctx) with zero-VRAM buffer/AST n-gram lookup drafting. It preempts `Slot 1` at token boundaries (`<= 50 ms`) and targets `<= 250 ms` p95 TTFT.
  * `OSC 133` raises `srxd` memory pressure polling from `500 ms` to `50 ms`. If pressure rises to `Elevated`, `srxd::ResourceLeaseBroker` asks `srx-llm` to shrink or erase idle `Slot 1` KV cache and mark worker buffers purgeable. Sharbh shows a non-blocking notice instead of triggering Jetsam kills or `>= 10 MB/s` swap thrash.

### CUJ 3: Fail-Closed Local Stall and Online Cloud Escalation

* **Given:** A developer runs in online `Hybrid` mode (`EgressTier::InternetRelay`) and hits repeated verification failures on a multi-file task.
* **When:** `LoopThrashGuard` trips after local retries fail.
* **Then:**
  * Sharbh does not downgrade to a smaller local quant for a capability stall. It does not send code to a cloud API silently.
  * `srxd` runs `LinearSecretMatcher` over the candidate payload. Any match blocks cloud escalation and shows the matched secret category.
  * On a clean pass, Sharbh shows a `CloudEscalationCard` with exact file paths, scrubbed token count, canonical post-redaction `source_digest`, target provider/model, and `expires_ns` TTL.
  * Approval reuses a signed `DeclassificationReceipt` (`destination_scope` pinned to the target model, `TaskUsdCap` enforcing spend). Denial or non-interactive CI exits non-zero with zero egress.

### CUJ 4: Airgap Enforcement Against Ambient or Spoofed Loopback Ports

* **Given:** An operator sets `EgressTier::AirgapLocal` on a host running ambient `Ollama` on `:11434` and an SSH tunnel on `127.0.0.1:8080`.
* **When:** An agent, worker, or plugin sends a `Quick` or `LocalPrivate` turn, or passes `context.declassified = true` to a cloud endpoint or MCP server.
* **Then:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) denies remote egress and `CallMcp` for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` regardless of `context.declassified`.
  * `srx-llm` ignores both ambient `Ollama` and the spoofed `:8080` listener. It routes only to a `SupervisedAirgap` worker isolated in `srx-sandbox` with verified `WeightCasStore` weights.
  * If no verified local model or supervised worker exists, the turn fails closed with offline recovery steps (`srx model import`, context trim, or build pause).

### CUJ 5: Benchmark-Gated Phase 2 Promotion and Rollback

* **Given:** Phase 1 runs on supervised `llama-server`, and the operator enables Phase 2 (`srx-llm-local`) for evaluation.
* **When:** `srx bench --verify-16gb` runs alongside `cargo check`, or a GPU fault crashes `srx-llm-local`.
* **Then:**
  * `srx-llm-local` becomes the default only after it passes every gate (`>= 85%` tok/s, `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`, `>= 99.5%` valid tool JSON, `>= 95%` semantic accuracy, `0` OOMs).
  * If `srx-llm-local` crashes 5 times within `60 s` (keyed to stable logical engine ID `srx-llm-local`), `srx-llm` stays alive (`< 25 MiB` RSS) and writes a redacted crash envelope via `srxd`. It aborts in-flight streams with partial deltas and falls back to `llama-server` only after verifying binary presence and GGUF compatibility.

---

## Technical Plan (Architecture)

### 1. Two-Plane Process Topology and Crate Isolation

Sharbh separates local inference into a memory-safe control plane (`srx-llm`, `< 25 MiB` RSS, `#![forbid(unsafe_code)]`) and crash-isolated workers. `srx-agent` drops its Cargo dependency on `srx-llm` ([crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml)) and speaks `srx-proto` IPC. Cargo feature unification cannot pull GPU or `unsafe` crates into `srx-agent`, `srx-llm`, or `srxd`.

`srx-llm-local` compiles as a second `[[bin]]` inside `crates/srx-llm` (`required-features = ["local-infer"]`, `--target-dir target/local-infer`, zero `local-infer` cfg in `lib.rs`). This keeps the frozen 44-crate workspace cap ([specs/README.md](../specs/README.md)).

```mermaid
flowchart TD
    Agent["srx-agent (No Cargo dep on srx-llm)"] -->|"srx-proto UDS IPC"| Srxd["srxd Control Plane (Single DB Writer)"]
    Srxd --> Cedar["CedarPolicyEngine (inv-5a AirgapLocal)"]
    Srxd --> Secret["LinearSecretMatcher (block-on-match)"]
    Srxd --> Broker["ResourceLeaseBroker (Single Host Authority)"]
    Sys["srx-sys (forbid unsafe, Linux PSI)"] -->|"Safe pressure metrics"| Broker
    SboxSys["srx-sandbox-sys (deny unsafe, macOS FFI)"] -->|"os_proc_available_memory and libproc"| Broker
    Broker -->|"LeaseGrant / LeaseRevoke (2s grace, 5s reap)"| SrxLlm["srx-llm (under 25 MiB, forbid unsafe)"]
    SrxLlm --> Router["IntentRouter and EscalationGate"]
    SrxLlm --> Fit["HeaderFitPredictor and YAML Calibration"]
    SrxLlm --> Cas["WeightCasStore (0700 dir, 0400 files)"]
    SrxLlm --> Draft["BufferNgramDrafter (0 MiB VRAM)"]
    subgraph Sandbox["srx-sandbox (Zero-Network Profile and Per-Model RO Subpath)"]
        LocalBin["srx-llm-local (mistral.rs and llguidance)"]
        SupLlama["SupervisedAirgap llama-server (--no-webui)"]
    end
    Router -->|"Airgap and Phase 2: dual async socketpair"| LocalBin
    Router -->|"Airgap and Phase 1: UDS or loopback with key"| SupLlama
    Router -->|"Online Only: loopback HTTP via hyper 1.x"| Disc["DiscoveredBestEffort (Ollama, mlx-lm, lm-studio, vllm)"]
    Router -->|"Deep or Approved Escalation: .no_auth()"| Cloud["CloudTransport (opencode-ai to srx-proxy)"]
```

This design reconciles the `< 50 MB` limit in [specs/agent.md](../specs/agent.md) and [specs/kernel.md](../specs/kernel.md) down to `< 25 MiB` for `srx-llm` and amends [adr/0006-transport.md](../adr/0006-transport.md) to split `LocalInferenceBackend` and `HyperLocalClient` from `CloudTransport`. It also updates `specs/agent.md` to document `stream()`.

### 2. Security Boundaries, Routing Truth Table, and Airgap Enforcement

#### 2.1 Complete `AirgapLocal` Policy Fix
In [baseline.cedar](../crates/srx-policy/policies/baseline.cedar), `inv-5a-airgap-forbid-egress` removes `&& !context.declassified`. It also widens `principal` from `Srx::Agent` to all non-human principals (`Srx::Agent`, `Srx::Worker`, `Srx::Plugin`) and adds `Srx::Action::"CallMcp"` beside `EgressHttp`, `CallA2a`, `InjectSecret`, and `InstallPlugin`. When `context.axes.egressTier == "AirgapLocal"`, Cedar denies those actions regardless of `context.declassified`. Inside `srx-llm`, `AirgapLlmGate` blocks remote transport for `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate` under every `EgressTier`.

#### 2.2 Runtime Security Classes (`SupervisedAirgap` vs. `DiscoveredBestEffort`)
`LocalEndpointProbe` removes raw TCP `airgap_local_safe: true` tagging and splits local engines into two classes. It checks both `127.0.0.1` and `::1` and disambiguates `llama-server` vs. `mlx-lm` on port `:8080` through HTTP response fingerprints:

| Runtime Class | Engines | Transport and Auth | Allowed in `AirgapLocal`? | Lifecycle Ownership |
| :--- | :--- | :--- | :--- | :--- |
| **`SupervisedAirgap`** | `srx-llm-local` (Phase 2), `llama-server` (Phase 1) | Dual anonymous `socketpair` (`srx-llm-local`); probed `AF_UNIX` in `0700` dir (`umask(0o177)`) or ephemeral `127.0.0.1:0` with 256-bit `--api-key-file` (`llama-server`); spawned inside `srx-sandbox` zero-network profile | **Yes** (sole permitted class) | Sharbh owns launch, `soft_unload`, crash quarantine (`5` in `60 s` on stable engine ID), and teardown |
| **`DiscoveredBestEffort`** | User `Ollama` (`:11434`), `mlx-lm` (`:8080`), `lm-studio` (`:1234`), `vllm` (`:8000`) | Loopback HTTP/1.1 (`127.0.0.1` / `::1`) via `hyper 1.x` after `< 150 ms` HTTP fingerprint (`/v1/models`, `/api/tags`, `/health`) plus `libproc` / `/proc` PID-to-binary check | **No** (hard-blocked) | Read-only discovery; rejects Ollama `:cloud` and auto-pull tags; queries `/api/ps` for memory accounting |

#### 2.3 Deterministic Routing and Escalation Truth Table

`EgressTier` variants match [crates/srx-proto/src/policy.rs](../crates/srx-proto/src/policy.rs): `AirgapLocal`, `LanVpnMesh`, and `InternetRelay`.

| `ModelIntent` | `EgressTier` | Primary Target | On Memory Pressure | On Capability / Grammar / Verification Stall |
| :--- | :--- | :--- | :--- | :--- |
| `EditPredict` (`Zeta2`) | Any | Resident model `Slot 0` (`<= 2K`) + `BufferNgramDrafter` | Trim context / pause during build (non-blocking notice) | Cancel or abstain; never prompt for cloud |
| `Quick` | `AirgapLocal` | `SupervisedAirgap` `Slot 1` | Smaller local quant / context cap / queue | Fail closed with offline recovery hint |
| `Quick` | `LanVpnMesh` | Local or approved LAN/VPN mesh endpoint | Smaller local quant / context cap | Fail closed; block public cloud unless tier changes |
| `Quick` | `InternetRelay` | Local (`SupervisedAirgap` or `DiscoveredBestEffort`) | Smaller local quant / context cap | `CloudEscalationCard` -> `DeclassificationReceipt` -> cloud |
| `LocalPrivate` | Any | `SupervisedAirgap` `Slot 1` (local only) | Smaller local quant / context cap / pause build | Fail closed; cloud escalation forbidden under every tier |
| `Standard` | `InternetRelay` | `/setup` profile (`Local-Only` vs. `Hybrid`) | Smaller local quant / context cap (if local) | `Local-Only`: fail closed; `Hybrid`: `CloudEscalationCard` -> `DeclassificationReceipt` |
| `Standard` | `LanVpnMesh` | Local or approved LAN/VPN mesh endpoint | Smaller local quant / context cap | Fail closed; block public cloud unless tier changes |
| `Verify` | `AirgapLocal` / `16 GiB` | Distinct model family if resident, else `Hold` | Queue or yield | Return `Hold` with distinct-family advisory; no silent self-verification |
| `Verify` | `InternetRelay` | Distinct provider family via `srx-proxy` | N/A | Requires `DeclassificationReceipt` before cloud call |
| `Deep` | `InternetRelay` | Opt-in `CloudTransport` (`opencode-ai` -> `srx-proxy`) | N/A | `StickyCredentialPool` cooldown / rotation |
| `Deep` | `LanVpnMesh` | Best local or approved LAN/VPN mesh model | Context cap / queue | Fail closed; block public cloud |
| `Deep` | `AirgapLocal` | `SupervisedAirgap` (best resident local model) | Context cap / queue | Fail closed; zero cloud egress |

Every online local-to-cloud escalation runs `srx_policy::LinearSecretMatcher` inside `srxd` (keeping `cedar-policy` out of `srx-llm` to preserve `< 25 MiB` RSS). **Rule:** Any `LinearSecretMatcher` match blocks escalation immediately; Sharbh never redacts silently and forwards context. Note the current 18-literal-prefix baseline in [crates/srx-policy/src/secrets.rs](../crates/srx-policy/src/secrets.rs) (missing `AIza`, JWT `eyJ`, DB URIs, and `.env` values); expanding patterns is tracked as a follow-up item before GA.

Phase 1 reuses existing `DeclassificationReceipt` (`{ receipt_id, source_digest, destination_scope, action_risk, approved_by, expires_ns, signature }`) unchanged:
* `source_digest` binds the canonical post-redaction payload plus the sorted allowed file-list digest.
* `destination_scope` pins the target provider and model identifier.
* `expires_ns` bounds TTL, and existing `TaskUsdCap` enforces spend limits.
* `srx-proxy` re-verifies `source_digest` against the wire body before egress and marks `receipt_id` consumed (or scoped with max-turn and TTL revocation).
* Multi-turn tasks re-run `LinearSecretMatcher` and `referenced_files ⊆ allowed_file_paths` on every turn. Any scope expansion triggers a delta `CloudEscalationCard`. Non-interactive CI fails fast with a non-zero exit code unless a pre-authorized receipt exists.

### 3. Single-Authority 16 GiB Unified-Memory Architecture

#### 3.1 `srxd::ResourceLeaseBroker`, Priority Slots, and Live OS Pressure
`srxd` implements `ResourceLeaseBroker` on `KernelStore` over `resource_grants` ([crates/srx-store/src/ddl.rs](../crates/srx-store/src/ddl.rs)). It adds `pid`, `state`, and a partial `UNIQUE` index limiting heavy `GpuVramBytes` (`> 512 MiB`) leases to one active holder on `<= 16 GiB` hosts. CPU-only `srx-onnx` (`<= 120 MiB`) can co-reside at `Nominal` pressure.

`crates/srx-proto/src/version.rs` reserves new `rpc_kind` IDs: `CMD_LEASE_REQUEST` (`0x0017`), `CMD_LEASE_RELEASE` (`0x0018`), `CMD_LEASE_STATUS` (`0x0019`), `CMD_PRESSURE_UPDATE` (`0x001A`), `CMD_LLM_POOL_SYNC` (`0x001B`), and `CMD_AUDIT_ENVELOPE` (`0x001C`).

Platform memory isolation respects existing crate safety walls:
* `srx-sys` stays `#![forbid(unsafe_code)]` and zero-GPU. It reads Linux `/proc/pressure/memory`, `/proc/meminfo`, and cgroup v2 `memory.current` in safe Rust.
* Existing `#![deny(unsafe_code)]` `srx-sandbox-sys` ([crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs)) hosts minimal macOS `os_proc_available_memory` and `libproc` PID-to-binary FFI.
* Metal `recommendedMaxWorkingSetSize` headroom is reported solely by `srx-llm-local` over IPC. `srxd` never links Apple Metal.

`16 GiB` arithmetic and coexistence rules:
* **Budget:** OS/WindowServer (`4.0–5.5 GiB`) + Sharbh (`~0.5 GiB`) + `rust-analyzer` (`1.0–2.0 GiB`) + `cargo check` (`1.5–3.5 GiB`) = `7.0–11.5 GiB`. That leaves `4.5–9.0 GiB` free. Reserving a `2.5 GiB` spike margin caps heavy active-build LLM working sets at **`<= 4.5 GiB`** (`<= 6.5 GiB` idle). Practical defaults are `3B–4B Q4`, or `7B Q4` with `4K–8K` `Q4_0` KV shrunk on `PressureLevel::Elevated`.
* **Two priority KV slots:** Sharbh segments the single resident model on `<= 16 GiB` hosts into `Slot 0` (`Interactive`, `<= 2K` token cap for `EditPredict`) and `Slot 1` (`Foreground`, `<= 8K–14K` tokens for `Quick`/`Standard`/`LocalPrivate`). `Slot 0` preempts `Slot 1` at token boundaries (`<= 50 ms`), eliminating model swaps and `30 s` hysteresis stalls.
* **Pressure and teardown:** `OSC 133` build start fires after `cargo check` execs, so Sharbh uses it to arm faster `srxd` pressure polling (`500 ms -> 50 ms`) instead of mutating `CARGO_BUILD_JOBS`. Workers reclaim memory internally: `MTLPurgeableState::Volatile` / `MADV_FREE_REUSABLE` in `srx-llm-local` (macOS), `POST /slots/{id}?action=erase` in `llama-server`, and `MADV_DONTNEED` solely for Linux CPU `mmap` weights. `soft_unload` grace timeout shrinks from `5,000 ms` to **`2,000 ms`** so graceful unload plus `killpg`/JobObject plus `waitpid` fit inside `5,000 ms`.
* **Typed errors:** Split `LlmError::InsufficientMemory` into `InsufficientMemory { required_mib, budget_mib }`, `UnsupportedKvQuant { quant }`, `ResidencyHysteresisActive { retry_after_ms }`, and `PromptTooLarge { bytes, cap_bytes }`.

#### 3.2 `HeaderFitPredictor` and Machine-Local Calibration
`srx-llm` inspects GGUF and safetensors headers in `< 1 ms` using bounded pure-Rust `Read + Seek` (`<= 16 MiB` header cap, `checked_*` arithmetic, zero `unsafe`, via `srx_sys::OsFs::read_capped_under`). It extracts tensor byte sizes, MoE `expert_count` / `expert_used_count`, and GQA KV geometry to compute a memory floor. Embedded GGUF Jinja2 `tokenizer.chat_template` strings carry `TrustRank::UntrustedExternal`; pinned templates override them.

Completed runs record `(model_sha256, ctx_len, kv_quant, backend_version, host_hw)` observations (`predicted_vram_bytes`, `observed_peak_rss_bytes`, `ttft_ms`, `decode_tok_per_s`) in **`$XDG_CACHE_HOME/sharbh/llm-calibration.yaml`**, not checkpoint-rewindable `srx-kernel.db`. After 5+ samples, Sharbh computes the 90th-percentile peak RSS margin to tune scratchpad overhead offline. Uncalibrated models start at an `8K` cap and expand after two clean runs confirm headroom.

#### 3.3 Immutable `WeightCasStore` and Zero-VRAM Drafting
* **`WeightCasStore`:** `srx model import` and resumable pulls check free disk space and `[llm] weight_cache_quota_gb` before transfer. They stream-verify SHA-256 (`64 KiB` buffer) into a temporary file, `fsync`, and atomically rename into an operator-owned `0700` dir with `0400` read-only files (`O_NOFOLLOW`), plus an immutable metadata sidecar.
* **Per-model sandbox confinement:** Each `SupervisedAirgap` worker's OS sandbox (`Seatbelt` subpath, `Landlock` `READ_FILE`, or Windows AppContainer read-only ACL) grants read access solely to one model directory after verifying `(dev, ino)` before spawn. At load time (`< 5 ms`), Sharbh verifies `(dev, ino, byte_size, mtime_ns)` against the ingest-time sidecar and raises `WeightDigestMismatch` on any discrepancy. `SCM_RIGHTS` `O_RDONLY` FD passing acts only as an optional Unix single-file GGUF fast path for `srx-llm-local` (`MAX_ANCILLARY_FDS = 4`).
* **`BufferNgramDrafter`:** On `<= 16 GiB` hosts, `EditPredict` pairs the resident model with open-buffer plus `Tree-sitter` AST n-gram lookup drafting (`0 MiB` extra VRAM). Neural draft models stay deferred to `>= 32 GiB` profiles.

### 4. Transport, Worker IPC, and Wire Contracts

#### 4.1 Local and Cloud Transport Traits
```rust
/// Incremental stream item emitted by local and cloud backends.
pub enum StreamEvent {
    Delta { seq: u64, text: String },
    Completed { usage: LlmUsage },
}

/// First-party local engine trait (llama-server, Ollama, mlx-lm, lm-studio, vllm, srx-llm-local).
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

#### 4.2 Phase 1 `HyperLocalClient` and Phase 2 Dual-`socketpair` IPC
* **Phase 1 (`HyperLocalClient`):** One dedicated `hyper 1.x`, `hyper-util`, and `http-body-util` client inside `srx-llm` drives `llama-server`, `Ollama`, `mlx-lm`, `lm-studio`, and `vllm`. It parses SSE streams, aborts canceled requests in `<= 50 ms`, reads native token counts (`prompt_eval_count`, `eval_count`, `cache_n`), and executes `soft_unload` (`keep_alive: 0` for Ollama, slot erase or `SIGTERM` for `llama-server`). For `llama-server`, Sharbh probes `--help` at launch: it uses `AF_UNIX` in a `0700` directory (`umask(0o177)`) when supported, or falls back to ephemeral `127.0.0.1:0` with a 256-bit `--api-key-file` inside `srx-sandbox` loopback-only isolation.
* **Phase 2 (`srx-llm` <-> `srx-llm-local`):** Uses non-blocking async I/O (`tokio::io::AsyncFd` or a dedicated IPC thread) over **two inherited anonymous `socketpair`s**:
  * **Data channel:** Carries one `srx-proto` `postcard` + `CRC32C` frame per message up to `MAX_FRAME_BYTES = 16 MiB`. Payloads above `16 MiB` fail with `LlmError::PromptTooLarge`.
  * **Priority control channel:** Carries `Cancel` and `LeaseRevoke` frames exclusively so priority signals never queue behind large prompts.
  * Optional Unix `SCM_RIGHTS` FD passing applies only to single-file GGUF loads inside `srx-llm-local`.

#### 4.3 Cloud Transport, Single-Writer Persistence, and Config Compatibility
* **`CloudTransport`:** `opencode-ai` (`.no_auth()`) routes opt-in `Deep` and approved escalations through `srx-proxy`. `srx-llm` never depends on `srx-store` or `rusqlite` (`srxd` is the exclusive single writer per [specs/kernel.md](../specs/kernel.md)). `StickyCredentialPool` syncs quarantine state via `CMD_LLM_POOL_SYNC`. Phase 1 adds migration columns to `llm_accounts` (`reason_code`, `consecutive_faults`, `retry_wall_ms`, `weight`), tracks `active_requests` via RAII lease guard in `CredentialPool::select()`, and marks static API key `401` responses `quarantined` (distinguishing them from OAuth `auth_expired`).
* **Wire and config skew:** Bump `PROTO_MINOR` to `1` (`1.1`) and carry `ModelIntent::EditPredict`, `TraceId`, `SpanId`, and `draft_hints` behind `ExtTlvEntry` for `N-1` compatibility. Version `.srx/config.toml` (`schema_version = 1`), preserve cloud-only profiles on upgrade, and expose `[llm] engine = "interop"` for rollback.

### 5. Pure-Rust Contract Layer (Superseding `BAML` and Phase 3 DSL)

Sharbh removes `baml-bridge` (prebuilt native library downloads) and rejects a custom Phase 3 DSL:
* **Blanket `SrxContract` + `llguidance` + fail-closed `SAP`:** `crates/srx-agent/src/contract.rs` defines a blanket `SrxContract` trait over `serde::DeserializeOwned + schemars::JsonSchema` (plus optional declarative `macro_rules! impl_srx_contract!`). `schemars` stays in `crates/srx-agent/Cargo.toml` so no `proc-macro` crate is needed and the 44-crate cap holds. Compile-time JSON schemas feed `llguidance` logit masking inside `srx-llm-local` and `llama-server`. Decoding runs **split-envelope**: a token-capped reasoning prefix precedes the tool-call / `HashAnchoredEdit` delimiter where CFG masking engages (`AgentPolicyGate` stays outside decoding). For backends without CFG masking, a ~200-LOC pure-Rust `MIT` `SAP` repairs only trailing commas, markdown fences, and unquoted JSON keys before `serde` validation. `SAP` rejects truncated strings or file paths, emits repair telemetry, and never bypasses `HashAnchoredEdit` or `Cedar`.
* **Workflows and policy:** Fallback ladders live in passive tighten-only config (`.srx/config.toml` + `ConfigLayer` lattice). Authorization invariants stay in `Cedar` (`VerifyLane 1` `cvc5`). Agent DAGs compile into [srx-kernel::dag](../crates/srx-kernel/src/dag.rs). Dynamic plugins wait on the `v0.4.0` `srx-wasm` (`WASI 0.3`) roadmap.

### 6. Observability, Local Compute Breakers, and Bootstrap CLI

Sharbh propagates 128-bit `TraceId` and 64-bit `SpanId` across `srx-agent -> srxd -> srx-llm -> srx-llm-local`. It sends audit envelopes via `CMD_AUDIT_ENVELOPE` to `srxd`, never logging raw prompt text. To avoid `synchronous = FULL` WAL amplification on rapid typing, `EditPredict` telemetry batches in memory and flushes every `5 s` or `50` events.

| Telemetry Field | Target Table / Sink | Purpose |
| :--- | :--- | :--- |
| `ttft_ms`, `prefill_ms`, `decode_ms`, `decode_tok_per_s` | `compute_receipts` (`ext_jcs`) | End-to-end latency and throughput SLIs |
| `kv_cache_bytes`, `kv_quant`, `slot_id` | `compute_receipts` (`ext_jcs`) | `Slot 0` / `Slot 1` memory residency tracking |
| `grammar_mask_ms`, `sap_repaired_kind` | `compute_receipts` (`ext_jcs`) | Mask overhead and fail-closed `SAP` audit |
| `engine_kind`, `model_sha256`, `route_decision_reason` | `srx-audit.db` (`RouteDecisionEvent`) | Explainable routing and airgap audit trail |
| `predicted_vs_observed_rss_delta` | `llm-calibration.yaml` | Offline 90th-percentile sizing calibration |

* **Local compute breakers:** Phase 1 keeps the frozen 5-value `breaker_events.kind` `CHECK` constraint (`AttemptCap`, `TaskUsdCap`, `CampaignUsdCap`, `SystemicFaultStreak`, `RollingCleanRate`). `$0` local runaway loops trigger `AttemptCap`, `LoopThrashGuard`, and per-turn timeouts plus thermal/battery `EditPredict` backoff. Dedicated `TaskComputeSecondsCap` and `TaskLocalTokenCap` DDL columns defer to a future `schema_ver` migration.
* **Operator CLI:** `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm status --json`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, `srx config migrate --backup`, `srx config restore <backup>`, and `srx bench --verify-16gb`.

---

## Alternatives Considered

### Alternative A: Bespoke Phase 3 Agentic Programming Language

* **Pros:** Unifies prompt templates, output schemas, routing policies, and multi-agent workflows in one syntax.
* **Cons:** Requires maintaining a parser, typechecker, compiler, formatter, LSP, and debugger at `v0.1.0-alpha.2`. Conflicts with [adr/0007-sandbox.md](../adr/0007-sandbox.md) (`psychoscript` cut, `WASI 0.3` deferred to `v0.4.0`). Small local models lack pretraining coverage in custom DSLs. Repo DSL routing weakens `TrustedRepoHead` tighten-only security.
* **Disposition:** Rejected. Blanket `SrxContract`, `llguidance`, fail-closed `SAP`, passive config, `Cedar`, and `srx-kernel::dag` cover these requirements with zero compiler cost.

### Alternative B: Dedicated 45th Workspace Crate for `srx-llm-local`

* **Pros:** Isolates GPU and `mistral.rs` dependencies in a separate `Cargo.toml` package.
* **Cons:** Breaks the frozen 44-crate workspace cap in [specs/README.md](../specs/README.md) and [features/freeze.md](../features/freeze.md) without adding OS isolation beyond a separate binary.
* **Disposition:** Rejected. Decoupling `srx-agent -> srx-llm` and compiling `srx-llm-local` as a separate `[[bin]]` (`required-features = ["local-infer"]`, `--target-dir target/local-infer`) preserves the 44-crate cap and prevents Cargo feature unification.

### Alternative C: Neural Speculative Draft Models on 16 GiB Hosts

* **Pros:** Neural draft models accelerate greenfield generation on high-VRAM hosts.
* **Cons:** A `7B Q4` target (`~4.5–5.5 GiB` with `4K–8K` `Q4_0` KV) plus a `1.5B` draft (`~1.3 GiB`) exceeds the `<= 4.5 GiB` active-build working set on 16 GiB laptops, causing Jetsam kills or swap thrash.
* **Disposition:** Rejected. `<= 16 GiB` hosts enforce one heavy GPU model plus zero-VRAM buffer/AST n-gram lookup drafting; neural draft models defer to `>= 32 GiB`.

### Alternative D: Ambient `Ollama` or `mlx-lm` Under `EgressTier::AirgapLocal`

* **Pros:** Reuses user-installed daemons offline without importing weights into `WeightCasStore`.
* **Cons:** Ambient daemons run outside `srx-sandbox`, retain internet egress for model pulls or `:cloud` tags, and allocate KV memory outside `srxd::ResourceLeaseBroker`.
* **Disposition:** Rejected. `EgressTier::AirgapLocal` permits only `SupervisedAirgap` workers.

### Alternative E: Per-Turn Cloud Escalation Prompts Only

* **Pros:** Restricts user consent to one request per prompt.
* **Cons:** Multi-step tasks create blocking dialog fatigue and reflexive approval clicks.
* **Disposition:** Rejected. Online escalation reuses a `LinearSecretMatcher`-verified, `source_digest`-bound, `destination_scope`-pinned, TTL-bounded `DeclassificationReceipt` under `TaskUsdCap`.

### Alternative F: Keeping `BAML` (`baml-bridge`) as `Foundation`

* **Pros:** Reuses an upstream schema-aligned parser without local code.
* **Cons:** `baml-bridge` fetches prebuilt shared libraries into `$BAML_HOME/bridges` ([design/baml/README.md](./baml/README.md)), breaking airgapped builds and Cargo SBOM auditing.
* **Disposition:** Rejected. `design/baml/README.md` flips to `Supersede` in favor of blanket `SrxContract`, `llguidance`, and fail-closed `SAP`.

### Alternative G: Linking `llama.cpp` via C++ FFI (`llama-cpp-2`)

* **Pros:** Removes loopback HTTP framing overhead.
* **Cons:** Violates `#![forbid(unsafe_code)]`, pulls C++/CUDA/Vulkan toolchains into the workspace, and lets C++ faults abort `srx-llm` ([design/llama-cpp/README.md](./llama-cpp/README.md)).
* **Disposition:** Rejected. `llama-server` remains strictly out-of-process (`Interop`).

### Alternative H: Static `VramLeaseGuard` Headroom and Manual Quantization Catalogs

* **Pros:** Avoids writing a header parser or calibration file.
* **Cons:** Fixed `OS_HEADROOM_MB` ignores live `cargo check` and LSP load; manual catalogs go stale quickly and miss MoE active-versus-total parameter sizing.
* **Disposition:** Rejected. Replaced by `HeaderFitPredictor`, `srxd::ResourceLeaseBroker`, and `$XDG_CACHE_HOME/sharbh/llm-calibration.yaml`.

### Alternative I: Split `opencode-ai` (TCP) and `hyper` (UDS) Local HTTP Stack

* **Pros:** Reuses `opencode-ai`'s SSE parser for TCP local endpoints.
* **Cons:** Splits local HTTP across two stacks because `opencode-ai` lacks UDS and eviction endpoints, and ties local stability to pre-1.0 `opencode-ai`.
* **Disposition:** Rejected. One `hyper 1.x` client handles all local engines; `opencode-ai` handles `CloudTransport` only.

### Alternative J: `SCM_RIGHTS` Temp-File Handoff for All Prompts `> 64 KiB`

* **Pros:** Sends large prompts in one metadata frame.
* **Cons:** macOS lacks `memfd_create`, forcing temp-file staging, extra sandbox write grants, and crash-cleanup risk on Windows.
* **Disposition:** Rejected. Private `srx-llm <-> srx-llm-local` IPC uses a non-blocking async data channel (`<= 16 MiB`) paired with a separate priority control `socketpair`. Optional Unix `SCM_RIGHTS` applies only to single-file GGUF weights.

### Retained Baseline Option

* **Supervised `Interop` (`llama-server` / `Ollama` / `mlx-lm` / `vllm`) without `mistral.rs`:**
  * **Pros:** Day-one model coverage and zero GPU compile cost inside Sharbh.
  * **Cons:** Needs external binaries and offers looser `llguidance` and slot control than a native worker.
  * **Disposition:** Retained as the Phase 1 baseline and Phase 2 exit-gate benchmark. If `srx-llm-local` misses `>= 85%` tok/s or `<= 105%` peak RSS on 16 GiB hardware, supervised `llama-server` stays default.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| `mistral.rs` Apple Silicon Metal maturity or compile bloat | Slower decode than `llama-server`/`mlx-lm`; long build times | Gate `srx-llm-local` behind `--features local-infer` and `--target-dir target/local-infer`; keep `llama-server` until `>= 85%` tok/s and `<= 105%` RSS parity pass |
| `llguidance` grammar masking latency | Higher TTFT or slow tool-call decode | Measure `grammar_mask_ms` in `compute_receipts`; run split-envelope decoding and enforce `< 2%` `GrammarRejected` threshold in `srx bench` |
| Malformed or hostile GGUF/safetensors headers | Parser panic, OOM, or integer overflow in `srx-llm` | Enforce `<= 16 MiB` bounded `Read + Seek`, `checked_*` math, zero `unsafe`, fuzzing, and `TrustRank::UntrustedExternal` on embedded chat templates |
| Prompt injection against `3B–8B` local models | Unauthorized tool calls or exfiltration attempts | Keep `AgentPolicyGate`, `Cedar`, and `HashAnchoredEdit` outside decoding; deny `CallMcp` and egress unconditionally under `AirgapLocal` |
| Fanless MacBook Air thermal throttling | Decode throughput drop during long sessions | Track decode tok/s drift and battery/thermal state; apply `EditPredict` backoff and surface non-blocking UI status notice |
| `WeightCasStore` disk exhaustion offline | Failed imports or degraded host disk space | Check free disk and `[llm] weight_cache_quota_gb` before ingest; use atomic temp-write, `fsync`, rename; provide `srx model gc` advisory |
| Permissive `SAP` JSON repair tampering | Altered tool arguments or truncated file paths | Restrict `SAP` to trailing commas, fences, and unquoted keys; reject truncated strings/paths; emit `sap_repaired_kind` telemetry; validate with `serde` and `HashAnchoredEdit` |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * `baseline.cedar` (`inv-5a-airgap-forbid-egress`) forbids `EgressHttp`, `CallA2a`, `CallMcp`, `InjectSecret`, and `InstallPlugin` for `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` under `EgressTier::AirgapLocal`, ignoring `context.declassified`.
  * `ModelIntent::LocalPrivate` blocks cloud escalation under every `EgressTier`.
  * `srx-llm` keeps `#![forbid(unsafe_code)]`, passes `.no_auth()` on remote transports, and never calls `.from_env()` for provider secrets.
  * `SupervisedAirgap` workers run inside zero-network `srx-sandbox` profiles with per-model read-only subpath confinement (`O_NOFOLLOW`, `(dev, ino)` verified).
  * `srx-llm-local` disables `mistral.rs` built-in Python/shell/web tools and runtime `hf-hub` downloads. CI verifies zero `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, or `rusqlite` in default `srx-llm` / `srx-agent` graphs.
  * `LinearSecretMatcher` runs in `srxd` and blocks escalation on match; raw prompt text is excluded from telemetry logs.
* **Performance and Latency (16 GiB Apple Silicon, `>= 100 GB/s`, concurrent `cargo check` + `rust-analyzer`):**
  * `srx-llm` stays `< 25 MiB` idle RSS; `srxd` stays `< 50 MiB` idle RSS.
  * `HeaderFitPredictor` parses headers in `< 1 ms` (`<= 16 MiB` cap); `WeightCasStore` load-time `(dev, ino, byte_size, mtime_ns)` check completes in `< 5 ms`.
  * `EditPredict` (`Slot 0`, `<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s` (`3B–4B Q4`) or `>= 15–20 tok/s` (`7B–8B Q4`).
  * `Quick` / `LocalPrivate` (`Slot 1`, `<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, `>= 20–25 tok/s`, valid tool JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
  * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in (30-min soak), `soft_unload` grace `2,000 ms`, `100%` reaped `<= 5,000 ms`.
  * Phase 2 promotion gate: `>= 85%` tok/s and `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`.
* **Rollout, Backward Compatibility, and Rollback:**
  * `PROTO_MINOR` bumps to `1` (`1.1`) using `ExtTlvEntry` for `N-1` skew.
  * `.srx/config.toml` sets `schema_version = 1`. Cloud-only configs remain intact on upgrade (`srx config migrate --backup` and `srx config restore <backup>`). Clean installs default to local-first.
  * `[llm] engine = "interop"` (`srx llm rollback --to-interop`) switches back to `llama-server` after checking binary availability and GGUF compatibility. Crash-loop quarantine (`5` in `60 s`) keys to stable engine ID `srx-llm-local`, with `srx llm reset-quarantine` to clear.

## Additional Resources

* [ADR-0006: Agent Runtime and LLM Transport](../adr/0006-transport.md)
* [ADR-0007: PTC and Extension Boundary](../adr/0007-sandbox.md)
* [Normative Agent Specification (`specs/agent.md`)](../specs/agent.md)
* [Normative Kernel Specification (`specs/kernel.md`)](../specs/kernel.md)
* [Normative Verification Specification (`specs/verify.md`)](../specs/verify.md)
* [`mistral.rs` Dossier](./mistral-rs/README.md) | [`llama.cpp` Dossier](./llama-cpp/README.md) | [`Ollama` Dossier](./ollama/README.md) | [`BAML` Dossier](./baml/README.md)

## Future Improvements

* **Neural speculative draft routing (`>= 32 GiB` tier):** Enable `0.5B–1.5B` neural draft models beside `14B–32B` targets when unified memory or VRAM exceeds `32 GiB`.
* **LAN/Cluster pool burst (`Exo` / `vllm`):** Extend `LocalInferenceBackend` to mTLS/SPIFFE LAN pools for `>= 70B` team models under `EgressTier::LanVpnMesh`.
* **Expanded `LinearSecretMatcher` corpus:** Add regex-free linear rules for `AIza`, JWT `eyJ`, DB URIs, and `.env` assignments prior to GA.
* **Dedicated local compute breaker DDL:** Add `TaskComputeSecondsCap` and `TaskLocalTokenCap` to `breaker_events` in a future `schema_ver` migration.
* **Multimodal `SCM_RIGHTS` FD blobs:** Reuse optional Unix FD passing for large image or audio attachments once `srx-llm-local` enables multimodal models.

---

## Detailed Implementation Plan

### Target Files to Create/Modify

#### 1. `design/llmfit/README.md` (Create)
* **Type / Scope:** Clean-Room Tool Dossier (`AGENTS.md` §2–3)
* **Proposed Changes:** Document `AlexsJones/llmfit` (`MIT`) with full surface audit, hardware/MoE/quantization sizing concepts, verified GitHub snapshot, and `Sharbh Verdict: Supersede` before normative specs adopt its sizing patterns.

#### 2. `design/baml/README.md`, `design/mistral-rs/README.md`, `design/landscape.md`, `design/INDEX.md` (Modify)
* **Type / Scope:** Architecture Dossiers and Landscape Registry
* **Proposed Changes:** Flip `design/baml/README.md` from `Foundation` to `Supersede` (blanket `SrxContract` + fail-closed `SAP` + `llguidance`), add ASD-STE100 headers, fix stale `ADR-0002`/`ADR-0004`/`FF-025` links in `design/mistral-rs/README.md`, and register `design/llmfit/README.md` via `cargo xtask docs sync`.

#### 3. `adr/0006-transport.md`, `adr/0007-sandbox.md`, `adr/0009-local-inference.md`, `adr/README.md` (Modify / Create)
* **Type / Scope:** Architecture Decision Records
* **Proposed Changes:** Amend `adr/0006-transport.md` (`Agent Runtime and LLM Transport`) to scope `opencode-ai` to `CloudTransport`, split `LocalInferenceBackend` / `HyperLocalClient`, lock `srx-llm` at `< 25 MiB` `#![forbid(unsafe_code)]`, and add a Phase 1 `Interop` bootstrap clause. Clean stale `psychoscript` remnants in `adr/0007-sandbox.md` (`PTC and Extension Boundary`). Create `adr/0009-local-inference.md` recording local-first routing, `srx-llm-local` `[[bin]]` isolation, `srxd::ResourceLeaseBroker`, 16 GiB parity gates, and rejection of a Phase 3 DSL. Register `ADR-0009` in `adr/README.md`.

#### 4. `specs/agent.md`, `specs/kernel.md`, `specs/proto.md`, `specs/README.md`, `features/freeze.md` (Modify)
* **Type / Scope:** Normative Specifications
* **Proposed Changes:** Reconcile `specs/agent.md` `< 50 MB` limit to `< 25 MiB`, document `stream()`, `LocalInferenceBackend`, `ModelIntent::EditPredict`, `CloudEscalationCard`, `schema_version = 1`, and zero-VRAM n-gram drafting. Remove the solid `srx-agent -> srx-llm` Cargo edge in `specs/README.md`. Document `CMD_LEASE_*`, `CMD_LLM_POOL_SYNC`, and `CMD_AUDIT_ENVELOPE` in `specs/kernel.md`, plus `PROTO_MINOR = 1` and `ExtTlvEntry` in `specs/proto.md`.

#### 5. `crates/srx-policy/policies/baseline.cedar` and `crates/srx-policy/tests/` (Modify)
* **Type / Scope:** Authorization Policy and Unit Tests
* **Proposed Changes:** Update `inv-5a-airgap-forbid-egress` to drop `&& !context.declassified`, widen `principal` to `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin`, and add `Srx::Action::"CallMcp"`. Add regression tests confirming `AirgapLocal` denies all five actions even when `context.declassified == true`.

#### 6. `Cargo.toml` and `deny.toml` (Modify)
* **Type / Scope:** Workspace Dependencies and License Policy
* **Proposed Changes:** Add `hyper` (`1.x`), `hyper-util`, and `http-body-util` (`MIT`) to `[workspace.dependencies]`. Add `schemars` for `srx-agent`. Add optional `mistralrs-core` and `llguidance` entries gated strictly behind `srx-llm/local-infer` with `default-features = false` (zero `openssl-sys`, `aws-lc-rs`, `native-tls`, `hf-hub`, and built-in `mistral.rs` tools disabled). Verify license allowlist in `deny.toml`.

#### 7. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/ids.rs`, `crates/srx-proto/src/codec.rs`, `crates/srx-proto/src/llm.rs` (Modify / Create)
* **Type / Scope:** `#![no_std]` Wire Contracts
* **Proposed Changes:** Bump `PROTO_MINOR` to `1` (`1.1`), reserve `rpc_kind` IDs `0x0017..=0x001C` (`CMD_LEASE_REQUEST`, `CMD_LEASE_RELEASE`, `CMD_LEASE_STATUS`, `CMD_PRESSURE_UPDATE`, `CMD_LLM_POOL_SYNC`, `CMD_AUDIT_ENVELOPE`), add `TraceId(u128)` / `SpanId(u64)` in `ids.rs`, and create `llm.rs` hosting shared wire DTOs (`ModelIntent` with `EditPredict`, `GrammarConstraint`, `LocalInferenceRequest`, `StreamEvent`, `LlmUsage`, `LeaseRevoke`, `LeaseRevokeAck`, `PromptTooLarge`). Keep `N-1` compatibility via `ExtTlvEntry`.

#### 8. `crates/srx-sys/src/memory.rs`, `crates/srx-sandbox-sys/src/memory.rs`, `crates/srx-sandbox-sys/src/probe.rs` (Create / Modify)
* **Type / Scope:** OS Platform Leaves (`srx-sys` `#![forbid(unsafe_code)]`, `srx-sandbox-sys` `#![deny(unsafe_code)]`)
* **Proposed Changes:** Keep `srx-sys` zero-GPU and `#![forbid(unsafe_code)]`, adding safe Linux `/proc/pressure/memory`, `/proc/meminfo`, and cgroup v2 `memory.current` probes plus a `MemoryPressureProbe` trait. Place minimal macOS `os_proc_available_memory` and `libproc` PID-to-binary FFI inside `srx-sandbox-sys` (`#![deny(unsafe_code)]`). Keep Metal headroom reporting exclusively inside `srx-llm-local` IPC.

#### 9. `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs` (Modify)
* **Type / Scope:** SQLite WAL Persistence (Exclusive `srxd` Single Writer)
* **Proposed Changes:** Add `pid`, `state`, and partial `UNIQUE` index for single heavy `GpuVramBytes` (`> 512 MiB`) lease on `resource_grants`. Add migration columns (`reason_code`, `consecutive_faults`, `retry_wall_ms`, `weight`) to `llm_accounts`. Keep the frozen 5-value `breaker_events.kind` `CHECK` constraint in Phase 1. Implement `srx_kernel::ResourceLeaseBroker` on `KernelStore`. Do not add `llm_calibrations` to rewindable `srx-kernel.db` (calibrations live in `$XDG_CACHE_HOME/sharbh/llm-calibration.yaml`). Add batched `RouteDecisionEvent` and crash envelope helpers in `audit_db.rs`.

#### 10. `crates/srx-kernel/src/config.rs`, `crates/srx-kernel/src/breaker.rs`, `crates/srxd/src/lib.rs` (Modify)
* **Type / Scope:** Kernel Config, Local Guards, and `srxd` Daemon RPCs
* **Proposed Changes:** Add `schema_version = 1` and `[llm]` config fields (`engine`, `standard_profile`, `weight_cache_quota_gb`) under the tighten-only `ConfigLayer` lattice. Map `$0` local runaway loops to `AttemptCap`, `LoopThrashGuard`, and per-turn timeouts in Phase 1. Wire `0x0017..=0x001C` in `srxd`, run `LinearSecretMatcher` inside `srxd` escalation dispatch, batch `EditPredict` telemetry (`5 s` / `50` events), and arm pressure polling (`500 ms -> 50 ms`) on `srx-pty` `OSC 133` build start.

#### 11. `crates/srx-llm/Cargo.toml`, `crates/srx-llm/src/types.rs`, `crates/srx-llm/src/guard.rs`, `crates/srx-llm/src/pool.rs` (Modify)
* **Type / Scope:** `srx-llm` Control Plane Core (`< 25 MiB`, `#![forbid(unsafe_code)]`, zero `srx-store`/`rusqlite` dep)
* **Proposed Changes:** Add `[[bin]] name = "srx-llm-local" path = "src/local_main.rs" required-features = ["local-infer"]` (zero `local-infer` cfg in `lib.rs`) and `hyper 1.x` deps. Re-export `srx-proto::llm` DTOs, define `LocalInferenceBackend`, and add `InsufficientMemory { required_mib, budget_mib }`, `UnsupportedKvQuant`, `ResidencyHysteresisActive`, `PromptTooLarge`, and `WeightDigestMismatch`. Enforce `EgressTier::AirgapLocal` and `ModelIntent::LocalPrivate` in `AirgapLlmGate`. Change `DEFAULT_SOFT_UNLOAD_MS` from `5_000` to `2_000` ms. Sync `StickyCredentialPool` over `CMD_LLM_POOL_SYNC`, add RAII guard to `CredentialPool::select()`, and mark static API key `401` as `quarantined`.

#### 12. `crates/srx-llm/src/probe.rs`, `crates/srx-llm/src/http_local.rs`, `crates/srx-llm/src/supervisor.rs`, `crates/srx-llm/src/router.rs` (Modify / Create)
* **Type / Scope:** Phase 1 Discovery, Supervision, `HyperLocalClient`, and Router
* **Proposed Changes:** Rewrite `probe.rs` to scan `127.0.0.1` and `::1`, fingerprint `llama-server` vs. `mlx-lm` on `:8080`, add `vllm` (`:8000`) and `lm-studio` (`:1234`), block Ollama `:cloud`/auto-pull tags, and tag all ambient servers `DiscoveredBestEffort`. Build `http_local.rs` (`hyper 1.x`, SSE, `<= 50 ms` cancel, real token usage, `soft_unload` + `POST /slots/{id}?action=erase`). Build `supervisor.rs` (probe `llama-server --help` for `AF_UNIX` `0700` vs. `127.0.0.1:0` + `--api-key-file`; zero-network `srx-sandbox`; stable engine ID `srx-llm-local` 5-in-60s quarantine; abort in-flight streams and retry only idempotent `Complete`; verify fallback binary + GGUF compatibility). Build `router.rs` implementing Table 2.3 (incl. `LanVpnMesh` and `Verify`) and `Slot 0` / `Slot 1` preemption.

#### 13. `crates/srx-llm/src/cas.rs`, `crates/srx-llm/src/fit.rs`, `crates/srx-llm/src/draft.rs`, `crates/srx-llm/src/local_ipc.rs`, `crates/srx-llm/src/local_main.rs`, `crates/srx-llm/src/main.rs` (Create / Modify)
* **Type / Scope:** Phase 2 Weight CAS, Header Sizing, Drafting, and `srx-llm-local` Binary
* **Proposed Changes:** Create `cas.rs` (disk-free/quota preflight, `64 KiB` SHA-256 streaming ingest, atomic temp-write-fsync-rename to `0700`/`0400`, `O_NOFOLLOW`, `< 5 ms` `(dev, ino, byte_size, mtime_ns)` check against sidecar). Create `fit.rs` (`<= 16 MiB` pure-Rust GGUF/safetensors parser, `checked_*` math, MoE/GQA geometry, `TrustRank::UntrustedExternal` chat templates, `$XDG_CACHE_HOME/sharbh/llm-calibration.yaml` 90th-percentile calibration). Create `draft.rs` (`BufferNgramDrafter`). Create `local_ipc.rs` (non-blocking async dual `socketpair`: data channel `<= 16 MiB` + priority control channel for `Cancel`/`LeaseRevoke`, optional Unix `SCM_RIGHTS` single-file GGUF fast path). Create `local_main.rs` (`mistral.rs` + split-envelope `llguidance`, `MTLPurgeableState::Volatile`/`MADV_FREE_REUSABLE`/`MADV_DONTNEED`, Metal headroom IPC, built-in tools disabled, zero `hf-hub`). Update `main.rs` (`srx-llm status --json`).

#### 14. `crates/srx-agent/Cargo.toml`, `crates/srx-agent/src/contract.rs`, `crates/srx-agent/src/sap.rs`, `crates/srx-agent/src/runtime.rs` (Modify / Create)
* **Type / Scope:** Agent Decoupling and Pure-Rust Contract Layer
* **Proposed Changes:** Remove direct `srx-llm` dependency from `crates/srx-agent/Cargo.toml`, add `schemars`, and import `srx-proto::llm`. Create `contract.rs` (blanket `SrxContract` over `DeserializeOwned + JsonSchema`, optional `macro_rules! impl_srx_contract!`, split-envelope delimiter). Create `sap.rs` (~200-LOC fail-closed `SAP`: trailing commas, fences, unquoted keys only; reject truncated strings/paths; emit `sap_repaired_kind`). Wire `runtime.rs` to dispatch `Quick`, `EditPredict`, `LocalPrivate`, `Standard`, `Verify`, and `Deep` over `srx-proto`.

#### 15. `crates/srx/src/main.rs` and `crates/srx/src/report.rs` (Modify)
* **Type / Scope:** Operator CLI Surface
* **Proposed Changes:** Wire `srx doctor --verify-local`, `srx model import <path>`, `srx route explain`, `srx llm reset-quarantine`, `srx llm rollback --to-interop`, `srx config migrate --backup`, `srx config restore <backup>`, and `srx bench --verify-16gb`.

#### 16. Verification and Test Suites (`crates/srx-llm/tests/`, `crates/srxd/tests/`, `crates/srx-agent/tests/`, `crates/srx-xtask/`) (Create / Modify)
* **Type / Scope:** Unit, Property, Replay, DST, Fuzz, and HIL Benchmark Tests
* **Proposed Changes:** Add `Lane0`/`Lane1` tests for widened `inv-5a`, `LanVpnMesh` / `Verify` routing, `LinearSecretMatcher` block-on-match, `srx-proxy` `source_digest` re-check, dual-`socketpair` cancel latency (`<= 50 ms`), `HeaderFitPredictor` fuzzing, `WeightCasStore` sidecar/TOCTOU checks, `ResourceLeaseBroker` single-GPU partial `UNIQUE` index, `2,000 ms` `soft_unload` + `5,000 ms` reap, and fail-closed `SAP`. Add `cargo xtask bench local-16gb` for `Lane2` HIL verification.

---

### Verification Plan

Verification follows `VerifyLane` and `Bucket D` / `Bucket N` rules in [specs/verify.md](../specs/verify.md):

* **Compilation, Crate Wall, and License Gates (`Lane0` / CI, `Bucket D`):**
  * `cargo check --workspace` (`< 200 ms` incremental budget; zero GPU crates in default graph).
  * `cargo tree -p srx-agent --all-features` and `cargo tree -p srx-llm --no-default-features` verifying zero `mistralrs`, `candle`, `openssl-sys`, `aws-lc-rs`, `native-tls`, `metal`, `hf-hub`, `rusqlite`, or `wasmtime`.
  * `cargo build -p srx-llm --bin srx-llm-local --features local-infer --target-dir target/local-infer` and `cargo test -p srx-llm --features local-infer --target-dir target/local-infer`.
  * `cargo deny check licenses bans sources`.
  * `cargo clippy --workspace --all-targets -- -D warnings`.
  * `cargo xtask docs check` and `cargo xtask flow agents check`.
* **Deterministic Unit, Property, Replay, and DST Gates (`Lane0` and `Lane1`, `Bucket D`):**
  * `cargo test -p srx-policy -p srx-proto -p srx-sys -p srx-sandbox-sys -p srx-store -p srx-kernel -p srxd -p srx-llm -p srx-agent`.
  * Fuzz `HeaderFitPredictor` against malformed headers (`<= 16 MiB` cap, zero panics).
  * Deterministic simulation (`V-LLM-01` through `V-LLM-16`): widened `inv-5a` (`Agent`/`Worker`/`Plugin` + `CallMcp`, `declassified == true`), spoofed `:8080` rejection, `Ollama` `:cloud` rejection, `LinearSecretMatcher` block-on-match, `srx-proxy` `source_digest` verification, dual-`socketpair` `<= 50 ms` cancel under `16 MiB` prompt load, `2,000 ms` `soft_unload` + `5,000 ms` reap, `5`-in-`60 s` stable-ID quarantine fallback, and fail-closed `SAP` truncation denial.
* **Hardware-in-the-Loop 16 GiB Soak and Parity Gates (`Lane2` / Release CI, `Bucket N`):**
  * Run `srx bench --verify-16gb` (`cargo xtask bench local-16gb`) on a 16 GiB Apple Silicon SKU (`>= 100 GB/s`) with concurrent `cargo check` + `rust-analyzer` for 30 minutes.
  * Pass criteria:
    * `EditPredict` (`Slot 0`, `<= 2K` ctx): p95 TTFT `<= 250 ms`, cancel `<= 50 ms`, `>= 30 tok/s` (`3B–4B Q4`) or `>= 15–20 tok/s` (`7B–8B Q4`).
    * `Quick` / `LocalPrivate` (`Slot 1`, `<= 8K–14K` ctx): warm p95 TTFT `<= 1.5 s`, `>= 20–25 tok/s`, valid tool JSON `>= 99.5%` (`< 2%` `GrammarRejected`), semantic accuracy `>= 95%`.
    * Residency: `0` OOM/Jetsam kills, `< 10 MiB/s` sustained swap-in, `soft_unload` p95 `<= 2 s`, `100%` reaped `<= 5 s`.
    * Phase 2 gate: `srx-llm-local` hits `>= 85%` tok/s and `<= 105%` peak RSS vs. `llama-server` / `mlx-lm`.

---

*Drafted with EGM*
