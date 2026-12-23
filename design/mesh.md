# Compute and Inference Mesh for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Post-Stage 7 Revision)
* **Date:** `2026-12-23`
* **Standard:** ASD-STE100 Issue 9
* **Target Release:** `v0.4.0+` (proposed `adr/0021-mesh.md`; amends [ADR-0011](../adr/0011-inference.md) and extends [ADR-0016](../adr/0016-blobs.md); follows `v0.4.0` `srx-remote`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Compute Spec](../specs/compute.md) | [Collaboration Spec](../specs/collab.md) | [Local Inference Design](./inference.md) | [Blob Distribution](./blobs.md) | [Air-Gap Operation](./airgap.md) | [Proximity Mesh](./proximity.md) | [ADR-0006](../adr/0006-transport.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0016](../adr/0016-blobs.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0018](../adr/0018-proximity.md) | [P-02](../principles/confinement.md) | [P-07](../principles/frugality.md) | [P-08](../principles/offline.md) | [P-13](../principles/inference.md)

---

## Overview

Developers on a `16 GiB` laptop hit RAM, GPU, and CPU limits during Rust builds, tests, and local LLM inference. Many developers also own a desktop or GPU host, or work near teammates with idle machines. Today Sharbh cannot pool those machines without manual SSH target lists or external cluster tools.

This design defines a peer-to-peer (P2P) compute and inference mesh over authenticated `iroh` QUIC. It has no central master server. It stays inside the frozen `44`-crate cap, `#![forbid(unsafe_code)]`, `Apache-2.0` core, and the [deny.toml](../deny.toml) Cargo license allowlist ([AGENTS.md](../AGENTS.md) §1). It holds `0 MiB` idle RSS when disabled and obeys `P-02` confinement.

Sharbh delivers this mesh in three gated phases:

* **Phase 1 (`v0.4.0+`):** Offload whole compute jobs (builds, tests, evals) and whole LLM requests across a user's `PersonalFleet`. Allow inference-only offload (such as cross-family `ModelIntent::Verify`) to opt-in `TeamPeer` hosts. Route multi-host model sharding in v1 to `Interop` clusters (`Exo`, `vllm`, `mlx.distributed`) behind `LlmTransport`.
* **Phase 1.5:** Add Distributed Speculative Decoding. A local `3B–4B` model drafts tokens. One paired GPU host verifies token batches (`< 1 KiB` token IDs) over LAN or WAN.
* **Phase 2:** Add pure-Rust layer-sharded pipeline parallelism (PP) inside `srx-llm-local`, gated to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`). Add `TeamPeer` arbitrary code execution only after `SandboxTier::Tier1MicroVm` microVMs ship.

---

## The Problem

Six concrete codebase, security, and hardware barriers block multi-machine offload today:

1. **Two of three prerequisite layers remain incomplete:**
   `srx-collab` already links `iroh = "=1.7.0"` and `iroh-blobs = "=0.105.0"` behind `--features blob-iroh` ([crates/srx-collab/Cargo.toml](../crates/srx-collab/Cargo.toml)) and binds the single host `iroh::Endpoint` in `IrohBlobNode::start` ([crates/srx-collab/src/iroh.rs](../crates/srx-collab/src/iroh.rs)) per [ADR-0016](../adr/0016-blobs.md). However, `LocalMeshTransport` ([crates/srx-collab/src/mesh.rs](../crates/srx-collab/src/mesh.rs)) and `LocalBlobSwarm` ([crates/srx-collab/src/swarm.rs](../crates/srx-collab/src/swarm.rs)) remain in-memory fakes for room transport. `srx-remote` lacks network transport (`FederatedDispatchRouter` in [dispatch.rs](../crates/srx-remote/src/dispatch.rs) is a synchronous `BTreeMap` validator). `srx-llm-local` has not yet passed its 30-minute `16 GiB` soak ([ADR-0011](../adr/0011-inference.md)).
2. **`ResourceLeaseBroker` cannot protect donor local work:**
   `KernelStore::request_slot` ([kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) lacks admission-time preemption. `idx_resource_grants_single_heavy_gpu` ([ddl.rs](../crates/srx-store/src/ddl.rs)) allows only one heavy GPU grant in `Active` or `Revoking` state. That blocks local `EditPredict` (inline code completion) during the `2–5 s` soft unload window and exceeds the `<= 250 ms` TTFT target ([inference.md](./inference.md)). `KernelStore::promote_aged_batch` elevates `Batch (1)` grants to `Foreground (2)` after `30 s`. Inside [local.rs](../crates/srx-llm/src/local.rs), a held mutex blocks `LeaseRevoke` during active generation, and macOS Metal cannot preempt an active command buffer.
3. **`baseline.cedar` fails open, `Srx::Peer` lacks trust tiers, and activations leak prompts:**
   [baseline.cedar](../crates/srx-policy/policies/baseline.cedar) ends with `base-permit-safe-defaults` (`permit (principal, action, resource);`). New mesh actions fail open unless explicit `forbid` rules block them. Rule `inv-5a-airgap-forbid-egress` omits `Srx::User` and `Srx::Peer`. [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema) has no `trustTier` field on `Srx::Peer` and omits `Srx::Peer` from `appliesTo.resource`. `CedarPolicyEngine::build_entities` ([engine.rs](../crates/srx-policy/src/engine.rs)) omits `Srx::Peer` attributes when `Peer` is the resource. Transformer residual streams (`residual` in [gqa.rs](../crates/srx-llm/src/gqa.rs)) invert to near-verbatim prompt tokens, so PP across `TeamPeer` leaks plaintext prompts.
4. **`LocalPrivate` single-host rules block `PersonalFleet` offload:**
   `AirgapLlmGate::check_remote_allowed` ([guard.rs](../crates/srx-llm/src/guard.rs)) permits `ModelIntent::LocalPrivate` only on `RuntimeClass::SupervisedAirgap`. `select_route` ([router.rs](../crates/srx-llm/src/router.rs)) never routes `LocalPrivate` to `LanVpnMesh`. [inference.md](./inference.md) states that `LocalPrivate` never leaves the device. Routing `LocalPrivate` to a user desktop requires an opt-in amendment to [ADR-0011](../adr/0011-inference.md).
5. **Network limits and monolithic `srx-llm` block opportunistic laptop PP:**
   Analytical estimates for dense `qwen2.5-coder-32b-instruct` Q4_K_M (`18.12 GiB`) across four `16 GiB` Apple Silicon laptops (assuming `75 GB/s` effective bandwidth, Wi-Fi 6 at `18–35 MiB/s`, and `5%/min` Poisson preemption hazard) give `3.95 tok/s` pure compute max (`2.0–3.86 tok/s` after hops), `9.6–19.2 s` Wi-Fi 6 prefill (`8K` prompt), `5.4–6.0 GiB` per donor (above the `4.5 GiB` active-build cap), and `34–71%` multi-stage abort rates. [gqa.rs](../crates/srx-llm/src/gqa.rs) rejects MoE (`n_expert > 1`) and lacks CUDA. [kv.rs](../crates/srx-llm/src/kv.rs) hardcodes two slots. `MAX_WAN_FRAME_BYTES = 512 KiB` ([mesh.rs](../crates/srx-collab/src/mesh.rs)) cannot carry one `128`-token `32B` prefill chunk (`1.25–2.5 MiB`).
6. **Frozen `44`-crate cap, endpoint contention, and `handshake` capability echo:**
   Root [Cargo.toml](../Cargo.toml) holds `44` crates (`0` free slots). Compile walls keep `iroh` and `rustls` out of `srxd` (the local daemon kernel) and default `srx-llm`. Two processes cannot share one host Ed25519 `NodeID` endpoint ([blobs.md](./blobs.md)). `DaemonRuntime::handshake` ([crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)) echoes `hello.client_caps` without an intersection check, so older daemons advertise unsupported mesh flags.

---

## Goals

### Phase 1 Goals (`v0.4.0+`)

* **Single host `iroh::Endpoint` within `44` crates:** Extend `IrohBlobNode` inside `crates/srx-collab/src/iroh.rs` with `--features compute-mesh` for `sharbh/mesh/1`. Keep `iroh_blobs::ALPN` in-process with zero UDS proxy. Keep `srxd` and default `srx-llm` free of `iroh` and `rustls`, with `0 MiB` idle RSS when disabled.
* **Whole-job and whole-request offload:** Offload `PersonalFleet` builds, tests, and evals under `Tier2OsSandbox` with zero ambient secrets. Forward whole-request LLM calls over `iroh` QUIC to the donor `srx-llm` router (`srx-llm-local`, `llama-server`, `vllm`, `mlx-lm`, `Exo`). Add zero Python or CUDA supervisors inside `srxd`. Route v1 multi-host sharding to `Interop` clusters behind `LlmTransport`.
* **No background gossip:** Discover headroom with `< 100 B` `CapacityProbe` messages sent on demand (cap `<= 16` peers, hedged timeout) plus piggybacked `<= 24 B` headroom hints. Admit work with donor `SQLite BEGIN IMMEDIATE` `TryReserve` checks after an in-memory pre-filter and per-peer rate limit.
* **Donor protection and admission-time preemption:** Pin guest leases to `BackgroundIo (0)` with `lease_origin` tracking. Decouple `SIGKILL` and OS process exit wait into `srxd`. Restrict GPU donation to `--dedicated` hosts or idle `> 16 GiB` hosts while local sessions stay active. Apply a `60 s` monotonic and wall-clock cooldown after each eviction.
* **Fail-closed trust, policy, and downgrade rules:**
  * Restrict `TeamPeer` (`Srx::Peer`) to inference-only (`TrustRank::UntrustedExternal`, clean committed `HEAD` prompt/diff, zero PP).
  * Keep `ModelIntent::LocalPrivate` single-host by default. Allow `PersonalFleet` offload only with explicit `private_scope = "personal-fleet"` opt-in and `RuntimeClass::PersonalMeshSupervised`.
  * Block mesh activity under `EgressTier::AirgapLocal`. Allow direct LAN, Thunderbolt, or VPN links only under `LanVpnMesh`.
  * Cap `SelfHostedIrohRelay` traffic at `16 MiB` per transfer and `256 MiB/day` cumulative in the transport layer.
  * Never downgrade a preempted turn to a smaller model silently. Attempt capability-equivalent token-frontier failover (up to `max_mesh_retries = 2`) first, then emit `AvailabilityHold` (CLI exit status `75`, receipt `exit_code = NULL`).
* **Unified pairing, minimal schema, and telemetry:**
  * Enroll peers through `srx pair` and `paired_devices` with Trust On First Use (`TOFU`) disabled. Match pre-paired `NodeID`s only.
  * Reserve `KERNEL_V7_USER_VERSION = 7` (after live `v6`), `CapFlags::COMPUTE_MESH_V1 = 1 << 23`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, `rpc_kind` `0x0B00..=0x0B0F`, `TargetKind::MeshPeer = 6`, `SpanBucket::MeshOffload = 8`, `Cedar` `inv-15a..inv-15e`, and `FF-200..=FF-204`.
  * Fix `DaemonRuntime::handshake` to intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`.
  * Append `<= 256 B/hop` monotonic telemetry trailers to requester `compute_receipts.ext_jcs` for `srx mesh explain` and `srx mesh diag <trace_id>`.

