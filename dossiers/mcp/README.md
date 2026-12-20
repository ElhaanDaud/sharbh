# Model Context Protocol (`MCP`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [modelcontextprotocol/modelcontextprotocol](https://github.com/modelcontextprotocol/modelcontextprotocol) | [modelcontextprotocol.io](https://modelcontextprotocol.io)
* **Access & License:** Open-source specification (**MIT** / CC-BY-4.0 docs; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** JSON-RPC 2.0 specification (**`2026-07-28` stateless revision**), Streamable HTTP, `stdio`, OAuth 2.1 (`RFC 8707`, `RFC 9728`), `MCP Apps`
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/modelcontextprotocol` | SPDX `NOASSERTION` | release `2026-07-28` | stars `9,972` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `stdio` JSON-RPC 2.0 subprocess servers run cleanly across local CLI agents and hosts. |
| **TUI** | Partial | Hosts expose `tui_fallback` text rendering for tools and `MCP Apps`. |
| **Desktop GUI** | Full | Supported by Claude Desktop, Goose, Cursor, Zed, VS Code, and Sharbh `srx-ui`. |
| **IDE** | Full | Standard integration boundary for databases, issue trackers, linters, and browser QA. |
| **Web** | Full | **Streamable HTTP** (`2025`–`2026`) replaces legacy stateful HTTP+SSE transports. |
| **Mobile** | Indirect | Accessed via host daemons or authenticated Streamable HTTP endpoints. |
| **Tablet** | Indirect | Same host/HTTP surface as mobile. |
| **TV** | None | Protocol specification only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Spec evolution timeline:** `2025-03-26` / `2025-06-18` / `2025-11-25` shifted to **Streamable HTTP**, OAuth 2.1, **RFC 8707** Resource Indicators, and **RFC 9728** Protected Resource Metadata.
* **`2026-07-28` breaking paradigm shift:** Removed protocol-level sessions and initialization handshakes, making MCP **stateless per-request** with metadata carried on every call.
* **Mandatory discovery & MRTR:** Added mandatory `server/discover` capability discovery and **Multi Round-Trip Requests (MRTR)**; moved Tasks out of core into official extensions.
* **Interactive `MCP Apps`:** Allows servers to return structured UI views rendered safely by capable hosts (with text fallbacks for TUI/CLI).

---

## Core Concepts and Technical Mechanisms

* **Three core server primitives:**
  * **Tools:** Model-invoked executable functions with typed JSON Schema inputs.
  * **Resources:** Application-driven read-only context identified by URIs.
  * **Prompts:** User-selected reusable prompt templates.
* **Stateless `2026-07-28` wire model:** Every request embeds its own protocol version and capability metadata, eliminating sticky-session load-balancer nightmares and stale handshake desyncs across serverless and multi-instance deployments.
* **Streamable HTTP transport:** Replaces fragile dual-endpoint HTTP+SSE channels with one unified HTTP endpoint streaming JSON-RPC 2.0 responses cleanly.
* **Strict OAuth 2.1 binding:** Remote servers act as OAuth 2.1 Resource Servers; clients *must* send `resource` parameters (**RFC 8707**) so bearer tokens stay cryptographically bound to one intended MCP target (blocking confused-deputy token replay).
* **Client elicitation:** Lets servers pause mid-call to request structured confirmation or missing parameters from the user through the host UI.

```mermaid
flowchart LR
    Host["ADE Host (srx-mcp + AgentPolicyGate)"] -->|"stdio (sandboxed)"| Local["Local MCP Server"]
    Host -->|"Streamable HTTP + OAuth 2.1 (RFC 8707)"| Remote["Remote MCP Server (2026-07-28 Stateless)"]
    Remote --> Prims["Tools / Resources / Prompts / MCP Apps"]
    Local --> Prims
```

---

## Release Notes and Feature Evolution

* **`2025-03-26` / `2025-06-18` / `2025-11-25` transport shift:** Replaced dual-endpoint HTTP+SSE with single-endpoint **Streamable HTTP** and bound remote auth to OAuth 2.1 (`RFC 8707` Resource Indicators, `RFC 9728` Protected Resource Metadata).
* **`2026-07-28` stateless revision (`pushed 2026-12-19`, `9,972` stars):** Removed protocol-level sessions and initialization handshakes so every request carries protocol version and capability metadata; added mandatory `server/discover` and **Multi Round-Trip Requests (MRTR)**, moved Tasks to official extensions, and expanded `MCP Apps`.
* **2026 reference SDK security fixes:** Addressed OAuth issuer leakage (`CVE-2026-115563` in `ClientCredentialsOAuthProvider` / `PrivateKeyJWTOAuthProvider`) and PowerShell `authorization_endpoint` command injection (`CVE-2026-119025`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Method / Field / Transport | Default / Contract | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Transports** | `stdio` subprocess, Streamable HTTP | Single HTTP endpoint streams JSON-RPC 2.0 responses | `srx-mcp` dual-mode client |
| **Discovery & RPCs** | `server/discover`, `tools/list`, `tools/call`, `resources/read`, `prompts/get` | Stateless per-request JSON-RPC 2.0 (`2026-07-28`) | Lazy schema index in `srx-mcp` |
| **MRTR & elicitation** | Multi Round-Trip Requests, elicitation callbacks | Pauses mid-call for structured user input or approval | `srx-ui` / `srx-tui` approval card |
| **OAuth 2.1 fields** | `resource` (`RFC 8707`), Protected Resource Metadata (`RFC 9728`), `issuer` | Cryptographically binds bearer tokens to one MCP server | Host proxy strips & injects tokens |
| **Interactive UI** | `MCP Apps`, `tui_fallback` | Structured UI view with plain text CLI/TUI fallback | `srx-ui` panel + `Ratatui` view |
| **Context budget** | Host tool cap (`~40` active tools) | Prevents eager JSON Schema prompt inflation | Lazy lookup keeping Zone 0 `<1,000` tok |
| **Untrusted output tag** | `TrustRank::ToolOutput` | Treats tool descriptions and payloads as untrusted text | `Cedar` taint rule in `srx-policy` |

---

## Developer Workflow Analysis

1. **Server registration and discovery:** Host registers a local `stdio` binary inside `srx-sandbox` or a remote Streamable HTTP endpoint, calls `server/discover`, and indexes `tools/list` schemas lazily.
2. **OAuth 2.1 token binding:** Before remote calls, client validates the explicit `issuer` metadata (`RFC 9728`) and sends the target `resource` parameter (`RFC 8707`) without passing URLs through a shell.
3. **Policy-gated invocation:** Model calls `tools/call` or `resources/read`; host checks `Cedar` permissions and handles MRTR or elicitation prompts interactively when inputs are missing.
4. **Tainted response rendering:** Host marks returned content as `TrustRank::ToolOutput` and renders `MCP Apps` inside Desktop panes or `tui_fallback` text inside SSH terminals.

---

## Empirical Metrics and Benchmarks

* **Adoption scale:** `9,972` GitHub stars on the core spec repo (`modelcontextprotocol/modelcontextprotocol`, `2026-07-28`, pushed `2026-12-19`); adopted across virtually every major 2026 coding agent and IDE.
* **Tool-schema token overhead:** Loading dozens of verbose MCP tool schemas unconditionally consumes thousands of idle context tokens — exact lazy-schema savings inside `srx-mcp` remain `Unmeasured` until Checkpoint `0C`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** MCP is a transport/schema spec only. Local `stdio` MCP servers inherit host privileges unless wrapped inside OS sandboxes (`Landlock`/`bwrap`/`Seatbelt`/microVMs). Tool descriptions act as untrusted prompt inputs (*tool poisoning* risk).
* **Disclosed CVEs (2026 — reference SDKs):**
  * **`CVE-2026-115563` (Python SDK OAuth):** Unattended OAuth client providers (`ClientCredentialsOAuthProvider`, `PrivateKeyJWTOAuthProvider`) could leak secrets, auth codes, or PKCE verifiers to an unauthorized authorization server when an explicit issuer was omitted.
  * **`CVE-2026-119025` (PowerShell cmd injection):** Crafted OAuth `authorization_endpoint` URLs from untrusted MCP servers enabled `$(...)` subexpression injection when opened unescaped via PowerShell on Windows/WSL.
* **Context bloat (pain point):** Injecting 50+ MCP tool definitions eagerly burns massive prompt budgets every turn.
* **Spec churn (pain point):** Transitioning from stateful `2024`/`2025` HTTP+SSE servers to `2026-07-28` stateless discovery forces dual-mode adapters.

---

## Architectural Trade-offs and Limitations

* **No built-in sandbox or policy engine:** Requires host-side confinement (`srx-sandbox`) and authorization (`Cedar`).
* **Prompt-injection surface:** Untrusted tool descriptions and returned resource text enter the model context directly unless tainted (`TrustRank`).
* **Eager schema inflation:** Naive clients starve context windows unless they index and load MCP tools lazily.
* **Rapid spec evolution:** Stateful legacy servers require adapter shims alongside `2026-07-28` stateless servers.

---

## How Sharbh Surpasses or Uses This

### What Makes MCP Effective Today

* Universal open standard connecting editors and agents to external tools, databases, browsers, and issue trackers without vendor-specific plugin silos.
* `2026-07-28` stateless revision, Streamable HTTP, and RFC 8707/9728 OAuth bindings eliminate stateful SSE fragility and confused-deputy token replay.

### How Sharbh Outperforms or Uses It

* **`Foundation` boundary (`srx-mcp`):** Implements `2026-07-28` stateless MCP + Streamable HTTP + legacy `stdio` fallback natively in pure Rust (`ADR-0004`, `FF-030`).
* **Sandboxed `stdio` + `Cedar` + `TrustRank`:** Confines *every* local MCP server inside `srx-sandbox`, strips bearer tokens via the host egress proxy, validates explicit OAuth issuers (blocking `CVE-2026-115563` and `CVE-2026-119025`), and tags MCP outputs as `TrustRank::ToolOutput`.
* **Lazy schema loading & `tui_fallback` `MCP Apps`:** Indexes MCP tool catalogs lazily to keep Zone 0 under `1,000` tokens and renders interactive `MCP Apps` with clean `Ratatui` text fallbacks. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Running local `stdio` MCP servers with ambient host privileges and raw `.env` secrets.
* Passing untrusted OAuth endpoint URLs to shell command lines (`CVE-2026-119025`).
* Dumping dozens of unused MCP tool JSON schemas into every prompt unconditionally.

---

## Primary Sources

* [MCP Specification GitHub Repository](https://github.com/modelcontextprotocol/modelcontextprotocol)
* [MCP Official Specification Docs (`2026-07-28`)](https://modelcontextprotocol.io)
* [MCP Security & Authorization Guide (OAuth 2.1 / RFC 8707)](https://modelcontextprotocol.io)
* [OpenCVE — MCP SDK CVEs](https://www.opencve.io)

---

## Cross-References

* [ACP Dossier](../acp/README.md)
* [A2A Dossier](../a2a/README.md)
* [Goose Dossier](../goose/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
