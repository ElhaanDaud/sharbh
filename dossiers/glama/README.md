# Glama

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Glama](https://glama.ai) | [punkpeye/awesome-mcp-servers](https://github.com/punkpeye/awesome-mcp-servers)
* **Access & License:** **Proprietary** closed-source SaaS (`glama.ai`, freemium and paid workspace tiers; separate community list `awesome-mcp-servers` is `MIT`)
* **Language / Stack:** Closed hosted web registry, automated inspection scanner, and managed SSE / streamable-HTTP reverse-proxy gateway
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Glama**
<!-- srx:research:start -->
* **Verified Snapshot:** source `glama.ai` (closed MCP registry + managed proxy) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | No official open-source local gateway binary ships. |
| **TUI** | None | Web-only directory and workspace administration. |
| **Desktop GUI** | None | Accessed through browser UIs and remote MCP URLs. |
| **IDE** | Indirect | IDEs and agents connect to Glama's hosted reverse-proxy MCP endpoints. |
| **Web** | Full | Primary directory, A-D server security grades, playground, and OAuth token vaulting portal. |
| **Mobile** | None | Responsive web viewing only. |
| **Tablet** | None | Responsive web viewing only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Automated A-D grading:** Scans public MCP repositories to score license metadata, maintenance activity, and heuristic security checks.
* **Managed reverse-proxy gateway:** Routes SSE and streamable-HTTP MCP tool calls through Glama servers with hosted OAuth token vaulting, request logging, and per-tool access rules.
* **Disqualification rationale:** Closed-source SaaS gateway and proprietary directory backend violate Sharbh's `MIT` clean-room, auditable, zero-egress boundary.
* **Separate MIT community asset:** Creator-maintained `awesome-mcp-servers` stays separate (`MIT`) from the proprietary `glama.ai` platform.

---

## Core Concepts and Technical Mechanisms

* **Unified MCP directory and inspector:** Indexes community MCP servers with searchable metadata, capability schemas, and automated quality grades.
* **Centralized cloud proxy:** Terminates OAuth credentials on Glama servers so browser-based or cloud agents invoke downstream MCP tools without holding raw API keys locally.
* **Opaque workspace RBAC:** Applies per-tool allowlists and audit logs exclusively inside Glama's multi-tenant SaaS tier.

```mermaid
flowchart LR
    Agent["Cloud / Local Agent"] --> Proxy["Glama Hosted Reverse Proxy (Proprietary)"]
    Proxy --> Vault["Hosted OAuth Token Vault"]
    Proxy --> Grade["Opaque A-D Grading Engine"]
    Proxy --> Target["Upstream Third-Party MCP Server"]
```

---

## Empirical Metrics and Benchmarks

* **Index breadth:** Indexes thousands of public MCP servers (`glama.ai/mcp/servers`); exact verified active counts change daily (`Undisclosed` fixed baseline).
* **Grading false-negative rate:** Independent accuracy measurements comparing opaque A-D vendor grades against deterministic `osv-scanner`, `rustsec`, and `sigstore` verification remain `Unmeasured`.
* **Proxy hop latency:** Added round-trip overhead routing local stdio/HTTP MCP traffic through remote Glama cloud servers remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **High-value centralized proxy risk:** Routing multi-tenant MCP traffic and OAuth credentials through a third-party cloud proxy creates a single blast radius for misconfigurations or supply-chain breaches.
* **Opaque trust scoring:** Closed A-D grading heuristics cannot be reproduced offline or verified cryptographically like Sigstore attestations and SBOM diffs.
* **Mandatory cloud egress:** Sending local workspace tool invocations and auth tokens to external SaaS infrastructure breaks `Airgap-Local` and strict-privacy repos.
* **Proprietary lock-in:** Workspace rules, tool logs, and vaulted connections stay trapped inside closed vendor APIs.

---

## Architectural Trade-offs and Limitations

* **Closed gateway runtime:** Cannot embed, audit, or self-host cleanly under `MIT`.
* **No offline registry cache:** Discovery and proxying require continuous external cloud connectivity.
* **Conflates discovery with proxying:** Couples public metadata lookup to a proprietary runtime intermediary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Human-readable MCP server grading paired with hosted OAuth vaulting helps cloud-only teams screen third-party connectors quickly.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default MCP discovery because both the hosted gateway and directory backend are proprietary SaaS (`ADR-0001`, `ADR-0006`).
* **Local-first pure-Rust replacement:** Pairs a native Official MCP Registry client (OpenAPI v0.1 + local SQLite cache) with `sigstore` verification, CI SBOM/license checks, `Cedar` per-tool gating inside `AgentPolicyGate`, and OS-keyring credential injection in the `srx-sandbox` host egress proxy (`ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`, `FF-MCP-001`).
* **Zero intermediary cloud hop:** Direct local or pinned-egress connections eliminate third-party proxy exposure and keep offline caches usable (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never route local tool calls or OAuth tokens through a closed-source multi-tenant SaaS proxy.
* Never substitute opaque vendor A-D grades for reproducible local SBOM, license, and `sigstore` checks.
* Never copy proprietary Glama code, grading prompts, or schemas.

---

## Primary Sources

* [Glama Official Site](https://glama.ai)
* [Official MCP Registry (`modelcontextprotocol/registry`)](https://github.com/modelcontextprotocol/registry)
* [punkpeye/awesome-mcp-servers (`MIT`)](https://github.com/punkpeye/awesome-mcp-servers)

---

## Cross-References

* [Smithery Dossier](../smithery/README.md)
* [Sigstore Dossier](../sigstore/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