### Post-Phase 1 Goals

* **Phase 1.5 (Distributed Speculative Decoding):** Pair a local `3B–4B` draft model with one GPU host for batch verification (`< 1 KiB` token IDs). Require identical tokenizer vocabulary and a positive RTT break-even check.
* **Phase 2 (Wired `--dedicated` `PersonalFleet` PP):** Add unified `GqaStage`, Ring topology, group-wise 3D activation quantization, and `HashSeq` layer virtual sharding. Gate to wired `--dedicated` `PersonalFleet` hosts (`RTT <= 2 ms`, `BW >= 5 Gbps`).
* **Phase 2+ (`TeamPeer` Compute):** Enable `TeamPeer` arbitrary code execution only after `SandboxTier::Tier1MicroVm` microVMs ship (`donor.sandbox_tier == Tier1MicroVm`).

---

## Non-Goals

* **No 45th workspace crate** and no `#![allow(unsafe_code)]` inside core crates.
* **No second `iroh::Endpoint` host** inside `srx-relay` or `srx-remote`, and no `iroh` inside `srxd` or default `srx-llm`.
* **No Tensor Parallelism (TP)** over Wi-Fi, `1 GbE`, or WAN.
* **No layer-sharded PP across `TeamPeer`**, opportunistic `16 GiB` laptops, Wi-Fi, or WAN `srx-relay`.
* **No background gossip daemon** or central scheduler.
* **No live KV-cache migration** across peers.
* **No silent capability downgrade** to smaller models on preemption or stream errors.
* **No Python, PyTorch, or CUDA supervisors** (`vllm`, `mlx-lm`) inside `srxd`.
* **No `TOFU` LAN discovery** and no agent-step offload in Phase 1 stateless compute workers.

---

## Glossary of Key Terms

* **`CapacityProbe`:** On-demand `< 100 B` request sent to paired peers (`<= 16`) to read RAM, VRAM, GPU backend, and donor state.
* **`COBs`:** Collaborative Objects stored in Git refs for review, plan, and document sync (`srx-collab`).
* **`EgressTier`:** Closed policy enum with `AirgapLocal` (zero network), `LanVpnMesh` (direct LAN, Thunderbolt, or VPN only), and `InternetRelay` (optional WAN `srx-relay`).
* **`GqaStage`:** Planned Phase 2 `gqa.rs` struct with optional `token_embd`, a `layer_range`, and optional `output_norm` / `lm_head`.
* **`HashSeq`:** An `iroh-blobs` `BLAKE3` ordered hash sequence that indexes model metadata and layer slices under one signed root.
* **`Interop` / `Supersede`:** Sharbh verdict tiers. `Supersede` means Sharbh builds a pure-Rust replacement. `Interop` means Sharbh invokes an optional external tool without making it primary.
* **`LoopThrashGuard`:** Kernel guard that halts repeated identical tool or agent failures.
* **`ModelIntent`:** Routing intent enum. `Standard` handles general coding turns. `Verify` runs cross-family diff review. `LocalPrivate` enforces private execution.
* **`PersonalFleet`:** Pre-paired devices owned by the same user (`Peer.trustTier == "PersonalFleet"`). Eligible for uncommitted worktrees and opt-in `LocalPrivate` offload.
* **`Refinery`:** Parallel worktree merge and verification queue inside `srx-vcs`.
* **`RuntimeClass::PersonalMeshSupervised`:** Proposed `ADR-0011` class that permits `LocalPrivate` offload inside a confined `PersonalFleet` donor sandbox when `private_scope = "personal-fleet"` is set.
* **`SandboxTier`:** Confinement lattice. `Tier1MicroVm = 1` is strongest (microVM). `Tier2OsSandbox = 2` uses Seatbelt or Landlock. `Tier3WorktreeOnly = 3` is weakest (same-UID worktree only).
* **`SAS`:** Short Authentication String compared visually by users to confirm key identity during pairing or key rotation.
* **`TeamPeer`:** Opt-in teammate device (`Srx::Peer`, `Peer.trustTier == "TeamPeer"`). Phase 1 restricts it to inference-only on clean `HEAD` with `TrustRank::UntrustedExternal` output.
* **`TOFU`:** Trust On First Use. Sharbh disables `TOFU` for mesh discovery and requires prior cryptographic pairing.
* **`Trinity`:** Sharbh's three-repository architecture: `Sharbh` (Track A ADE), `Prangri` (GUI toolkit: `srx-sbc`, `srx-gui`, plus shared `srx-kit` `StranglerSeam` separated from Track A desktop `srx-ui`), and `Shulni` (Track B language and SBC target).
* **`TryReserve`:** Donor-local `SQLite BEGIN IMMEDIATE` admission check inside `KernelStore::request_slot` that grants or denies a guest lease.

---

## Open Questions

Two empirical checks remain open before implementation:

* **Question 1 — `srx-collab` active-transfer overhead (Workstream 0):** While `IrohBlobNode` stays `< 40 MiB` idle RSS at rest (`0 MiB` when disabled), does `1–10 Gbps` LAN artifact transfer inside `srx-collab` stay under `5%` CPU overhead and keep control probes responsive?
* **Question 2 — Phase 2 MoE readiness gate:** Should Phase 2 pure-Rust PP wait for MoE routing in `gqa.rs` (such as `qwen3-30b-a3b`), or ship first on dense models with Asymmetric Speculative Pipelining?

---

## Critical User Journeys (CUJs)

### CUJ 1: `PersonalFleet` Whole-Request LLM and Build Offload

