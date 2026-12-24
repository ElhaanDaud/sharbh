# Envoy Gateway

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [envoyproxy/gateway](https://github.com/envoyproxy/gateway) *(`gateway.envoyproxy.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5` on `main`, `go 1.27.4` on `v1.10.1`) control plane managing Envoy Proxy via Kubernetes Gateway API (`.agents/`, `.github/`, `api/`, `charts/`, `cmd/`, `examples/`, `internal/`, `pkg/`, `proto/`, `release-notes/`, `site/`, `test/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Envoy Gateway** (`envoyproxy/gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `envoyproxy/gateway` | SPDX `Apache-2.0` | release `v1.10.1` | stars `3,230` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `envoy-gateway` controller/server binary (`cmd/`) and `egctl` helper CLI for translation and diagnostics. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes Gateway API controller. |
| **IDE** | Partial | Repository tracks `.agents/` contributor metadata; no official IDE plugin. |
| **Web** | None | No built-in admin web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Maintenance branch:** Upstream maintains `v1.9.5` (`2026-12-10`) alongside `v1.10.1` (`2026-12-10`).
* **Release-branch OSV gating (`v1.10.1`):** PR `#10640` runs full OSV vulnerability scans on release branch pull requests.
* **Hardened base image (`v1.10.1`):** Updates `distroless/base-nossl` digest (`#10647`) and bumps Go to `1.27.4` (`#10596`).
* **Multi-advisory December `2026` wave:** Seven advisories published `2026-12-16` target cert validation, DFP loopback RBAC, rate limiting, `TokenReview`, `ReferenceGrant`, and xDS panics.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes Gateway API control plane (`internal/`, `pkg/`):** Translates `GatewayClass`, `Gateway`, `HTTPRoute`, and extension policies into Envoy xDS configs.
* **Envoy xDS translation stack (`go.mod`):** Uses `envoyproxy/go-control-plane` (`v0.15.0`) and `envoyproxy/go-control-plane/envoy` (`v1.40.1`).
* **Policy extensions (`api/`):** Adds `SecurityPolicy`, `BackendTrafficPolicy`, and `ClientTrafficPolicy` alongside `cel.dev/expr` (`v0.27.0`).
* **Integrated rate limiting (`envoyproxy/ratelimit`):** Couples an external gRPC rate-limit service directly into Envoy filter chains.
* **Standalone and K8s modes:** Runs either inside Kubernetes clusters or as a standalone Envoy management plane.
* **Certificate host mismatch flaw (`GHSA-hj9h-c8g8-hvq5`):** High-severity `2026-12-16` advisory reports improper certificate hostname validation.
* **DFP loopback RBAC bypasses (`GHSA-4mhq-wpmx-f3h2`, `GHSA-2v8f-fr4q-h3h5`):** Two High advisories bypass dynamic-forward-proxy loopback RBAC via case/trailing-dot or duplicated host-rewrite headers.
* **Cross-tenant TCP listener DoS (`GHSA-gh7q-fc5g-jqj5`):** High-severity `2026-09-03` flaw lets `SecurityPolicy` targeting an unprogrammed TCP listener stall the control plane.
* **Rate-limit and `TokenReview` flaws (`GHSA-96cx-jxxx-xq9c`, `GHSA-498c-phfc-22mm`):** Medium advisories leave gRPC `ShouldRateLimit` unauthenticated and omit namespace checks in `TokenReview`.
* **`ReferenceGrant` and xDS panic flaws (`GHSA-w8pq-w3vf-3w7r`, `GHSA-f6cj-6hq3-w6jp`):** Medium advisories let telemetry sinks bypass `ReferenceGrant` and crash xDS on all-zero-weight external `backendRefs`.
* **Why Sharbh uses it as Interop:** Sharbh validates Gateway API and Envoy Gateway CRDs read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping Go xDS controllers outside the pure-Rust ADE.

```mermaid
flowchart LR
    GW["Gateway / HTTPRoute / SecurityPolicy CRDs"] --> EG["Envoy Gateway v1.10.1 (Apache-2.0)"]
    EG --> xDS["Envoy Proxy xDS Data Plane"]
    GW --> Srx["Sharbh srx-verify CRD and ReferenceGrant Check"]
```

---

## Release Notes and Feature Evolution

* **`v1.10.1` (`2026-12-10`, pushed `2026-12-24`, `3,230` stars, `1,039` forks, `Apache-2.0`):** Bumped Go to `1.27.4` (`#10596`), refreshed `distroless/base-nossl` (`#10647`), updated `cel.dev/expr` (`#10581`), and added full OSV scanning on release branch PRs (`#10640`).
* **Maintenance line:** `v1.9.5` (`2026-12-10`) tracks the previous minor branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/envoyproxy/gateway`, `go 1.27.5` (`main`), `go-control-plane v0.15.0`, `cel.dev/expr v0.27.0`, `ratelimit`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.github/`, `api/`, `charts/`, `cmd/`, `examples/`, `internal/`, `pkg/`, `proto/`, `release-notes/`, `site/`, `test/`, `tools/`.
* **Configuration surface:** Helm chart (`charts/`), `EnvoyProxy`, `Gateway`, `HTTPRoute`, `SecurityPolicy`, `BackendTrafficPolicy`, and `ReferenceGrant` CRDs.
* **Keybindings:** None (controller and `egctl` CLI).

---

## Developer Workflow Analysis

1. **Track December `2026` security patches:** Audit deployed versions carefully against the `2026-12-16` advisory batch before enabling DFP or rate limiting.
2. **Validate `ReferenceGrant` boundaries:** Audit cross-namespace telemetry sink `backendRefs` inside `srx-verify` (`GHSA-w8pq-w3vf-3w7r`).
3. **Require client certs on rate-limit gRPC:** Protect `ShouldRateLimit` endpoints via mTLS and network policy (`GHSA-96cx-jxxx-xq9c`).
4. **Lint backend weights and TCP listeners:** Catch zero-weight external `backendRefs` (`GHSA-f6cj-6hq3-w6jp`) and unprogrammed listeners (`GHSA-gh7q-fc5g-jqj5`) in PR checks (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,230` stars and `1,039` forks on `envoyproxy/gateway` (`Apache-2.0`), release `v1.10.1`.
* **xDS convergence latency and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-hj9h-c8g8-hvq5` (High, `2026-12-16`):** Improper validation of TLS certificate with host mismatch.
* **`GHSA-4mhq-wpmx-f3h2` (High, `2026-12-16`):** DFP loopback RBAC bypass via case variation or trailing dot in hostname.
* **`GHSA-2v8f-fr4q-h3h5` (High, `2026-12-16`):** DFP loopback RBAC bypass via duplicated host-rewrite header.
* **`GHSA-gh7q-fc5g-jqj5` (High, `2026-09-03`):** `SecurityPolicy` targeting unprogrammed TCP listener enables cross-tenant control-plane DoS.
* **`GHSA-96cx-jxxx-xq9c` (Medium, `2026-12-16`):** Rate-limit gRPC server omits client certificates for `ShouldRateLimit`.
* **`GHSA-498c-phfc-22mm` (Medium, `2026-12-16`):** `TokenReview` omits namespace validation.
* **`GHSA-w8pq-w3vf-3w7r` (Medium, `2026-12-16`):** Telemetry sink `backendRefs` bypass `ReferenceGrant`.
* **`GHSA-f6cj-6hq3-w6jp` (Medium, `2026-12-16`):** All-zero-weight external service `backendRefs` panic xDS translation.
* **User pain points:** Rapidly evolving Gateway API CRDs, dense December `2026` security advisory cluster, and complex Envoy filter debugging.

---

## Architectural Trade-offs and Limitations

* **Clean Gateway API ergonomics vs. Envoy/xDS complexity:** Envoy Gateway hides raw Envoy YAML behind standard Kubernetes CRDs, yet inherits subtle xDS translation, hostname-normalization, and cross-namespace RBAC edge cases.
* **External control plane:** Sharbh never embeds xDS translation controllers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official CNCF/EnvoyProxy `Apache-2.0` Gateway API controller (`3,230` stars, `1,039` forks) with `distroless` images and OSV PR scans. | Seven `2026-12-16` advisories (plus `2026-09-03` High DoS) expose subtle hostname, `ReferenceGrant`, and xDS edge cases. |
| Supports both Kubernetes and standalone modes with CEL-backed policy CRDs. | Smaller star base than [Kong](../kong/README.md) or [Traefik](../traefik/README.md) and steep xDS troubleshooting curve. |

| Opportunities | Threats |
| :--- | :--- |
| Clean Kubernetes Gateway API standard target for Sharbh CRD verification in `srx-verify`. | [Kong](../kong/README.md) (`Apache-2.0`) and [Apache APISIX](../apisix/README.md) (`Apache-2.0`) offer richer turnkey API-gateway plugins. |
| Automated release-branch OSV scans (`#10640`) strengthen dependency hygiene. | Service meshes like Cilium/Istio bundle native Gateway API support directly. |

* **Strategic takeaway:** Model Envoy Gateway strictly as external `Apache-2.0` `Interop` ingress infrastructure with read-only CRD validation in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Envoy Gateway (`v1.10.1`) | Kong (`3.9.5`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` (OSS core) | Clean-room `Apache-2.0` core |
| Focus | Gateway API Envoy control plane | OpenResty API/AI gateway | Read-only CRD/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS (Ent. tiers separate) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with mirrored images | Supported (DB-less) | Fail-closed local-first default |
| Extensibility | Gateway API + ExtProc + CEL | Lua / Go / WASM plugins | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; engineering effort centers on Gateway API upgrades and multi-tenant policy audits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes platform engineer:** Wants vendor-neutral Gateway API routing backed by Envoy without hand-authoring xDS.
* **Security architect:** Wants declarative `SecurityPolicy` guardrails with verified `ReferenceGrant` isolation.
* **SRE:** Wants `distroless` controller images and OSV-scanned release branches (`#10640`).
* **Switching costs:** Low for core `HTTPRoute` resources; moderate for Envoy-specific `SecurityPolicy` and `BackendTrafficPolicy` extensions.

---

## STRIDE Threat Model

| Category | Risk in Envoy Gateway (`v1.10.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Cert host mismatch (`GHSA-hj9h-c8g8-hvq5`) | Verify TLS host checks and track patched builds |
| **Tampering** | DFP loopback RBAC bypass (`GHSA-4mhq-wpmx-f3h2`, `GHSA-2v8f-fr4q-h3h5`) | Normalize hostnames; disable unused DFP |
| **Repudiation** | Unaudited `SecurityPolicy` changes | Gate Gateway API YAML via Git PRs |
| **Information Disclosure** | Telemetry sink bypasses `ReferenceGrant` (`GHSA-w8pq-w3vf-3w7r`) | Audit cross-namespace `backendRefs` in `srx-verify` |
| **Denial of Service** | Unprogrammed TCP DoS / zero-weight xDS panic | Lint listeners and backend weights pre-apply |
| **Elevation of Privilege** | `TokenReview` omits NS check / unauth rate limit | Require mTLS on gRPC rate limit + patched builds |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| DFP loopback RBAC bypass | High | Medium | Internal SSRF/RBAC breach | Advisory + host-header test | Upgrade; restrict DFP backends |
| Cert host mismatch (`GHSA-hj9h-c8g8-hvq5`) | High | Low | TLS MITM exposure | TLS audit | Apply patched release |
| Cross-tenant TCP DoS (`GHSA-gh7q-fc5g-jqj5`) | High | Low | Control-plane outage | Listener policy lint | Reject unprogrammed refs |
| Zero-weight `backendRefs` panic | Medium | Medium | xDS translation crash | Pre-apply CRD check | Set positive weights or remove |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams migrating off legacy `Ingress` controllers to standard Gateway API with Envoy. |
| **Positioning & Messaging** | Markets "Manages Envoy Proxy as a Standalone or Kubernetes-based Application Gateway" (`gateway.envoyproxy.io`, `v1.10.1`). |
| **Distribution & Acquisition Channels** | Distributed via `envoyproxy/gateway` (`3,230` stars), CNCF/EnvoyProxy channels, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Standard-driven pull: teams adopt Envoy Gateway as the canonical reference controller for Kubernetes Gateway API. |
| **Ecosystem, Partnerships & Moats** | Official EnvoyProxy governance, `go-control-plane` lineage, and `1,039` community forks. |
| **Retention, Expansion & Risks** | Standard `HTTPRoute` portability keeps switching cost low; competes with Kong, APISIX, and Cilium Gateway API. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Audit Gateway API and Envoy Gateway CRDs read-only inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let Sharbh check multi-tenant `ReferenceGrant` and weight invariants without bundling xDS code.
* **Boundary messaging:** Flag the December `2026` advisory wave, require mTLS on rate-limit gRPC, and keep Go controllers outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Envoy Gateway Effective Today

* Offers the official CNCF/EnvoyProxy `Apache-2.0` Gateway API controller (`v1.10.1`, `3,230` stars) with `distroless` builds and OSV PR scanning (`#10640`).

### 2. How Sharbh Outperforms or Uses It

* **Pre-apply CRD hygiene:** `srx-verify` and `srx-policy` flag missing `ReferenceGrant` links, zero-weight `backendRefs`, and unprogrammed TCP listeners (`srxd`, `ADR-0008`).
* **Advisory awareness:** Surfaces the `2026-12-16` hostname, `TokenReview`, and rate-limit mTLS fixes during review.
* **Zero xDS bloat:** Keeps Go control-plane controllers and Envoy proxies outside Sharbh's Rust runtime.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing to canonicalize hostnames (case, trailing dot, duplicate headers) before RBAC evaluation (`GHSA-4mhq-wpmx-f3h2`, `GHSA-2v8f-fr4q-h3h5`).
* Allowing telemetry sink `backendRefs` to skip `ReferenceGrant` validation (`GHSA-w8pq-w3vf-3w7r`).
* Panicking translation pipelines on all-zero-weight external references (`GHSA-f6cj-6hq3-w6jp`).

---

## Primary Sources

* [envoyproxy/gateway Repository (Apache-2.0)](https://github.com/envoyproxy/gateway)
* [Envoy Gateway Official Website](https://gateway.envoyproxy.io)
* [Envoy Gateway `v1.10.1` Release Notes](https://github.com/envoyproxy/gateway/releases/tag/v1.10.1)
* [GHSA-hj9h-c8g8-hvq5 (Cert Host Mismatch)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-hj9h-c8g8-hvq5)
* [GHSA-4mhq-wpmx-f3h2 (DFP Loopback Case/Dot Bypass)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-4mhq-wpmx-f3h2)
* [GHSA-2v8f-fr4q-h3h5 (DFP Loopback Duplicate Header)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-2v8f-fr4q-h3h5)
* [GHSA-gh7q-fc5g-jqj5 (Unprogrammed TCP Listener DoS)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-gh7q-fc5g-jqj5)
* [GHSA-96cx-jxxx-xq9c (Unauth `ShouldRateLimit` gRPC)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-96cx-jxxx-xq9c)
* [GHSA-498c-phfc-22mm (`TokenReview` Missing Namespace)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-498c-phfc-22mm)
* [GHSA-w8pq-w3vf-3w7r (Telemetry `ReferenceGrant` Bypass)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-w8pq-w3vf-3w7r)
* [GHSA-f6cj-6hq3-w6jp (Zero-Weight `backendRefs` Panic)](https://github.com/envoyproxy/gateway/security/advisories/GHSA-f6cj-6hq3-w6jp)

---

## Cross-References

* [Envoy Dossier](../envoy/README.md)
* [Kong Dossier](../kong/README.md)
* [Apache APISIX Dossier](../apisix/README.md)
* [Traefik Dossier](../traefik/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
