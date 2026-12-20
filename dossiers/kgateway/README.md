# kgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kgateway-dev/kgateway](https://github.com/kgateway-dev/kgateway)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Go Kubernetes Gateway API control plane managing Envoy (C++) L4/L7 data plane and embedded Rust `agentgateway` v2.1+ AI data plane
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kgateway-dev/kgateway` | SPDX `Apache-2.0` | release `v2.5.3` | stars `5,781` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`kgateway` (`v2.5.3`, CNCF Sandbox, `Apache-2.0`, evolved from Solo.io's Gloo Gateway lineage) implements the Kubernetes Gateway API alongside an AI-native data plane embedding Rust `agentgateway` v2.1+.

* **Dual data-plane split:** Uses Envoy (C++) for traditional HTTP/gRPC microservice ingress and east-west traffic while delegating stateful streaming AI traffic to Rust `agentgateway`.
* **Native `MCP` federation:** Understands stateful bidirectional `MCP` streams to authenticate, route, filter, and federate external tool servers across cluster namespaces.
* **Native `A2A` protocol routing:** Governs policy-checked Agent-to-Agent (`A2A`) communications between independent cluster agents across trust boundaries.
* **Gateway API CRD surface:** Reuses standard `GatewayClass`, `Gateway`, and `HTTPRoute` resources paired with AI-specific `AgentgatewayPolicy` and `AgentgatewayBackend` CRDs.
* **Centralized LLM egress control:** Enforces provider credentials, failover, budget/spend caps, rate limiting, PII masking, and compliance telemetry at the cluster edge.
* **Single-hop marking:** Coordinates with upstream agent gateways through explicit `srx.policy_applied=true` markers to prevent double masking and double token counting.
* **Cluster-only posture:** Runs strictly outside developer laptops inside Kubernetes clusters, never embedded inside Sharbh's local binary graph.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Managed via `kubectl`, `helm`, and Gateway API manifests rather than a standalone developer IDE CLI. |
| TUI | None | No TUI interface. |
| Desktop GUI | None | No desktop app. |
| IDE | None | No IDE extension; YAML/CRD schema editing uses standard Kubernetes tooling. |
| Web | Partial | External observability dashboards (`Prometheus`, `Grafana`, `OTel`); no bundled IDE web workspace. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **GatewayClass selection:** Distinct `GatewayClass` objects route standard L7 traffic to Envoy pods and AI/MCP/A2A traffic to `agentgateway` pods.
* **Policy attachment CRDs:** `AgentgatewayPolicy` and `AgentgatewayBackend` attach LLM keys, rate limits, RBAC, and MCP federation rules declaratively per route.
* **Header deduplication contract:** Propagating `srx.policy_applied=true` signals cluster proxies that `srxd`'s local `AgentPolicyGate` already applied PII masking and token accounting.
* **TLS and mTLS edge:** Terminates `SPIFFE` or cert-manager mTLS between `srx-cluster` workers and external LLM/MCP endpoints.

---

## Architecture

```mermaid
flowchart LR
  Local["srxd Local AgentPolicyGate (rmcp + Cedar)"] --> Header["srx.policy_applied=true Header"]
  Header --> Edge["kgateway Control Plane (Gateway API CRDs)"]
  Edge --> Envoy["Envoy Proxy (HTTP / gRPC Ingress)"]
  Edge --> AGW["Embedded agentgateway (Rust / MCP / A2A / LLM)"]
  AGW --> Ext["External LLM Providers and Remote MCP Fleet"]
```

* Explicit single-hop signaling avoids double-wrapping PII placeholders or double-counting OTel token metrics across local and cluster gateways.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `5,781` GitHub stars, release `v2.5.3`, pushed `2026-12-18`, SPDX license `Apache-2.0` (`kgateway-dev/kgateway`).
* **Maturity tier:** CNCF Sandbox project combining Envoy Gateway API management with the Rust `agentgateway` data plane.
* **Operational footprint:** Requires Kubernetes, Envoy, and controller pods; far exceeds solo-laptop `<50 MB` idle RSS targets.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy cluster dependency:** Requires Kubernetes, Gateway API CRDs, and Envoy pods, making it unsuitable for solo offline development.
* **Double-masking hazard:** Stacking `AgentPolicyGate` (`rmcp` + `Cedar`) in front of uncoordinated `kgateway`/`agentgateway` policies double-wraps PII placeholders and doubles OTel token counts.
* **Envoy streaming limits:** Traditional Envoy filters struggle with stateful bidirectional `MCP`/`A2A` framing, requiring operators to manage two distinct data planes (Envoy plus `agentgateway`).
* **CRD version sprawl:** Tracking rapid Gateway API, `kgateway`, and `AgentgatewayPolicy` schema updates raises cluster upgrade burden.
* **Central secret concentration:** Storing all team LLM provider keys in one cluster edge expands blast radius if gateway RBAC or secrets stores are misconfigured.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Extends standard Kubernetes Gateway API primitives to `LLM`, `MCP`, and `A2A` traffic via the embedded Rust `agentgateway` data plane.
* Centralizes cluster-boundary provider failover, spend limits, rate limiting, and audit logs under CNCF Sandbox `Apache-2.0` governance.

### How Sharbh Outperforms or Uses It
* **Single-hop contract (`srx.policy_applied=true`):** When `srx-cluster` or burst workers route through `kgateway`, Sharbh sends `srx.policy_applied=true` so PII masking, rate limits, and token accounting execute once across the trust boundary.
* **Lightweight local default:** Solo laptops bypass Kubernetes and Envoy completely, using `srxd`'s built-in credential-injecting egress proxy offline.
* **Consistent `Cedar` policy semantics:** Keeps local authorization anchored in Z3-analyzable `Cedar` policies inside `AgentPolicyGate` rather than forcing cluster-side CRDs onto local tasks.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Envoy or Kubernetes Gateway API stack required on solo developer laptops.
* No uncoordinated stacked proxies causing double PII masking or double-counted OTel spans.
* No Envoy C++ proxy embedded or packaged inside Sharbh's `MIT` pure-Rust workspace.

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
