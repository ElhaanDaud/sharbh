# async-nats

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** **Rust** client
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`async-nats`**

---

## Core Concepts & Technical Mechanisms

`async-nats` is the official CNCF Graduated (`Apache-2.0`) async Rust client for NATS messaging, **JetStream** persistent streams, Key-Value (`KV`) buckets, and Object Store distribution.

* **Multi-node event bus:** Publishes durable task dispatches, completion envelopes, and worker heartbeats across distributed runner pools when a workspace scales beyond a single laptop.
* **JetStream KV & Object Store:** Offers replicated coordination primitives and artifact staging for cluster bursts without pulling Kafka, ZooKeeper, or heavy Java brokers.
* **Distinct from local IPC:** Separated cleanly behind Sharbh's **`ClusterEventBus`** trait — never conflated with **`LocalIpcTransport`** (Unix Domain Sockets inside `ade-daemon`).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Compiled **exclusively inside `ade-cluster-bridge`** (`cargo tree` gate prevents leakage into `ade-daemon`).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Graduated). Pin exact versions in `Cargo.lock` and enforce `rustls` TLS.
* **Network-partition & replay hazards:** Distributed messaging introduces duplicate delivery, stale consumer leases, and reconnect storms — requiring mandatory `idempotency_key` deduplication, `request_sha256` payload checks, and monotonic lease fencing.
* **Zero solo-laptop requirement:** Linking `async-nats` or expecting a broker on single-developer machines violates the zero-K8s-tax principle.
* **Verdict rationale:** Compiled exclusively inside `ade-cluster-bridge` behind `ClusterEventBus` (separate from `LocalIpcTransport`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Compact, pure-Rust Tokio client supporting pub/sub, durable JetStream queues, KV state, and Object Store under CNCF Graduated `Apache-2.0` governance.
* Scales worker coordination cleanly across clusters without JVM operational weight.

### How Sharbh Outperforms or Uses It
* **Zero-K8s-tax trait split (`LocalIpcTransport` vs `ClusterEventBus`):** Local laptop runs talk directly over authenticated Unix Domain Sockets (`SO_PEERCRED` / `LOCAL_PEERCRED` + capability tokens) with zero broker. When bursting to multi-node teams/clusters, `ade-cluster-bridge` lazily binds `async-nats` to `ClusterEventBus`.
* **Idempotent, fenced dispatch:** Enforces mandatory `idempotency_key` + `request_sha256` and lease fencing on every `ClusterEventBus` message so JetStream redeliveries never duplicate mutating worktree operations or bypass circuit breakers.
* **Attenuated identity per subject:** Scopes NATS credentials and `SPIFFE` mTLS bindings per task and namespace so compromised burst workers cannot publish spoofed control-plane completions.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No broker dependency on solo laptops:** Default `ade-daemon` carries zero `async-nats` symbols and requires zero running `nats-server`.
* **No conflation of local IPC and network pub/sub:** Prevents network-partition retries, message ordering quirks, or unauthenticated subject wildcards from weakening local control-plane guarantees.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 17.1, Section 18.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
