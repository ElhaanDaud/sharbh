# nats-server

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nats-io/nats-server](https://github.com/nats-io/nats-server)
* **Access & License:** CNCF Graduated, **`Apache-2.0`**
* **Language / Stack:** **Go** static single-binary broker (core pub/sub, **JetStream**, KV, Object Store, leaf nodes, `wRPC` lattices)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`nats-server`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nats-io/nats-server` | SPDX `Apache-2.0` | release `v2.15.4` | stars `21,408` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nats-server` daemon plus companion `nats` CLI (`nats kv`, `nats object`, `nats bench`). |
| **TUI** | Partial | `nats-top` terminal monitor polls `/varz` and `/connz` stats. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No editor plugin or LSP integration. |
| **Web** | Partial | Built-in HTTP monitoring JSON endpoints (`/varz`, `/connz`, `/jsz`); no admin SPA. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Core `nats` CLI commands:** `nats kv add <bucket> --history <n> --replicas <r> --ttl <dur>`, `nats object add/put/get`, and `nats bench <subj> --msgs=<n> --size=<b> --clients=<c>`.
* **Global CLI flags:** `-s` / `--server <url>` (defaults to `localhost:4222`), `--context <name>`, `--creds <file>`, and `--nkey <file>`.
* **Rust client wrapper:** `async-nats` (`Apache-2.0`) links `srx-cluster` workers over `TLS`/`mTLS` without bundling the `Go` server binary.
* **Monitoring endpoints:** `/varz`, `/connz`, and `/jsz` expose heap, consumer, and slow-subscriber telemetry over HTTP.

---

## Core Concepts and Technical Mechanisms

`nats-server` (`v2.15.4`, CNCF Graduated, `Apache-2.0`) is a single-binary `Go` messaging broker unifying pub/sub, durable `JetStream`, Key-Value buckets, Object Stores, and the fabric behind `wasmCloud` `wRPC` lattices.

* **`v2.15` meta-layer (`ADR-62`):** Replaces older consensus paths with desired-state reconciliation for adding, moving, or evacuating stream peers cleanly.
* **Lower multi-tenant lock contention:** `v2.15` `JetStream` accounting cuts per-account lock contention and allocations on direct header reads.
* **Faster `sync: always` writes:** Reduces disk-flush latency for synchronously replicated durable streams.
* **`JetStream` `KV` buckets:** Maps keys onto compacted streams (`$KV_<bucket>.<key>`) with optional memory cache, TTLs, and history.
* **`JetStream` `Object Store`:** Chunks large binaries across `$OBJ_<bucket>.<chunk>` streams with checksums and manifests.
* **Single static binary:** Bundles clustering, leaf nodes, account isolation, `JWT`/`NKey` auth, and `TLS`/`mTLS` with zero `ZooKeeper` or `etcd`.
* **Built-in observability:** Serves `/varz`, `/connz`, `/jsz`, and `nats-top` metrics for consumer lag and slow subscribers.
* **Subject-based security:** Applies publish/subscribe ACLs per account using decentralized `JWT`s and `NKey` `Ed25519` keys.
* **Leaf-node edge bridging:** Links isolated edge runners back to a central hub without inbound firewall ports.
* **Shared `wasmCloud` backbone:** Feeds both Sharbh's optional `ClusterEventBus` (`async-nats`) and optional `wasmCloud` lattices with one cluster daemon.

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

## Release Notes and Feature Evolution

* **`v2.15` meta-layer rework (`ADR-62`):** Introduced desired-state reconciliation, lower multi-tenant lock contention, and faster `sync: always` writes.
* **`v2.15.4` (`21,399` stars, pushed `2026-12-18`):** Active CNCF Graduated `Apache-2.0` release with `JetStream`, `KV`, `Object Store`, and leaf nodes.
* **Sharbh intake status (verified `2026-12-20`):** Optional external cluster **`Interop`** via `async-nats`; solo laptops use `UDS` + `SQLite`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `-s` / `--server` | CLI flag | Broker URL (`localhost:4222`) | External `srx-cluster` only |
| `--creds` / `--nkey` | Auth flag | `JWT`/`NKey` `Ed25519` credentials | Mandatory on cluster bus |
| `nats kv` / `nats object` | CLI | Manages `KV` and blob buckets | External cluster state |
| `nats bench` | CLI | Measures pub/sub throughput | Operator sizing check |
| `/varz`, `/connz`, `/jsz` | HTTP | Live JSON monitoring stats | Scraped externally |

---

## Developer Workflow Analysis

1. **Stay brokerless locally:** Solo Sharbh sessions run over authenticated Unix Domain Sockets (`LocalIpcTransport`) and `SQLite` `srx-kernel.db`.
2. **Start external cluster broker:** Operators deploy `nats-server` `v2.15.4` with `TLS`/`mTLS` and `JWT`/`NKey` auth.
3. **Connect lazily:** `srx-cluster` connects via `async-nats` (`Apache-2.0`) only during multi-node bursts.
4. **Scope account subjects:** Decentralized `JWT` ACLs isolate worker subjects and `wasmCloud` `wRPC` namespaces.
5. **Monitor with `nats-top`:** Operators watch `/varz`, `/connz`, and `/jsz` to tune `JetStream` replication.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** `v2.15.4` holds `21,399` GitHub stars with active commits pushed `2026-12-18`.
* **Built-in benchmark harness:** Operators measure throughput and latency on target hardware with `nats bench <subject> --msgs=<n> --size=<bytes> --clients=<n>`.
* **Overhead trade-off:** Stateful `KV` and `Object Store` add revision, manifest, and checksum metadata over raw pub/sub (`Unmeasured` exact Sharbh multi-node p99).

---

## Security Posture, CVEs, and User Pain Points

* **`Go` server outside Rust core:** Bundling inside desktop release archives conflicts with Sharbh's pure-Rust posture.
* **Unnecessary solo-laptop tax:** Background broker opens TCP port `4222`, spends RAM/disk logs, and adds auth setup with zero gain over `UDS`.
* **`KV`/Object latency vs. pub/sub:** Treating `JetStream` `KV` as a hot relational DB adds replication and compaction delay.
* **Pre-`v2.15` split-brain pain:** Older topologies needed manual peer fixes before `ADR-62` reconciliation landed.
* **Plaintext port exposure:** Running without `TLS` or `JWT`/`NKey` exposes all subjects on port `4222`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2.15.4` as of `2026-12-20`; unauthenticated port `4222` exposure remains the top misconfig risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Graduated `Apache-2.0` (`21,399` stars, `v2.15.4`); single static binary; `ADR-62` `JetStream`; `KV`/`Object`; `JWT`/`NKey`; leaf nodes. |
| **Weaknesses** | External `Go` binary; wasteful on solo laptops; `KV` replication tax vs. raw pub/sub; open `4222` risk if unconfigured. |
| **Opportunities** | Share one operator-managed `nats-server` across `srx-cluster` `ClusterEventBus` and `wasmCloud` bursts (`FF-CLU-002`). |
| **Threats** | Plaintext TCP misconfigs exposing cluster subjects and accidental bundling inside desktop installers. |

### Strategic Takeaways

* **SO:** Connect lazily spawned `srx-cluster` workers to operator-managed `nats-server` over `async-nats` (`FF-CLU-002`).
* **WO:** Keep solo laptops on zero-broker `LocalIpcTransport` (`UDS`) and `SQLite` `srx-kernel.db` (`ADR-0001`, `ADR-0002`).
* **ST:** Refuse plaintext TCP and enforce `mTLS`/`SPIFFE` or `JWT`/`NKey` account ACLs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle the `Go` `nats-server` binary inside pure-Rust desktop release archives (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `nats-server` (`Apache-2.0` `Interop`) | `Kafka` / `etcd` | `Sharbh Local UDS` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `Apache-2.0` (heavy JVM/ops) | `MIT` core (`$0`) | Zero broker tax |
| **Idle Footprint** | Single `Go` binary (cluster) | Heavy multi-node JVM | Zero extra daemon (`UDS`) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local broker possible | Complex local stack | Full `AirgapLocal` default | Local-first |
| **Auth Model** | Decentralized `JWT`/`NKey` | SASL / Kerberos / certs | OS `UDS` peer UID | Fail-closed auth |
| **Sharbh Status** | Optional cluster `Interop` | Excluded from core | Built-in solo transport | Lazy burst only |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cluster Operator** | Run low-ops multi-node bus. | `Kafka` needs heavy JVM tuning. | Low; `async-nats` Rust client. | Shared `wasmCloud` fabric. |
| **Solo Developer** | Keep local ADE fast and light. | Port `4222` daemon wastes RAM. | Zero; default `UDS` + `SQLite`. | Zero-broker solo UX. |
| **Security Engineer** | Lock down agent event subjects. | Open `4222` leaks all topics. | Low; enforce `mTLS` + `JWT`. | Fail-closed `TLS` default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue worker joins cluster bus. | `NKey` `Ed25519` + `mTLS`. | Refuse plaintext/anonymous connects. |
| **Tampering** | Unauthorized publish to control topic. | Account-scoped `JWT` ACLs. | Bind subjects to worker identity. |
| **Repudiation** | Disputed cluster dispatch event. | `JetStream` ordered logs. | Record msg seq in `VerificationEnvelope`. |
| **Information Disclosure** | Cleartext TCP sniff on port `4222`. | `TLS`/`mTLS` support. | Enforce `TLS` inside `srx-cluster`. |
| **Denial of Service** | Slow subscriber stalls broker. | `JetStream` limits + `/varz`. | Set stream byte/msg caps per account. |
| **Elevation of Privilege** | Edge node widens hub subjects. | Leaf-node subject imports. | Least-privilege `JWT` export lists. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Plaintext unauth port `4222`** | Critical | Medium | Full subject eavesdrop/inject | Client `TLS` gate | Reject non-`TLS` URLs in `srx-cluster`. |
| **Broker bundled in desktop app** | High | Low | Violates pure-Rust policy | Release audit CI | Keep `async-nats` client-only. |
| **`JetStream` disk fills on bursts** | High | Medium | Dropped durable events | `/jsz` storage alert | Set max bytes/TTL retention caps. |
| **Misused `KV` on hot DB path** | Low | Medium | Higher tail latency | `nats bench` check | Keep hot state inside `SQLite`. |
| **Network split on edge runner** | Medium | Medium | Delayed event delivery | Leaf-node alert | Resume via `ADR-62` reconciliation. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, distributed systems operators, and cloud-native teams building multi-node pub/sub, `JetStream`, and `wasmCloud` `wRPC` lattices. |
| **Positioning & Messaging** | Positions `nats-server` (`v2.15.4`, `21,408` stars) as a CNCF Graduated single-binary `Apache-2.0` broker uniting pub/sub, `JetStream`, `KV`, and `Object Store`. |
| **Distribution & Acquisition Channels** | Distributes static `Go` binaries, `nats` CLI, `nats-top`, CNCF channels, `nats-io/nats-server` on GitHub, and `async-nats` on `crates.io`. |
| **Pricing, Packaging & Monetization** | Ships `Apache-2.0` CNCF open-source software at zero cost; commercial `Synadia` enterprise or managed cloud pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses bottoms-up infra adoption: drop one static binary without `ZooKeeper` or `etcd`, run `nats bench`, and scale to leaf nodes and `JetStream`. |
| **Ecosystem, Partnerships & Moats** | Anchors teams via CNCF Graduated trust, `wasmCloud` `wRPC` lattices, `JWT`/`NKey` decentralized auth, and `v2.15` `ADR-62` desired-state reconciliation. |
| **Retention, Expansion & Risks** | Expands across multi-region clusters; plaintext port `4222` misconfigs, misused `KV` latency, and solo-laptop daemon overhead limit single-machine use. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Position `nats-server` (`Interop`) strictly as an operator-managed multi-node cluster fabric connected lazily by `srx-cluster` via `async-nats` (`Apache-2.0`, `FF-CLU-002`).
* **Zero-lock-in land-and-expand path:** Keep solo laptops on zero-broker `LocalIpcTransport` (`UDS`) and `SQLite` `srx-kernel.db` (`ADR-0001`–`ADR-0003`). Connect `srx-cluster` bursts with `mTLS`/`SPIFFE` and `JWT`/`NKey` ACLs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Boundary messaging:** Sharbh never bundles a `Go` broker binary in desktop archives (`ADR-0006`, `ADR-0008`) or opens port `4222` locally, keeping `nats-server` optional for cluster scale.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven CNCF Graduated single-binary broker uniting pub/sub, `JetStream` durability, `KV`, and `Object Store` under `Apache-2.0`.
* `v2.15` `ADR-62` meta-layer and lower per-account lock contention strengthen multi-tenant cluster resilience.

### How Sharbh Outperforms or Uses It

* **Optional external cluster `Interop`:** Only lazily spawned `srx-cluster` connects to an operator-managed `nats-server` via `async-nats` (`Apache-2.0`) during multi-node bursts (`ADR-0001`, `ADR-0006`, `FF-CLU-002`).
* **Zero solo-laptop tax:** Solo local Sharbh sessions run offline over `LocalIpcTransport` (authenticated Unix Domain Sockets) and `SQLite` `srx-kernel.db` with zero broker installed (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Fail-closed `mTLS` defaults:** Cluster connectors refuse plaintext TCP and enforce `TLS`/`mTLS` (`SPIFFE` or `JWT`/`NKey`) with account-scoped subjects (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling a separate `Go` broker binary inside pure-Rust desktop release archives.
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