* **Given:** A developer runs Sharbh on a `16 GiB` laptop paired with an idle `64 GiB` desktop under `LanVpnMesh`. The user opts in to `private_scope = "personal-fleet"` only when offloading `LocalPrivate` prompts.
* **When:** The developer runs a `cargo test` build and a `32B` `Standard` coding turn.
* **Then:**
  * The laptop sends a `< 100 B` `CapacityProbe` (or uses fresh piggybacked hints for a 1-RTT `TryReserve`).
  * The desktop grants `BackgroundIo (0)` leases (`lease_origin = PersonalMesh`), runs `cargo test` inside `Tier2OsSandbox` in an isolated `CARGO_TARGET_DIR`, and proxies the LLM call to the donor `srx-llm` router.
  * Completion returns output plus a `<= 256 B/hop` monotonic trailer stored in the laptop `compute_receipts.ext_jcs`.

### CUJ 2: Donor Preemption and Zero Silent Downgrade

* **Given:** An idle `> 16 GiB` or `--dedicated` donor runs a `PersonalMesh` guest inference lease (`BackgroundIo (0)`). (Opportunistic `<= 16 GiB` laptops reject guest GPU leases during active local sessions.)
* **When:** The owner triggers local `Foreground` or `Interactive` GPU work.
* **Then:**
  * `KernelStore::request_slot` returns `PreemptRequired { victims }`. `srxd` sends `SIGKILL` to `srx-llm-local --mode guest-stage`, waits for OS process exit (bounded timeout), marks the victim `'Released'`, and retries local admission. Warm local `EditPredict` holds `<= 250 ms` TTFT on hosts that keep it resident; cold reload after preemption reports its measured reload time.
  * The donor applies a `60 s` cooldown in `srxd` RAM before accepting new guest leases.
  * The requester attempts capability-equivalent token-frontier failover (up to `max_mesh_retries = 2`). If no equivalent peer remains, it emits `AvailabilityHold` (CLI exit status `75`, receipt `exit_code = NULL`), marks partial output, and prompts `[Retry on mesh] [Run on local <model>] [Cancel]`.

### CUJ 3: `TeamPeer` Inference-Only Cross-Family `ModelIntent::Verify`

* **Given:** A developer pairs with a teammate GPU host (`--trust team`) under `LanVpnMesh`. The host serves a distinct model family behind `srx-llm`.
* **When:** The developer invokes `ModelIntent::Verify`. Case A has clean committed `HEAD`. Case B has uncommitted edits or a dirty submodule (`./shulni`).
* **Then:**
  * Case A scrubs a bounded prompt and diff from clean `HEAD` with `StreamingSecretScrubber` (block on match) and checks `inv-3` / `DeclassificationReceipt`. It sends no full repository archive. Output receives `TrustRank::UntrustedExternal`.
  * Case B fails closed locally and lists each dirty root.
  * `Cedar` `inv-15b` blocks any `TeamPeer` compute job or PP shard until `donor.sandbox_tier == Tier1MicroVm`.

### CUJ 4: `AirgapLocal` Exclusion and WAN `srx-relay` Cost Guard

* **Given:** Case A sets `EgressTier::AirgapLocal`. Case B runs under `InternetRelay` over `SelfHostedIrohRelay` (no direct UDP hole-punch).
* **When:** Case A runs `srx mesh enable` or triggers offload. Case B attempts a `19 GiB` weight pull, a `120 MiB` artifact transfer, or cumulative transfers over `256 MiB/day`.
* **Then:**
  * Case A fails closed under `Cedar` `inv-15a` with `0 MiB` mesh RSS.
  * Case B blocks transfers over `16 MiB` (or past the `256 MiB/day` cap) inside the transport layer, prints estimated egress cost and override command, and allows control or `<= 16 MiB` requests within budget.

---

## Technical Plan (Architecture)

### 1. Single Host `iroh::Endpoint` (`srx-collab` `IrohBlobNode`)

Sharbh extends the already-shipped `IrohBlobNode` inside [crates/srx-collab/src/iroh.rs](../crates/srx-collab/src/iroh.rs) ([ADR-0016](../adr/0016-blobs.md)) rather than creating a second `iroh::Endpoint` inside `srx-relay`. Live [crates/srx-relay/src/bridge.rs](../crates/srx-relay/src/bridge.rs) remains a `16 KiB` JSON TCP listener (`127.0.0.1:7841`) for pairing and webhooks.

```mermaid
flowchart LR
    Srxd["srxd Kernel (No iroh, No rustls)"] -->|"UDS RPC + Cedar inv-15"| Collab["srx-collab :: IrohBlobNode (--features blob-iroh,compute-mesh)"]
    Srxd -->|"UDS + LeaseBroker v7"| SrxLlm["srx-llm Router"]
    SrxLlm -->|"Local Pipe"| SrxLlmLocal["srx-llm-local (Metal / CPU / guest-stage)"]
    SrxLlm -->|"HyperLocalClient"| Interop["Interop (llama-server, vllm, mlx-lm, Exo)"]
    Collab -->|"In-Process Router"| Blob["iroh-blobs (iroh_blobs::ALPN)"]
    Collab -->|"In-Process Dispatch"| Remote["srx-remote::FederatedDispatchRouter"]
    Collab -->|"QUIC tls-ring-ml-kem"| Peers["Paired PersonalFleet / TeamPeer Nodes"]
```

| ALPN String | Owner | Purpose | Status |
| :--- | :--- | :--- | :--- |
| `iroh_blobs::ALPN` | `srx-collab :: IrohBlobNode` | In-process `BLAKE3` content-verified blob transfer | Shipped (`ADR-0016`, in-process) |
| `sharbh/collab/1` | `srx-collab` | CRDT, COBs, and room presence frames | Planned (`v0.3.0`) |
| `sharbh/mesh/1` | `srx-collab` -> `srx-remote` | Length-prefixed `CapacityProbe`, `TryReserve`, whole-job, whole-request LLM, cancel, and trailers | Phase 1 (`v0.4.0+`) |

When mesh and blob features stay inactive, `srx-collab` workers stay stopped (`0 MiB` idle RSS). Under `AirgapLocal`, `srxd` refuses to spawn network workers.

### 2. Discovery, Admission, and Anti-DoS Controls

Sharbh omits any background gossip daemon. Most fleets hold `2–10` paired machines, where gossip drains battery and drifts behind fast `16 GiB` memory shifts.

```mermaid
flowchart TD
    Req["Requester srxd + srx-collab"] -->|"Fresh Hint (under 10 s)?"| Path{"Cold or Warm?"}
    Path -->|"Warm / Prefix-Affine"| Reserve["1-RTT Speculative TryReserve"]
    Path -->|"Cold"| Probe["Hedged CapacityProbe (under 100 B, max 16 peers)"]
    Probe --> Reserve
    Reserve -->|"Rate Limit + RAM Pre-Filter"| Broker{"Donor request_slot (BEGIN IMMEDIATE)"}
    Broker -->|"Denied or Cooldown (60 s)"| Next["Next Peer / Hint Cache / Hold (exit 75)"]
    Broker -->|"Granted (BackgroundIo = 0)"| Exec["Tier2OsSandbox Job or Donor srx-llm"]
    Exec -->|"Output + max 256 B/hop Trailer"| Receipt["Requester compute_receipts.ext_jcs"]
```

* **Piggybacked headroom hints:** Replies and `MeshHopTrailer` frames carry `<= 24 B` donor headroom and `cooldown_until_ns`. Requesters keep this table in RAM only. Warm multi-turn sessions (`req.prefix_hash`) issue 1-RTT speculative `TryReserve` to preserve KV prefix caches.
* **Donor DoS protection:** Donors pre-filter requests in RAM and apply per-peer rate limits before `SQLite BEGIN IMMEDIATE`. Event-driven OS listeners (`IOPSNotification`, `NSProcessInfoThermalState`, `/proc/pressure/memory`) pause opportunistic donors with zero polling timers.
* **Hysteresis and retries:** Donors enforce a `60 s` cooldown in `srxd` RAM (monotonic plus wall-clock) after eviction. Requesters enforce `max_mesh_retries = 2` per peer.

### 3. Minimal `v7` Storage and Decoupled `srxd` Preemption

Live `srx-kernel.db` uses `KERNEL_V6_USER_VERSION = 6` (`64` tables, [ADR-0017](../adr/0017-airgap.md)). This design reserves `KERNEL_V7_USER_VERSION = 7` with one column and one table. It drops volatile donor state (kept in `MeshConfig` and `srxd` RAM) and duplicate receipt history (kept in append-only `srx-audit.db` under `AuditCategory::MeshEvent` and `compute_receipts`):

