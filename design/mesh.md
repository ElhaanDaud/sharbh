# Decentralized Distributed Compute and Inference Mesh for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.4.0+` (proposed `adr/0021-mesh.md`; sequenced after `v0.3.0` `iroh` / `ADR-0016` `blobs.md` and `v0.4.0` `srx-remote`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Compute Spec](../specs/compute.md) | [Collaboration Spec](../specs/collab.md) | [Local Inference Design](./inference.md) | [Blob Distribution](./blobs.md) | [Air-Gap Operation](./airgap.md) | [Proximity Mesh](./proximity.md) | [ADR-0006](../adr/0006-transport.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [P-02](../principles/confinement.md) | [P-07](../principles/frugality.md) | [P-08](../principles/offline.md) | [P-11](../principles/inference.md)

---

## Overview

Developers who run Sharbh on a `16 GiB` laptop hit strict RAM, GPU, and CPU limits during Rust builds, test runs, and local LLM inference. Many of those developers also own a desktop, Mac Studio, or Linux GPU box, or work near teammates with idle hardware. Today Sharbh cannot pool those machines without manual SSH target lists or external cluster infrastructure.

This design defines a coordinator-less peer-to-peer (P2P) compute and inference mesh that lets users add local and paired machines over authenticated `iroh` QUIC without a central master server. It stays inside the frozen `44`-crate workspace cap, `#![forbid(unsafe_code)]`, `Apache-2.0` license boundary and allowlisted deps, `0 MiB` idle RSS when disabled, and `P-02` confinement rules.

Delivery is split into three gated phases so users get high-value offload first without inheriting broken multi-laptop pipeline physics:

* **Phase 1 (`v0.4.0+`, after `v0.3.0` `iroh`/`srx-blob` and `v0.4.0` `srx-remote`):** Offload whole compute jobs (builds, tests, evals, agent steps) and whole LLM requests across a user's `PersonalFleet`, and allow inference-only offload (such as cross-family `ModelIntent::Verify`) to opt-in `TeamPeer` hosts. Multi-host model sharding in v1 routes to `Interop` clusters (`Exo`, `vllm`, `mlx.distributed`) behind `LlmTransport`.
* **Phase 1.5:** Add Distributed Speculative Decoding where a local `3B–4B` model drafts tokens and one paired GPU host verifies batches over LAN or WAN (`< 1 KiB` token IDs).
* **Phase 2:** Add first-party pure-Rust layer-sharded pipeline parallelism (PP) inside `srx-llm-local`, gated strictly to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`). Add `TeamPeer` arbitrary code execution only after `SandboxTier 3` microVMs ship.

---

## The Problem

Adding spare machines for faster builds and larger models runs into six concrete codebase, security, and hardware barriers today:

1. **Four assumed foundations are unshipped or in-memory stubs:**
   Workspace manifests do not yet link `iroh` or `iroh-blobs` ([Cargo.toml](../Cargo.toml#L1-L165), [crates/srx-relay/Cargo.toml](../crates/srx-relay/Cargo.toml#L10-L35) has empty `iroh-mesh = []`). `LocalMeshTransport` ([mesh.rs](../crates/srx-collab/src/mesh.rs#L253)) and `LocalBlobSwarm` ([swarm.rs](../crates/srx-collab/src/swarm.rs#L173)) are in-memory fakes. `srx-remote` has zero network transport ([dispatch.rs](../crates/srx-remote/src/dispatch.rs#L34-L98) is a synchronous `BTreeMap` validator). `srx-llm-local` has not yet cleared its single-host 30-minute `16 GiB` soak ([ADR-0011](../adr/0011-inference.md)).
2. **`ResourceLeaseBroker` cannot protect the donor's local interactive work:**
   [KernelStore::request_slot](../crates/srx-store/src/kernel_db.rs#L2745-L2846) has no admission-time preemption. `idx_resource_grants_single_heavy_gpu` ([ddl.rs](../crates/srx-store/src/ddl.rs#L365-L368)) blocks the donor's own `EditPredict` even while a guest lease is `Revoking` (`2 s` soft-unload / `5 s` reap violates the `<= 250 ms` TTFT target in [inference.md](./inference.md) by `8x–20x`). [promote_aged_batch](../crates/srx-store/src/kernel_db.rs#L2924-L2948) elevates `Batch (1)` to `Foreground (2)` after `30 s`. Inside [local.rs](../crates/srx-llm/src/local.rs#L109), a held mutex blocks `LeaseRevoke` during generation, and macOS Metal cannot preempt an in-flight command buffer mid-kernel.
3. **`baseline.cedar` fails open, `Srx::Peer` lacks trust tiers, and activation inversion leaks prompts:**
   [baseline.cedar](../crates/srx-policy/policies/baseline.cedar#L403-L410) ends with a catch-all `permit (principal, action, resource);`, so new mesh actions fail open unless explicitly denied. `inv-5a-airgap-forbid-egress` omits `Srx::User` and `Srx::Peer`. [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema#L51-L57) has no `trustTier` field on `Srx::Peer`, and [build_entities](../crates/srx-policy/src/engine.rs#L342-L395) drops `Srx::Peer` attributes when `Peer` is the resource. Transformer residual streams ([gqa.rs](../crates/srx-llm/src/gqa.rs#L480-L487)) invert back to near-verbatim prompt tokens, so splitting layers across `TeamPeer` exposes plaintext prompts.
4. **`LocalPrivate` single-host promises conflict with `PersonalFleet` offload:**
   [AirgapLlmGate::check_remote_allowed](../crates/srx-llm/src/guard.rs#L28-L37) permits `ModelIntent::LocalPrivate` only on `RuntimeClass::SupervisedAirgap`, and [select_route](../crates/srx-llm/src/router.rs#L116-L137) never routes `LocalPrivate` to `LanVpn`. [inference.md](./inference.md) promises `LocalPrivate` never leaves the device under any `EgressTier`. Routing `LocalPrivate` to a user's own desktop requires an explicit opt-in amendment to [ADR-0011](../adr/0011-inference.md).
5. **Network physics and monolithic `srx-llm` make opportunistic laptop PP unusable:**
   Splitting dense `qwen2.5-coder-32b-instruct` Q4_K_M (`18.12 GiB`) across four `16 GiB` Apple Silicon laptops yields `3.95 tok/s` pure compute maximum (`2.0–3.86 tok/s` after hops), `9.6–19.2 s` Wi-Fi 6 prefill, `5.4–6.0 GiB` per donor (above the `4.5 GiB` active-build cap), and `34–71%` multi-stage abort rates at `5%/min` preemption hazard. [gqa.rs](../crates/srx-llm/src/gqa.rs#L58-L61) rejects MoE (`n_expert > 1`) and has no CUDA backend, [kv.rs](../crates/srx-llm/src/kv.rs#L13-L16) hardcodes two slots, and `MAX_WAN_FRAME_BYTES = 512 KiB` ([mesh.rs](../crates/srx-collab/src/mesh.rs#L21)) cannot carry one `128`-token `32B` prefill chunk (`1.25–2.5 MiB`).
6. **Frozen `44`-crate cap, endpoint contention, and blind capability echo:**
   Root [Cargo.toml](../Cargo.toml#L3-L47) has exactly `44` crates (`0` free slots). Compile walls keep `iroh` and `rustls` out of `srxd` and `srx-llm`, and two processes cannot share one host Ed25519 NodeID `iroh::Endpoint` ([blobs.md](./blobs.md)). [DaemonRuntime::handshake](../crates/srxd/src/lib.rs#L491-L496) returns `hello.client_caps` without intersecting server-supported flags, so older daemons falsely advertise new mesh capabilities.

---

## Goals

### Phase 1 Goals (`v0.4.0+`)

* **Single host `iroh::Endpoint` ownership within `44` crates:** Route `sharbh/collab/1`, `sharbh/blobs/1`, `sharbh/mesh/1`, and `sharbh/tensor/1` through `srx-relay bridge --features iroh-mesh` over local UDS. Keep `srxd` and `srx-llm` free of `iroh`, keep `#![forbid(unsafe_code)]`, and hold `0 MiB` idle RSS when disabled.
* **High-ROI whole-job and whole-request offload:** Offload `PersonalFleet` builds, tests, evals, agent steps, and whole LLM requests over `iroh` QUIC. Forward whole-request inference directly to the donor's own `srx-llm` router (`srx-llm-local`, `llama-server`, `vllm`, `mlx-lm`, `Exo`) with zero new Python or CUDA supervisors inside `srxd`. Route v1 multi-host sharding to `Interop` clusters behind `LlmTransport`.
* **Zero background gossip:** Discover peer headroom through requester-owned on-demand `< 100 B` scatter-gather `CapacityProbe` messages and admit work atomically with donor-local `SQLite BEGIN IMMEDIATE` `TryReserve` leases plus a `60 s` post-eviction hysteresis cooldown.
* **Donor protection and instant preemption:** Pin guest leases to `BackgroundIo (0)` with `lease_origin` tracking, add atomic admission-time preemption inside `ResourceLeaseBroker::request_slot`, isolate opportunistic guest inference in a `SIGKILL`-able worker, and block opportunistic `<= 16 GiB` laptops from donating GPU leases during active local Sharbh sessions or builds.
* **Fail-closed trust, policy, and downgrade rules:**
  * Restrict `TeamPeer` (`Srx::Peer`) in Phase 1 to inference-only (`TrustRank::UntrustedExternal`, committed `HEAD` only, zero PP).
  * Keep `ModelIntent::LocalPrivate` single-host by default; permit `PersonalFleet` offload only with explicit `private_scope = "personal-fleet"` opt-in and `RuntimeClass::PersonalMeshSupervised` (amending [ADR-0011](../adr/0011-inference.md)).
  * Block mesh activity completely under `AirgapLocal`, allow direct LAN/Thunderbolt/VPN only under `LanVpnMesh`, and block bulk transfers (`> 16 MiB`), weight syncs, and pipeline activations over `SelfHostedIrohRelay` by default.
  * Never silently downgrade a preempted inference turn to a smaller model; emit typed `AvailabilityHold` (`exit 75`, `exit_code = NULL`) or require explicit user opt-in with provenance badges.
