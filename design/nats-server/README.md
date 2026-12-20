# nats-server

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nats-io/nats-server](https://github.com/nats-io/nats-server)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go server binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`nats-server`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nats-io/nats-server` | SPDX `Apache-2.0` | release `v2.15.4` | stars `21,399` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`nats-server` is the CNCF Graduated (`Apache-2.0`) Go messaging and JetStream server binary backing NATS pub/sub, durable queues, KV stores, Object Stores, and `wasmCloud` `wRPC` lattices.

* **Low-ops distributed broker:** Runs as a single static Go binary with clustering, leaf-node bridging, account isolation, JWT/NKey authentication, and TLS/mTLS support.
* **Optional cluster backbone:** Connects distributed `srx-cluster` instances, overnight burst runners, and optional `wasmCloud` edge hosts across nodes.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Separate **Go server binary** operated outside Sharbh's desktop installs (listed under Section 17.2 external binary policy — never bundled into Sharbh release archives).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Graduated).
* **Unnecessary on solo laptops:** Running a background broker daemon on a single machine adds operational state, disk logs, open ports, and auth setup with no benefit over authenticated Unix Domain Sockets.
* **Verdict rationale:** External team/cluster server only (not required on solo laptops).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small, proven, single-binary distributed broker delivering pub/sub, JetStream durability, and multi-tenant account isolation under `Apache-2.0`.
* Serves both Sharbh's optional `ClusterEventBus` (`async-nats`) and optional `wasmCloud` lattices with one shared cluster component.

### How Sharbh Outperforms or Uses It
* **Strictly optional external `Interop`:** Connected solely by the lazily spawned `srx-cluster` binary via `async-nats` when teams run multi-node bursts or shared event backplanes.
* **Zero solo-laptop tax:** Solo local Sharbh sessions run entirely offline over `LocalIpcTransport` (UDS) and SQLite `srx-kernel.db` with zero `nats-server` installed or running.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No bundled Go broker inside desktop release archives:** Keeps Sharbh's install footprint small and pure-Rust.
* **No unauthenticated local TCP port exposure:** Cluster connections require explicit TLS/mTLS (`SPIFFE` / JWT) configuration and account-scoped subjects.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