```sql
ALTER TABLE resource_grants
    ADD COLUMN lease_origin INTEGER NOT NULL DEFAULT 0 CHECK (lease_origin IN (0, 1, 2));
-- 0 = Local, 1 = PersonalMesh, 2 = TeamMesh

CREATE TABLE mesh_peer_trust (
    device_id BLOB PRIMARY KEY
        CHECK (length(device_id) = 16)
        REFERENCES paired_devices(device_id) ON DELETE RESTRICT,
    trust_tier INTEGER NOT NULL CHECK (trust_tier IN (1, 2)),
    allow_compute INTEGER NOT NULL DEFAULT 0 CHECK (allow_compute IN (0, 1)),
    allow_infer INTEGER NOT NULL DEFAULT 0 CHECK (allow_infer IN (0, 1)),
    max_cache_mib INTEGER NOT NULL DEFAULT 16384 CHECK (max_cache_mib >= 0),
    updated_ns INTEGER NOT NULL
) STRICT;
```

`KernelStore::init` rejects online downgrade; rollback restores the pre-migration `VACUUM INTO .pre-v7.bak` snapshot. Direct `v5 -> v7` migration chains `v5 -> v6 -> v7`.

Preemption stays cleanly split between `srx-store` and `srxd`:

* **Guest priority:** Guest leases (`lease_origin != 0`) enter at `ResourcePriority::BackgroundIo (0)`. `KernelStore::promote_aged_batch` already filters `effective_priority = 1` (`Batch`), so guests stay exempt from `30 s` elevation.
* **Decoupled takeover:** `KernelStore::request_slot` never calls `SIGKILL`. On budget or `idx_resource_grants_single_heavy_gpu` collision with a guest row, it returns `PreemptRequired { victims }`. `srxd` releases the SQLite lock, sends `SIGKILL` to `srx-llm-local --mode guest-stage`, waits for OS exit (`kqueue`/`pidfd`/`waitpid`, bounded timeout), transitions victim rows to `'Released'`, and retries local admission. This prevents both `SQLITE_CONSTRAINT_UNIQUE` errors and pre-reap double-allocation OOM.
* **`16 GiB` laptop gate:** Opportunistic `<= 16 GiB` laptops reject guest GPU leases while any local Sharbh session or build holds a lease.

### 4. Whole-Request Inference Offload and `ADR-0011` Amendment

* **Donor proxy:** `sharbh/mesh/1` forwards `LlmRequest` to the donor `srx-llm` router ([http.rs](../crates/srx-llm/src/http.rs), `HyperLocalClient`). `srxd` adds zero Python or CUDA supervisors. Non-preemptible `DiscoveredBestEffort` backends (`vllm`, `mlx-lm`, `Exo`) accept guest calls only on `--dedicated` donors.
* **Framing, cancel, and heartbeat:** `sharbh/mesh/1` uses length-prefixed binary frames (`4 MiB` prompt limit matching `MAX_WORKER_PROMPT_BYTES`, `16 MiB` control limit). It defines an explicit stream-cancel frame and heartbeat lease TTL so dropped requesters free donor GPUs.
* **Capability tables over cold-load probes:** Control frames rely on mutual Ed25519 QUIC auth (no per-probe signatures inside `srx-llm`, which holds no private key). [probe.rs](../crates/srx-llm/src/probe.rs) maps fingerprinted engines to a static capability table with two grammar tiers: `JsonSchemaConstrained` (preferred) and `JsonSchemaPostValidated` (guarded by `GrammarValidator::validate` in [guard.rs](../crates/srx-llm/src/guard.rs), max `1` retry). This avoids cold model loads from 1-token startup self-tests.
* **OpenAI schema fix:** Add the missing `"name"` field in `response_format.json_schema` inside [http.rs](../crates/srx-llm/src/http.rs) so strict `vllm` backends stop returning HTTP `400`.
* **Phase 1 token-frontier failover:** When a donor preempts mid-stream, replay `[prompt || emitted[0..t]]` onto an exact capability-equivalent peer (identical `model_id`, `quant_level`, `format`, grammar tier, `runtime_class`, `trust_tier`, and tokenizer digest) up to `max_mesh_retries = 2` before emitting `AvailabilityHold`.
* **`ADR-0011` amendment:** Add `RuntimeClass::PersonalMeshSupervised` (confined donor sandbox only, never `DiscoveredBestEffort`). Keep `LocalPrivate` single-host by default. Permit `PersonalFleet` offload only with explicit `private_scope = "personal-fleet"` opt-in.

### 5. Whole-Job Compute Offload and Confinement

* **Donor sandbox:** Execute `PersonalFleet` builds, tests, and evals inside `SandboxTier::Tier2OsSandbox` with zero ambient secrets (`P-02`). Check `TrustRank::RepoUnverified` before running `build.rs` or proc-macros. Fetch Cargo dependencies in a separate offline-safe prefetch phase before entering the build sandbox.
* **Toolchain and cache isolation:** Exchange `ToolchainCapabilityManifest` (`platform`, `rustc_semver`, `targets`, `xcode_sdk`, `sandbox_tier`) over QUIC. Refuse cross-OS or cross-arch runs (`CMP-02`, `PlatformUnavailable`). Track remote caches in existing `cache_ledger` ([ddl.rs](../crates/srx-store/src/ddl.rs)) per `(peer_pubkey, repo_id, toolchain_hash)` with a `16 GiB` default quota, LRU eviction, and explicit `TransferCaps` overlay limits.
* **Two-layer sync vs. clean `HEAD`:** `PersonalFleet` jobs ship a Git base OID plus a bounded `DeterministicTarArchive` (reproducible archive builder) onto an ephemeral `NativeCowClone` (copy-on-write worktree). Phase 1 `TeamPeer` `ModelIntent::Verify` sends only a bounded prompt and diff scrubbed by `StreamingSecretScrubber` (block on match, checked against `inv-3` and `DeclassificationReceipt`). Full `gix` ODB archive export waits for Phase 2+ `Tier1MicroVm` compute.

### 6. Namespaces, `Cedar` Strict Schema, and Transport Guards

Namespace allocations verified against [version.rs](../crates/srx-proto/src/version.rs), [surfaces.rs](../crates/srx-proto/src/surfaces.rs), [ADR-0017](../adr/0017-airgap.md), and [ADR-0018](../adr/0018-proximity.md):

| Namespace | Phase 1 Allocation | Notes |
| :--- | :--- | :--- |
| `CapFlags` | `COMPUTE_MESH_V1 = 1 << 23` | `21` live (`AIRGAP_BUNDLE_V1`); `22` reserved in `ADR-0018` |
| `EXT_TAG_*` | `EXT_TAG_MESH_JOB_CTX = 0x0005` | `0x0003` live; `0x0004` reserved in `ADR-0018` |
| `rpc_kind` | `0x0B00..=0x0B0F` (`16` opcodes) | Between `VOICE_START` (`0x0A20`) and `DREAM_START` (`0x0BE0`) |
| `WORKER_ID_MESH_*` | `..._0006+` | Appended after existing daemon worker IDs |
| `TargetKind` | `MeshPeer = 6` | Live values in `surfaces.rs` are `1..=5` |
| `SpanBucket` | `MeshOffload = 8` | `6` live; `7` reserved in `ADR-0018` |
| Feature Freeze | `FF-200..=FF-204` | Live `origin/main` ends at `FF-199` |

