# kgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kgateway-dev/kgateway](https://github.com/kgateway-dev/kgateway)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Go Kubernetes Gateway API control plane managing Envoy (C++) L4/L7 data plane and embedded Rust `agentgateway` v2.1+ AI data plane
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kgateway-dev/kgateway` | SPDX `Apache-2.0` | release `v2.5.3` | stars `5,782` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Managed via `kubectl`, `helm`, and Gateway API manifests rather than a standalone developer IDE CLI. |
| **TUI** | None | No TUI interface. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No IDE extension; YAML/CRD schema editing uses standard Kubernetes tooling. |
| **Web** | Partial | External observability dashboards (`Prometheus`, `Grafana`, `OTel`); no bundled IDE web workspace. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **GatewayClass selection:** Distinct `GatewayClass` objects route standard L7 traffic to Envoy pods and AI/MCP/A2A traffic to `agentgateway` pods.
* **Policy attachment CRDs:** `AgentgatewayPolicy` and `AgentgatewayBackend` attach LLM keys, rate limits, RBAC, and MCP federation rules declaratively per route.
* **Header deduplication contract:** Propagating `srx.policy_applied=true` signals cluster proxies that `srxd`'s local `AgentPolicyGate` already applied PII masking and token accounting.
* **TLS and mTLS edge:** Terminates `SPIFFE` or cert-manager mTLS between `srx-cluster` workers and external LLM/MCP endpoints.

---

## Core Concepts & Technical Mechanisms

`kgateway` (`v2.5.3`, `CNCF` Sandbox, `Apache-2.0`, evolved from Solo.io's `Gloo Gateway` lineage) implements the `Kubernetes Gateway API` alongside an AI-native data plane embedding `Rust` `agentgateway` v2.1+.

* **Dual data-plane split:** Uses `Envoy` (`C++`) for traditional `HTTP`/`gRPC` ingress and east-west traffic while delegating stateful streaming AI traffic to `Rust` `agentgateway`.
* **Native `MCP` federation:** Authenticates, routes, filters, and federates stateful bidirectional `MCP` streams across cluster namespaces.
* **Native `A2A` protocol routing:** Governs policy-checked Agent-to-Agent (`A2A`) communications between cluster agents across trust boundaries.
* **`Gateway API` `CRD` surface:** Reuses standard `GatewayClass`, `Gateway`, and `HTTPRoute` resources paired with `AgentgatewayPolicy` and `AgentgatewayBackend`.
* **Centralized `LLM` egress control:** Enforces provider credentials, failover, spend caps, rate limits, `PII` masking, and audit telemetry at the cluster edge.
* **Single-hop marking (`srx.policy_applied=true`):** Prevents double `PII` masking and double `OTel` token counting between local `srxd` and cluster proxies.
* **`SPIFFE` / `cert-manager` `mTLS`:** Terminates encrypted identity-verified tunnels between `srx-cluster` workers and external endpoints.
* **`Helm` / `kubectl` operations:** Declarative cluster lifecycle outside solo developer laptops.
* **Observability exports:** Publishes metrics and traces to `Prometheus`, `Grafana`, and `OpenTelemetry` (`OTel`).
* **Cluster-only posture:** Runs strictly inside `Kubernetes` clusters — never embedded inside Sharbh's `MIT` pure-Rust binary graph.

```mermaid
flowchart LR
  Local["srxd Local AgentPolicyGate (rmcp + Cedar)"] --> Header["srx.policy_applied=true Header"]
  Header --> Edge["kgateway Control Plane (Gateway API CRDs)"]
  Edge --> Envoy["Envoy Proxy (HTTP / gRPC Ingress)"]
  Edge --> AGW["Embedded agentgateway (Rust / MCP / A2A / LLM)"]
  AGW --> Ext["External LLM Providers and Remote MCP Fleet"]
