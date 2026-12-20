# kgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kgateway-dev/kgateway](https://github.com/kgateway-dev/kgateway)
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Envoy + Gateway API (embeds `agentgateway` v2.1+)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kgateway-dev/kgateway` | SPDX `Apache-2.0` | release `v2.5.3` | stars `5,781` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`kgateway` (CNCF Sandbox, `Apache-2.0`, evolved from Solo.io's Gloo Gateway lineage) is a Kubernetes Gateway API control plane and data plane targeting HTTP/gRPC traffic alongside AI-native LLM, MCP, and A2A routing.

* **Embeds `agentgateway` v2.1+:** Because traditional Envoy filters struggled with stateful bidirectional streaming MCP/A2A traffic, `kgateway` v2.1+ embeds the Rust **`agentgateway`** proxy engine directly to handle AI routing, tool federation, RBAC, PII masking, and telemetry emission.
* **Cluster-boundary egress control:** Centralizes provider credentials, budget limits, rate limiting, and egress allowlists across Kubernetes namespaces using Gateway API CRDs.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **Envoy + Kubernetes Gateway API** control plane plus embedded `agentgateway` Rust proxy — strictly an external cluster-boundary deployment, never linked or bundled inside Sharbh.
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox).
* **Double-masking / double-counting risk:** If Sharbh's local `AgentPolicyGate` (`rmcp` + `cedar-policy`) masks payloads, emits token metrics, and checks RBAC **and** `kgateway` repeats the exact same pass without coordination, PII placeholders double-wrap, OTel counts double, and debugging fails.
* **Verdict rationale:** Optional cluster-boundary proxy (marks `srx.policy_applied=true` to prevent double masking/counting).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Extends standard Kubernetes Gateway API governance to LLM providers, remote MCP servers, and A2A endpoints using the embedded Rust `agentgateway` data plane.
* Gives platform teams one centralized cluster-egress boundary for provider failover, spend caps, and compliance logging.

### How Sharbh Outperforms or Uses It
* **Single-hop contract (`srx.policy_applied=true`):** When `srx-cluster` or remote workers route through `kgateway`, Sharbh propagates **`srx.policy_applied=true`** headers/attributes so PII masking, rate-limiting, and token accounting execute **once** across the trust boundary rather than double-applying between `rmcp` and `kgateway`/`agentgateway`.
* **Optional enterprise edge only:** Local laptop workflows route directly through `srxd`'s lightweight host credential-injecting egress proxy; `kgateway` is never required locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No Envoy/K8s Gateway API stack on developer laptops:** Keeps solo idle footprint under `<50 MB` RSS.
* **No uncoordinated stacked proxies:** Eliminates duplicate policy evaluation and double-counted OTel spans via explicit `srx.policy_applied=true` propagation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