* **DTO reuse and handshake fix:** Add versioned `#[serde(deny_unknown_fields)]` DTOs in `crates/srx-proto/src/mesh.rs` with `EXT_TLV_MUST_UNDERSTAND` (unknown critical TLV rejection). Extend existing `FederatedDispatchRouter` ([dispatch.rs](../crates/srx-remote/src/dispatch.rs)) and canonical `HoldReason` ([specs/compute.md](../specs/compute.md)) instead of creating duplicate routers or hold enums. Update `DaemonRuntime::handshake` ([crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs)) to return `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()`.
* **`Cedar` strict schema (`srx.cedarschema`, `engine.rs`, `baseline.cedar`):**
  * Add `Peer.trustTier: String` and `Srx::MeshJob`. Add `Srx::Peer` to `appliesTo.resource` for mesh actions with explicit per-action `appliesTo` blocks.
  * Add `SecurityContext` fields: `meshIsLocalPrivate: Bool`, `meshPrivateScope: String`, `meshRuntimeClass: String`, `meshAllowCompute: Bool`, and `meshAllowInfer: Bool`. Split `principal_peer_*` and `target_peer_*` in `PolicyContext` and `build_entities`.
  * Wire the four Phase 1 actions (`DispatchMeshJob`, `AcceptMeshJob`, `OffloadInference`, `PairMeshPeer`) into existing invariants: `inv-3` (taint and `DeclassificationReceipt`), `inv-4` (untrusted read isolation), `inv-5` (`AirgapLocal` egress wall), `inv-9` (plan/tool risk), and `inv-11d` (repo trust).
  * Add five fail-closed `forbid` rules overriding `base-permit-safe-defaults`:
    * `inv-15a`: Block all mesh actions under `AirgapLocal` for every principal.
    * `inv-15b`: Forbid `DispatchMeshJob` when `resource is Srx::Peer && resource.trustTier == "TeamPeer"` until `donor.sandbox_tier == Tier1MicroVm`.
    * `inv-15c`: Forbid `OffloadInference` when `context.meshIsLocalPrivate` unless `resource is Srx::Peer && resource.trustTier == "PersonalFleet" && context.meshPrivateScope == "personal-fleet" && context.meshRuntimeClass == "PersonalMeshSupervised"`.
    * `inv-15d`: Forbid `AcceptMeshJob` and `OffloadInference` from `Observer` or `KioskViewer` roles or when `meshAllowCompute == false` / `meshAllowInfer == false`.
    * `inv-15e`: Forbid `resource is Srx::Peer && (resource.revoked || !resource.verified)` (complements `inv-7` and `inv-7a` for principals).
* **Transport, relay, and pairing guards:** Enforce `RelayMode::Disabled` under `LanVpnMesh`. Enforce `> 16 MiB` per-transfer and `256 MiB/day` cumulative `SelfHostedIrohRelay` caps in `srx-collab` (not `Cedar`, which lacks live ICE path and artifact size). Consolidate pairing under `srx pair --trust personal|team --capabilities compute,infer` backed by `paired_devices` with soft-revoke. Key rotation changes `NodeID` and requires `srx pair` re-enrollment with `SAS` comparison. Add `srx mesh setup|enable|status|pause --for 2h|evict|explain|diag <trace_id>`. Run feature-scoped `cargo deny` checks in CI ([deny.toml](../deny.toml) defaults to `all-features = false`).

### 7. Trace Propagation, Telemetry Trailers, and Typed Holds

* **Trace propagation:** Forward 24-byte `EXT_TAG_TRACE_CTX` through [ipc.rs](../crates/srx-llm/src/ipc.rs), `sharbh/mesh/1`, and W3C `traceparent` headers inside [http.rs](../crates/srx-llm/src/http.rs). Strip untrusted `srx.policy_applied` headers or attributes at ingress per `CMP-18` ([specs/compute.md](../specs/compute.md)).
* **Monotonic trailers:** Attach `<= 256 B/hop` trailers (monotonic durations immune to clock skew) with `peer_short_id`, `transport_path`, `active_device`, `grammar_mode`, `cas_sync_ms`, `queue_ms`, `net_rtt_us`, `compute_ms`, `pressure_level`, and `abort_reason`. Persist them in requester `compute_receipts.ext_jcs` and redacted donor records in `srx-audit.db` (`AuditCategory::MeshEvent`).
* **Typed holds:** Map donor preemption holds to `ExitDisposition::AvailabilityHold` (CLI exit status `75`, receipt `exit_code = NULL`) so `Refinery` and `LoopThrashGuard` do not treat preemption as code failure.

### 8. Deferred Seams (Phase 1.5 and Phase 2)

* **Phase 1.5 — Distributed Speculative Decoding:** Local `3B–4B` drafts `M = 6–8` tokens; one paired GPU host verifies batches (`< 1 KiB` token IDs). Requires identical draft/target tokenizer vocabularies and positive WAN RTT break-even.
* **Phase 2 — Wired `--dedicated` `PersonalFleet` PP:** Refactor `GqaModel` into unified `GqaStage` in [gqa.rs](../crates/srx-llm/src/gqa.rs). Use Ring topology (Stage `0` retains `token_embd`, `output_norm`, `lm_head`, `Tokenizer`, `llguidance`). Add a dedicated group-wise 3D activation quantizer (not private 4D `kv.rs::quantize_q8_0`), `KvSlot::truncate` rollback, `HashSeq` virtual layer sharding, `TentativeHold` gang leases, and cross-OS Thunderbolt link-local SSRF verification.

### 9. Trinity Coverage (`Prangri` and `Shulni`)

Per [ADR-0009](../adr/0009-shulini.md), Track A keeps zero build or runtime dependency on `./shulni` or `./prangri`:

* **`Prangri` (`pn`) GUI toolkit:** `srx-sbc` (Track B SBC renderer), `srx-gui`, and Track A desktop `srx-ui` never link `iroh` or mesh stacks. Donor badges, pause states, and preemption prompts cross `StranglerSeam` as `srx-kit` `ViewModel` and `UiIntent` payloads.
* **`Shulni` (`sn`) Track B boundary:** On `512 MiB` Linux ARM SBCs, `srx-collab` runs out-of-process behind `srxd` (`0 MiB` idle when disabled). `RP2350` microcontrollers do not run `srx-collab` mesh workers.

---

## Alternatives Considered

### Alternative A: Full Original Scope in v1

Ship background gossip, opportunistic `16 GiB` laptop PP, remote `vllm`/`mlx-lm` supervisors inside `srxd`, and `TeamPeer` compute in one release.

* **Pros:** Covers every requested capability in one milestone.
* **Cons:** Analytical bounds project `2.0–3.86 tok/s` dense `32B` PP, `5.4–6.0 GiB` per `16 GiB` donor, and `34–71%` abort rates under `5%/min` preemption hazard. Activation inversion leaks prompts to `TeamPeer`. Remote Python/CUDA supervisors bloat `srxd`.
* **Reason for Rejection:** Technical and physics trade-offs make opportunistic PP and remote Python supervisors unviable for Phase 1. Phase 1 ships whole-job and whole-request offload first.

### Alternative B: Permanent `Interop`-Only Multi-Host Sharding

Keep `srx-llm-local` single-host indefinitely and route all sharded models to external `Interop` clusters (`Exo`, `llama.cpp --rpc`, `vllm`, `mlx.distributed`).

* **Pros:** Avoids `gqa.rs`, `kv.rs`, and `cas.rs` sharding complexity. Provides immediate MoE, CUDA, and MLX parity ([dossiers/exo/README.md](../dossiers/exo/README.md)).
* **Cons:** Omits Sharbh-native per-stage lease preemption and pure-Rust `Supersede` ownership if multi-host sharding becomes a core workflow.
* **Reason for Rejection:** Adopted for v1 multi-host needs, not as a permanent limit. Phase 2 revisits native `GqaStage` PP on wired `--dedicated` `PersonalFleet` hosts.

### Alternative C: Tensor Parallelism (TP) Across Local Peers

Split attention heads and MLP layers across peers with `AllReduce` barriers per layer (`128` barriers per `32B` token).

* **Pros:** Parallelizes memory bandwidth across GPUs.
* **Cons:** Needs `< 10 µs` NVLink or RDMA interconnects. Wi-Fi, `1 GbE`, and WAN latency stall every decode step.
* **Reason for Rejection:** Consumer network physics excludes TP on LAN, Wi-Fi, and WAN links.

### Alternative D: Separate `iroh::Endpoint` or UDS Proxy in `srx-relay bridge`

Place a second `iroh::Endpoint` in `srx-relay bridge` (or separate endpoints per subsystem) and proxy `iroh-blobs` across local UDS.

* **Pros:** Leaves `crates/srx-collab/src/iroh.rs` untouched.
* **Cons:** `srx-collab` already ships `IrohBlobNode` (`iroh = "=1.7.0"`, `iroh-blobs = "=0.105.0"`) under [ADR-0016](../adr/0016-blobs.md), while `srx-relay/src/bridge.rs` is a `16 KiB` JSON TCP listener. Proxying raw bidirectional QUIC streams across UDS demands an unbuilt stream multiplexer protocol and duplicates `iroh` dependency trees.
* **Reason for Rejection:** Extending shipped `IrohBlobNode` keeps `iroh_blobs::ALPN` in-process, preserves single-`NodeID` ownership, and honors `ADR-0016`.

### Alternative E: Background Gossip and Live KV-Cache Migration

Run a continuous headroom gossip daemon and migrate `100–300 MiB` KV caches to backup peers on preemption.