* **Consolidated pairing, schema, and observability:**
  * Fold mesh enrollment into `srx pair` and `paired_devices` with one-time cryptographic pairing and opt-in LAN discovery only.
  * Allocate `KERNEL_V7_USER_VERSION = 7` (after `ADR-0017` `v6`), `CapFlags` bits `23..=24`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, `WORKER_ID_MESH_*` at `..._0006+`, `rpc_kind` `0x0B00..=0x0B3F`, `TargetKind::MeshPeer = 6`, `Cedar` `inv-15a..inv-15f`, and `FF-187..=FF-191`.
  * Fix `DaemonRuntime::handshake` to intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`.
  * Attach `<= 256 B/hop` monotonic telemetry trailers into requester `compute_receipts.ext_jcs` for `srx mesh explain` and `srx mesh diag <trace_id>`.

### Phase 1.5 and Phase 2 Goals

* **Phase 1.5 (Distributed Speculative Decoding):** Support local `3B–4B` drafting with single-peer GPU batch verification (`< 1 KiB` token IDs) over LAN or WAN.
* **Phase 2 (Wired `--dedicated` `PersonalFleet` PP):** Support unified `GqaStage` layer-sharded PP in Ring topology with Asymmetric Speculative Pipelining and layer-granular `iroh-blobs` `HashSeq` virtual sharding, gated strictly to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`).
* **Phase 2+ (`TeamPeer` Compute):** Enable `TeamPeer` arbitrary compute execution only after `SandboxTier 3` microVMs ship.

---

## Non-Goals

* **No 45th workspace crate** and no `#![allow(unsafe_code)]` inside core crates.
* **No competing per-subsystem `iroh::Endpoint` instances** and no `iroh` dependency in `srxd` or `srx-llm`.
* **No Tensor Parallelism (TP)** over Wi-Fi, `1 GbE`, or WAN.
* **No layer-sharded PP across `TeamPeer` (`Srx::Peer`)**, opportunistic `16 GiB` laptops, Wi-Fi, or WAN `srx-relay`.
* **No background gossip daemon** or persistent central scheduler.
* **No live KV-cache migration** across peers.
* **No silent capability downgrade** to smaller models on preemption or stream errors.
* **No bulk transfers (`> 16 MiB`), weight syncs, or pipeline activations over `SelfHostedIrohRelay`** by default.
* **No Python, PyTorch, or CUDA remote supervisors** (`vllm`, `mlx-lm`) inside `srxd`.
* **No TOFU LAN discovery** (opt-in discovery matches only pre-paired `NodeID`s).

---

## Glossary of Key Terms

* **`CapacityProbe`:** An on-demand `< 100 B` scatter-gather request sent by a requester to paired peers to read live RAM, VRAM, GPU backend, and donor availability.
* **`GqaStage`:** The planned unified `gqa.rs` model representation holding an optional `token_embd`, a contiguous `layer_range`, and optional `output_norm` / `lm_head`. Single-host mode spans `0..block_count` with both endpoints enabled.
* **`HashSeq`:** An `iroh-blobs` `BLAKE3`-verified ordered sequence of blob hashes indexing model metadata and individual layer slices under one signed root.
* **`MeshHoldReason`:** Typed availability-hold enum mapped to `ExitDisposition::AvailabilityHold` (`exit 75`, `exit_code = NULL`) so donor preemption never poisons loop guards.
* **`PersonalFleet`:** Pre-paired devices sharing the same user identity (`Peer.trustTier = PersonalFleet`). Eligible for uncommitted worktrees and opt-in `LocalPrivate` offload.
* **`RuntimeClass::PersonalMeshSupervised`:** Proposed `ADR-0011` runtime class permitting `LocalPrivate` offload only inside a confined donor sandbox on a `PersonalFleet` host when `private_scope = "personal-fleet"` is enabled.
* **`TeamPeer`:** Opt-in pre-paired teammate device (`Srx::Peer`, `Peer.trustTier = TeamPeer`). Restricted in Phase 1 to inference-only workloads on committed `HEAD` with `TrustRank::UntrustedExternal` output.
* **`TryReserve`:** Atomic donor-local `SQLite BEGIN IMMEDIATE` admission check inside `ResourceLeaseBroker::request_slot` that grants or denies a guest lease without distributed locks.

---

## Open Questions

All eight architectural decisions from brainstorming are locked. Only three Phase 0 and Phase 2 empirical checks remain open:

* **Question 1 — Cross-OS Thunderbolt interface verification (Phase 0):** What exact OS check verifies a physical Thunderbolt Bridge interface on macOS (`en*` hardware port match), Linux (`sysfs` Thunderbolt PCI/USB4 parent), and Windows so `ssrf.rs` never relies on blanket `fe80::/10` or `169.254.0.0/16` allowlisting?
* **Question 2 — `srx-relay bridge` UDS ALPN overhead (Phase 0):** Does local UDS framing between `srx-relay bridge` and `srx-mesh` stay under `5%` CPU and `< 25 MiB` idle RSS during sustained `1–10 Gbps` LAN artifact transfers?
* **Question 3 — Phase 2 MoE readiness gate:** Should Phase 2 pure-Rust PP wait until `gqa.rs` adds MoE routing (such as `qwen3-30b-a3b`), or launch first on dense models with Asymmetric Speculative Pipelining?

---

## Critical User Journeys (CUJs)

### CUJ 1: `PersonalFleet` Whole-Request LLM and Build Offload over `LanVpnMesh`

* **Given:** A developer runs Sharbh on a `16 GiB` laptop paired with an idle `64 GiB` desktop under `EgressTier::LanVpnMesh`. Both run `srx-relay bridge --features iroh-mesh`. The laptop enables `private_scope = "personal-fleet"` only if it intends to offload `LocalPrivate` prompts.
* **When:** The developer starts a `cargo test` step and a `32B` `Standard` coding turn.
* **Then:**
  * The laptop's `srx-mesh` sends a `< 100 B` `CapacityProbe` to paired peers (no background gossip).
  * The desktop grants atomic `TryReserve` leases (`lease_origin = PersonalMesh`, `BackgroundIo (0)`) and executes the build in an isolated `CARGO_TARGET_DIR` and the LLM request via its own `srx-llm` router.
  * Completion returns verified outputs plus a `<= 256 B/hop` monotonic telemetry trailer recorded in the laptop's `compute_receipts.ext_jcs`.

### CUJ 2: Immediate Donor Preemption Protecting Local `EditPredict`

* **Given:** An opportunistic `16 GiB` laptop accepted a `PersonalMesh` guest inference lease (`BackgroundIo (0)`) while idle.
* **When:** The laptop owner begins typing, triggering local `EditPredict` (`Foreground` / `Interactive`).
* **Then:**
  * Donor `ResourceLeaseBroker::request_slot` atomically preempts the guest lease at admission time, bypassing `single_gpu_cap` blocking, and `SIGKILL`s the isolated guest worker (`srx-llm-local --mode guest-stage`) so unified memory clears promptly.
  * The donor applies a `60 s` post-eviction hysteresis cooldown before accepting new guest leases.
  * The requester receives `MeshHoldReason::DonorPreemptedLocalInteractive` mapped to `exit 75` (`exit_code = NULL`), marks partial output, and prompts `[Retry on mesh] [Run on local <model>] [Cancel]` with zero silent downgrade to a smaller model.

### CUJ 3: `TeamPeer` Inference-Only Cross-Family `ModelIntent::Verify`

