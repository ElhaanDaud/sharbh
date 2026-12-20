# wasmCloud

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [wasmCloud/wasmCloud](https://github.com/wasmCloud/wasmCloud)
* **Access & License:** CNCF Incubating (Nov 2024), **Apache-2.0**
* **Language / Stack:** **Rust** (`wasmtime`) + NATS `wRPC` lattice
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`wasmCloud`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `wasmCloud/wasmCloud` | SPDX `Apache-2.0` | release `v2.14.0` | stars `2,520` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`wasmCloud` is a CNCF Incubating (accepted November 2024, `Apache-2.0`) distributed application runtime built in Rust on top of `wasmtime` and NATS **`wRPC` lattices** for executing WebAssembly Component Model (WASI 0.2 / 0.3) workloads across edge nodes, clouds, and Kubernetes clusters.

* **Location-transparent component mesh:** Links capability providers (HTTP, KV, messaging, secrets) to WIT-typed Wasm components over a NATS `wRPC` lattice so components can execute on any authorized host in the mesh.
* **Natural alignment with `srx-wit`:** Shares the same Bytecode Alliance WASI Component Model and `wasmtime` foundation as Sharbh's local `srx-wasm`.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External distributed host mesh combining Rust/`wasmtime` hosts and a NATS cluster (`nats-server`). Out-of-scope for solo local execution (handled directly by `srx-wasm` using `wasmtime 48.0.x` LTS).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Incubating).
* **CVE floor synchronization:** Because `wasmCloud` embeds `wasmtime`, bursting untrusted or semi-trusted components onto a `wasmCloud` cluster requires asserting that remote hosts meet Sharbh's **patched `wasmtime` CVE floor** (matching or exceeding the late-2026 Cranelift security patch baseline on `48.0.x` LTS).
* **Distributed latency & ops cost:** Running a NATS `wRPC` lattice on a single developer laptop adds unnecessary broker and scheduling overhead for fast local plugins.
* **Verdict rationale:** Optional burst target for `async-distributable` `srx-wit` components gated on patched `wasmtime` CVE floor.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Runs polyglot, capability-sandboxed WASI 0.2/0.3 components across heterogeneous edge and cluster nodes under CNCF Incubating `Apache-2.0` governance.
* Reuses NATS infrastructure already used by Sharbh's optional `ClusterEventBus` (`async-nats`).

### How Sharbh Outperforms or Uses It
* **Write once in `srx-wit`, burst optionally to `wasmCloud`:** Plugins run locally inside `srx-wasm` (`wasmtime 48.0.x` LTS, `fuel` + memory caps, CAS FD execution) with zero NATS latency. Only components explicitly tagged `async-distributable` burst onto `wasmCloud` via `srx-cluster`.
* **Remote CVE-floor & signature gating:** Refuses to dispatch components to `wasmCloud` hosts that cannot attest a patched `wasmtime` CVE floor, and preserves `sigstore` offline/SLSA bundle verification on component digests.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No NATS lattice required for local plugins:** Solo machines load WASI components directly inside disposable `srx-wasm` processes.
* **No silent downgrade of sandbox safety:** Remote burst hosts must honor capability limits, `Cedar` permissions, and `wasmtime` patch floors matching local guarantees.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 17.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