* **Pros:** Keeps a continuous cluster table and resumes mid-stream without prefill replay.
* **Cons:** Assuming a `5–10 s` gossip interval, state drifts `100x–200x` behind `50 ms` `16 GiB` memory shifts, drains battery, and causes double-booking. Live KV migration consumes hundreds of megabytes of RAM and link bandwidth.
* **Reason for Rejection:** On-demand `CapacityProbe` with piggybacked hints plus atomic `TryReserve` and stateless token-frontier failover achieve lower idle cost and safe memory bounds.

### Alternative F: Ship Phase 1 Over `ssh` / Direct TLS Without `iroh`

Build Phase 1 whole-job and whole-request offload solely on `ssh` and direct TLS (`ALLOWED_FEDERATED_TRANSPORTS` in [dispatch.rs](../crates/srx-remote/src/dispatch.rs)).

* **Pros:** Works today without extending `IrohBlobNode`.
* **Cons:** Requires manual firewall/IP setup, lacks built-in NAT hole-punching and `SelfHostedIrohRelay` fallback for roaming laptops, and duplicates identity management outside `srx-collab`'s shipped `iroh` endpoint.
* **Reason for Rejection:** `srx-collab` already binds `iroh 1.7.0`; reusing it gives one authenticated transport across blobs, collaboration, and mesh offload.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Activation inversion leaks prompts across `TeamPeer` | High | High | Forbid `TeamPeer` PP in Phase 1 and Phase 2; enforce `inv-15b` for compute. |
| `base-permit-safe-defaults` exposes new mesh actions | Medium | High | Wire actions into `inv-3/4/5/9/11d` and `inv-15a..inv-15e`; add negative CI tests. |
| `16 GiB` donor OOM or Metal non-preemptibility | High | High | Restrict GPU donation on `<= 16 GiB` laptops to idle state; decouple `SIGKILL` + OS exit wait in `srxd`; enforce `60 s` cooldown. |
| Silent `SelfHostedIrohRelay` egress costs (modeled at `$0.09/GB`) | Medium | High | Block `> 16 MiB` transfers and `> 256 MiB/day` cumulative relay bytes in the transport layer. |
| Dirty worktree yields false-green `TeamPeer` `Verify` | Medium | Medium | Export scrubbed prompt/diff from clean `HEAD` only; fail closed and list dirty roots. |
| `Interop` grammar and template drift (`http.rs` / `mlx-lm`) | High | Medium | Add `"name"` in [http.rs](../crates/srx-llm/src/http.rs); use static capability tables with `JsonSchemaPostValidated` and `GrammarValidator::validate`. |
| `DaemonRuntime::handshake` echoes unsupported `CapFlags` | High | High | Intersect `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` and enforce `EXT_TLV_MUST_UNDERSTAND`. |
| Adversarial `TryReserve` floods `BEGIN IMMEDIATE` | Medium | High | Pre-filter in RAM and enforce per-peer probe/reserve rate limits before SQLite writes. |

---

## Strategic Frameworks (`AGENTS.md` §3)

### SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Zero new workspace crates (`44`-crate cap), reuses shipped `IrohBlobNode` (`ADR-0016`), `0 MiB` idle RSS, decoupled `srxd` preemption, zero silent downgrade, and `AirgapLocal` exclusion. |
| **Weaknesses** | Needs `srx-remote` transport and `srx-llm-local` 30-minute soak before promotion; Phase 1 defers native PP and `TeamPeer` compute. |
| **Opportunities** | Uses idle desktops and teammate GPU hosts for private compute and cross-family `Verify` with zero cloud token bills. |
| **Threats** | Compromised `TeamPeer` output poisoning, cumulative WAN relay egress, and upstream `Interop` schema drift. |

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue LAN host impersonates a peer | Pre-paired `NodeID` matching only (no `TOFU`), mutual QUIC auth (`tls-ring-ml-kem`), and `SAS` re-enrollment on key rotation. |
| **Tampering** | Compromised `TeamPeer` alters outputs or claims | Inference-only in Phase 1, `TrustRank::UntrustedExternal` output clamping, and `CMP-18` ingress stripping of `srx.policy_applied`. |
| **Repudiation** | Unlogged guest compute or inference | Redacted donor receipts in `srx-audit.db` (`AuditCategory::MeshEvent`) and requester `<= 256 B/hop` trailers in `compute_receipts.ext_jcs`. |
| **Information Disclosure** | Prompt leak via activation inversion or `LocalPrivate` | No `TeamPeer` PP; `StreamingSecretScrubber` block on match for `Verify`; `inv-15c` opt-in `PersonalMeshSupervised` gate. |
| **Denial of Service** | Flood exhausts donor RAM, SQLite lock, or relay quota | `BackgroundIo (0)`, RAM pre-filter + rate limits, `60 s` cooldown, `max_mesh_retries = 2`, `16 MiB` / `256 MiB/day` relay caps. |
| **Elevation of Privilege** | Mesh bypasses `AirgapLocal` or `base-permit-safe-defaults` | Fail-closed `inv-15a..inv-15e` covering all principals and roles; `Tier2OsSandbox` on `PersonalFleet` donors. |

### Competitive Positioning and TCO

| Metric | Cloud APIs and VMs | Ad-Hoc `Exo` / SSH Scripts | Sharbh Compute and Inference Mesh |
| :--- | :--- | :--- | :--- |
| Marginal cost on owned hardware | Per-token / per-hour plus egress | Zero after manual setup | Zero direct LAN/TB; WAN relay capped |
| Idle daemon footprint | External | Persistent Python common | `0 MiB` disabled; `< 40 MiB` `srx-collab` at rest |
| `16 GiB` laptop safety | External | Manual kill or OOM | Decoupled `srxd` kill/reap; idle-only GPU donation |
| Policy and audit | Provider-dependent | None by default | `Cedar` `inv-15a..inv-15e`, monotonic trailers, exit `75` |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Jobs-to-be-Done:** Offload heavy Rust builds and `32B` coding turns from a `16 GiB` laptop to owned hardware, and run cross-family `Verify` reviews without cloud egress.
* **Personas:**
  * **Solo multi-machine developer:** Owns a `16 GiB` laptop plus a desktop or GPU host and avoids manual SSH scripts.
  * **Air-gap-conscious team lead:** Needs cross-family `ModelIntent::Verify` reviews with zero cloud egress and zero uncommitted-file leaks.
* **Switching cost:** Low. Users run `srx mesh setup` once to enable default-off settings, enroll peers with `srx pair`, and fall back locally when no peer is paired.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Action |
| :--- | :--- | :--- | :--- |
| Donor preempts guest inference mid-stream | Medium | `HoldReason` preemption frame | Try capability-equivalent failover (`<= 2`); else exit `75` (`exit_code = NULL`) and prompt user. |
| Peer drops mid-build | Medium | QUIC timeout or disconnect | Retry next peer up to `max_mesh_retries = 2`, then fail closed with `Hold`. |
| `mlx-lm` ignores `response_format` | High | Static capability table | Mark `JsonSchemaPostValidated`; guard with `GrammarValidator::validate` (max `1` retry). |
| `SelfHostedIrohRelay` exceeds `16 MiB` or `256 MiB/day` | Medium | Transport-layer byte counter | Block transfer, print estimated cost and override command. |
| `AirgapLocal` toggled mid-session | High | Policy reload listener | Stop network workers (`0 MiB` RSS) and log redacted receipt. |
| `NodeID` key changes | High | QUIC auth rejection | Block peer (`inv-15e` / `inv-7`); require `srx pair` re-enrollment with `SAS` check. |

### Go-to-Market (GTM) Strategy

* Ship opt-in in `v0.4.0+` behind `--features compute-mesh` after `srx-remote` transport and `srx-llm-local` soak gates pass.
* Keep zero-config installs local-first (`0 MiB` mesh RSS, zero background broadcasts).
* Onboard users with one `srx mesh setup` wizard highlighting `0 MiB` idle RSS, `<= 250 ms` warm `EditPredict` TTFT protection, and zero cloud token bills.

---

## Non-Functional Requirements