* **Given:** A developer pairs with a teammate's desktop (`--trust team`) under `LanVpnMesh`. The teammate runs a distinct model family behind `srx-llm`.
* **When:** The developer runs a `ModelIntent::Verify` review request. Case A has a clean committed `HEAD` worktree. Case B has uncommitted edits or a dirty submodule (`./shulni`).
* **Then:**
  * Case A ships only the scrubbed committed `HEAD` archive from the local Git ODB (`gix`), never raw uncommitted files. Returned critique text is tagged `TrustRank::UntrustedExternal` and logged with provenance.
  * Case B fails closed locally and lists the exact dirty roots instead of running `Verify` against stale `HEAD` code.
  * Any attempt to dispatch arbitrary `cargo test`, `LocalPrivate`, or pipeline-sharded layers to a `TeamPeer` is denied by `Cedar` `inv-15*`.

### CUJ 4: `AirgapLocal` Exclusion and WAN `srx-relay` Bulk-Transfer Guard

* **Given:** Case A sets `EgressTier::AirgapLocal`. Case B runs under `EgressTier::InternetRelay` with only `SelfHostedIrohRelay` reachable (no direct UDP hole-punch).
* **When:** Case A runs `srx mesh enable` or triggers remote offload. Case B attempts a `19 GiB` weight pull or `120 MiB` build artifact transfer.
* **Then:**
  * Case A fails closed under `Cedar` `inv-15*` with `0 MiB` `srx-mesh` and `srx-relay bridge` RSS.
  * Case B blocks the `> 16 MiB` bulk transfer over `SelfHostedIrohRelay` by default, prints the estimated egress cost and remediation command, and allows small control or `< 16 MiB` requests only.

---

## Technical Plan (Architecture)

### 1. Process Topology, `44`-Crate Wall, and Single Host `iroh::Endpoint` ALPN Multiplexer

Sharbh preserves the frozen `44`-crate workspace cap and strict compile walls by placing mesh networking in one lazy transport multiplexer (`srx-relay bridge --features iroh-mesh`) and compute orchestration in one feature-gated worker binary (`srx-remote :: srx-mesh --features p2p-mesh`). Neither `srxd` nor default `srx-llm` links `iroh`, `iroh-blobs`, or `rustls`.

```mermaid
flowchart LR
    Srxd["srxd Kernel (No iroh, No rustls)"] -->|"UDS RPC + Cedar inv-15"| SrxMesh["srx-remote :: srx-mesh (--features p2p-mesh)"]
    Srxd -->|"UDS + LeaseBroker v7"| SrxLlm["srx-llm Router"]
    SrxLlm -->|"Local Pipe"| SrxLlmLocal["srx-llm-local (Metal / CPU / guest-stage)"]
    SrxLlm -->|"HyperLocalClient"| Interop["Interop (llama-server, vllm, mlx-lm, Exo)"]
    Bridge["srx-relay bridge (--features iroh-mesh, Single iroh::Endpoint)"] <-->|"UDS sharbh/mesh/1 + tensor/1"| SrxMesh
    Bridge <-->|"UDS sharbh/collab/1"| Collab["srx-collab"]
    Bridge <-->|"UDS sharbh/blobs/1"| Blob["srx-blob"]
    Bridge <-->|"QUIC tls-ring-ml-kem"| Peers["Paired PersonalFleet / TeamPeer Nodes"]
```

| ALPN String | Owning Backend Binary | Transport Purpose | Phase |
| :--- | :--- | :--- | :--- |
| `sharbh/collab/1` | `srx-collab` | CRDT, COBs, and room presence frames | Existing (`v0.3.0`) |
| `sharbh/blobs/1` | `srx-blob` | `iroh-blobs` `BLAKE3` content-verified transfers | Existing (`v0.3.0`) |
| `sharbh/mesh/1` | `srx-remote :: srx-mesh` | `CapacityProbe`, `TryReserve`, whole-job compute, whole-request LLM, and telemetry trailers | Phase 1 (`v0.4.0+`) |
| `sharbh/tensor/1` | `srx-remote :: srx-mesh` | Binary tensor chunks exceeding `512 KiB` (`MAX_WAN_FRAME_BYTES`) for Phase 2 PP | Phase 2 |

When mesh and collaboration features are disabled, `srx-relay bridge` and `srx-mesh` stay stopped (`0 MiB` idle RSS). Under `EgressTier::AirgapLocal`, `srxd` refuses to spawn either binary.

### 2. Requester-Owned Scatter-Gather Discovery and Atomic Donor Admission

Sharbh omits any background gossip daemon. Most personal and team fleets hold `2–10` paired machines, where gossip drains battery and drifts behind fast `16 GiB` memory swings.

```mermaid
flowchart TD
    Req["Requester srx-mesh"] -->|"Scatter-Gather CapacityProbe (under 100 B)"| Filter["Filter by TrustTier, EgressTier, Capability Manifest"]
    Filter -->|"Select Best Eligible Peer"| Reserve["Send TryReserve (Workload, Est. RAM/VRAM, TTL)"]
    Reserve -->|"SQLite BEGIN IMMEDIATE"| Admit{"Donor ResourceLeaseBroker::request_slot"}
    Admit -->|"Denied or Cooldown (60 s)"| Fallback["Try Next Peer or Fail-Closed Hold (exit 75)"]
    Admit -->|"Granted (BackgroundIo = 0)"| Exec["Execute Job or Proxy Donor srx-llm"]
    Exec -->|"Output + max 256 B/hop Trailer"| Receipt["Requester compute_receipts.ext_jcs"]
```

* **Zero polling timers:** Donors monitor battery, thermal, and memory pressure strictly through event-driven OS notifications (`IOPSNotification` on macOS, `NSProcessInfoThermalState`, and `/proc/pressure/memory` `poll()` on Linux).
* **Hysteresis and anti-thrash:** After any guest eviction, the donor enters a `60 s` cooldown before accepting new guest leases. The requester tracks a per-peer preemption circuit breaker capped at `max_mesh_retries = 2`.

### 3. `ResourceLeaseBroker` `v7` Preemption and `16 GiB` Donor Safety

Live `srx-kernel.db` uses `KERNEL_V6_USER_VERSION = 6` (`64` tables, [ADR-0017](../adr/0017-airgap.md)). This design reserves `KERNEL_V7_USER_VERSION = 7` for additive mesh tables and one column while keeping `srx-audit.db` frozen at `v1`:

```sql
ALTER TABLE resource_grants
    ADD COLUMN lease_origin INTEGER NOT NULL DEFAULT 0 CHECK (lease_origin IN (0, 1, 2));
-- 0 = Local, 1 = PersonalMesh, 2 = TeamMesh

CREATE TABLE mesh_peer_trust (
    device_id BLOB PRIMARY KEY REFERENCES paired_devices(device_id),
    trust_tier INTEGER NOT NULL CHECK (trust_tier IN (1, 2)),
    allow_compute INTEGER NOT NULL DEFAULT 0 CHECK (allow_compute IN (0, 1)),
    allow_infer INTEGER NOT NULL DEFAULT 0 CHECK (allow_infer IN (0, 1)),
    max_cache_mib INTEGER NOT NULL DEFAULT 4096 CHECK (max_cache_mib >= 0),
    updated_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE mesh_donor_state (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    profile INTEGER NOT NULL CHECK (profile IN (0, 1)), -- 0 = Opportunistic, 1 = Dedicated
    paused_until_ns INTEGER NULL,
    last_eviction_ns INTEGER NULL,
    pause_reason TEXT NULL
) STRICT;

CREATE TABLE mesh_lease_history (
    lease_id BLOB PRIMARY KEY CHECK (length(lease_id) = 16),
    device_id BLOB NOT NULL REFERENCES paired_devices(device_id),
    workload_kind TEXT NOT NULL,
    peak_rss_bytes INTEGER NOT NULL CHECK (peak_rss_bytes >= 0),
    peak_vram_bytes INTEGER NOT NULL CHECK (peak_vram_bytes >= 0),
    duration_ms INTEGER NOT NULL CHECK (duration_ms >= 0),
    disposition TEXT NOT NULL,
    recorded_ns INTEGER NOT NULL
) STRICT;
```

Live peer headroom and Phase 2 shard placement stay in RAM only so `PRAGMA synchronous = FULL` never stalls on transient probes. Online downgrade is rejected by `KernelStore::init`; rollback restores the pre-migration `VACUUM INTO .pre-v7.bak` snapshot.

Preemption invariants inside `KernelStore::request_slot` and `srx-llm-local`:

* **Pinned priority:** All guest leases (`lease_origin != 0`) enter at `ResourcePriority::BackgroundIo (0)` and stay exempt from `promote_aged_batch` (`30 s` elevation applies only to `Batch = 1`).
* **Atomic admission-time preemption:** When a local `Foreground (2)` or `Interactive (3)` request collides with a guest grant on memory budget or `idx_resource_grants_single_heavy_gpu`, `request_slot` atomically marks the guest grant `Revoking`, sends `SIGKILL` to the guest worker, and admits the local request without waiting `2–5 s` for soft unload.
* **Isolated guest worker:** Opportunistic guest inference runs in a dedicated `SIGKILL`-able process (`srx-llm-local --mode guest-stage`) so macOS Metal and Linux unified memory reclaim immediately when killed.
* **`16 GiB` laptop gate:** Opportunistic donors with `<= 16 GiB` RAM reject guest GPU leases while any local Sharbh interactive session or active Rust build holds a lease.

