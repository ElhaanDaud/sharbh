# `rmcp`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk)
* **Access & License:** Open-source, **Apache-2.0** *(transitioned from MIT under the Model Context Protocol organization)*
* **Language / Stack:** **Rust** (`rmcp` `3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio async, `rmcp-macros`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rmcp`** (`modelcontextprotocol/rust-sdk`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/rust-sdk` | SPDX `NOASSERTION` | release `rmcp-v3.16.0` | stars `4,259` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embeddable SDK powers Rust CLI MCP clients and local `stdio` tool servers. |
| **TUI** | Library | Tokio-native codec embeds cleanly inside daemon and terminal agent runtimes. |
| **Desktop GUI** | Library | Drives typed MCP tool catalogs and elicitation payloads behind host adapters. |
| **IDE** | Library | Links inside `srx-agent` to connect external IDE and diagnostics MCP servers. |
| **Web** | Partial | Supports `transport-streamable-http-server` for remote HTTP/SSE MCP endpoints. |
| **Mobile** | Library | Pure-Rust wire codec avoids Node/Python sidecar dependencies. |
| **Tablet** | Library | Shares core Rust crate builds with mobile targets. |
| **TV** | None | Protocol SDK library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default Cargo features (`server`, `macros`):** Enables `ServerHandler` and `rmcp-macros` (`#[tool]`, `#[prompt]`) out of the box without extra feature flags.
* **Opt-in `client` feature:** Compiles typed MCP client session logic only for hosts that invoke external tool servers.
* **Transport feature gates (`transport-io`, `transport-streamable-http-server`):** Isolates `stdin`/`stdout` subprocess pipes from Streamable HTTP server dependencies.
* **MSRV `1.88.0` floor:** Requires Rust `1.88.0` or newer, setting the workspace floor above `alacritty_terminal` (`1.85.0`) and `gix` (`1.82.0`).

---

## Core Concepts & Technical Mechanisms

`rmcp` is the official Rust SDK for the **Model Context Protocol (MCP)**, providing typed client and server implementations over both local `stdio` and Streamable HTTP transports:

* **Protocol codec & session lifecycle:** Implements JSON-RPC 2.0 MCP capability negotiation, tool/resource/prompt listing, streaming notifications, cancellation, and structured error mapping.
* **`rmcp-macros`:** Procedural macros generating typed JSON Schema tool descriptors and handlers directly from Rust structs and `schemars`.
* **Transport separation:** Runs over child-process `stdin`/`stdout` (`transport-io`) or Streamable HTTP/SSE (`transport-streamable-http-server`) for remote MCP servers.
* **Handler trait split (`server` / `client`):** Separates `ServerHandler` implementations from outbound client session state to keep compile footprints minimal.
* **Schema derivation via `schemars`:** Derives JSON Schema parameter validators from Rust types, reducing manual schema drift between code and tool metadata.

```mermaid
flowchart LR
    Agent["srx-agent Orchestrator"] --> Gate["AgentPolicyGate (Cedar + OPA)"]
    Gate --> Adapter["srx-mcp Adapter Trait"]
    Adapter --> Codec["rmcp 3.16.x Codec (client / server / macros)"]
    Codec --> Stdio["transport-io (Sandboxed stdio Child)"]
    Codec --> Http["transport-streamable-http-server (Egress Proxy)"]
```

---

## Release Notes and Feature Evolution

* **`rmcp-v3.16.0` (verified `2026-12-20`, `4,259` stars):** Tracks active MCP specification revisions under `Apache-2.0` after transitioning from `MIT` under the MCP organization.
* **Modular Cargo feature graph:** Splits `server`, `client`, `macros`, `transport-io`, and `transport-streamable-http-server` so embedded hosts pay only for needed transports.
* **Macro ergonomics (`rmcp-macros`):** Provides `#[tool]` and `#[prompt]` attribute macros to generate JSON-RPC routing and `schemars` descriptors directly from Rust functions.
* **Rapid minor-version churn:** Incorporates evolving MCP OAuth, Streamable HTTP, structured output, and elicitation drafts, requiring an adapter boundary.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Feature `server` (default) | Cargo | Enables `ServerHandler` trait for hosting MCP tools | Disabled in client-only `srx` sub-binaries |
| Feature `macros` (default) | Cargo | Exports `#[tool]` and `#[prompt]` via `rmcp-macros` | Confined inside `srx-mcp` adapter crate |
| Feature `client` | Cargo | Enables typed client session negotiation and calls | Enabled inside `srx-agent` MCP host |
| Feature `transport-io` | Cargo | Uses child `stdin`/`stdout` JSON-RPC framing | Spawned inside `srx-sandbox` with pinned paths |
| Feature `transport-streamable-http-server` | Cargo | Exposes Streamable HTTP/SSE server endpoint | Routed through host egress proxy and TLS policy |
| MSRV `1.88.0` | Toolchain | Minimum supported Rust compiler release | Workspace baseline in root `Cargo.toml` |

---

## Developer Workflow Analysis

1. **Tool server registration:** Operators register pinned local binaries or approved HTTP URLs in `.srx/mcp.yaml` without `npx -y` or `uvx` auto-downloads.
2. **Typed capability handshake:** `srx-mcp` negotiates capabilities and maps tool schemas into `AgentPolicyGate` before exposing tools to any model.
3. **Single-hop policy enforcement:** Every MCP invocation passes one `Cedar` deny-wins gate tagged `srx.policy_applied=true` to avoid duplicate masking or double counting.
4. **Taint-tracked tool returns:** Responses from external MCP servers carry explicit `TrustRank` metadata so untrusted strings never alter policy or prompts.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `4,259` GitHub stars (`modelcontextprotocol/rust-sdk`, release `rmcp-v3.16.0`, pushed `2026-12-20`, transitioned to `Apache-2.0`).
* **MSRV requirement:** Rust `1.88.0` (`rmcp 3.15.x`+), setting the baseline compiler version across Sharbh's MCP integration crate.
* **Framing latency:** Exact per-call `stdio` vs. Streamable HTTP overhead inside `srx-mcp` remains `Unmeasured` until Checkpoint `0E`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Wire-protocol codec only; `rmcp` provides no `Cedar` authorization, no egress proxy, no taint tracking, and no child-process sandbox.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `modelcontextprotocol/rust-sdk` as of `2026-12-20`; track MCP transport auth and SSRF advisories closely.
* **Spec-churn breakage (pain point):** Frequent MCP draft revisions break downstream callers unless isolated behind a single internal trait boundary.
* **Unpinned launcher risk (pain point):** Ecosystem configs often invoke `npx -y` or `uvx`, pulling unverified remote code on every session start.

---

## Architectural Trade-offs & Limitations

* **MSRV floor driver:** `rmcp 3.15.x` requires **Rust `1.88.0`**, setting Sharbh's workspace-wide MSRV floor (superseding `alacritty_terminal`'s `1.85.0` and `gix`'s `1.82.0`).
* **Spec-churn API breaks:** MCP revisions continue evolving rapidly (auth/OAuth, Streamable HTTP, structured outputs, elicitation), producing breaking changes across `rmcp` minor versions.
* **No built-in policy engine:** `rmcp` encodes and decodes wire messages; it does not enforce `Cedar` authorization, `TrustRank` tainting, double-masking prevention, or sandboxed child-process isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Official, Apache-2.0, Tokio-native Rust MCP SDK eliminating hand-rolled JSON-RPC framing and schema derivation boilerplate.
* First-class `stdio` and Streamable HTTP support aligns with Sharbh's external `Interop` strategy for browser QA, memory servers, and SRE tools.

### How Sharbh Outperforms or Uses It
* **Isolated wire-protocol codec behind `srx-mcp` trait inside `srx-agent` (`Foundation`):**
  * Contains all `rmcp 3.x` breaking-change churn inside a single adapter crate so `srxd`, `srx-kernel`, and UI layers never import `rmcp` types directly.
  * **Single `AgentPolicyGate` hop (zero duplicate proxy):** Every tool call flowing through `rmcp` crosses **exactly one** `AgentPolicyGate` combining monotonic deny-wins `Cedar` (`cedar_allow AND !cedar_forbid`) and optional OPA checks, tagged with `srx.policy_applied=true` to prevent double masking or double token counting.
  * **Sandboxed child stdio servers:** Local `stdio` MCP servers spawn inside `srx-sandbox` with zero ambient host API keys; URL-based remote MCP endpoints are restricted to user-global trust roots under Sharbh's host egress proxy.
  * **Zero unpinned launchers:** Refuses to auto-spawn `npx -y` or `uvx` MCP commands; requires explicit pinned binary paths or CAS-verified packages.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never exposes raw `rmcp` client types across the whole Sharbh workspace.
* Never builds a duplicate standalone MCP proxy stack alongside `srx-agent`'s single `AgentPolicyGate`.
* Never trusts tool descriptions or tool responses emitted by external MCP servers without `TrustRank` taint tracking.

---

## Primary Sources

* [MCP Rust SDK GitHub Repository](https://github.com/modelcontextprotocol/rust-sdk)
* [Model Context Protocol Specification](https://modelcontextprotocol.io)
* [rmcp Crate Docs](https://docs.rs/rmcp)
* [rmcp Releases (`rmcp-v3.16.0`)](https://github.com/modelcontextprotocol/rust-sdk/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