* **Security and Privacy:** Mutual QUIC auth (`tls-ring-ml-kem`) on pre-paired `NodeID`s only; zero `TOFU`; zero prompts or code in donor audit logs; `telemetry.otlp.enabled = false` default; fail-closed `Cedar` `inv-15a..inv-15e`.
* **Performance and Resource Budgets:**
  * `0 MiB` idle RSS when mesh is disabled or under `AirgapLocal`.
  * `< 40 MiB` `srx-collab` idle RSS at rest ([specs/collab.md](../specs/collab.md)); `< 5%` active CPU overhead during `1–10 Gbps` LAN transfers.
  * `< 100 B` `CapacityProbe` payload; `<= 24 B` piggybacked headroom hint; `<= 256 B/hop` monotonic trailer.
  * `4 MiB` prompt / `16 MiB` control limits on `sharbh/mesh/1`.
  * `16 MiB` per-transfer and `256 MiB/day` cumulative `SelfHostedIrohRelay` caps.
  * `60 s` donor cooldown in `srxd` RAM; `max_mesh_retries = 2` circuit breaker.
* **Rollout and Rollback:**
  * Gated behind `--features compute-mesh` in `srx-collab` and `p2p-mesh` in `srx-remote`.
  * Feature-scoped `cargo deny` CI checks ([deny.toml](../deny.toml) sets `all-features = false`).
  * `v7` migration takes `VACUUM INTO .pre-v7.bak` first; `v5 -> v7` chains `v5 -> v6 -> v7`.
  * `DaemonRuntime::handshake` intersection stops mixed-version false capability claims.
* **ADR Exit Trigger:** Re-open `adr/0021-mesh.md` if `srx-collab` active CPU exceeds `5%` on `1–10 Gbps` transfers, if network isolation fails `AirgapLocal` verification, or if `srx-llm-local` MoE changes Phase 2 PP bounds.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2211.17192v2`](https://arxiv.org/abs/2211.17192v2) | `adopt` | [decoding](../research/decoding.md) | Grounds Phase 1.5 speculative decoding with matched draft/target tokenizers. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` informs Phase 2 adaptive parallel decoding (requires trained auxiliary heads). |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | `adopt` | [decoding](../research/decoding.md) | `RouteLLM` supports capability-aware routing between local `3B–4B` and larger peers. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` motivates prefix-affine `1-RTT` `TryReserve` and token-frontier reuse. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces fail-closed `inv-15a..inv-15e` trust-tier and policy walls. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Anjali et al. (ACM VEE 2020) container/microVM blending informs Phase 2+ `Tier1MicroVm` isolation. |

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

---

## Future Improvements

* **Phase 1.5 — Distributed Speculative Decoding:** Matched-tokenizer local `3B–4B` draft with single-peer GPU batch verification after WAN RTT break-even verification.
* **Phase 2 — Wired `--dedicated` `PersonalFleet` PP:** Unified `GqaStage`, Ring topology, group-wise 3D activation quantization, `HashSeq` virtual sharding, `TentativeHold`, MoE routing, and Thunderbolt link-local SSRF verification.
* **Phase 2+ — `TeamPeer` Arbitrary Compute:** Unlock committed-`HEAD` remote builds and tests once `SandboxTier::Tier1MicroVm` microVMs ship.
* **Gated CUDA / Vulkan Backends in `srx-llm-local`:** Extend pure-Rust inference beyond Metal and CPU while keeping default builds GPU-crate-free.

---

## Detailed Implementation Plan

### Workstream 0: Empirical Checks and License Gates

#### 1. `../deny.toml` and `../Cargo.toml` (`Modify`)

* **What:** Add feature-scoped `cargo deny` checks for `compute-mesh` and `p2p-mesh`. Benchmark `srx-collab :: IrohBlobNode` rest RSS (`< 40 MiB`) and active `1–10 Gbps` transfer CPU (`< 5%`).
* **Why:** Root [deny.toml](../deny.toml) defaults to `all-features = false`, and Workstream 0 confirms active transfer headroom before runtime code lands.

### Workstream 1: Protocol, Handshake Fix, `Cedar` Policy, and Minimal `v7` Schema

#### 2. `../crates/srx-proto/src/version.rs`, `../crates/srx-proto/src/surfaces.rs`, `../crates/srx-proto/src/lib.rs`, and `../crates/srx-proto/src/mesh.rs` (`Modify` / `Create`)

* **What:** Reserve `CapFlags::COMPUTE_MESH_V1 = 1 << 23`, `EXT_TAG_MESH_JOB_CTX = 0x0005`, `WORKER_ID_MESH_*` (`..._0006+`), `rpc_kind` `0x0B00..=0x0B0F`, `TargetKind::MeshPeer = 6`, and `SpanBucket::MeshOffload = 8`. Extend canonical `HoldReason` in `surfaces.rs` / `specs/compute.md` instead of creating a duplicate enum. Create `mesh.rs` with `#[serde(deny_unknown_fields)]` DTOs: `CapacityProbe`, `TryReserve`, `HeadroomHint`, `ToolchainCapabilityManifest`, and `MeshHopTrailer`. Re-export `mesh` from `lib.rs`.
* **Why:** Existing DTOs deny unknown fields, and Phase 1 reserves only opcodes and bits used in Phase 1.

#### 3. `../crates/srxd/src/lib.rs` (`Modify`)

* **What:** Fix `DaemonRuntime::handshake` to return `hello.client_caps & DAEMON_SUPPORTED_CAPS.bits()` and reject unknown critical TLVs under `EXT_TLV_MUST_UNDERSTAND`.
* **Why:** Prevents older daemons from advertising unsupported mesh capabilities.

#### 4. `../crates/srx-policy/schema/srx.cedarschema`, `../crates/srx-policy/policies/baseline.cedar`, and `../crates/srx-policy/src/engine.rs` (`Modify`)

* **What:** Add `Peer.trustTier: String`, `Srx::MeshJob`, per-action `appliesTo` blocks (including `Srx::Peer` in `resource`), `SecurityContext` fields (`meshIsLocalPrivate`, `meshPrivateScope`, `meshRuntimeClass`, `meshAllowCompute`, `meshAllowInfer`), and actions `DispatchMeshJob`, `AcceptMeshJob`, `OffloadInference`, and `PairMeshPeer`. Split `principal_peer_*` and `target_peer_*` in `PolicyContext` and `build_entities`. Wire actions into `inv-3`, `inv-4`, `inv-5`, `inv-9`, and `inv-11d`, and add `inv-15a..inv-15e`.
* **Why:** Closes `base-permit-safe-defaults`, satisfies `ValidationMode::Strict`, and prevents principal/resource attribute collisions.

#### 5. `../crates/srx-store/src/ddl.rs`, `../crates/srx-store/src/kernel_db.rs`, `../crates/srx-kernel/src/broker.rs`, `../crates/srx-kernel/src/audit.rs`, `../crates/srx-kernel/src/config.rs`, and `../crates/srx-store/src/audit_db.rs` (`Modify`)

* **What:** Bump `KERNEL_V7_USER_VERSION = 7` (after live `v6`) with `resource_grants.lease_origin` and `mesh_peer_trust` (`CHECK (length(device_id) = 16)`, `ON DELETE RESTRICT`, `max_cache_mib = 16384`), taking `VACUUM INTO .pre-v7.bak` first. Update `KernelStore::request_slot` to return `PreemptRequired { victims }` without invoking `SIGKILL`. Add `MeshConfig` (`private_scope = "local-only"`, relay caps `16 MiB` / `256 MiB/day`, donor `profile`) and `AuditCategory::MeshEvent` (`srx-audit.db` stays `v1`).
* **Why:** Fixes the `idx_resource_grants_single_heavy_gpu` deadlock, keeps `SIGKILL` out of `srx-store`, and avoids redundant state/receipt tables.

### Workstream 2: `IrohBlobNode` Extension and `FederatedDispatchRouter` Mesh Wiring

#### 6. `../crates/srx-collab/Cargo.toml`, `../crates/srx-collab/src/iroh.rs`, and `../crates/srx-collab/src/lib.rs` (`Modify`)

* **What:** Add `--features compute-mesh` extending `IrohBlobNode`'s existing `iroh::Endpoint` + `Router` to accept `sharbh/mesh/1` alongside in-process `iroh_blobs::ALPN` (zero UDS proxy). Implement length-prefixed framing (`4 MiB` prompt / `16 MiB` control), cancel + heartbeat lease TTL, `RelayMode::Disabled` under `LanVpnMesh`, `16 MiB` per-transfer and `256 MiB/day` cumulative `SelfHostedIrohRelay` byte caps, and `0 MiB` RSS under `AirgapLocal`.
* **Why:** Reuses the shipped single host `iroh::Endpoint` ([ADR-0016](../adr/0016-blobs.md)) without modifying `srx-relay/src/bridge.rs` or duplicating `iroh` trees.

