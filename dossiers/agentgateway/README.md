# agentgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [agentgateway/agentgateway](https://github.com/agentgateway/agentgateway)
* **Access & License:** Linux Foundation / AAIF, **Apache-2.0**
* **Language / Stack:** Standalone **Rust** proxy binary (**NOT on `crates.io`**)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`agentgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentgateway/agentgateway` | SPDX `Apache-2.0` | release `v1.8.1` | stars `6,937` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`agentgateway` (`agentgateway/agentgateway`, Linux Foundation / AAIF, **`Apache-2.0`**) is an AI-native data-plane proxy written in Rust (built on Tokio, Hyper, and Tonic) engineered for stateful, streaming agent traffic that traditional HTTP proxies struggle to inspect:

* **MCP & A2A federation:** Proxies remote HTTP/SSE Model Context Protocol (MCP) and Agent-to-Agent (A2A) streams, bridging authentication, routing, and tool-level access control.
* **LLM routing & spend controls:** Supports multi-provider routing, failover, budget/rate limits, prompt enrichment, and OpenTelemetry (`OTel`) trace emission.
* **PII masking & RBAC tool authz:** Enforces per-tool RBAC and payload scrubbing at the proxy hop.
* **Standalone binary, NOT a `crates.io` library:** Distributed as a **standalone Rust proxy binary** (and embedded directly inside **`kgateway` v2.1+** for Kubernetes Gateway API deployments). It is **not published on `crates.io`** as an embeddable library crate, so Sharbh cannot link it into `srxd`.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Out-of-process standalone **Rust** proxy binary (discovered/launched optionally for remote egress, never bundled inside Sharbh's `MIT` desktop archives — tracked under Section 17.2 external binary policy).
* **Licensing & supply-chain posture:** **Apache-2.0** under Linux Foundation / AAIF governance.
* **Double-proxy & double-masking hazard:** Because Sharbh already runs in-process `cedar-policy` authorization and `rmcp` tool routing inside `AgentPolicyGate`, inserting `agentgateway` blindly creates two policy hops — risking duplicate PII masking, skewed OTel token counts, or inconsistent RBAC decisions.
* **Solo-laptop overhead:** Running a separate proxy daemon for purely local `stdio` MCP tools adds avoidable process latency and config complexity.
* **Verdict rationale:** Out-of-process Rust proxy sidecar for external/remote HTTP MCP & A2A egress (single `AgentPolicyGate` hop; never double-proxy with `rmcp`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Purpose-built Rust proxy handling stateful streaming MCP, A2A, and LLM traffic without garbage-collection pauses.
* Integrates cleanly with Kubernetes Gateway API via `kgateway` v2.1+ for centralized enterprise egress governance, RBAC, PII scrubbing, and OTel emission.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` sidecar for remote egress:** Engaged when routing external/remote HTTP MCP or A2A traffic across team or enterprise trust boundaries, keeping local `stdio` MCP tools direct through `srx-agent` (`rmcp`).
* **Single `AgentPolicyGate` hop invariant:** Stamps forwarded requests with `srx.policy_applied=true` so either the local `rmcp` + `cedar-policy` hop or the `agentgateway` / `kgateway` edge hop owns masking, rate-limiting, and counting — **never double-proxying or double-masking**.
* **No fictional `crates.io` dependency:** Explicitly models `agentgateway` as an external out-of-process binary discovered by `srx doctor` (not a Cargo library), keeping `srxd` free of proxy runtime bloat.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No mandatory proxy daemon for solo local coding:** Offline laptops talk directly to local stdio MCP servers inside `srx-sandbox` + host egress proxy.
* **No policy drift between local Cedar and remote gateway:** Restricts external URL endpoints to user-global trust roots and keeps monotonic deny-wins semantics across boundaries.
* **No bundled external binary bloat:** Leaves `agentgateway` lifecycle to external sidecar or `kgateway` cluster deployments.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 17.2, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
