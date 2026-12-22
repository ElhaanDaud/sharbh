# kube-rs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kube-rs/kube](https://github.com/kube-rs/kube)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Rust async Kubernetes client and CRD controller runtime built on `tokio`, `hyper`, `tower`, and default `rustls` TLS
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`kube-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kube-rs/kube` | SPDX `Apache-2.0` | release `5.3.0` | stars `3,884` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`5.3.0` (verified `2026-12-16`, `3,883` stars):** Advances the CNCF Sandbox `Apache-2.0` async Rust Kubernetes client and CRD controller runtime.
* **Reflector and shutdown hardening:** Improves watch/reflector readiness gates, graceful shutdown before warm caches, and boxed `kube::Error` variants.
* **`rustls` default TLS:** Enforces memory-safe pure-Rust TLS by default, keeping `openssl-tls` strictly opt-in and off Sharbh's build graph.
* **Server-Side Apply & `tower` stack:** Supports typed `#[derive(CustomResource)]`, `Patch::Apply` with `field_manager`, and `tower::Layer` mTLS/tracing hooks.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Cargo features `["runtime", "derive", "rustls-tls"]` | Build config | Disables default OpenSSL; enables pure-Rust TLS | Enforced inside `srx-cluster/Cargo.toml` |
| `KUBECONFIG` / `Config::infer()` | Discovery | Reads kubeconfig, in-cluster token, or exec plugin | Used only when `srx-cluster` spawns |
| `Patch::Apply` + `field_manager` | Write mode | Server-Side Apply preserving GitOps ownership | Prevents clobbering `Argo CD` / `Flux` fields |
| `store.wait_until_ready()` | Controller boot | Blocks reconcile until watch cache warms | Prevents false delete/recreate races |
| CI `cargo tree` check | Workspace gate | Fails if `kube` or `k8s-openapi` enters `srxd` | Preserves `<50 MB` idle local `srxd` |

---

## Developer Workflow Analysis

1. **Zero-K8s solo workflow:** Developers run Sharbh locally with zero `kubeconfig`, `kind`, or `k3s` setup and zero `kube-rs` crates linked into `srxd`.
2. **Cluster burst controller:** Enterprise fleets launch lazily spawned `srx-cluster`, authenticating via `SPIFFE` SVID mTLS `tower` layers.
3. **Warm-cache reconciliation:** Controllers call `store.wait_until_ready()` before reconciling CRDs so cold restarts never trigger phantom deletes.
4. **GitOps-safe patching:** `Patch::Apply` with explicit `field_manager` updates Sharbh-owned fields without fighting `Argo CD` or `Flux`.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Sandbox `Apache-2.0` async Rust client (`5.3.0`, `3,883` stars); default `rustls` TLS; typed CRD derives; `tower` middleware composes cleanly with `SPIFFE` mTLS and tracing. |
| **Weaknesses** | `k8s-openapi` inflates compile time if leaked outside `srx-cluster`; eventual-consistency watch loops mismatch sub-second local task scheduling; broad RBAC widens blast radius. |
| **Opportunities** | Replaces Go `client-go` sidecars and fragile `kubectl` stdout parsing inside Sharbh's optional cluster plane. |
| **Threats** | Accidental `openssl-tls` feature drift breaking pure-Rust builds; cold-cache reconcile races issuing false deletes; compromised worker pods probing cluster API. |

### Strategic Takeaways

* **SO:** Isolate `kube-rs` inside lazily spawned `srx-cluster` behind Sharbh's 8 local-default kernel traits (`ADR-0002`, `ADR-0004`).
* **WO:** Gate CI with `cargo tree` so `kube` and `k8s-openapi` never enter default `srxd` or desktop UI binaries.
* **ST:** Enforce `SPIFFE` mTLS, attenuated delegation tokens, minimal namespaced RBAC, and `rustls`-only TLS.
* **WT:** Require `store.wait_until_ready()` on boot and `Patch::Apply` with explicit `field_manager` on every write.

---

## Competitive Positioning and TCO

