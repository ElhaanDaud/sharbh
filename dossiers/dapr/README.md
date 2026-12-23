# Dapr

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [dapr/dapr](https://github.com/dapr/dapr) *(`dapr.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) CNCF-graduated distributed application and agentic AI runtime (`charts/`, `cmd/`, `dapr/`, `pkg/`, `swagger/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dapr** (`dapr/dapr`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dapr/dapr` | SPDX `Apache-2.0` | release `v1.19.3` | stars `26,263` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Companion `dapr` CLI lives in a separate repo; this repo holds runtime daemons (`daprd`, `operator`, `sentry`, `placement`, `scheduler`). |
| **TUI** | None | No built-in TUI. |
| **Desktop GUI** | None | Headless sidecar and Kubernetes control-plane runtime. |
| **IDE** | None | SDK/HTTP/gRPC API integration externally. |
| **Web** | Partial | Companion Dapr Dashboard lives in a separate repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agentic AI positioning (`dapr.io`):** Upstream repository description explicitly positions Dapr for both microservices architecture and agentic AI workflows.
* **Anthropic component fix (`v1.19.3`):** Release `v1.19.3` fixed the Anthropic conversation component rejecting assistant turns that only call tools.
* **Three active patch trains (`2026-12-02`):** Shipped synchronized security updates `v1.19.3`, `v1.18.12`, and `v1.17.21` on the same day.
* **No Go sidecars in Sharbh:** Sharbh keeps agent runtime, orchestration, and IPC pure Rust inside `srxd` and `srx-agent` (`ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Sidecar building-block runtime (`cmd/`, `pkg/`):** Exposes uniform HTTP and gRPC APIs (`connectrpc.com/connect v1.19.1`) for state, pub/sub, workflows, actors, secrets, and service invocation.
* **Control-plane services (`dapr/`, `charts/`):** Splits cluster coordination across `operator`, `sentry` (mTLS CA), `placement` (actors), and `scheduler` daemons.
* **Conversation and agentic AI components (`v1.19.3`):** Wraps LLM providers (including Anthropic tool-calling turns fixed in `v1.19.3`) behind Dapr component abstractions.
* **Sentry JWKS identity fix (`v1.19.3`):** Patched a security flaw where Sentry's JWKS validator issued certificates for identities absent from the signed token.
* **Cross-namespace actor/workflow fix (`v1.19.3`):** Blocked invoking actors and workflows from another namespace through the internal actor API.
* **Sidecar route-escape fix (`v1.19.3`):** Prevented one sidecar from making another app's sidecar call app routes outside the actor callback path.
* **gRPC proxy internal-API fix (`v1.19.3`):** Stopped an application from sending Dapr internal API calls through its own sidecar's gRPC proxy.
* **Canonical gRPC ACL fix (`v1.19.3`):** Closed access-control policy bypasses using non-canonical gRPC method names.
* **Operator secret disclosure (`GHSA-99h8-29cw-6j59`):** High-severity `2026-10-22` advisory reports the Dapr Operator disclosing resources and secrets scoped to other apps.
* **Service Invocation traversal (`CVE-2026-41491`):** High-severity `GHSA-85gx-3qv6-4463` (`2026-04-16`) reports path-traversal ACL bypass in Service Invocation.
* **Why Sharbh uses it as Interop:** Sharbh runs local agent orchestration natively in pure Rust (`srxd`, `srx-agent`, `srx-policy`, `srx-sandbox`, `ADR-0008`), treating external `Dapr` (`Apache-2.0`) strictly as optional cluster/microservice `Interop` requiring `v1.19.3+`.

```mermaid
flowchart LR
    App["Microservice or Cluster Agent Pod"] --> Side["Dapr Sidecar v1.19.3 (Apache-2.0)"]
    Side --> Ctrl["operator / sentry / placement / scheduler"]
    Sharbh["Sharbh srx-agent + srx-policy (Pure Rust)"] -.->|"Optional External Interop (Require v1.19.3+)"| Side
```

---

## Release Notes and Feature Evolution

* **`v1.19.3` (`2026-12-02`, pushed `2026-12-23`, `26,263` stars, `2,201` forks, `Apache-2.0`):** Fixed Redis pub/sub connection leak on subscription restart; fixed Anthropic conversation component rejecting tool-only assistant turns; patched five security flaws (Sentry JWKS cert issuance, cross-namespace actor/workflow invocation, sidecar route escape, gRPC proxy internal-API access, and non-canonical gRPC ACL bypass).
* **`v1.18.12` and `v1.17.21` (`2026-12-02`):** Synchronized security backports across prior minor branches.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/dapr/dapr`, `go 1.27.5`, `connectrpc.com/connect v1.19.1`, `argo-rollouts v1.4.1`, `pii-scrubber`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.build-tools/`, `charts/`, `cmd/`, `dapr/`, `docker/`, `docs/`, `grafana/`, `img/`, `pkg/`, `swagger/`, `tests/`, `tools/`, `utils/`.
* **Configuration surface:** Kubernetes CRDs (`Component`, `Configuration`, `Resiliency`, `Subscription`) plus sidecar mTLS and ACL policy specs.
* **Keybindings:** None (daemon/API runtime).

---

## Developer Workflow Analysis

1. **Keep local agent runtime pure Rust:** Run Sharbh multi-agent loops directly inside `srxd` and `srx-agent` without spawning per-app `daprd` sidecars.
2. **Audit Dapr apps at `v1.19.3+`:** Verify cluster targets run patched branches (`v1.19.3`, `v1.18.12`, `v1.17.21`) before connecting external services.
3. **Review canonical ACL and route rules:** Inspect gRPC and HTTP Service Invocation ACL policies (`CVE-2026-41491`) and app-scoped secret bindings (`GHSA-99h8-29cw-6j59`).
4. **Never expose sidecar internal ports:** Keep Dapr gRPC/HTTP internal APIs isolated from untrusted prompt-driven tool calls.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,263` stars and `2,201` forks on `dapr/dapr` (`Apache-2.0`), release `v1.19.3`.
* **Sidecar RSS, gRPC hop latency, and pub/sub throughput:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`v1.19.3` multi-vulnerability patch (`2026-12-02`):** Fixed Sentry JWKS identity forgery, cross-namespace actor/workflow invocation, sidecar callback-path escape, gRPC proxy internal-API access, and non-canonical gRPC ACL bypass.
* **`GHSA-99h8-29cw-6j59` (High, `2026-10-22`):** Operator discloses resources and secrets scoped to other apps.
* **`GHSA-85gx-3qv6-4463` / `CVE-2026-41491` (High, `2026-04-16`):** Service Invocation path-traversal ACL bypass.
* **Historical token advisories:** `GHSA-284c-x8m7-9w5h` / `CVE-2024-35223` (API token CVE) and `GHSA-59m6-82qm-vqgj` / `CVE-2023-37918` (HTTP API token auth bypass).
* **User pain points:** Per-pod Go sidecar memory/upgrade overhead; frequent subtle ACL/canonicalization security bugs across HTTP/gRPC/actor paths; complex four-daemon control plane (`operator`, `sentry`, `placement`, `scheduler`).

---

## Architectural Trade-offs and Limitations

* **Polyglot sidecar abstraction vs. attack surface:** Putting state, pub/sub, LLM APIs, and actors behind one sidecar simplifies multi-language microservices, yet concentrates ACL, proxy, and cross-namespace authorization risks across `v1.19.3` and `CVE-2026-41491`.
* **Kubernetes control plane vs. single-daemon ADE:** Four separate Go daemons plus per-app sidecars exceed workstation budgets compared to pure-Rust `srxd` + `srx-agent`.
* **External service boundary:** Sharbh leaves Dapr strictly external `Apache-2.0` `Interop` for teams already deploying Dapr in production.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated portable runtime (`26,263` stars, `2,201` forks, `Apache-2.0`) spanning microservices and agentic AI workflows. | Repeated high-severity ACL, canonicalization, JWKS, and secret-disclosure bugs across `2026` (`v1.19.3`, `GHSA-99h8-29cw-6j59`, `CVE-2026-41491`). |
| Strong multi-branch security maintenance (`v1.19.3`, `v1.18.12`, `v1.17.21`) and polyglot HTTP/gRPC APIs. | Four control-plane daemons plus per-pod Go sidecar overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Optional `Interop` bridge for enterprises deploying Dapr-backed backend agent services. | Native language SDKs and lightweight in-process Rust runtimes (`srx-agent`) avoid sidecar latency and ACL complexity. |
| Canonical request verification lessons harden `srx-policy` (`Cedar`) across IPC boundaries. | Service meshes (`Istio`, `Linkerd`, `Cilium`) overlap with Dapr mTLS/invocation features. |

* **Strategic takeaway:** Keep Dapr strictly external `Apache-2.0` `Interop` requiring `v1.19.3+`, and enforce canonical, non-bypassable ACL checks inside `srx-policy` (`srxd`).

---

## Competitive Positioning and TCO

| Dimension | Dapr (`v1.19.3`) | Sharbh `srx-agent` (Pure Rust) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime model | Go sidecars + 4 control-plane daemons | In-process pure Rust (`srxd`) |
| Pricing / cost | `$0` OSS (+ cluster compute) | `$0` core |
| Idle RAM / footprint | `Unmeasured` (per-app sidecars) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted possible | Fail-closed local-first default |
| Extensibility | YAML components (`Component`, `Resiliency`) | Typed Rust traits + `WASI` + `Cedar` |

* **Operational TCO:** Pays off for large polyglot microservice fleets standardizing on one CNCF sidecar; unnecessary overhead for local ADE agent orchestration.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Microservices / platform architect:** Wants portable pub/sub, state, actor, and workflow APIs across languages and clouds.
* **Security engineer:** Wants canonical gRPC/HTTP ACL enforcement, strict namespace actor isolation, and patched `v1.19.3+` Sentry JWKS validation.
* **ADE / agent developer:** Wants fast local tool calling and workflow state without managing four Go cluster daemons.
* **Switching costs:** High for polyglot production fleets deeply tied to Dapr state/pubsub/actor APIs; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Dapr (`v1.19.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Sentry JWKS issues wrong-identity cert (`v1.19.3`) | Require `v1.19.3+`; pure-Rust signing in `srxd` |
| **Tampering** | Path-traversal / non-canonical gRPC ACL bypass (`CVE-2026-41491`) | Canonicalize routes before `srx-policy` (`Cedar`) |
| **Repudiation** | Cross-namespace actor calls evade logs | Append-only local receipts in `srxd` |
| **Information Disclosure** | Operator leaks other app secrets (`GHSA-99h8-29cw-6j59`) | Scope secret access strictly per session |
| **Denial of Service** | Redis pub/sub connection leak on restart (`v1.19.3`) | Enforce bounded connection pools |
| **Elevation of Privilege** | App sends internal API calls via gRPC proxy (`v1.19.3`) | Isolate internal control plane from app traffic |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Sentry JWKS cert forgery (`v1.19.3` fix) | Critical | Low | Cluster mTLS identity | Version probe | Upgrade to `v1.19.3+`; rotate certs |
| Operator cross-app secret leak (`GHSA-99h8-29cw-6j59`) | High | Medium | Multi-tenant secret leak | RBAC + version audit | Patch + rotate exposed secrets |
| Service Invocation ACL bypass (`CVE-2026-41491`) | High | Medium | Unauthorized RPC call | Route audit | Upgrade + canonicalize paths |
| Cross-NS actor/workflow invoke (`v1.19.3` fix) | High | Low | Tenant state corruption | Policy check | Upgrade to `v1.19.3+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise polyglot microservice teams, Azure/cloud-native shops, and backend teams building durable agentic workflows on Kubernetes. |
| **Positioning & Messaging** | Markets the CNCF-graduated portable runtime for microservices and agentic AI (`dapr.io`, `v1.19.3`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `dapr/dapr` (`26,263` stars), Helm charts, `dapr` CLI, and managed cloud offerings (for example Azure Container Apps). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial vendor support/SaaS revenues (such as Diagrid) are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer sidecar adoption expanding into enterprise Kubernetes workflow resiliency and AI-agent orchestration. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated status, `26,263`-star community, broad component catalog, and polyglot SDKs. |
| **Retention, Expansion & Risks** | Deep runtime API lock-in inside application code; `2026` ACL/JWKS advisories drive security scrutiny and upgrade urgency. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Dapr strictly as external `Apache-2.0` cluster/microservice `Interop` requiring `v1.19.3+` — zero Go sidecars inside Sharbh.
* **Zero-lock-in land-and-expand path:** Run fast local multi-agent orchestration inside pure-Rust `srxd` and `srx-agent` without deploying `operator`/`sentry`/`placement`/`scheduler`.
* **Boundary messaging:** Enforce canonical route/ACL checks in `srx-policy` (`Cedar`), isolate internal APIs completely from app proxies, and audit Dapr versions (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Dapr Effective Today

* Provides CNCF-graduated portable APIs (`26,263` stars, `Apache-2.0`, `v1.19.3`) for workflows, actors, pub/sub, state, and tool-calling LLM components across languages.

### 2. How Sharbh Outperforms or Uses It

* **Zero sidecar overhead locally:** Runs multi-agent orchestration and IPC inside pure-Rust `srxd` and `srx-agent` within `<= 180 MiB` PSS.
* **Canonical policy enforcement:** Learns directly from `CVE-2026-41491` and `v1.19.3` by canonicalizing paths and separating internal IPC inside `srx-policy` (`ADR-0008`).
* **Version-gated `Interop`:** Audits external Dapr manifests inside `srx-sandbox`, flagging pre-`v1.19.3` targets and cross-app secret scopes.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing application proxies to reach internal control-plane APIs (`v1.19.3`).
* Evaluating ACL policies on non-canonical gRPC or HTTP path strings (`CVE-2026-41491`).
* Requiring four cluster control-plane daemons plus per-app sidecars for local agent workflows.

---

## Primary Sources

* [dapr/dapr Repository (Apache-2.0)](https://github.com/dapr/dapr)
* [Dapr Official Website](https://dapr.io)
* [Dapr `v1.19.3` Release Notes](https://github.com/dapr/dapr/releases/tag/v1.19.3)
* [GHSA-99h8-29cw-6j59 (Operator Secret Disclosure)](https://github.com/dapr/dapr/security/advisories/GHSA-99h8-29cw-6j59)
* [GHSA-85gx-3qv6-4463 / CVE-2026-41491 (Service Invocation ACL Bypass)](https://github.com/dapr/dapr/security/advisories/GHSA-85gx-3qv6-4463)

---

## Cross-References

* [Linkerd Dossier](../linkerd2/README.md)
* [Istio Dossier](../istio/README.md)
* [Argo Workflows Dossier](../argo-workflows/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
