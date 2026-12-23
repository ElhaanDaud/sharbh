# Linkerd

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [linkerd/linkerd2](https://github.com/linkerd/linkerd2) *(`linkerd.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.12`, `3.1 MB`) control plane + **Rust** (`1.6 MB`, `Cargo.toml` / `linkerd2-proxy v2.380.0`) ultralight CNCF-graduated Kubernetes service mesh
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Linkerd** (`linkerd/linkerd2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `linkerd/linkerd2` | SPDX `Apache-2.0` | release `edge-26.12.4` | stars `11,595` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `linkerd` CLI (`cli/`) for `check`, `install`, `stat`, `tap`, `viz`, and proxy diagnostics. |
| **TUI** | None | CLI tables and streaming `linkerd viz tap` output only. |
| **Desktop GUI** | None | Kubernetes control plane and sidecar proxies. |
| **IDE** | Partial | Root repo ships `.devcontainer/` and standard Helm/YAML chart schemas (`charts/`). |
| **Web** | Partial | Optional `linkerd-viz` dashboard web UI deployed separately in-cluster (`/web/app`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `runconduit/conduit` redirects cleanly to `linkerd/linkerd2` on GitHub.
* **Rust proxy architecture:** Repo embeds `Cargo.toml` / `Cargo.lock` and tracks `linkerd2-proxy` (`v2.380.0` in `edge-26.12.4`, `.proxy-version`) for memory-safe data-plane forwarding.
* **Published security audits:** Ships `audits/` directory alongside `DCO`, `GOVERNANCE.md`, `STEERING.md`, `SECURITY.md`, and `ADOPTERS.md`.
* **Edge vs stable releases:** GitHub releases publish weekly `edge-YY.MM.N` builds (`edge-26.12.4`, `2026-12-17`); commercial Buoyant builds distribute hardened stable images separately.

---

## Core Concepts and Technical Mechanisms

* **Memory-safe `Rust` micro-proxy:** Runs `linkerd2-proxy` (`v2.380.0`, `Rust` + `Tokio`/`Hyper`) instead of heavy `C++` proxies, cutting per-pod RSS and memory-safety CVE surface.
* **Automatic zero-config `mTLS`:** Enables mutual `TLS` between meshed `Kubernetes` pods automatically via control-plane identity certificates without complex `CRD` boilerplate.
* **Minimalist `Go` control plane:** Uses `go 1.26.12` (`3.1 MB` — a fraction of `istio`'s `20.5 MB`) for destination discovery, identity, and proxy injection.
* **Built-in `linkerd check` diagnostics:** Verifies cluster readiness, `RBAC`, webhook TLS expiry, and `proxy` versions via one read-only CLI command.
* **Published third-party `audits/`:** Documents independent security reviews directly in-tree alongside `DCO` and `STEERING.md` governance.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `rustls`/`quinn` for its own `srxd` edge transport and invokes external `linkerd check` / manifest tooling (`Apache-2.0`) strictly as optional read-only `Interop` inside `srx-sandbox`.

```mermaid
flowchart LR
    Repo["Repo Linkerd Charts / Policy YAML"] --> Sbx["srx-sandbox (linkerd check, Read-Only)"]
    Sbx -.->|"Optional Interop (Apache-2.0)"| L5D["Linkerd edge-26.12.4 (Go + Rust Proxy)"]
    L5D --> Mesh["Auto mTLS Pod Mesh + Audits"]
```

---

## Release Notes and Feature Evolution

* **`edge-26.12.4` (`2026-12-17`, pushed `2026-12-23`, `11,595` stars, `Apache-2.0`):** Updated `linkerd2-proxy` to `v2.380.0` (`#15876`), bumped Kubernetes dependency group (`#15862`), `golang.org/x/tools` `0.54.0` (`#15863`), and `/web/app` Babel deps.

---

## Application Settings, Keybindings, and Configuration Schema

* **Manifests (`go.mod` / `Cargo.toml`):** `module github.com/linkerd/linkerd2`, `go 1.26.12`, `.proxy-version`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cli/`, `charts/`, `audits/`, `controller/`, `web/`, `TEST.md`, `EXTENSIONS.md`.
* **Governance docs:** `DCO`, `GOVERNANCE.md`, `STEERING.md`, `SECURITY.md`, `MAINTAINERS.md`, `ADOPTERS.md`.

---

## Developer Workflow Analysis

1. **Read-only `linkerd check` default:** Inspect mesh health and cert expiry without granting cluster-write permissions.
2. **Validate `AuthorizationPolicy` diffs:** Review server/policy CRDs offline inside `srx-sandbox` before applying to production.
3. **Track `edge` vs enterprise stable policy:** Note that upstream GitHub tags ship `edge-*` builds while stable production tracks often come from downstream distributions.
4. **Keep Sharbh transport native:** Reuse Sharbh's own `rustls`/`quinn` stack for `srxd` rather than pulling Linkerd crates into `Cargo.toml`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,595` stars and `1,433` forks on `linkerd/linkerd2` (`Apache-2.0`), release `edge-26.12.4` (`proxy v2.380.0`).
* **Proxy latency and RSS:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Strong Rust data-plane posture:** Choosing Rust for `linkerd2-proxy` eliminates whole classes of memory-corruption CVEs affecting C++ service-mesh proxies.
* **Upstream `edge` vs stable artifact split:** Teams relying solely on upstream GitHub releases get weekly `edge-*` builds rather than long-term-support stable tags (which caused notable community packaging friction).
* **`linkerd viz tap` payload visibility:** Live request tapping can expose headers or sensitive paths if broadly enabled in shared clusters.
* **User pain points:** Stable release packaging transition to Buoyant Enterprise Linkerd; smaller enterprise feature matrix than `istio` for complex Gateway/mesh routing.

---

## SWOT Analysis

* **Strengths:** Ultralight CNCF-graduated mesh (`11,595` stars, `Apache-2.0`), memory-safe Rust `linkerd2-proxy` (`v2.380.0`), automatic `mTLS`, `audits/`, and simple `linkerd check` ops.
* **Weaknesses:** Upstream GitHub only tags weekly `edge-*` builds; narrower L7 feature surface than `istio`; optional `linkerd-viz` JS/React dep churn.
* **Opportunities:** Architectural validation for Sharbh's pure-Rust `rustls` networking posture plus clean `Apache-2.0` `Interop` for Kubernetes teams.
* **Threats:** Competes intensely with `istio` Ambient mode and `cilium` native eBPF mesh.

---

## Competitive Positioning and TCO

| Dimension | Linkerd (`edge-26.12.4`) | Sharbh Transport (`srxd` / `rustls`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Data plane | Rust `linkerd2-proxy v2.380.0` | Pure Rust `rustls` / `quinn` |
| Control plane | Go (`1.26.12`, `3.1 MB`) | Pure Rust daemon (`srxd`) |
| Diagnostics | `linkerd check` / `viz` | Native `srx-verify` / `srx-ui` |
| Release track | Weekly `edge-*` (stable via vendor) | SemVer `VERSION` + SSH tags |
| Role in Sharbh | Optional mesh `Interop` | First-party edge transport |

* **Operational TCO:** Delivers low-overhead mTLS inside Kubernetes clusters while letting Sharbh reuse its own Rust networking stack natively.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / SRE engineer:** Wants automatic `mTLS`, low sidecar memory overhead, and one-command `linkerd check` health diagnostics.
* **Security architect:** Wants a memory-safe Rust proxy data plane backed by public `audits/` and `DCO` governance.
* **Developer:** Wants offline chart/policy review inside Sharbh with zero cluster-write credentials exposed.
* **Switching costs:** Medium for clusters with custom `Server`/`AuthorizationPolicy` CRDs; zero for Sharbh core because Linkerd stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Linkerd (`edge-26.12.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Expired identity issuer CA | Monitor expiry via `linkerd check` |
| **Tampering** | Permissive policy CRD merged | Review policy diffs + human gate |
| **Repudiation** | Ad-hoc `linkerd install` unlogged | Log approvals in `srx-audit.db` |
| **Information Disclosure** | `linkerd viz tap` exposes headers | Restrict `tap` + redact auth headers |
| **Denial of Service** | Unstable `edge-*` rollout in prod | Pin tested release digests |
| **Elevation of Privilege** | Broad webhook/CNI RBAC | Keep Linkerd external to workstation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unvetted weekly `edge-*` pushed to prod | Regression outage | High | Release policy | Pin tested `edge` or vendor stable |
| Identity issuer cert expires | Mesh-wide mTLS drop | Critical | `linkerd check` | Alert ahead of cert expiry window |
| `viz tap` run in shared prod cluster | Header/path leak | High | RBAC policy | Restrict `tap` access strictly |
| `web/app` JS dependency drift | Viz UI vuln | Low | Dep audit | Disable `linkerd-viz` when unneeded |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Lean Kubernetes platform teams, startups, and regulated enterprises prioritizing operational simplicity and Rust memory safety. |
| **Positioning & Messaging** | Markets the ultralight, security-first CNCF service mesh (`linkerd.io`, `edge-26.12.4`) powered by a Rust micro-proxy under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `linkerd/linkerd2` (`11,595` stars), Helm charts, `linkerd` CLI, and Buoyant Enterprise Linkerd distributions. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` `edge-*` OSS (`$0`) paired with commercial Buoyant Enterprise Linkerd stable releases. Exact revenue and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Simplicity-led OSS adoption wins teams overwhelmed by `istio`, converting regulated production fleets into Buoyant stable subscriptions. |
| **Ecosystem, Partnerships & Moats** | First-mover Rust `linkerd2-proxy` moat, published `audits/`, CNCF graduated brand, and `linkerd check` DX. |
| **Retention, Expansion & Risks** | Strong loyalty among lean ops teams; upstream stable-build removal created friction benefiting `istio` Ambient and `cilium`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `linkerd check` and chart review as optional `Apache-2.0` `Interop` without embedding control-plane crates in Sharbh core.
* **Zero-lock-in land-and-expand path:** Share the Rust `rustls` memory-safety philosophy natively in `srxd` while validating Linkerd manifests offline inside `srx-sandbox`.
* **Boundary messaging:** Flag `edge-*` release pinning, restrict `linkerd viz tap` exposure, and human-gate live mesh changes (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Linkerd Effective Today

* Proves Rust service-mesh proxies outperform heavier C++ sidecars (`11,595` stars, `Apache-2.0`, `linkerd2-proxy v2.380.0`) with automatic `mTLS`, public `audits/`, and minimal `Go` ops.

### How Sharbh Outperforms or Uses It

* **Shared Rust memory-safety posture:** Runs Sharbh's own transport directly on pure-Rust `rustls`/`quinn` inside `srxd`.
* **Read-only offline checks:** Validates Linkerd charts and health diagnostics inside `srx-sandbox` without cluster write creds.
* **Strict SemVer stability:** Publishes SSH-signed SemVer releases (`VERSION`) instead of relying solely on weekly `edge-*` snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit

* Splitting free OSS builds onto weekly `edge-*` tags while gating stable LTS releases externally.
* Exposing sensitive request headers via broad live `tap` permissions.
* Bundling Go Kubernetes control-plane dependencies inside Sharbh's pure-Rust workspace.

---

## Primary Sources

* [linkerd/linkerd2 Repository (Apache-2.0)](https://github.com/linkerd/linkerd2)
* [Linkerd Official Website](https://linkerd.io)
* [Linkerd `edge-26.12.4` Release Notes](https://github.com/linkerd/linkerd2/releases/tag/edge-26.12.4)
* [Linkerd Security Audits](https://github.com/linkerd/linkerd2/tree/main/audits)

---

## Cross-References

* [Istio Dossier](../istio/README.md)
* [Envoy Dossier](../envoy/README.md)
* [Cilium Dossier](../cilium/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