| Dimension | `kube-rs` (`5.3.0`) | Alternatives (Go `client-go`, `kubectl` shell-out) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free CNCF OSS (`Apache-2.0`); pure Rust | `client-go` adds Go sidecar; `kubectl` fragile | Single Rust cluster plane |
| **Idle Footprint** | `0 MB` in solo `srxd` (lazy `srx-cluster`) | Sidecar always consumes RAM | `<50 MB` solo `srxd` preserved |
| **Offline / Air-Gap** | Solo skips K8s entirely; cluster uses air-gap API | Requires cluster binary/sidecar | Zero K8s requirement locally |
| **Extensibility** | Typed CRDs, `Reflector`, `tower` layers | `kubectl` relies on text parsing | Clean trait-wrapped `srx-cluster` |
| **Governance / License** | CNCF Sandbox (`Apache-2.0`, `rustls`) | Go/OSS split runtime | `MIT` core + `rustls` CI gate |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform / SRE Engineer** | Reconcile remote burst workers via CRDs | Fragile `kubectl` stdout scraping in agents | Low; native K8s API + SSA | Typed `#[derive(CustomResource)]` |
| **Solo Developer** | Build fast locally without Kubernetes | ADEs demanding Docker/k3s for local work | Zero; `srx-cluster` stays disabled | SQLite `srx-kernel.db` local default |
| **Security Architect** | Constrain cluster controller RBAC and TLS | OpenSSL build drift and cluster-admin grants | Low; `rustls` + namespaced RBAC | `SPIFFE` mTLS + `cargo tree` gate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue pod calls K8s controller endpoint | `SPIFFE` SVID mTLS via `tower` middleware | Compromised node workload cert |
| **Tampering** | Controller overwrites GitOps-managed fields | Server-Side Apply with explicit `field_manager` | Manual `kubectl` force-conflicts |
| **Repudiation** | Unrecorded pod exec or resource mutation | K8s audit log + `srx-audit.db` correlation | Short API-server audit retention |
| **Information Disclosure** | Over-broad RBAC reads cluster `Secrets` | Namespaced least-privilege RBAC (no secret list) | Misconfigured enterprise binding |
| **Denial of Service** | Unbounded watch churn saturates API server | `Reflector` / `Store` cache + backoff policy | Thundering herd on cluster reboot |
| **Elevation of Privilege** | Compromised worker escapes to cluster admin | Dedicated `srx-oracle` namespace + scoped tokens | K8s API server zero-day |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cold-cache reconcile issues false delete** | High | Medium | Active worker pods dropped | `store.wait_until_ready()` gate | Block writes until reflector syncs |
| **`kube` crate leaks into `srxd`** | Medium | Low | Core build bloat | CI `cargo tree` check | Remove dep; keep in `srx-cluster` |
| **`openssl-tls` feature re-enabled** | Medium | Low | Cross-compile / TLS policy break | CI feature-matrix check | Enforce `default-features = false` |
| **GitOps field fight with Argo/Flux** | Medium | Medium | Config oscillation | SSA conflict response | Assign unique `field_manager` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust platform engineers and SRE teams who build Kubernetes operators, CRD controllers, and cluster tooling without Go `client-go` sidecars. |
| **Positioning & Messaging** | Presents the CNCF Sandbox (`Apache-2.0`) async Rust Kubernetes client (`5.3.0`) that includes typed `#[derive(CustomResource)]` schemas, `tower` middleware, and default `rustls`. |
| **Distribution & Acquisition Channels** | `crates.io`, `kube.rs` documentation, CNCF Sandbox ecosystem visibility, and GitHub (`kube-rs/kube`, `3,884` stars, release `5.3.0`). |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` CNCF Sandbox open-source crate library with zero commercial SaaS tiers, support contracts, or hosted monetization (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developer crate adoption: add `kube` (`runtime`, `derive`, `rustls-tls`), call `Config::infer()`, warm `Store` caches, and ship `Controller` reconcilers. |
| **Ecosystem, Partnerships & Moats** | Deep `tokio`/`hyper`/`tower` composability, `k8s-openapi` schema coverage, and Server-Side Apply `field_manager` interoperability with `Argo CD` and `Flux`. |
| **Retention, Expansion & Risks** | Strong Rust ecosystem lock-in; `k8s-openapi` compile bloat, accidental `openssl-tls` feature drift, broad RBAC scope, and cold-cache reconcile races create risk. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Build on CNCF Sandbox `kube-rs` (`Apache-2.0`, `5.3.0`) inside lazily spawned `srx-cluster` behind Sharbh's `8` local-default kernel traits (`ADR-0002`, `ADR-0004`).
* **Permissive fallback hedge and supply-chain governance:** Pin revisions in `Cargo.lock`, enforce `cargo-deny` `Apache-2.0` and `rustls` checks, and keep `kube`/`k8s-openapi` out of `<50 MB` `srxd` via `cargo tree`. Mandate `store.wait_until_ready()` and `SPIFFE` mTLS on cluster boot.
* **Boundary against premature forks:** Wrap `kube-rs` out-of-process instead of upstream Kubernetes API forks. Solo Sharbh stays local-first on `srx-kernel.db` with zero mandatory `kubeconfig` or cluster dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Idiomatic async Rust Kubernetes client and controller runtime under permissive CNCF Sandbox `Apache-2.0` terms.
* Native `tower` middleware and default `rustls` TLS compose cleanly with `SPIFFE` mTLS identity and structured tracing without Go sidecars.

### How Sharbh Outperforms or Uses It
* **First-party trait wrapper (`Foundation`, `ADR-0002`, `ADR-0004`):** Wraps `kube-rs` inside lazily spawned **`srx-cluster`** behind Sharbh's 8 local-default kernel traits (`Principal`, `SandboxProvider`, `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, `TelemetrySink`).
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
