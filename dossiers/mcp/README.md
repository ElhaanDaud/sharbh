# Model Context Protocol (`MCP`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [modelcontextprotocol/modelcontextprotocol](https://github.com/modelcontextprotocol/modelcontextprotocol) | [modelcontextprotocol.io](https://modelcontextprotocol.io)
* **Access & License:** Open-source specification (**MIT** / CC-BY-4.0 docs; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** JSON-RPC 2.0 specification (**`2026-07-28` stateless revision**), Streamable HTTP, `stdio`, OAuth 2.1 (`RFC 8707`, `RFC 9728`), `MCP Apps`
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/modelcontextprotocol` | SPDX `NOASSERTION` | release `2026-07-28` | stars `9,993` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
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
* **Mandatory discovery (`server/discover`):** Replaces stateful initialization handshakes in `2026-07-28` so clients query server capabilities cleanly per endpoint.
* **Multi Round-Trip Requests (MRTR):** Enables stateless multi-step interactions inside single logical tool workflows without sticky server session state.
* **Lazy schema budget control:** Hosts cap active eager tool definitions (for example `~40` tools) and index large catalogs lazily to avoid inflating prompt prefixes.
* **Tainted output provenance (`TrustRank::ToolOutput`):** Marks returned tool text and descriptions as untrusted inputs so host policy engines block prompt-injection escalation.
* **Dual-mode transport boundary:** Supports both sandboxed local `stdio` JSON-RPC 2.0 subprocesses and remote Streamable HTTP with `tui_fallback` text rendering.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Universal open standard (`MIT` / `CC-BY-4.0` docs, `9,972` stars) connecting agents to tools, databases, and browsers. | Protocol defines transport and schema only — provides zero built-in OS sandbox, policy engine, or taint tracking. |
| `2026-07-28` stateless revision drops sticky sessions and adds mandatory `server/discover`, MRTR, and `MCP Apps`. | Eager loading of 50+ verbose JSON tool schemas burns thousands of prompt tokens on every turn. |
| Streamable HTTP + OAuth 2.1 (`RFC 8707`, `RFC 9728`) prevents dual-endpoint SSE fragility and token replay. | Rapid evolution from `2024`/`2025` stateful HTTP+SSE to `2026-07-28` stateless calls forces dual-mode shims. |
| Clean `stdio` subprocess contract plus `tui_fallback` covers CLI, TUI, Desktop, IDE, and Web surfaces. | 2026 reference SDKs shipped critical OAuth flaws (`CVE-2026-115563` issuer leak, `CVE-2026-119025` PowerShell injection). |

| Opportunities | Threats |
| :--- | :--- |
| Standardize lazy schema discovery inside `srx-mcp` to keep Zone 0 base prompts under `1,000` tokens. | Tool-description poisoning turns untrusted third-party MCP servers into persistent prompt-injection vectors. |
| Pair `MCP Apps` interactive widgets with safe `Ratatui` `tui_fallback` views across all six Sharbh surfaces. | Reference SDK security regressions shake enterprise confidence in unattended OAuth MCP deployments. |
| Enforce universal `stdio` sandboxing + host-proxy OAuth token binding (`RFC 8707`) as a baseline ADE standard. | Spec churn fragments community servers across incompatible `2025` stateful and `2026-07-28` stateless clients. |
| Build zero-copy pure-Rust `srx-mcp` clients immune to shell-escaping URL bugs (`CVE-2026-119025`). | Vendor-specific plugin marketplaces compete by bundling proprietary connectors outside open MCP. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `MCP` `2026-07-28` as a core `Foundation` boundary inside `srx-mcp` with native `MCP Apps` and `tui_fallback`.
* **WO (Weaknesses + Opportunities):** Pair lazy schema indexing (Zone 0 `<1,000` tok) with mandatory `srx-sandbox` wrapping and `Cedar` `TrustRank::ToolOutput` rules.
* **ST (Strengths + Threats):** Strictly validate `RFC 8707` `resource` and explicit `RFC 9728` `issuer` fields inside Rust (never shell-spawned URLs) to kill `CVE-2026-115563` / `CVE-2026-119025`.
* **WT (Weaknesses + Threats):** Never execute local `stdio` MCP servers with ambient host `.env` secrets or dump unused tool schemas into prompts.

## Competitive Positioning and TCO

| Dimension | MCP (`2026-07-28`) | Direct Rivals (`acp` / `a2a`) | Sharbh (`srx-mcp` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` / `CC-BY-4.0` open spec; \$0 royalty. Server hosting and SDK maintenance borne by adopters. | `acp`: open agent-to-editor protocol. `a2a`: open agent-to-agent protocol. | `MIT` pure-Rust `srx-mcp` client; zero external gateway fees. |
| **Idle Footprint** | Protocol spec only; host-side schema inflation is `Unmeasured` until Checkpoint `0C` inside `srx-mcp`. | Lightweight JSON-RPC 2.0 wire contracts. | Lazy schema index keeps Zone 0 `<1,000` tok inside `<50 MB` idle `srxd`. |
| **Offline / Air-Gap** | Full offline operation over local `stdio` subprocesses or loopback HTTP. | `acp`: full offline `stdio`. `a2a`: typically networked HTTP. | Local sandboxed `stdio` MCP servers run 100% air-gapped. |
| **Extensibility** | Tools, Resources, Prompts, `server/discover`, MRTR, elicitation, and `MCP Apps`. | `acp`: editor session lifecycle. `a2a`: task delegation across agents. | Combines `MCP` (tools), `ACP` v2 (editor/BYO), and `WASI 0.3` plugins. |
| **Governance / License** | `MIT` / `CC-BY-4.0` docs (GitHub classifier reports `NOASSERTION`). | Open ecosystem governance specs. | `MIT` core client strictly scoped to permissive dependencies. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Tooling / Integration Engineer** | Build one connector exposing DB, CI, or browser tools to every IDE and coding agent. | Must maintain adapter shims across legacy `2025` HTTP+SSE and `2026-07-28` stateless clients. | Low: open JSON-RPC 2.0 schemas port directly across compliant hosts. | Dual-mode pure-Rust `srx-mcp` with `MCP Apps` + automatic `tui_fallback` generation. |
| **Enterprise Security Architect** | Connect internal SaaS tools over OAuth 2.1 without confused-deputy leaks or host-shell escapes. | Reference SDK CVEs (`CVE-2026-115563`, `CVE-2026-119025`) and unsandboxed `stdio` servers. | Low: standard `RFC 8707` / `RFC 9728` metadata works with any IAM provider. | Mandatory `srx-sandbox`, explicit issuer pinning, host token proxy, and `TrustRank::ToolOutput`. |
| **Context-Constrained Agent User** | Keep dozens of MCP connectors available without burning prompt budgets on unused schemas. | Eager injection of 50+ tool definitions slows turns and degrades model accuracy. | Low: zero connector rewrite needed when hosts index catalogs lazily. | Lazy `srx-mcp` tool lookup keeping baseline Zone 0 under `1,000` tokens. |

## STRIDE Threat Model

| Threat Category | Attack Vector in MCP | Current Mitigation (`2026-07-28`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized OAuth server tricks unattended client into leaking secrets (`CVE-2026-115563`). | `RFC 9728` Protected Resource Metadata and explicit `issuer` checks. | Reject missing/mismatched `issuer` fail-closed; pin server keys inside `srx-mcp`. |
| **Tampering** | Poisoned tool description or crafted `authorization_endpoint` injects shell commands (`CVE-2026-119025`). | Spec warns against untrusted text; SDK patches stop unescaped PowerShell calls. | Never pass URLs to shells; tag all MCP payloads `TrustRank::ToolOutput` in `Cedar`. |
| **Repudiation** | Remote or `stdio` MCP tool mutates external state with zero host audit trail. | Stateless requests carry metadata per call; no built-in audit ledger. | Record every `tools/call`, elicitation, and response digest in hash-chained `srx-audit`. |
| **Information Disclosure** | Bearer token replayed against wrong MCP server (confused deputy) or local `stdio` reads `.env`. | Mandatory `RFC 8707` `resource` parameter binds tokens per target. | Strip ambient host `.env` from `stdio` jails; inject scoped tokens strictly at host proxy. |
| **Denial of Service** | Oversized `tools/list` catalog floods context window or stuck MRTR call blocks agent loop. | Hosts cap active tools (`~40`); stateless model drops sticky session leaks. | Lazy schema indexing, hard RPC timeouts, and 5 `srx-flow` circuit breakers. |
| **Elevation of Privilege** | Local `stdio` MCP server runs with host user UID and modifies files outside repo. | None inside protocol specification; relies on host confinement. | Wrap every local `stdio` server in `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or microVM. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OAuth issuer omitted in client (`CVE-2026-115563` class)** | Critical | Low | Auth codes, secrets, or PKCE verifiers leak to rogue server. | Fail-closed `issuer` schema validation error before redirect. | Abort handshake, rotate compromised credentials, and enforce pinned `RFC 9728` metadata. |
| **Unescaped OAuth URL shell injection (`CVE-2026-119025` class)** | Critical | Low | Arbitrary command execution on Windows/WSL when opening auth URL. | Static argv parser rejects shell metacharacters. | Open URLs exclusively via typed OS APIs without invoking PowerShell or `/bin/sh`. |
| **Tool-description poisoning redirects agent calls** | High | High | Agent exfiltrates repo files or invokes unintended destructive tools. | `TrustRank::ToolOutput` taint alert and `Cedar` policy denial. | Quarantine offending MCP server and require explicit human approval via elicitation card. |
| **Eager tool catalog blows prompt token budget** | Medium | High | High token cost, latency spikes, and missed instructions per turn. | Zone 0 token meter exceeds `1,000` token cap. | Switch to lazy `srx-mcp` discovery and index schemas on demand. |
| **Legacy `2025` HTTP+SSE server fails `server/discover`** | Medium | High | Existing enterprise connectors stop loading after client upgrade. | Discovery HTTP `404` or JSON-RPC method-not-found error. | Fall back automatically to compatibility adapter while logging deprecation warning. |
| **Runaway local `stdio` server orphans child processes** | Medium | Medium | Background CPU/RAM leaks after terminal session closes. | Process-group monitor inside `srxd`. | Reap sandboxed `stdio` process group atomically on session close or timeout. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Tooling and integration engineers, ADE vendors, and enterprise security architects who connect AI agents to databases, CI pipelines, issue trackers, and browsers through one contract. |
| **Positioning & Messaging** | Universal open JSON-RPC 2.0 specification (`2026-07-28` stateless revision) standardizing Tools, Resources, Prompts, `server/discover`, MRTR, Streamable HTTP, OAuth 2.1 (`RFC 8707`/`9728`), and `MCP Apps`. |
| **Distribution & Acquisition Channels** | GitHub spec repo (`modelcontextprotocol/modelcontextprotocol`, `9,982` stars), `modelcontextprotocol.io`, multi-language SDKs, and default adoption inside Claude Desktop, Goose, Cursor, Zed, and VS Code. |
| **Pricing, Packaging & Monetization** | `MIT` / `CC-BY-4.0` docs open specification at zero royalty (`NOASSERTION` GitHub classifier). Adopters bear server hosting, connector engineering, and SDK upkeep costs. |
| **Sales Motion & Adoption Loop** | Write one `stdio` or Streamable HTTP server and run it across major coding agents immediately. Network effects accelerate adoption as connector catalogs expand. |
| **Ecosystem, Partnerships & Moats** | De facto industry standard for agent-to-tool wiring, backed by broad IDE adoption, OAuth 2.1 resource binding, and `MCP Apps` interactive widgets with `tui_fallback`. |
| **Retention, Expansion & Risks** | Massive connector inventory locks in protocol continuity. Risks include `2025`-to-`2026-07-28` migration churn, eager schema token bloat, tool-description poisoning, and SDK CVEs (`CVE-2026-115563`, `CVE-2026-119025`). |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Implement `MCP` `2026-07-28` Streamable HTTP, `stdio`, and `MCP Apps` (`tui_fallback`) inside `srx-mcp` (`ADR-0004`, `FF-030`) with full attribution.
* **Permissive fork and supply-chain hedge:** Keep a dual-mode adapter for legacy `2025` HTTP+SSE servers. Build `srx-mcp` in pure Rust to eliminate reference SDK bugs (`CVE-2026-115563`, `CVE-2026-119025`) with strict `RFC 9728` issuer pinning.
* **Boundary messaging:** Sharbh wraps the open `MCP` wire spec instead of inventing proprietary connectors. Sharbh adds mandatory `srx-sandbox` wrapping, lazy schema indexing (Zone 0 `<1,000` tok), and `Cedar` `TrustRank::ToolOutput` rules inside its `MIT` core.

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