#### 7. `../crates/srx-remote/src/dispatch.rs` and `../crates/srx-remote/src/lib.rs` (`Modify`)

* **What:** Extend `FederatedDispatchRouter` with `< 100 B` hedged `CapacityProbe` (`<= 16` peers), piggybacked `<= 24 B` hint cache with prefix-affine `1-RTT` `TryReserve`, RAM pre-filter + per-peer rate limits, `Tier2OsSandbox` + `TrustRank::RepoUnverified` donor build dispatch, two-phase Cargo dependency fetch, `cache_ledger` `CARGO_TARGET_DIR` isolation (`16 GiB` LRU GC, `TransferCaps`), `DeterministicTarArchive` onto `NativeCowClone`, clean `HEAD` `StreamingSecretScrubber` prompt/diff export for `TeamPeer` `Verify`, `max_mesh_retries = 2`, and `<= 256 B/hop` monotonic trailers.
* **Why:** Reuses existing `FederatedDispatchRouter` and `cache_ledger` instead of creating parallel mesh modules.

### Workstream 3: `srx-llm` Offload, `srxd` Supervision, Trace Propagation, and CLI / UI

#### 8. `../crates/srx-llm/src/guard.rs`, `../crates/srx-llm/src/types.rs`, `../crates/srx-llm/src/router.rs`, `../crates/srx-llm/src/http.rs`, `../crates/srx-llm/src/probe.rs`, `../crates/srx-llm/src/ipc.rs`, `../crates/srx-llm/src/local.rs`, and `../crates/srx-llm/src/gguf_engine.rs` (`Modify`)

* **What:** Add `RuntimeClass::PersonalMeshSupervised` and `private_scope = "personal-fleet"`. Implement Phase 1 capability-equivalent token-frontier failover (`router.rs`) before `AvailabilityHold` (`exit 75`). Add `"name"` in `response_format.json_schema` (`http.rs`). Replace cold-load self-tests in `probe.rs` with static per-engine tables (`JsonSchemaConstrained` vs `JsonSchemaPostValidated` + `GrammarValidator::validate`). Forward `EXT_TAG_TRACE_CTX` in `ipc.rs` and W3C `traceparent` in `http.rs`, stripping untrusted `srx.policy_applied` (`CMP-18`). Add `--mode guest-stage` in `local.rs` and inter-layer `cancel.is_cancelled()` checks in `gguf_engine.rs`.
* **Why:** Enables donor `srx-llm` proxying, avoids cold-load spikes and HTTP `400` errors, protects donor GPUs, and preserves end-to-end tracing.

#### 9. `../crates/srxd/src/main.rs`, `../crates/srx/src/main.rs`, `../crates/srx/src/mesh.rs`, `../crates/srx/src/diag.rs`, and `../crates/srx-kit/` view models (`Modify` / `Create`)

* **What:** Handle `PreemptRequired { victims }` inside `srxd` (`SIGKILL` + bounded `kqueue`/`pidfd`/`waitpid` + `'Released'` update + admission retry), maintain `60 s` monotonic + wall-clock cooldown in `srxd` RAM, and run event-driven OS battery/thermal/pressure listeners. Stop mesh workers under `AirgapLocal`. Consolidate `srx pair --trust personal|team --capabilities compute,infer`. Add `srx mesh setup|enable|status|pause --for 2h|evict|explain|diag <trace_id>`. Emit `ViewModel` / `UiIntent` types through `srx-kit` over `StranglerSeam`.
* **Why:** Keeps process supervision in `srxd`, aligns `srx mesh enable` with `CUJ 4`, and keeps `Prangri` and `srx-ui` free of `iroh`.

### Workstream 4: Named Tests, Docs, ADR, Specs, and Freeze Ledger

#### 10. Named Integration Test Suites (`Create`)

* `../crates/srx-policy/tests/mesh_cedar.rs`: Tests `inv-15a..inv-15e`, `base-permit-safe-defaults` negative cases, `Peer` as resource, `Tier1MicroVm` gate, `Observer`/`KioskViewer` denial, and `LocalPrivate` opt-in.
* `../crates/srx-store/tests/mesh_broker_v7.rs`: Tests `v5 -> v6 -> v7` migration, `.pre-v7.bak`, `CHECK (length(device_id) = 16)`, `PreemptRequired`, and `BackgroundIo (0)` exemption from `promote_aged_batch`.
* `../crates/srx-collab/tests/mesh_iroh_mux.rs`: Tests `IrohBlobNode` hosting `iroh_blobs::ALPN` + `sharbh/mesh/1`, `4 MiB` / `16 MiB` framing, cancel/heartbeat TTL, `RelayMode::Disabled`, `16 MiB` / `256 MiB/day` relay caps, and `0 MiB` under `AirgapLocal`.
* `../crates/srx-remote/tests/mesh_dispatch.rs`: Tests hedged `CapacityProbe`, `1-RTT` hint cache, rate limits, `Tier2OsSandbox`, `cache_ledger` LRU GC, `StreamingSecretScrubber` block-on-match, dirty-root refusal, and trailers.
* `../crates/srx-llm/tests/mesh_infer.rs`: Tests `PersonalMeshSupervised`, token-frontier failover, `http.rs` `"name"` fix, `JsonSchemaPostValidated`, `traceparent` forwarding, `CMP-18` stripping, and `guest-stage` `SIGKILL` exit wait.
* `../crates/srxd/tests/handshake_caps.rs`: Tests `DaemonRuntime::handshake` capability intersection.
* `../crates/srx/tests/mesh_cli.rs`: Tests `CUJ 1`–`CUJ 4` and `srx mesh setup|enable|status|pause|evict|explain|diag`.

#### 11. Docs, ADR, Specs, and Freeze Ledger (`Create` / `Modify`)

* `./mesh.md` and `./README.md` (`Modify`): Keep finalized design and index entry aligned.
* `../adr/0021-mesh.md` (`Create`) and `../adr/README.md` (`Modify`): Record `ADR-0011` and `ADR-0016` amendments, `IrohBlobNode` reuse, minimal `v7` schema, decoupled preemption, and `handshake` fix.
* `../specs/compute.md`, `../specs/collab.md`, `../specs/proto.md`, `../specs/kernel.md`, `../specs/agent.md`, and `../specs/surfaces.md` (`Modify`): Sync normative contracts, opcodes, and Trinity seams.
* `../features/freeze.md` and `../features/ledger.yaml` (`Modify`): Append `FF-200..=FF-204`.

### Deferred Roadmap Targets (Phase 1.5 and Phase 2)

Do not modify these paths during Phase 1:

* `../crates/srx-llm/src/gqa.rs`, `../crates/srx-llm/src/kv.rs`, `../crates/srx-llm/src/cas.rs`: Deferred to Phase 2 `GqaStage`, group-wise 3D activation quantizer, and MoE.
* `../crates/srx-collab/src/swarm.rs`: Deferred to Phase 2 `HashSeq` virtual layer sharding.
* `../crates/srx-sandbox/src/ssrf.rs`: Deferred to Phase 2 cross-OS Thunderbolt link-local verification.
* `CapFlags::PIPELINE_INFER_V1`, `sharbh/tensor/1`, `Srx::InferenceShard`, `ServeInferenceShard`: Reserved only when Phase 2 starts.

---

### Verification Plan

* **Crate walls and license checks:**
  * `cargo tree -p srxd` (confirm zero `iroh`, `iroh-blobs`, `rustls`, `candle`)
  * `cargo tree -p srx-ui` (confirm zero `iroh`, `srx-collab` mesh, `rustls`)
  * `cargo tree -p srx-llm --no-default-features` and `cargo tree -p srx-remote --no-default-features`
  * `cargo deny check --all-features` plus feature-scoped checks for `compute-mesh` and `p2p-mesh`
* **Unit and integration tests:**
  * `cargo test -p srx-policy --test mesh_cedar`
  * `cargo test -p srx-store --test mesh_broker_v7`
  * `cargo test -p srx-collab --features compute-mesh --test mesh_iroh_mux`
  * `cargo test -p srx-remote --features p2p-mesh --test mesh_dispatch`
  * `cargo test -p srx-llm --test mesh_infer`
  * `cargo test -p srxd --test handshake_caps`
  * `cargo test -p srx --test mesh_cli`
* **Docs, tracker, and workspace checks:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask design check --strict`
  * `cargo xtask research check`
  * `cargo xtask track check`
  * `cargo xtask validate`

*Drafted with EGM*