### 4. Whole-Request Inference Offload, Capability Descriptors, and `ADR-0011` Amendment

* **Donor router proxy:** `srx-mesh` tunnels `LlmRequest` over `sharbh/mesh/1` directly to the donor's own `srx-llm` router, which forwards to local `SupervisedAirgap` (`srx-llm-local`, `llama-server`) or operator-managed `DiscoveredBestEffort` (`vllm`, `mlx-lm`, `Exo`) endpoints via `HyperLocalClient` ([http.rs](../crates/srx-llm/src/http.rs#L53-L102)). `srxd` adds zero Python, PyTorch, or CUDA supervisors.
* **Signed Inference Capability Descriptors:** Extend [probe.rs](../crates/srx-llm/src/probe.rs#L146-L247) to emit signed descriptors containing `model_id`, `format`, `max_ctx`, `quant_level`, `supported_grammars_bitmask`, and `runtime_class`. Run a 1-token startup self-test before advertising `JsonSchema` enforcement (catching silent `mlx-lm` ignores).
* **OpenAI schema compatibility fix:** Add the missing `"name"` field inside `response_format.json_schema` in [http.rs](../crates/srx-llm/src/http.rs#L584-L589) so strict `vllm` backends stop returning HTTP `400`.
* **`ADR-0011` amendment:** Add `RuntimeClass::PersonalMeshSupervised` (confined donor sandbox only, never `DiscoveredBestEffort`). Keep `ModelIntent::LocalPrivate` single-host by default; allow `PersonalFleet` offload only when the user sets `private_scope = "personal-fleet"` explicitly. Block `LocalPrivate` unconditionally under `AirgapLocal` and on `TeamPeer`.
* **v1 multi-host sharding:** Route multi-host sharded requests to `Interop` clusters (`Exo`, `vllm`, `mlx.distributed`) behind `LlmTransport`.

### 5. Whole-Job Compute Offload, Dirty-Worktree Safety, and Toolchain Isolation

* **Signed Toolchain Capability Manifests:** Donors advertise `platform`, `rustc_semver`, installed `rustup` targets, `xcode_sdk`, and `sandbox_tier`. Requesters refuse cross-OS or cross-arch execution (`CMP-02`, `PlatformUnavailable`, `exit 75`).
* **Isolated remote caches:** Donors partition `CARGO_TARGET_DIR` by `(peer_pubkey, repo_id, toolchain_hash)` so `build.rs` outputs never cross-contaminate peers or repositories.
* **Two-layer sync versus committed `HEAD`:**
  * `PersonalFleet` jobs use a Git base OID plus a bounded `DeterministicTarArchive` overlay applied onto an ephemeral CoW worktree (`NativeCowClone`).
  * `TeamPeer` compute remains disabled in Phase 1 (pending `SandboxTier 3` microVMs). For Phase 1 `TeamPeer` `ModelIntent::Verify`, requesters export strictly from the local Git ODB (`gix`), never raw working-tree files. If the worktree, submodules (`./shulni`, `./prangri`), or `--add-dir` roots contain uncommitted edits, `Verify` fails closed locally and prints the exact dirty root paths.

### 6. Wire Framing, Capability Handshake Fix, `Cedar` Policy, and Network Rules

Collision-free namespace allocations (verified against [version.rs](../crates/srx-proto/src/version.rs#L176-L335), [ADR-0017](../adr/0017-airgap.md), and [ADR-0018](../adr/0018-proximity.md)):

| Namespace | Allocation | Clear Of |
| :--- | :--- | :--- |
| `CapFlags` | `COMPUTE_MESH_V1 = 1 << 23`, `PIPELINE_INFER_V1 = 1 << 24` | `BLOB_SWARM_V1` (`19`), `MARKET_V1` (`20`), `ADR-0017` (`21`), `ADR-0018` (`22`) |
| `EXT_TAG_*` | `EXT_TAG_MESH_JOB_CTX = 0x0005` | `TRACE_CTX` (`0x0001`), `REQ_ID` (`0x0002`), `ADR-0017` (`0x0003`), `ADR-0018` (`0x0004`) |
| `rpc_kind` | `0x0B00..=0x0B3F` (mesh control, probe, lease, pause, evict, explain) | `VOICE_START` (`0x0A20`), `DREAM_START` (`0x0BE0`) |
| `WORKER_ID_MESH_*` | `..._0006+` | Existing worker identifiers |
| `TargetKind` | `MeshPeer = 6` | Existing `0..=5` targets ([surfaces.rs](../crates/srx-proto/src/surfaces.rs#L549-L555)) |
| `SpanBucket` | `MeshOffload = 8` | `OfflineTransferIo = 6`, `ProximityRadio = 7` |
| Feature Freeze | `FF-187..=FF-191` | `FF-186` (live on `origin/main`) |

* **Dedicated DTOs:** Define versioned mesh structs in `crates/srx-proto/src/mesh.rs` with `#[serde(deny_unknown_fields)]` and `EXT_TLV_MUST_UNDERSTAND` rather than mutating existing closed DTOs.
* **Handshake intersection fix:** Update [DaemonRuntime::handshake](../crates/srxd/src/lib.rs#L491-L496) to return `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` instead of blindly echoing `hello.client_caps`.
* **`Cedar` schema and `inv-15a..inv-15f`:**
  * Extend [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema#L51-L57) with `Peer.trustTier: String`, resource entities `Srx::MeshJob` and `Srx::InferenceShard`, and actions `DispatchMeshJob`, `AcceptMeshJob`, `OffloadInference`, `ServeInferenceShard`, and `PairMeshPeer`.
  * Fix [CedarPolicyEngine::build_entities](../crates/srx-policy/src/engine.rs#L342-L395) to populate `Srx::Peer` attributes when `Peer` appears as either `principal` or `resource`.
  * Wire all five actions into `inv-3`, `inv-4`, `inv-5`, `inv-9`, `inv-11d`, and add six fail-closed `forbid` rules overriding `@id("base-permit-safe-defaults")`:
    * `inv-15a`: Block all mesh actions under `EgressTier::AirgapLocal` for every principal (`User`, `Agent`, `Worker`, `Plugin`, `Peer`).
    * `inv-15b`: Forbid `ServeInferenceShard` and `OffloadInference` with sharded stages when `resource.trustTier == "TeamPeer"` (activation-inversion guard).
    * `inv-15c`: Forbid `DispatchMeshJob` to `TeamPeer` in Phase 1 (inference-only until `SandboxTier 3` microVMs land).
    * `inv-15d`: Forbid `ModelIntent::LocalPrivate` offload unless `resource.trustTier == "PersonalFleet"` and `private_scope == "personal-fleet"` and donor uses `PersonalMeshSupervised`.
    * `inv-15e`: Forbid bulk mesh transfers (`> 16 MiB`), weight syncs, and pipeline activations over `SelfHostedIrohRelay` without explicit operator override.
    * `inv-15f`: Forbid any `Peer` with `revoked == true` or `verified == false`.
* **Network, SSRF, and pairing controls:**
  * Set `RelayMode::Disabled` under `EgressTier::LanVpnMesh` (zero `n0.computer` default relays).
  * Allow link-local addresses (`fe80::/10`, `169.254.0.0/16`) inside `ssrf.rs` under `LanVpnMesh` strictly on verified Thunderbolt interfaces (pending Phase 0 Question 1).
  * Limit opt-in LAN discovery strictly to pre-paired `NodeID`s (zero TOFU).
  * Consolidate pairing under `srx pair` and `paired_devices` with `--trust personal|team --capabilities ...`, guided `srx mesh setup` wizard, SAS verification on `SSHSIG` key rotation, donor badge, and `srx mesh pause --for 2h` / `srx mesh evict`.
  * Add feature-scoped `cargo deny` CI checks because [deny.toml](../deny.toml#L5) defaults to `all-features = false`.

### 7. Distributed Trace Propagation, Monotonic Telemetry Trailers, and Typed Faults

* **Trace propagation:** Forward 24-byte `EXT_TAG_TRACE_CTX` (`TraceId`, `SpanId`) plus `stage_index` through [srx-llm/src/ipc.rs](../crates/srx-llm/src/ipc.rs#L154-L200), `sharbh/mesh/1` frames, and W3C `traceparent` headers inside [http.rs](../crates/srx-llm/src/http.rs#L395-L419). Strip untrusted `srx.policy_applied` claims at ingress (`CMP-18`).
* **Piggybacked monotonic trailers:** Append a `<= 256 B/hop` trailer using monotonic durations (immune to clock skew) on every completion, abort, and preemption frame: `peer_short_id`, `transport_path` (`tb | lan_direct | wan_direct | relay`), `active_device` (`metal | cuda | cpu`, exposing silent CPU fallback at [gguf_engine.rs](../crates/srx-llm/src/gguf_engine.rs#L277)), `cas_sync_ms`, `queue_ms`, `net_rtt_us`, `compute_ms`, `pressure_level`, and `abort_reason`. Store trailers in requester `compute_receipts.ext_jcs` for `srx mesh explain` and `srx mesh diag <trace_id>`.
* **Typed holds and donor receipts:** Map `MeshHoldReason` (`DonorPreemptedLocalInteractive`, `DonorPressureCritical`, `EgressTightened`, `WeightDigestMismatch`) to `ExitDisposition::AvailabilityHold` (`exit 75`, `exit_code = NULL`) so preemption never triggers `Refinery` or `LoopThrashGuard` failure loops. Record redacted donor-side receipts (peer prefix, role, digest, peak RSS/VRAM, duration; zero prompts or code).

### 8. Phase 1.5 and Phase 2 Seams (Speculative Decoding and Wired `--dedicated` PP)

* **Phase 1.5 — Distributed Speculative Decoding:** The requester drafts `M = 6–8` tokens on its resident `3B–4B` model and sends `< 1 KiB` token IDs to one paired GPU host for batched verification over LAN or WAN. This avoids pipeline bubbles and multi-peer deadlock while reusing current `gqa.rs`.
* **Phase 2 — Wired `--dedicated` `PersonalFleet` Pure-Rust PP:**
  * Gate strictly to `--dedicated` `PersonalFleet` hosts on wired links (`RTT <= 2 ms`, `BW >= 5 Gbps`).
  * Refactor `GqaModel` inside [gqa.rs](../crates/srx-llm/src/gqa.rs#L206-L346) into one unified `GqaStage { layer_range, tok_embeddings: Option, layers, output_norm: Option, lm_head: Option }` so single-host mode remains `0..block_count` with both endpoints enabled.
  * Use Ring topology where Stage `0` retains `token_embd`, `output_norm`, `lm_head`, `Tokenizer`, and `llguidance` to avoid `[151,936]` logit transfers and `pending_tokens` desync.
  * Apply Asymmetric Speculative Pipelining: draft `M = 6–12` tokens locally, verify `[1, M, d_model]` in one batched pass on `sharbh/tensor/1`, compress wire activations with existing `quantize_q8_0` ([kv.rs](../crates/srx-llm/src/kv.rs#L80-L112)), and roll back rejected suffix tokens in `O(1)` via `KvSlot::truncate` (`kv.rs:416-420`).
  * Use `iroh-blobs` `HashSeq` virtual sharding (`header.gguf-meta`, `embed_head`, per-layer `blk.{i}`), Stateless Token-Frontier Continuation (`1.6 KiB` replay of `[prompt || emitted[0..t]]` via `longest_common_prefix` on replacement stages), and a Requester-Driven Ephemeral Gang Coordinator (`1.5–3 s` `TentativeHold` micro-leases ordered lexicographically by `NodeID` or Wound-Wait).

### 9. Trinity Coverage (`Prangri` GUI and `Shulni` Track B)

Per [ADR-0009](../adr/0009-shulini.md), Track A keeps zero build or runtime dependency on `./shulni` or `./prangri`:

* **`Prangri` (`pn`) GUI toolkit:** `srx-sbc` and `srx-gui` never link `iroh`, `srx-relay`, or mesh network stacks. Live donor badges, preemption retry dialogs, and `srx mesh status` views pass strictly as `srx-kit` `ViewModel` and `UiIntent` payloads over `StranglerSeam`.
* **`Shulni` (`sn`) Track B SBC boundary:** On `512 MiB` Linux ARM SBCs running Track B `srx-sbc`, `srx-relay bridge` and `srx-mesh` execute out-of-process behind `srxd` (`0 MiB` idle when disabled). `RP2350` microcontrollers do not run `srx-mesh` or `srx-relay bridge`.

---

## Alternatives Considered

### Alternative A: Full Original Hypothesis in v1

Ship background gossip, whole-job compute, whole-request LLM offload, pure-Rust pipeline parallelism (PP) across opportunistic `16 GiB` laptops, remote Python/CUDA supervisors (`vllm`, `mlx-lm`) inside `srxd`, and `TeamPeer` compute and PP in one release.

* **Pros:** Covers the broadest scope on paper in one milestone.
* **Cons:** Depends on four unshipped foundations (`iroh`, `srx-blob`, `srx-remote` transport, and `srx-llm-local` 30-minute soak). Dense `32B` Q4 batch-1 PP across four `16 GiB` Apple Silicon laptops yields `2.0–3.86 tok/s`, consumes `5.4–6.0 GiB` per donor, and suffers `34–71%` abort rates under `5%/min` preemption hazard. Activation inversion leaks plaintext prompts to `TeamPeer`. Remote Python/CUDA supervisors break `srxd` footprint and crate walls.
* **Reason for Rejection:** Rejected by author: Phase 1 ships whole-job and whole-request offload over existing donor `srx-llm` routers first, keeping pure-Rust PP gated to Phase 2 wired `--dedicated` `PersonalFleet`.

### Alternative B: Permanent `Interop`-Only Multi-Host Sharding

Keep `srx-llm-local` strictly single-host forever and route every multi-host sharded model to external `Interop` clusters (`Exo`, `llama.cpp --rpc`, `vllm`, `mlx.distributed`) behind `LlmTransport`.

* **Pros:** Zero `gqa.rs`, `kv.rs`, or `cas.rs` sharding debt. Provides immediate MoE, CUDA, MLX, and Thunderbolt RDMA parity and matches [dossiers/exo/README.md](../dossiers/exo/README.md).
* **Cons:** Gives up Sharbh-native per-stage `ResourceLeaseBroker` preemption and pure-Rust `Supersede` ownership if multi-host sharding becomes a core user workflow.
* **Reason for Rejection:** Partially adopted for v1 only and rejected as a permanent ceiling by author: use `Interop` behind `LlmTransport` in Phase 1, then add native pure-Rust `GqaStage` PP in Phase 2 for wired `--dedicated` `PersonalFleet`.

### Alternative C: Tensor Parallelism (TP) Across Local Peers

Split attention heads and MLP layers across local peers with `AllReduce` barriers after every layer (`128` barriers per token for a `32B` model).

* **Pros:** Parallelizes memory bandwidth across homogeneous GPUs.
* **Cons:** Requires `< 10 µs` NVLink or RDMA interconnects. Over Wi-Fi, `1 GbE`, or WAN, synchronization latency stalls every decode step.
* **Reason for Rejection:** Rejected by author: network physics excludes TP on consumer LAN, Wi-Fi, and WAN links.

### Alternative D: `srx-collab` or Separate Per-Subsystem `iroh::Endpoint` Ownership

Host the single `iroh::Endpoint` inside `srx-collab`, or run separate Ed25519 `NodeID` endpoints inside `srx-remote` and `srx-collab`.

* **Pros:** Avoids adding ALPN dispatch inside `srx-relay bridge`.
* **Cons:** `srx-collab` already carries `loro` CRDT, COBs, `srx-blob`, and `srx-proximity` under a `< 40 MiB` budget. Separate endpoints break single-`NodeID` pairing and duplicate QUIC sockets and relay connections.
* **Reason for Rejection:** Rejected by author: `srx-relay bridge --features iroh-mesh` (`< 25 MiB` idle, `0 MiB` disabled) acts as the single host `iroh::Endpoint` ALPN multiplexer.

### Alternative E: Background Gossip Scheduler and Live KV-Cache Migration

Run a continuous peer-headroom gossip daemon and migrate `100–300 MiB` KV caches to backup peers when a donor preempts mid-generation.

* **Pros:** Maintains a continuous cluster view and resumes mid-stream without token replay.
* **Cons:** Background gossip drains laptop battery, drifts `100x–200x` behind `50 ms` `16 GiB` memory swings, and causes double-booking races. Live KV migration consumes hundreds of megabytes of RAM and bandwidth on constrained laptops.
* **Reason for Rejection:** Rejected by author: Phase 1 uses requester-owned `< 100 B` on-demand `CapacityProbe` plus donor atomic `SQLite BEGIN IMMEDIATE` `TryReserve`, and Phase 2 uses Stateless Token-Frontier Continuation (`1.6 KiB` token replay).

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Activation inversion leaks prompts across `TeamPeer` | High | High | Forbid PP on `TeamPeer` unconditionally via `Cedar` `inv-15b`. |
| `baseline.cedar` catch-all `permit` leaves new actions open | Medium | High | Wire every mesh action into `inv-3`, `inv-4`, `inv-5`, `inv-9`, `inv-11d`, and fail-closed `inv-15a..inv-15f`; test negative cases in CI. |
| `16 GiB` donor starvation or non-preemptible Metal buffer | High | High | Block opportunistic `<= 16 GiB` GPU donation during active local sessions or builds; run guest inference in a `SIGKILL`-able worker; apply atomic admission-time preemption and `60 s` hysteresis. |
| Silent `SelfHostedIrohRelay` fallback causes high egress bills | Medium | High | At `\$0.09/GB`, block `> 16 MiB` bulk transfers, weight syncs, and pipeline activations over `SelfHostedIrohRelay` by default via `inv-15e`. |
| Dirty worktree produces false-green `TeamPeer` `Verify` | Medium | Medium | Export committed `HEAD` strictly via `gix` ODB; fail closed locally and list dirty roots (including `./shulni`, `./prangri`, and `--add-dir`). |
| Heterogeneous `Interop` grammar and template drift | High | Medium | Fix missing `"name"` in `response_format.json_schema` (`http.rs:584-589`); run a 1-token `JsonSchema` self-test before advertising support in signed descriptors. |
| `DaemonRuntime::handshake` echoes unsupported `CapFlags` | High | High | Intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` and require `EXT_TLV_MUST_UNDERSTAND`. |
| Blanket link-local allowlisting weakens SSRF walls | Medium | High | Allow `fe80::/10` and `169.254.0.0/16` under `LanVpnMesh` strictly on verified Thunderbolt interfaces (Phase 0 check). |

---

## Strategic Frameworks (`AGENTS.md` §3)

### SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Zero new workspace crates (`44`-crate cap), `0 MiB` idle RSS, single host `iroh::Endpoint` multiplexer, atomic donor-local admission, zero silent capability downgrade, and strict `AirgapLocal` exclusion. |
| **Weaknesses** | Depends on unshipped `v0.3.0` (`iroh`, `srx-blob`) and `v0.4.0` (`srx-remote` transport); Phase 1 omits native pure-Rust PP and `TeamPeer` code execution. |
| **Opportunities** | Turns idle desktops, Mac Studios, and teammate GPU boxes into private zero-cloud compute and cross-family `Verify` capacity. |
| **Threats** | Compromised `TeamPeer` poisoning outputs, misconfigured WAN relays incurring egress costs, and upstream `Interop` backend schema drift. |

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue LAN host impersonates a paired peer | Pre-paired `NodeID` matching only (zero TOFU), `iroh` mutual QUIC auth (`tls-ring-ml-kem`), and `SSHSIG` verification with SAS key-rotation recovery. |
| **Tampering** | Compromised `TeamPeer` modifies artifacts or receipts | Restrict `TeamPeer` to inference-only in Phase 1, clamp outputs to `TrustRank::UntrustedExternal`, and strip untrusted `srx.policy_applied` claims (`CMP-18`). |
| **Repudiation** | Unlogged guest compute or inference consumption | Record redacted donor-side receipts in `mesh_lease_history` and requester-side `<= 256 B/hop` trailers in `compute_receipts.ext_jcs`. |
| **Information Disclosure** | Prompt leak via activation inversion or `LocalPrivate` egress | Forbid PP on `TeamPeer` (`inv-15b`); require explicit `private_scope = "personal-fleet"` plus `PersonalMeshSupervised` (`inv-15d`); zero prompt text in donor audit logs. |
| **Denial of Service** | Guest workloads exhaust donor RAM, battery, or relay bandwidth | Pin guests to `BackgroundIo (0)`, enforce atomic preemption, `60 s` hysteresis, `max_mesh_retries = 2`, event-driven OS pause listeners, and `> 16 MiB` relay cap (`inv-15e`). |
| **Elevation of Privilege** | Mesh bypasses `AirgapLocal` or `base-permit-safe-defaults` | Wire all five actions into `inv-15a..inv-15f` covering all principals; build `TeamPeer` exports from committed `HEAD` ODB only. |

### Competitive Positioning and TCO

| Metric | Cloud APIs and Cloud VMs | Ad-Hoc `Exo` / SSH Scripts | Sharbh Compute and Inference Mesh |
| :--- | :--- | :--- | :--- |
| Marginal cost on owned hardware | High (per-token / per-hour + egress) | Zero after manual setup | Zero direct LAN/TB; WAN bulk capped by default |
| Idle daemon footprint | N/A (external) | Variable (often persistent Python) | `0 MiB` disabled; `< 25 MiB` `srx-relay bridge` |
| `16 GiB` laptop preemption safety | N/A | Manual kill or OOM thrash | Atomic `BackgroundIo (0)` preemption + `SIGKILL` worker |
| Policy, audit, and `AirgapLocal` | Provider-dependent | None by default | `Cedar` `inv-15a..inv-15f`, monotonic trace trailers, `exit 75` holds |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:**
  * *Solo multi-machine developer:* Owns a `16 GiB` laptop plus a desktop or GPU workstation; wants builds and `32B` turns offloaded without maintaining SSH scripts.
  * *Air-gap-conscious team lead:* Wants cross-family `ModelIntent::Verify` diffs checked by a teammate's machine with zero cloud egress and zero uncommitted-file leakage.
* **Switching cost:** Low. Users run `srx mesh setup` once to flip the default-off gates, enroll peers with `srx pair`, and fall back to local execution automatically whenever no peer is paired.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Action |
| :--- | :--- | :--- | :--- |
| Donor preempts guest inference mid-stream | Medium | `MeshHoldReason::DonorPreemptedLocalInteractive` | Return `exit 75` (`exit_code = NULL`), mark partial output, prompt user; enter `60 s` donor cooldown. |
| Peer drops mid-build | Medium | QUIC connection timeout / disconnect | Retry on next eligible peer up to `max_mesh_retries = 2`, then fail closed with `Hold`. |
| `mlx-lm` silently ignores `response_format` | High | 1-token startup `JsonSchema` self-test | Omit `JsonSchema` bit from signed Inference Capability Descriptor; route structured calls elsewhere. |
| `SelfHostedIrohRelay` fallback on `> 16 MiB` transfer | Medium | Pre-send size check + `transport_path == relay` | Block transfer via `inv-15e`; print estimated egress cost and override command. |
| `AirgapLocal` enabled mid-session | High | Policy reload listener | Terminate `srx-mesh` and `srx-relay bridge` immediately (`0 MiB` RSS) and log redacted receipt. |
| `SSHSIG` peer key rotates | High | Signature verification mismatch | Block peer immediately (`inv-15f`); require SAS re-verification via `srx pair`. |

### Go-to-Market (GTM) Strategy

* Ship opt-in in `v0.4.0+` behind default-off gates (`--features iroh-mesh` and `--features p2p-mesh`) after `v0.3.0` `iroh`/`srx-blob` and `v0.4.0` `srx-remote` land.
* Keep zero-config installs local-first with `0 MiB` mesh RSS and zero background broadcasts.
* Onboard users through one `srx mesh setup` wizard and lead messaging with measurable `16 GiB` laptop safety, zero cloud token bills, and plain-English preemption controls.

---

## Non-Functional Requirements

* **Security and Privacy:** Mutual QUIC auth (`tls-ring-ml-kem`) on pre-paired `NodeID`s only; zero TOFU discovery; zero prompts or code in donor audit logs; `telemetry.otlp.enabled = false` by default; `Cedar` `inv-15a..inv-15f` fail-closed over `base-permit-safe-defaults`.
* **Performance and Resource Budgets:**
  * `0 MiB` idle RSS when mesh is disabled or in `AirgapLocal`.
  * `< 25 MiB` idle RSS for `srx-relay bridge` (`specs/collab.md:26`).
  * `< 100 B` `CapacityProbe` payload (`< 5 ms` typical LAN RTT).
  * `<= 256 B/hop` monotonic telemetry trailer.
  * `> 16 MiB` bulk transfer hard-blocked on `SelfHostedIrohRelay` by default.
  * `60 s` donor post-eviction hysteresis; `max_mesh_retries = 2` requester circuit breaker.
* **Rollout and Rollback:**
  * Gated behind `--features iroh-mesh` (`srx-relay`) and `--features p2p-mesh` (`srx-remote`).
  * Feature-scoped `cargo deny` checks run in CI (`deny.toml:5` sets `all-features = false`).
  * Schema migration `v5`/`v6` -> `v7` takes a pre-migration `VACUUM INTO .pre-v7.bak` snapshot (`KernelStore::init` rejects online downgrade).
  * `DaemonRuntime::handshake` capability intersection prevents mixed-version false claims.
* **ADR Exit Trigger:** Re-open `adr/0021-mesh.md` if `srx-relay bridge` UDS mux overhead exceeds `5%` CPU or `25 MiB` idle RSS on `1–10 Gbps` LAN tests, if network isolation fails `AirgapLocal` verification, or if `srx-llm-local` MoE changes Phase 2 PP economics.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2211.17192v2`](https://arxiv.org/abs/2211.17192v2) | `adopt` | [decoding](../research/decoding.md) | Speculative decoding grounds Phase 1.5 single-peer verification and Phase 2 Asymmetric Speculative Pipelining. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` motivates adaptive parallel decoding to amortize cross-node RTT. |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | `adopt` | [decoding](../research/decoding.md) | `RouteLLM` supports capability-aware routing between local `3B–4B` models and larger paired peers. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` motivates prefix reuse via `KvSlot::longest_common_prefix` during token-frontier continuation. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces `inv-15a..inv-15f` fail-closed mesh isolation and trust-tier boundaries. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs ground the Phase 2+ `SandboxTier 3` prerequisite for `TeamPeer` arbitrary compute. |

---

## Additional Resources

* [Local-First Hybrid LLM Inference Design](./inference.md)
* [Content-Verified Blob Distribution](./blobs.md) (`ADR-0016`)
* [Zero-RF Air-Gap Operation](./airgap.md) (`ADR-0017`)
* [Orthogonal BLE 5 Proximity Mesh](./proximity.md) (`ADR-0018`)
* [Normative Compute Specification](../specs/compute.md)
* [Normative Collaboration Specification](../specs/collab.md)
* [Exo Dossier](../dossiers/exo/README.md) (`Interop` verdict)
* [ADR-0011: Local-First Hybrid LLM Inference](../adr/0011-inference.md)

## Future Improvements

* **Phase 1.5 — Distributed Speculative Decoding:** Pair local `3B–4B` drafting with single-peer GPU batch verification (`< 1 KiB` token IDs) over LAN or WAN.
* **Phase 2 — Pure-Rust Wired `--dedicated` `PersonalFleet` PP:** Add unified `GqaStage`, Ring topology, Asymmetric Speculative Pipelining (`quantize_q8_0` wire activations), `HashSeq` virtual layer sharding, Stateless Token-Frontier Continuation, and MoE routing inside `gqa.rs`.
* **Phase 2+ — `TeamPeer` Arbitrary Compute:** Unlock committed-`HEAD` remote builds and tests on `TeamPeer` hosts after `SandboxTier 3` microVMs ship.
* **Gated CUDA / Vulkan Backends in `srx-llm-local`:** Extend first-party pure-Rust inference beyond Metal and CPU while keeping default builds GPU-crate-free.
* **Thunderbolt RDMA Fast Path:** Investigate optional low-latency link transport for wired Mac Studio clusters once Phase 2 benchmarks justify added complexity.

---

## Detailed Implementation Plan

### Phase 0: Empirical Feasibility Spikes and License Gates

#### 1. `../deny.toml` and `../Cargo.toml` (`Modify`)

* **What:** Add feature-scoped `cargo deny` checks for optional `iroh 1.7.0`, `iroh-blobs 0.105.0` (`tls-ring-ml-kem`), and any opt-in pre-paired LAN discovery crate. Record Phase 0 results for cross-OS Thunderbolt interface verification and `srx-relay bridge` UDS ALPN throughput (`< 5%` CPU, `< 25 MiB` idle RSS on `1–10 Gbps` LAN transfers).
* **Why:** Root `deny.toml:5` sets `all-features = false`, so optional mesh dependencies bypass default license checks. Phase 0 confirms both license hygiene and empirical host performance before runtime code lands.

### Phase 1: Wire Protocol, Handshake Fix, `Cedar` Policy, and `v7` Storage Foundations

#### 2. `../crates/srx-proto/src/version.rs`, `../crates/srx-proto/src/surfaces.rs`, `../crates/srx-proto/src/lib.rs`, and `../crates/srx-proto/src/mesh.rs` (`Modify` / `Create`)

* **What:** Reserve `CapFlags::COMPUTE_MESH_V1 = 1 << 23`, `CapFlags::PIPELINE_INFER_V1 = 1 << 24`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, `WORKER_ID_MESH_*` (`..._0006+`), `rpc_kind` `0x0B00..=0x0B3F`, `TargetKind::MeshPeer = 6`, and `SpanBucket::MeshOffload = 8`. Create `mesh.rs` with closed `#[serde(deny_unknown_fields)]` DTOs: `CapacityProbe`, `TryReserve`, `MeshHoldReason`, `InferenceCapabilityDescriptor`, `ToolchainCapabilityManifest`, and `MeshHopTrailer`. Re-export `mesh` from `lib.rs`.
* **Why:** Existing `srx-proto` DTOs enforce `#[serde(deny_unknown_fields)]`, so mesh contracts require dedicated versioned structs and collision-free opcode allocations clear of `ADR-0016`, `ADR-0017`, and `ADR-0018`.

#### 3. `../crates/srxd/src/lib.rs` (`Modify`)

* **What:** Update `DaemonRuntime::handshake` (`491–496`) to return `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` and reject unknown critical TLVs under `EXT_TLV_MUST_UNDERSTAND`.
* **Why:** Currently `handshake` echoes `hello.client_caps` directly, causing older daemons to advertise unsupported mesh capabilities falsely.

#### 4. `../crates/srx-policy/schema/srx.cedarschema`, `../crates/srx-policy/policies/baseline.cedar`, and `../crates/srx-policy/src/engine.rs` (`Modify`)

* **What:** Add `Peer.trustTier: String`, resource entities `Srx::MeshJob` and `Srx::InferenceShard`, and actions `DispatchMeshJob`, `AcceptMeshJob`, `OffloadInference`, `ServeInferenceShard`, and `PairMeshPeer`. Update `CedarPolicyEngine::build_entities` to populate `Srx::Peer` attributes when `Peer` acts as either `principal` or `resource`. Wire all five actions into `inv-3`, `inv-4`, `inv-5`, `inv-9`, and `inv-11d`, and add fail-closed `inv-15a..inv-15f` `forbid` rules.
* **Why:** `baseline.cedar` ends with `@id("base-permit-safe-defaults") permit (principal, action, resource);`. Without explicit `forbid` rules and peer-as-resource attributes, mesh actions fail open and bypass `AirgapLocal`, `TeamPeer`, and `LocalPrivate` walls.

#### 5. `../crates/srx-store/src/ddl.rs`, `../crates/srx-store/src/kernel_db.rs`, `../crates/srx-kernel/src/broker.rs`, `../crates/srx-kernel/src/audit.rs`, `../crates/srx-kernel/src/config.rs`, and `../crates/srx-store/src/audit_db.rs` (`Modify`)

* **What:** Bump `KERNEL_V7_USER_VERSION = 7` (after `ADR-0017` `v6`) with `ALTER TABLE resource_grants ADD COLUMN lease_origin`, `mesh_peer_trust` (FK to `paired_devices`), `mesh_donor_state`, and `mesh_lease_history`, creating a `VACUUM INTO .pre-v7.bak` backup prior to migration. Add atomic admission-time preemption in `KernelStore::request_slot` that pins `lease_origin != Local` grants to `BackgroundIo (0)` (exempt from `promote_aged_batch`), bypasses `idx_resource_grants_single_heavy_gpu` lockout against local `Foreground`/`Interactive` requests, and enforces the `60 s` post-eviction hysteresis cooldown. Add `MeshConfig` (`private_scope = "local-only"` default, relay bulk cap `16 MiB`, donor profile) and `AuditCategory::MeshEvent` while keeping `srx-audit.db` frozen at `v1`.
* **Why:** Protects donor `16 GiB` laptops from local `EditPredict` lockouts and `Batch` auto-promotion traps, keeps transient headroom out of synchronous SQLite writes, and preserves rollback safety.

### Phase 2: Single Host `iroh::Endpoint` ALPN Multiplexer and `srx-mesh` Worker

#### 6. `../crates/srx-relay/Cargo.toml`, `../crates/srx-relay/src/bridge.rs`, `../crates/srx-relay/src/config.rs`, and `../crates/srx-relay/src/main.rs` (`Modify`)

* **What:** Wire `--features iroh-mesh` in `srx-relay bridge` as the single host `iroh::Endpoint` ALPN multiplexer routing `sharbh/collab/1`, `sharbh/blobs/1`, `sharbh/mesh/1`, and `sharbh/tensor/1` over local UDS. Enforce `RelayMode::Disabled` in `LanVpnMesh` (zero `n0.computer` default relays), hard-block `> 16 MiB` bulk transfers, weight syncs, and pipeline activations over `SelfHostedIrohRelay` by default, and keep idle RSS at `0 MiB` when disabled or under `AirgapLocal`.
* **Why:** Prevents competing Ed25519 `NodeID` endpoints under the `44`-crate cap, keeps `iroh` and `rustls` out of `srxd` and `srx-llm`, and blocks runaway WAN relay egress charges (`\$0.09/GB`).

#### 7. `../crates/srx-sandbox/src/ssrf.rs` (`Modify`)

* **What:** Add Phase 0 verified Thunderbolt interface-scoped link-local allowlisting under `LanVpnMesh` without blanket `fe80::/10` or `169.254.0.0/16` rules.
* **Why:** Permits direct Thunderbolt Bridge IP links between paired desktops while preserving SSRF defenses on general network interfaces.

#### 8. `../crates/srx-remote/Cargo.toml`, `../crates/srx-remote/src/dispatch.rs`, `../crates/srx-remote/src/lib.rs`, `../crates/srx-remote/src/mesh.rs`, and `../crates/srx-remote/src/bin/srx_mesh.rs` (`Modify` / `Create`)

* **What:** Add feature `p2p-mesh` and `[[bin]] name = "srx-mesh"`. Implement requester-owned `< 100 B` scatter-gather `CapacityProbe`, donor `TryReserve` handler over UDS to `srxd`, signed Toolchain Capability Manifest exchange, isolated `CARGO_TARGET_DIR` per `(peer_pubkey, repo_id, toolchain_hash)`, two-layer `PersonalFleet` dirty sync (Git base OID plus bounded `DeterministicTarArchive` onto `NativeCowClone`), `gix` ODB committed-`HEAD` export with fail-closed dirty-root check (including `./shulni`, `./prangri`, and `--add-dir`), event-driven OS battery/thermal/pressure listeners, `max_mesh_retries = 2` circuit breaker, and `<= 256 B/hop` monotonic telemetry trailers.
* **Why:** Keeps compute scheduling and dispatch inside `srx-remote` instead of growing `srx-collab`, eliminates background gossip battery drain, and stops stale-code `Verify` runs and build-cache poisoning.

### Phase 3: `srx-llm` Offload, Guest Worker Isolation, Trace Propagation, and CLI / UI Seams

#### 9. `../crates/srx-llm/src/guard.rs`, `../crates/srx-llm/src/types.rs`, `../crates/srx-llm/src/router.rs`, `../crates/srx-llm/src/http.rs`, `../crates/srx-llm/src/probe.rs`, `../crates/srx-llm/src/ipc.rs`, `../crates/srx-llm/src/local.rs`, and `../crates/srx-llm/src/gguf_engine.rs` (`Modify`)

* **What:** Add `RuntimeClass::PersonalMeshSupervised` and explicit opt-in `private_scope = "personal-fleet"` (`ADR-0011` amendment). Replace the silent stream-error retry loop in `router.rs` (`736–809`) with fail-closed `Hold` (`exit 75`) or explicit opt-in degraded provenance. Add the missing `"name"` field inside `response_format.json_schema` in `http.rs` (`584–589`). Extend `probe.rs` (`146–247`) to emit signed Inference Capability Descriptors gated by a 1-token `JsonSchema` self-test. Propagate 24-byte `EXT_TAG_TRACE_CTX` through `ipc.rs` (`154–200`) and W3C `traceparent` headers in `http.rs` (`395–419`), stripping untrusted `srx.policy_applied` claims (`CMP-18`). Add `--mode guest-stage` `SIGKILL`-able worker execution in `local.rs` and inter-layer `cancel.is_cancelled()` checks in `gguf_engine.rs` (`463–485`).
* **Why:** Enables safe whole-request proxying to the donor's own `srx-llm` router, fixes strict `vllm` HTTP `400` failures and silent `mlx-lm` schema ignores, protects `16 GiB` donors from non-preemptible Metal buffers, and restores end-to-end trace correlation.

#### 10. `../crates/srxd/src/main.rs`, `../crates/srx/src/main.rs`, `../crates/srx/src/mesh.rs`, `../crates/srx/src/diag.rs`, and `../crates/srx-kit/` view models (`Modify` / `Create`)

* **What:** Supervise `srx-relay bridge` and `srx-mesh` lazily from `srxd` with immediate shutdown when `AirgapLocal` activates. Consolidate pairing into `srx pair --trust personal|team --capabilities ...` backed by `paired_devices`. Add `srx mesh setup`, `status`, `pause --for 2h`, `evict`, `explain`, and `diag <trace_id>` using plain-English ASD-STE100 labels. Emit donor badge, auto-pause reason, and preemption prompt `ViewModel` / `UiIntent` payloads through `srx-kit` over `StranglerSeam`.
* **Why:** Avoids adding a fifth fragmented pairing CLI, gives donors immediate visibility and an emergency brake, and keeps `Prangri` (`srx-sbc`, `srx-gui`) free of `iroh` and mesh network dependencies.

### Phase 4: Named Test Suites, Documentation, ADR, Specs, and Freeze Ledger

#### 11. Named Integration Test Suites (`Create`)

* `../crates/srx-policy/tests/mesh_cedar.rs`: Tests `inv-15a..inv-15f`, `base-permit-safe-defaults` negative coverage, `Peer` as resource, `TeamPeer` PP/compute blocks, and `LocalPrivate` single-host default versus explicit opt-in.
* `../crates/srx-store/tests/mesh_broker_v7.rs`: Tests `v7` migration, `VACUUM INTO .pre-v7.bak` backup, admission-time preemption under `single_gpu_cap`, `BackgroundIo (0)` exemption from `promote_aged_batch`, and `60 s` hysteresis.
* `../crates/srx-remote/tests/mesh_dispatch.rs`: Tests scatter-gather `CapacityProbe`, `TryReserve`, dirty-worktree fail-closed checks (including `./shulni`, `./prangri`, `--add-dir`), `CARGO_TARGET_DIR` isolation, `max_mesh_retries = 2`, `exit 75` hold mapping, and monotonic trailer storage.
* `../crates/srx-llm/tests/mesh_infer.rs`: Tests `PersonalMeshSupervised`, `http.rs` `json_schema` `"name"` fix, 1-token `JsonSchema` self-test, zero silent downgrade, `EXT_TAG_TRACE_CTX` / W3C `traceparent` forwarding, and `guest-stage` `SIGKILL` reclamation.
* `../crates/srx-relay/tests/mesh_alpn_mux.rs`: Tests four-ALPN UDS demultiplexing, `RelayMode::Disabled` in `LanVpnMesh`, `> 16 MiB` `SelfHostedIrohRelay` cap, and `0 MiB` RSS in `AirgapLocal`.
* `../crates/srxd/tests/handshake_caps.rs`: Tests `DaemonRuntime::handshake` capability intersection against older and newer client bitmasks.
* `../crates/srx/tests/mesh_cli.rs`: Tests `CUJ 1`–`CUJ 4`, `srx mesh setup|status|pause|evict|explain|diag`, and plain-English CLI output.

#### 12. Documentation, ADR, Specs, and Freeze Ledger (`Create` / `Modify`)

* `./mesh.md` (`Create`) and `./README.md` (`Modify`): Publish the finalized design document and register it in the design index.
* `../adr/0021-mesh.md` (`Create`) and `../adr/README.md` (`Modify`): Record the `ADR-0011` amendment (`RuntimeClass::PersonalMeshSupervised`, `private_scope = "personal-fleet"`), `srx-relay bridge` single-endpoint multiplexer decision, `v7` additive schema, and `DaemonRuntime::handshake` fix.
* `../specs/compute.md`, `../specs/collab.md`, `../specs/proto.md`, `../specs/kernel.md`, `../specs/agent.md`, and `../specs/surfaces.md` (`Modify`): Synchronize normative contracts, opcodes, schema tables, and Trinity UI seams.
* `../features/freeze.md` and `../features/ledger.yaml` (`Modify`): Append `FF-187..=FF-191`.

### Deferred Roadmap Targets (Phase 1.5 and Phase 2 — Out of Phase 1 Scope)

Phase 1 implementers must **not** modify these paths for sharded inference:

* `../crates/srx-llm/src/gqa.rs`, `../crates/srx-llm/src/kv.rs`, and `../crates/srx-llm/src/cas.rs`: Deferred to Phase 2 unified `GqaStage`, `quantize_q8_0` wire activations, `KvSlot::truncate` speculative rollback, and MoE routing.
* `../crates/srx-collab/src/swarm.rs`: Deferred to Phase 2 `HashSeq` layer-granular virtual sharding.
* `../crates/srx-remote/src/mesh.rs` (`sharbh/tensor/1` Ring and `TentativeHold`): Deferred to Phase 2 wired `--dedicated` `PersonalFleet` PP.

---

### Verification Plan

* **Crate walls and license checks:**
  * `cargo tree -p srxd` (confirm zero `iroh`, `iroh-blobs`, `rustls`, or `candle`)
  * `cargo tree -p srx-ui` (confirm zero `iroh`, `srx-relay`, or mesh network stacks)
  * `cargo tree -p srx-llm --no-default-features` and `cargo tree -p srx-remote --no-default-features` (confirm default builds stay free of `iroh` and GPU crates)
  * `cargo deny check --all-features` plus feature-scoped checks for `iroh-mesh` and `p2p-mesh`
* **Unit and integration tests:**
  * `cargo test -p srx-policy --test mesh_cedar`
  * `cargo test -p srx-store --test mesh_broker_v7`
  * `cargo test -p srx-remote --features p2p-mesh --test mesh_dispatch`
  * `cargo test -p srx-llm --test mesh_infer`
  * `cargo test -p srx-relay --features iroh-mesh --test mesh_alpn_mux`
  * `cargo test -p srxd --test handshake_caps`
  * `cargo test -p srx --test mesh_cli`
* **Documentation, tracker, and workspace gates:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask design check --strict`
  * `cargo xtask research check`
  * `cargo xtask track check`
  * `cargo xtask validate`

*Drafted with EGM*
