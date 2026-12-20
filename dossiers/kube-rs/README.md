# kube-rs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kube-rs/kube](https://github.com/kube-rs/kube)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Rust async Kubernetes client and CRD controller runtime built on `tokio`, `hyper`, `tower`, and default `rustls` TLS
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`kube-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kube-rs/kube` | SPDX `Apache-2.0` | release `5.3.0` | stars `3,883` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`kube-rs` (`5.3.0`) is the CNCF Sandbox (`Apache-2.0`) async Rust Kubernetes client and Custom Resource Definition (CRD) controller runtime, replacing Go `client-go` sidecars and `kubectl` stdout parsing inside Sharbh's optional cluster plane.

* **Typed API and CRD derivation:** Generates strongly typed Rust resource structs (`#[derive(CustomResource)]`) paired with `k8s-openapi` schemas and Server-Side Apply support.
* **Reflector and `Store` caches:** Syncs Kubernetes watch streams into lock-light in-memory `Store` caches via `kube::runtime::reflector` to avoid polling the API server on every lookup.
* **Declarative `Controller` runtime:** Runs `reconcile` and `error_policy` loops returning `Action::requeue(...)` or exponential backoff durations across watched primary and owned resources.
* **`tower` and `hyper` middleware stack:** Exposes `tower::Service` and `tower::Layer` hooks for custom auth, `SPIFFE` mTLS injection, retries, rate limits, timeouts, and tracing spans.
* **`rustls` default TLS backend:** Uses memory-safe pure-Rust `rustls` by default (blocking `openssl-sys` linkage) while keeping `openssl-tls` opt-in behind non-default feature flags.
* **Streaming pod logs and exec:** Supports async log tailing, attach, and exec streams for remote sandbox inspection and burst diagnostics.
* **Recent runtime hardening:** Release cycles improved watcher/reflector readiness triggers, graceful shutdown before warm caches, unified stream bounds, and boxed `kube::Error` variants to shrink stack footprints.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Library crate; consumed by Rust CLI and operator binaries rather than shipping a standalone user CLI. |
| TUI | None | No built-in TUI (external Rust tools such as `k9s` alternatives build atop `kube-rs`). |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | No IDE extension; standard `rust-analyzer` derive expansion works natively. |
| Web | None | No web UI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Feature flags:** `default-features = false` plus `["runtime", "derive", "rustls-tls"]` enforces pure-Rust TLS and strips unnecessary OpenSSL build requirements.
* **Cluster discovery:** Honors `KUBECONFIG`, in-cluster service-account tokens, and exec-credential plugins through `kube::Config::infer()`.
* **Server-Side Apply patch:** `Patch::Apply` with explicit `field_manager` values prevents clobbering fields owned by GitOps controllers (`Argo CD`, `Flux`).
* **Workspace CI gate:** Sharbh enforces `cargo tree` checks proving `kube` and `k8s-openapi` compile exclusively inside `srx-cluster` and never enter `srxd`.

---

## Architecture

```mermaid
flowchart LR
  Core["srxd (Zero K8s Deps, under 50 MB RSS)"] --> Trait["8 Local Kernel Traits (srx-kernel)"]
  Trait --> Cluster["srx-cluster (Lazily Spawned Optional Binary)"]
  Cluster --> Kube["kube-rs 5.3.0 (tower + hyper + rustls)"]
  Kube --> Reflector["Reflector / Store Cache + Controller Loop"]
  Reflector --> API["Kubernetes API (Argo / Tekton / Agent Substrate)"]
```

* Strict binary isolation lets Sharbh use `kube-rs` as a pure-Rust `Foundation` crate inside `srx-cluster` with zero compile-time or RAM cost for solo local developers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,883` GitHub stars, release `5.3.0`, pushed `2026-12-16`, SPDX license `Apache-2.0` (`kube-rs/kube`).
* **Governance tier:** CNCF Sandbox project with active Rust async ecosystem adoption (`tokio`, `tower`, `hyper`, `rustls`).
* **Compile-time impact:** Linking `k8s-openapi`, HTTP/TLS stacks, and JSON patch crates noticeably increases build times and binary size if placed in core desktop crates.

---

## Architectural Trade-offs, Security & User Pain Points

* **Workspace compile bloat:** `k8s-openapi` schema generation inflates clean build duration and audit dependency count if leaked outside `srx-cluster`.
* **Eventual-consistency mismatch:** Kubernetes watch/reconcile loops suit remote cluster state, not sub-second local task scheduling where SQLite single-writer state (`srx-kernel.db`) provides atomic transitions.
* **Over-broad RBAC risk:** Granting cluster-wide list/watch permissions to burst controllers widens blast radius if a remote worker pod is compromised.
* **TLS feature drift:** Accidentally enabling default or transitive `openssl-tls` features breaks pure-Rust cross-compilation and workspace `rustls` enforcement.
* **Cold-cache startup race:** Controllers that reconcile before `Store` readiness completes can emit false delete or recreate actions unless gated on `store.wait_until_ready()`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Idiomatic async Rust Kubernetes client and controller runtime under permissive CNCF Sandbox `Apache-2.0` terms.
* Native `tower` middleware and default `rustls` TLS compose cleanly with `SPIFFE` mTLS identity and structured tracing without Go sidecars.

### How Sharbh Outperforms or Uses It
* **First-party trait wrapper (`Foundation`):** Wraps `kube-rs` inside lazily spawned **`srx-cluster`** behind Sharbh's 8 local-default kernel traits (`Principal`, `SandboxProvider`, `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, `TelemetrySink`).
* **CI-enforced zero-K8s-tax core:** Automated `cargo tree` checks fail CI if `kube` or `k8s-openapi` ever enters default `srxd`, preserving `<50 MB` idle RSS and offline solo ergonomics.
* **Hardened cluster edge:** Pairs `kube-rs` calls with `SPIFFE` SVID mTLS, attenuated delegation tokens, `rustls`-only TLS, and dedicated `srx-oracle` namespaces for blind holdout verification.
* **Pure-Rust supply chain:** Pins exact crate revisions in `Cargo.lock` and checks license allowlist compliance (`Apache-2.0`) via `cargo-deny`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Kubernetes crates or `k8s-openapi` build cost inside default `srxd` or desktop UI binaries.
* No eventual-consistency watch loops replacing atomic SQLite transitions in local `srx-kernel.db`.
* No mandatory `kubeconfig`, `kind`, `k3s`, or cluster network requirement for solo developers.

---

## Primary Sources

* [kube-rs/kube GitHub repository](https://github.com/kube-rs/kube)
* [kube-rs official documentation](https://kube.rs/)
* [kube-rs releases and changelog](https://github.com/kube-rs/kube/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 17.1, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
