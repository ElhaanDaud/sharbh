# nats-server

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nats-io/nats-server](https://github.com/nats-io/nats-server)
* **Access & License:** CNCF Graduated, **`Apache-2.0`**
* **Language / Stack:** **Go** static single-binary broker (core pub/sub, **JetStream**, KV, Object Store, leaf nodes, `wRPC` lattices)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`nats-server`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nats-io/nats-server` | SPDX `Apache-2.0` | release `v2.15.4` | stars `21,399` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`nats-server` is the CNCF Graduated (`Apache-2.0`) Go messaging broker providing low-ops pub/sub, durable **JetStream** streams, Key-Value buckets, Object Stores, and the transport fabric for `wasmCloud` `wRPC` lattices.

* **v2.15 reworked meta-layer (`ADR-62`):** Replaces older consensus scaling paths with desired-state reconciliation for adding, moving, or evacuating stream and consumer peers cleanly.
* **Reduced multi-tenant lock contention:** v2.15 JetStream accounting lowers lock contention across streams sharing the same account and trims allocations on direct header retrieval.
* **Optimized `sync: always` replication:** Improves disk-flush latency for synchronously replicated durable streams.
* **JetStream Key-Value (`KV`) buckets:** Maps keys to compacted JetStream messages under `$KV_<bucket>.<key>` with optional in-memory read caching, TTLs, and history revisions.
* **JetStream Object Store:** Chunks large binary artifacts across `$OBJ_<bucket>.<chunk>` streams with built-in checksums and manifest tracking.
* **Single static binary:** Ships clustering, leaf-node bridging, account isolation, JWT/NKey auth, and TLS/mTLS with zero external ZooKeeper or etcd dependency.
* **Built-in observability endpoints:** Exposes HTTP monitoring paths including `/varz`, `/connz`, and `nats-top` stats for tracking heap, consumers, and slow subscribers.
* **Subject-based security:** Enforces fine-grained publish/subscribe ACLs per account using decentralized JWTs and `NKey` Ed25519 credentials.
* **Leaf-node edge bridging:** Connects isolated local clusters or edge runners back to a central hub without opening inbound firewall ports.
* **Shared `wasmCloud` backbone:** Powers both Sharbh's optional `ClusterEventBus` (`async-nats`) and optional `wasmCloud` lattices with one cluster daemon.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `nats-server` daemon plus companion `nats` CLI (`nats kv`, `nats object`, `nats bench`). |
| TUI | Companion | `nats-top` terminal monitor polls `/varz` and `/connz` stats. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Not shipped | No editor plugin or LSP integration. |
| Web | Monitoring JSON | Built-in HTTP monitoring endpoints (`/varz`, `/connz`, `/jsz`); no full admin SPA. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core `nats` CLI commands:** `nats kv add <bucket> --history <n> --replicas <r> --ttl <dur>`, `nats object add/put/get`, and `nats bench <subj> --msgs=<n> --size=<b> --clients=<c>`.
* **Global CLI flags:** `-s / --server <url>` (defaults to `localhost:4222`), `--context <name>`, `--creds <file>`, and `--nkey <file>`.
* **Rust client wrapper:** `async-nats` (`Apache-2.0`) connects `srx-cluster` workers over TLS/mTLS without bundling the Go server binary.

---

## Architecture

```mermaid
flowchart LR
    Local["Solo Sharbh (UDS + SQLite — Zero NATS)"] -. "No Broker Required" .-> Disk["srx-kernel.db"]
    Cluster["srx-cluster Workers (async-nats)"] --> TLS["mTLS / JWT / NKey"]
    TLS --> NATS["External nats-server v2.15 (Go)"]
    NATS --> JS["JetStream (ADR-62 Meta-Layer)"]
    JS --> KV["$KV_bucket.* (Read Cache / TTL)"]
    JS --> Obj["$OBJ_bucket.* (Chunked Blobs)"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `v2.15.4` carries `21,399` GitHub stars with active commits pushed `2026-12-18`.
* **Built-in benchmark harness:** Operators measure exact throughput and latency on target hardware via `nats bench <subject> --msgs=<n> --size=<bytes> --clients=<n>`.
* **Overhead trade-off:** Stateful `KV` and `Object Store` operations add revision, manifest, and checksum metadata overhead compared to raw core pub/sub (`unmeasured` exact Sharbh multi-node cluster p99).

---

## Architectural Trade-offs, Security & User Pain Points

* **Go server outside pure-Rust core:** Violates Sharbh's bundling policy (`AGENTS.md` Section 17.2) if packaged inside desktop release archives.
* **Unnecessary overhead on solo laptops:** Running a background broker daemon opens TCP ports (`4222`), consumes RAM/disk logs, and adds auth setup with zero gain over authenticated Unix Domain Sockets.
* **KV/Object latency vs. raw pub/sub:** Treating JetStream KV or Object Store as a hot relational database adds unnecessary replication and compaction overhead.
* **Split-brain care before v2.15:** Older cluster topologies faced painful manual peer recovery before `ADR-62` desired-state reconciliation landed.
* **Port exposure misconfiguration:** Starting `nats-server` without TLS or JWT/NKey auth exposes all subjects on `4222`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven CNCF Graduated single-binary broker uniting pub/sub, JetStream durability, KV, and Object Store under `Apache-2.0`.
* `v2.15` `ADR-62` meta-layer and reduced per-account lock contention strengthen multi-tenant cluster resilience.

### How Sharbh Outperforms or Uses It

* **Verdict: `Interop` (optional external cluster target):** Only the lazily spawned `srx-cluster` binary connects to an operator-managed `nats-server` via `async-nats` (`Apache-2.0`) during multi-node bursts.
* **Zero solo-laptop tax:** Solo local Sharbh sessions run completely offline over `LocalIpcTransport` (authenticated Unix Domain Sockets) and SQLite `srx-kernel.db` with zero broker installed.
* **Fail-closed mTLS defaults:** Cluster connectors refuse plaintext TCP and enforce TLS/mTLS (`SPIFFE` or JWT/NKey) with account-scoped subjects.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling a separate Go broker binary inside pure-Rust desktop release archives.
* Opening unauthenticated local TCP ports (`4222`) for single-machine IPC.

---

## Primary Sources

* [nats-io/nats-server GitHub repository](https://github.com/nats-io/nats-server)
* [NATS JetStream official documentation](https://docs.nats.io/nats-concepts/jetstream)
* [NATS CLI benchmarking documentation](https://docs.nats.io/using-nats/nats-tools/nats_cli/nats_bench)
* [Synadia NATS Server v2.15 release overview](https://www.synadia.com)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