```

---

## Release Notes and Feature Evolution

* **`Gloo Gateway` -> `kgateway` (`CNCF` Sandbox):** Transitioned into `CNCF` Sandbox governance under `Apache-2.0`, embedding `Rust` `agentgateway` v2.1+.
* **`v2.5.3` (`5,781` stars, pushed `2026-12-18`):** Active release combining `Envoy` `Gateway API` management with `AgentgatewayPolicy` / `AgentgatewayBackend` AI routing.
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional cluster-edge **`Interop`** target for `srx-cluster` burst workers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / CRD / Header | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `GatewayClass` | K8s CRD | Routes L7 to `Envoy`, AI to `agentgateway` | Cluster ingress split |
| `AgentgatewayPolicy` | K8s CRD | Keys, rate limits, `RBAC`, `MCP` rules | Align with local `Cedar` |
| `AgentgatewayBackend` | K8s CRD | Declares `LLM`/`MCP`/`A2A` targets | Remote `Interop` endpoints |
| `srx.policy_applied=true` | Header | Deduplicates masking & token metrics | Emitted by `AgentPolicyGate` |
| `SPIFFE` / `cert-manager` | mTLS | Secures worker-to-gateway hops | Authenticated `srx-cluster` |

---

## Developer Workflow Analysis

1. **Solo laptop bypass:** Developer laptops skip `Kubernetes` and `Envoy` completely, running `srxd`'s built-in credential-injecting egress proxy offline.
2. **Cluster burst opt-in:** `srx-cluster` workers route external `LLM`/`MCP`/`A2A` calls through operator-managed `kgateway` (`GatewayClass` -> `agentgateway`).
3. **Send single-hop header:** `srxd` injects `srx.policy_applied=true` so `PII` masking and `OTel` token accounting run once.
4. **Preserve `Cedar` semantics:** Authorization stays anchored in `Z3`-analyzable `Cedar` policies inside `AgentPolicyGate`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `5,781` GitHub stars, release `v2.5.3`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`kgateway-dev/kgateway`).
* **Maturity tier:** `CNCF` Sandbox project combining `Envoy` `Gateway API` management with the `Rust` `agentgateway` data plane.
* **Operational footprint:** Requires `Kubernetes`, `Envoy`, and controller pods; far exceeds solo-laptop `<50 MB` idle RSS targets (`Unmeasured` cluster-edge latency inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Heavy cluster dependency (pain point):** Requires `Kubernetes`, `Gateway API` `CRDs`, and `Envoy` pods, making it unsuitable for solo offline development.
* **Double-masking hazard (pain point):** Stacking `AgentPolicyGate` (`rmcp` + `Cedar`) in front of uncoordinated `kgateway`/`agentgateway` policies double-wraps `PII` placeholders and doubles `OTel` token counts.
* **`Envoy` streaming limits:** Traditional `Envoy` filters struggle with stateful bidirectional `MCP`/`A2A` framing, requiring two distinct data planes (`Envoy` plus `agentgateway`).
* **`CRD` version sprawl:** Tracking rapid `Gateway API`, `kgateway`, and `AgentgatewayPolicy` schema updates raises cluster upgrade burden.
* **Central secret concentration:** Storing all team `LLM` provider keys in one cluster edge expands blast radius if gateway `RBAC` or secrets stores are misconfigured.
* **CVEs and advisories:** Inherits `Envoy`/`Go` controller patch cadence; cluster operators track upstream advisories separately from Sharbh.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Extends standard `K8s Gateway API` to `LLM`/`MCP`/`A2A` (`5,781` stars, `v2.5.3`, `Apache-2.0`, `CNCF` Sandbox); embeds zero-GC `agentgateway`. |
| **Weaknesses** | Requires `Kubernetes` + `Envoy` + two data planes; `CRD` version sprawl; double-masking hazard if uncoordinated; central key concentration. |
| **Opportunities** | Integrating `srx-cluster` cleanly via `srx.policy_applied=true` single-hop handoff while keeping solo laptops completely daemonless. |
| **Threats** | Misconfigured cluster `RBAC`/secrets exposing all team provider keys and double-counted `OTel`/corrupted `PII` placeholders across stacked proxies. |

### Strategic Takeaways

* **SO:** Route `srx-cluster` egress through `kgateway` using `srx.policy_applied=true` so masking and counting execute once (`FF-MCP-003`).
* **WO:** Keep solo laptops completely free of `Kubernetes` and `Envoy`, using `srxd`'s built-in credential-injecting egress proxy.
* **ST:** Never embed `Envoy` `C++` or `Go` `K8s` controllers inside Sharbh's `MIT` pure-Rust workspace (`ADR-0001`, `ADR-0006`).
* **WT:** Keep local authorization anchored in `Z3`-analyzable `Cedar` policies rather than forcing cluster `CRDs` onto local runs.

---

## Competitive Positioning and TCO

| Dimension | `kgateway` (`K8s` `Interop`) | Plain `Envoy` Ingress | `Sharbh` Local Proxy | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`CNCF` Sandbox) | `Apache-2.0` (`CNCF`) | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | `K8s` + `Envoy` + `agentgateway` | `K8s` + `Envoy` pods | Inside `<50 MB` `srxd` | Zero laptop `K8s` |
| **Offline / Air-Gap** | Cluster-bound | Cluster-bound | Full `AirgapLocal` default | Local-first |
| **AI Streaming** | Native (`agentgateway`) | Weak stateful `MCP` | Native `rmcp` + `Cedar` | Single-hop |
| **Sharbh Status** | Optional cluster `Interop` | L4/L7 only | Built-in local default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cluster Platform Eng** | Govern `LLM`/`MCP`/`A2A` in `K8s`. | Two data planes + `CRD` churn. | Low; standard `Gateway API`. | `srx.policy_applied=true` handoff. |
| **Solo Developer** | Run agents offline without `K8s`. | Cluster stack dwarfs laptop RAM. | Zero; built-in `srxd` proxy. | `<50 MB` local-first daemon. |
| **Security Architect** | Protect centralized team API keys. | Misconfigured `RBAC` leaks keys. | Low; scoped `SPIFFE` `mTLS`. | Deny-wins `Cedar` + `mTLS`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted caller spoofs `srx.policy_applied`. | `SPIFFE` / `cert-manager` `mTLS`. | Trust marker only from verified peers. |
| **Tampering** | Misaligned `CRD` weakens local `Cedar` deny. | Deny-wins policy check. | Automated cross-layer policy tests. |
| **Repudiation** | Double-counted `OTel` token/cost metrics. | Single-hop header contract. | Trace ID correlation in `srx-audit.db`. |
| **Information Disclosure** | Cluster `RBAC` flaw exposes all `LLM` keys. | Least-privilege secrets store. | Per-namespace scoped creds + rotation. |
| **Denial of Service** | `CRD` upgrade skew breaks cluster routes. | Staged `Helm` rollouts. | Pin `Gateway API` + `kgateway` versions. |
| **Elevation of Privilege** | Compromised worker bypasses edge gateway. | `mTLS` + `NetworkPolicy`. | Enforce egress-only via `kgateway`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Double `PII` masking / `OTel` count** | Medium | High | Corrupt payloads & billing | Trace inspection | Emit `srx.policy_applied=true` once. |
| **Central gateway secret exposure** | Critical | Low | All team `LLM` keys leaked | `RBAC`/secret audit | Rotate keys; scope per namespace. |
| **`CRD` schema drift breaks cluster egress** | High | Medium | Outbound worker outage | `Helm` diff / CI | Pin `CRD` versions; stage upgrades. |
| **`Envoy` mishandles stateful `MCP` stream** | Medium | Medium | Dropped tool calls | Stream error | Route `MCP`/`A2A` to `agentgateway`. |
| **Unneeded `K8s` requirement on laptops** | Low | High | Heavy developer setup | Onboarding drag | Built-in `srxd` egress proxy locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes platform architects and security teams who govern shared `LLM`, `MCP`, and `A2A` egress alongside standard `Envoy` ingress. |
| **Positioning & Messaging** | CNCF Sandbox `Gateway API` control plane (`v2.5.3`) that pairs `Envoy` (`C++`) L4/L7 routing with embedded Rust `agentgateway` v2.1+ for stateful AI streams. |
| **Distribution & Acquisition Channels** | CNCF Sandbox governance (from Solo.io's `Gloo Gateway`, `kgateway-dev/kgateway`, `5,782` stars), `Helm` charts, `kubectl` CRDs, and `agentgateway` docs. |
| **Pricing, Packaging & Monetization** | Free CNCF `Apache-2.0` open-source project (`$0` software license). Enterprise support or commercial Solo.io distribution tiers remain `Undisclosed` in dossier. |
| **Sales Motion & Adoption Loop** | Platform-team standard adoption: deploy `GatewayClass`, `AgentgatewayPolicy`, and `AgentgatewayBackend` CRDs via `Helm`, then attach `Prometheus`/`OTel` and `SPIFFE` `mTLS`. |
| **Ecosystem, Partnerships & Moats** | Standards lock-in via `Kubernetes Gateway API`, `SPIFFE`/`cert-manager`, `OpenTelemetry`, and dual-engine `Envoy` plus zero-GC Rust `agentgateway` streaming. |
| **Retention, Expansion & Risks** | Cluster-wide key custody and `CRD` policies create sticky ops gravity. Risks include solo-laptop incompatibility, `CRD` churn, central key blast radius, and double `PII` masking. |

### Sharbh Counter-GTM Playbook

* Position `kgateway` as an optional cluster-edge `Interop` gateway for `srx-cluster` burst workers (`FF-MCP-003`). Send `srx.policy_applied=true` so `PII` masking and `OTel` token accounting run once (`ADR-0001`, `ADR-0004`, `ADR-0006`).
* Onboard solo developers with zero Kubernetes or `Envoy` friction. Use `srxd`'s built-in offline egress proxy and `Z3`-analyzable `Cedar` policies inside `AgentPolicyGate` (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* Reinforce clean-room boundaries: Sharbh keeps `Envoy` `C++` and Go `Gateway API` controllers outside its `MIT` Rust workspace (`ADR-0007`, `ADR-0008`). Teams run local-first on laptops and bridge to `kgateway` only for shared cluster bursts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Extends standard `Kubernetes Gateway API` primitives to `LLM`, `MCP`, and `A2A` traffic via the embedded `Rust` `agentgateway` data plane.
* Centralizes cluster-boundary provider failover, spend limits, rate limiting, and audit logs under `CNCF` Sandbox `Apache-2.0` governance.

### How Sharbh Outperforms or Uses It

* **Single-hop contract (`srx.policy_applied=true`):** When `srx-cluster` or burst workers route through `kgateway`, Sharbh sends `srx.policy_applied=true` so `PII` masking, rate limits, and token accounting execute once across the trust boundary (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-MCP-003`).
* **Lightweight local default:** Solo laptops bypass `Kubernetes` and `Envoy` completely, using `srxd`'s built-in credential-injecting egress proxy offline (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Consistent `Cedar` policy semantics:** Keeps local authorization anchored in `Z3`-analyzable `Cedar` policies inside `AgentPolicyGate` rather than forcing cluster-side `CRDs` onto local tasks (`ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Envoy` or `Kubernetes Gateway API` stack required on solo developer laptops.
* No uncoordinated stacked proxies causing double `PII` masking or double-counted `OTel` spans.
* No `Envoy` `C++` proxy embedded or packaged inside Sharbh's `MIT` pure-Rust workspace.

---

## Primary Sources

* [kgateway-dev/kgateway GitHub repository](https://github.com/kgateway-dev/kgateway)
* [kgateway official documentation](https://kgateway.dev/)
* [agentgateway documentation](https://agentgateway.dev/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
