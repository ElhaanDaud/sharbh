# Figma MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **Proprietary** — remote (`https://mcp.figma.com/mcp`) and desktop (`http://127.0.0.1:3845/mcp`) servers governed by Figma Developer Terms *(companion `figma/mcp-server-guide` repo SPDX license unverified)*
* **Language / Stack:** HTTP/JSON-RPC MCP endpoint (legacy `/sse` transport deprecated); OAuth for remote read/write canvas; read-only local desktop bridge on macOS/Windows
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma MCP**

---

## Core Concepts & Technical Mechanisms

Figma's official MCP server exposes structured design-system context directly to coding agents over standard HTTP/JSON-RPC MCP.

* **Dual Endpoint Model:** The remote cloud endpoint (`https://mcp.figma.com/mcp`) authenticates via OAuth and supports both reading and writing canvas nodes (rate-limited by plan tier). The desktop endpoint (`http://127.0.0.1:3845/mcp`) is read-only and requires a paid seat (Professional, Organization, Enterprise, or Education with a Dev or Full seat).
* **Structured Design Context:** Extracts layout trees, auto-layout constraints, spacing, typography, and design tokens/variables rather than relying on pixel-only screenshots.
* **Component Mapping Integration:** Pairs with published Code Connect templates so returned node URLs map straight to production component imports and props.

---

## Architectural Trade-offs & Limitations

* **No Native Linux Desktop App:** Figma does not ship an official native Linux desktop application, forcing Linux developers onto the remote cloud endpoint rather than `127.0.0.1:3845/mcp`.
* **Proprietary Terms & Paid Seats:** Closed-source server implementation, cloud account requirement, network dependency, and seat-tier rate limits conflict with offline local-first autonomy.
* **Deprecated `/sse` Transport:** Older SSE-based MCP clients break unless updated to streamable HTTP/JSON-RPC.
* **Data Egress Exposure:** Canvas writes and remote token queries traverse Figma's cloud infrastructure outside local repository control.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Authoritative access to production Figma files, variable collections, and live component layout trees for teams already standardized on Figma.
* Eliminates screenshot-guessing by returning structured hierarchy and token values over standard HTTP/JSON-RPC MCP.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects to `https://mcp.figma.com/mcp` or `http://127.0.0.1:3845/mcp` over standard HTTP MCP strictly for users with existing Figma seats.
* **Credential-injecting egress & policy gate:** OAuth tokens remain outside worker sandboxes inside Sharbh's host credential-injecting egress proxy, and mutating remote canvas calls require explicit `Cedar` policy permits inside `AgentPolicyGate`.
* **Local-first alternative path:** For teams refusing cloud design lock-in, Sharbh supersedes cloud-only canvas workflows with native Rust `.fig` and `.pen` inspection/preview panes so solo and Linux workflows remain fully operational offline.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary server terms, paid seat gating, and plan-tier rate limits embedded inside core ADE workflows.
* Mandatory cloud accounts and missing native Linux desktop parity.
* Coupling repository builds or offline agent loops to live third-party design SaaS availability.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
