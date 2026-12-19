# kube-rs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** **Rust** (Tokio client + controller runtime)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`kube-rs`**

---

## Core Concepts & Technical Mechanisms

`kube-rs` is the CNCF Sandbox (`Apache-2.0`) async Rust Kubernetes client and Custom Resource Definition (CRD) controller runtime built on Tokio and Tower.

* **Typed API & CRD watches:** Generates Rust structs for Kubernetes resources and CRDs, supporting reflector caches, Server-Side Apply, streaming pod logs/exec, and watch-based reconciliation loops.
* **Ecosystem bridge role:** Enables Sharbh's optional cluster plane to interact with Kubernetes-native targets — `Agent Substrate` sandboxes, `Argo Workflows` / `Tekton` DAG bursts, and one-way `kagent` CRD exports — purely in Rust without shelling out to `kubectl` or embedding Go clients.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Compiled **exclusively inside the lazy `ade-cluster-bridge` binary** — **zero Kubernetes dependencies in default `ade-daemon`**.
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox). Pin exact versions in `Cargo.lock`; enforce `rustls` workspace TLS (blocking `openssl-sys`).
* **Compile-time & dependency-graph tax:** `kube-rs` pulls `k8s-openapi`, HTTP/TLS stacks, and JSON patch crates that materially inflate build time, binary size, and transitive audit surface if linked into core desktop binaries.
* **Eventual-consistency mismatch:** Kubernetes watch/reconcile semantics are wrong for local sub-second laptop task orchestration, where SQLite single-writer state in `ade-kernel.db` gives immediate atomic transitions.
* **Verdict rationale:** Compiled exclusively inside lazy `ade-cluster-bridge` binary (zero K8s deps in default `ade-daemon`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, idiomatic async Rust client and controller framework eliminating Go sidecars or brittle `kubectl` stdout parsing when communicating with real Kubernetes clusters.
* Clean Tower middleware composition supports TLS/mTLS, `SPIFFE` identity injection, and structured tracing.

### How Sharbh Outperforms or Uses It
* **Zero-K8s-tax `ade-cluster-bridge` isolation:** Sharbh freezes 8 local-default kernel traits (`Principal`, `SandboxProvider`, `LocalIpcTransport` vs `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, `TelemetrySink`). `kube-rs` lives strictly inside the lazily spawned **`ade-cluster-bridge`** binary — enforced by a CI **`cargo tree` gate** proving zero K8s crates leak into `ade-daemon`.
* **Local-first default:** Solo developers never need a kubeconfig, `kind`, `k3s`, or cluster network access; `ade-cluster-bridge` spawns only when a workspace explicitly configures a cluster burst or GitOps export target.
* **Hardened cluster boundary:** Pairs `kube-rs` calls with `SPIFFE` SVID mTLS, attenuated delegation tokens, and dedicated `ade-oracle` namespaces/buckets when bursting blind holdout suites.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No Kubernetes dependency tax on solo laptops:** Default `ade-daemon` stays `<50 MB` idle RSS and builds without `k8s-openapi`.
* **No eventual-consistency leaks into local scheduling:** Local task DAGs, leases, and 5 circuit breakers remain atomic inside SQLite `ade-kernel.db` regardless of cluster availability.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 17.1, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
