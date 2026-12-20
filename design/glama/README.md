# Glama

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Glama](https://glama.ai)
* **Access & License:** **Proprietary** closed-source SaaS (`glama.ai`, freemium/paid workspace tiers; separate creator-maintained community lists such as `awesome-mcp-servers` are `MIT`)
* **Language / Stack:** Closed hosted web platform and managed SSE / streamable-HTTP reverse proxy
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Glama**

---

## Core Concepts & Technical Mechanisms

Glama combines a hosted MCP server registry with security/quality grading and a managed reverse-proxy gateway.

* **Directory and grading:** Scans listed MCP servers and assigns A–D grades covering license metadata, maintenance activity, and basic security signals.
* **Managed proxy:** Offers hosted SSE and streamable-HTTP proxying with OAuth token vaulting, call logging, and per-tool access control inside paid SaaS workspaces.

---

## Architectural Trade-offs & Limitations

* **Closed-source gateway:** Proxy logic, OAuth vaulting internals, and grading criteria are proprietary and cannot be audited, embedded, or redistributed under `MIT OR Apache-2.0`.
* **Mandatory cloud egress:** Routing MCP traffic through a third-party hosted reverse proxy violates local-first zero-egress constraints and places external credentials inside vendor infrastructure.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines human-readable server grading with turnkey hosted OAuth token vaulting for cloud-only teams.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default MCP workflows because both the hosted gateway and directory backend are proprietary SaaS.
* **Local-first pure-Rust replacement:** Sharbh pairs its pure-Rust Official MCP Registry client (OpenAPI v0.1 + local SQLite cache) with local `sigstore` verification, CI SBOM/license checks, `Cedar` per-tool authorization inside `AgentPolicyGate`, and OS-keyring-backed credential injection in the host egress proxy — zero third-party SaaS proxy required.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never forwards local tool invocations or OAuth tokens through a closed-source multi-tenant reverse proxy.
* Never delegates license or supply-chain trust decisions to opaque vendor A–D grades instead of reproducible local SBOM and `sigstore` verification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
