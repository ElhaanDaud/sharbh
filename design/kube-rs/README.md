# kube-rs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kube-rs/kube](https://github.com/kube-rs/kube)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** **Rust** (Tokio client + controller runtime)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`kube-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kube-rs/kube` | SPDX `Apache-2.0` | release `5.3.0` | stars `3,883` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`kube-rs` is the CNCF Sandbox (`Apache-2.0`) async Rust Kubernetes client and Custom Resource Definition (CRD) controller runtime built on Tokio and Tower.

* **Typed API & CRD watches:** Generates Rust structs for Kubernetes resources and CRDs, supporting reflector caches, Server-Side Apply, streaming pod logs/exec, and watch-based reconciliation loops.
* **Ecosystem bridge role:** Enables Sharbh's optional cluster plane to interact with Kubernetes-native targets — `Agent Substrate` sandboxes, `Argo Workflows` / `Tekton` DAG bursts, and one-way `kagent` CRD exports — purely in Rust without shelling out to `kubectl` or embedding Go clients.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Compiled **exclusively inside the lazy `srx-cluster` binary** — **zero Kubernetes dependencies in default `srxd`**.
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox). Pin exact versions in `Cargo.lock`; enforce `rustls` workspace TLS (blocking `openssl-sys`).
* **Compile-time & dependency-graph tax:** `kube-rs` pulls `k8s-openapi`, HTTP/TLS stacks, and JSON patch crates that materially inflate build time, binary size, and transitive audit surface if linked into core desktop binaries.
* **Eventual-consistency mismatch:** Kubernetes watch/reconcile semantics are wrong for local sub-second laptop task orchestration, where SQLite single-writer state in `srx-kernel.db` gives immediate atomic transitions.
* **Verdict rationale:** Compiled exclusively inside lazy `srx-cluster` binary (zero K8s deps in default `srxd`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, idiomatic async Rust client and controller framework eliminating Go sidecars or brittle `kubectl` stdout parsing when communicating with real Kubernetes clusters.
* Clean Tower middleware composition supports TLS/mTLS, `SPIFFE` identity injection, and structured tracing.

### How Sharbh Outperforms or Uses It
* **Zero-K8s-tax `srx-cluster` isolation:** Sharbh freezes 8 local-default kernel traits (`Principal`, `SandboxProvider`, `LocalIpcTransport` vs `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, `TelemetrySink`). `kube-rs` lives strictly inside the lazily spawned **`srx-cluster`** binary — enforced by a CI **`cargo tree` gate** proving zero K8s crates leak into `srxd`.
* **Local-first default:** Solo developers never need a kubeconfig, `kind`, `k3s`, or cluster network access; `srx-cluster` spawns only when a workspace explicitly configures a cluster burst or GitOps export target.
* **Hardened cluster boundary:** Pairs `kube-rs` calls with `SPIFFE` SVID mTLS, attenuated delegation tokens, and dedicated `srx-oracle` namespaces/buckets when bursting blind holdout suites.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No Kubernetes dependency tax on solo laptops:** Default `srxd` stays `<50 MB` idle RSS and builds without `k8s-openapi`.
* **No eventual-consistency leaks into local scheduling:** Local task DAGs, leases, and 5 circuit breakers remain atomic inside SQLite `srx-kernel.db` regardless of cluster availability.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 17.1, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
