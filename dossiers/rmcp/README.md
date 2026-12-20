# `rmcp`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk)
* **Access & License:** Open-source, **Apache-2.0** (transitioned from MIT under the Model Context Protocol organization; verify exact `LICENSE` tag per crate release via `cargo-deny`)
* **Language / Stack:** Rust (`rmcp` `3.x` / `rmcp-v3.16.0`, upstream crate MSRV `1.88.0`, Tokio async, `rmcp-macros`, `schemars`)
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
| **Web** | Partial | Supports `transport-streamable-http-server` to mount HTTP/SSE MCP endpoints on `axum` or `hyper`. |
| **Mobile** | Library | Pure-Rust wire codec avoids Node or Python sidecar dependencies. |
| **Tablet** | Library | Shares core Rust crate builds with mobile targets. |
| **TV** | None | Protocol SDK library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default Cargo features (`server`, `macros`):** Enables `ServerHandler` and `rmcp-macros` (`#[tool]`, `#[prompt]`) without extra feature flags.
* **Opt-in `client` feature:** Compiles typed MCP client session logic only for hosts that invoke external tool servers.
* **Transport feature gates:** Isolates `transport-io`, `transport-child-process`, `transport-streamable-http-server`, `transport-streamable-http-client`, and `transport-streamable-http-client-reqwest` dependencies.
* **Spec alignment:** `rmcp v3` tracks the stable `MCP 2026-07-28` specification and replaces legacy SSE-only patterns with Streamable HTTP.
* **SPDX caveat:** GitHub reports `NOASSERTION` because of repository layout; Sharbh verifies crate `Cargo.toml` license fields (`Apache-2.0`) via `cargo-deny`.
* **MSRV requirement:** Upstream `rmcp 3.x` requires Rust `1.88.0+`, which sits below Sharbh's baseline (`Edition 2024`, Cargo resolver `3`, stable `1.100.x`, rolling MSRV `1.92.0+`).

---

## Core Concepts & Technical Mechanisms

`rmcp` (`rmcp-v3.16.0`) is the official Tokio-native Rust SDK for the **Model Context Protocol (MCP)**. It implements typed clients and servers aligned with the stable `MCP 2026-07-28` specification.

* **JSON-RPC 2.0 session lifecycle:** Handles capability negotiation, tool/resource/prompt listing, streaming notifications, cancellations, multi-round-trip requests, result discriminators, and structured errors.
* **`rmcp-macros`:** Procedural macros annotate Rust functions with `#[tool]` and `#[prompt]` to generate `schemars` JSON Schema descriptors and dispatch typed arguments.
* **Handler trait split (`server` / `client`):** Separates `ServerHandler` implementations from outbound client session state to keep compile footprints minimal.
* **Streamable HTTP transports:** Feature `transport-streamable-http-server` mounts session-managed or stateless MCP services on `axum` or `hyper`, while `transport-streamable-http-client` and `transport-streamable-http-client-reqwest` decouple client framing from HTTP backends.
* **Local `stdio` transports:** Provides `transport-io` for server-side `stdin`/`stdout` JSON-RPC framing and `transport-child-process` to spawn local MCP subprocesses from Rust clients.
* **Schema derivation via `schemars`:** Derives JSON Schema parameter validators from Rust types, which reduces drift between code and tool metadata.
* **Modern Rust baseline:** Upstream `rmcp v3` requires Rust `1.88.0+`, fitting cleanly beneath Sharbh's workspace baseline (`Edition 2024`, Cargo resolver `3`, stable `1.100.x`, rolling MSRV `1.92.0+`).

```mermaid
flowchart LR
    Agent["srx-agent / srxd / srx-kernel"] --> Gate["AgentPolicyGate (Cedar + Optional OPA)"]
    Gate --> Adapter["srx-mcp Adapter Trait"]
    Adapter --> Codec["rmcp 3.16.x Codec (client / server / macros)"]
    Codec --> Stdio["transport-io / transport-child-process (srx-sandbox)"]
    Codec --> Http["transport-streamable-http-* (Host Egress Proxy)"]
```

* Confining `rmcp 3.x` strictly inside `srx-mcp` stops minor-version wire breaks from affecting `srxd`, `srx-kernel`, or UI crates.

---

## Release Notes and Feature Evolution

* **`rmcp-v3.16.0` (verified `2026-12-20`, `4,259` stars):** Tracks active MCP specification revisions under `Apache-2.0` after transition from `MIT` under the MCP organization.
* **Modular Cargo feature graph:** Splits `server`, `client`, `macros`, `transport-io`, `transport-child-process`, and Streamable HTTP transports so embedded hosts pay only for needed transports.
* **Macro ergonomics (`rmcp-macros`):** Provides `#[tool]` and `#[prompt]` attribute macros to generate JSON-RPC routing and `schemars` descriptors directly from Rust functions.
* **Rapid minor-version churn:** Incorporates MCP OAuth, Streamable HTTP, structured output, and elicitation revisions, which requires one internal adapter boundary.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Feature `server` (default) | Cargo | Enables `ServerHandler` trait to host MCP tools | Disabled in client-only `srx` sub-binaries |
| Feature `macros` (default) | Cargo | Exports `#[tool]` and `#[prompt]` via `rmcp-macros` | Confined inside `srx-mcp` adapter crate |
| Feature `client` | Cargo | Enables typed client session negotiation and calls | Enabled inside `srx-agent` MCP host |
| Feature `transport-io` | Cargo | Uses server-side `stdin`/`stdout` JSON-RPC framing | Spawned inside `srx-sandbox` with pinned paths |
| Feature `transport-child-process` | Cargo | Spawns local MCP child processes from Rust clients | Launches pinned binaries only inside `srx-sandbox` |
| Feature `transport-streamable-http-server` | Cargo | Exposes Streamable HTTP/SSE server endpoint | Routed through host egress proxy and TLS policy |
| MSRV `1.88.0` | Toolchain | Upstream minimum Rust compiler release | Satisfied by Sharbh rolling MSRV `1.92.0+` |

---

## Developer Workflow Analysis

1. **Tool server registration:** Operators register pinned local binaries or approved HTTP URLs in `.srx/mcp.yaml` without `npx -y` or `uvx` auto-downloads.
2. **Typed capability handshake:** `srx-mcp` negotiates capabilities and maps tool schemas into `AgentPolicyGate` before any model calls a tool.
3. **Single-hop policy enforcement:** Every MCP call passes one `Cedar` deny-wins gate tagged `srx.policy_applied=true` to avoid duplicate masking or double counting.
4. **Taint-tracked tool returns:** Responses from external MCP servers carry explicit `TrustRank` metadata so untrusted strings never alter policy or prompts.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `4,259` GitHub stars (`modelcontextprotocol/rust-sdk`, release `rmcp-v3.16.0`, pushed `2026-12-20`, SPDX `NOASSERTION`, crate license `Apache-2.0`).
* **MSRV requirement:** Upstream `rmcp 3.x` requires Rust `1.88.0+`, compatible with Sharbh's rolling MSRV `1.92.0+`.
* **Framing latency:** Per-call `stdio` versus Streamable HTTP overhead (and comparison against custom `postcard` IPC) remains `Unmeasured` until Checkpoint `0E`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Wire-protocol codec only; `rmcp` omits `Cedar` authorization, egress proxy rules, `TrustRank` taint tracking, PII masking, and child-process sandboxing.
* **CVEs and advisories:** No major NVD CVE entries exist for `modelcontextprotocol/rust-sdk` as of `2026-12-20`; track MCP transport auth and SSRF advisories closely.
* **Spec-churn breakage (pain point):** Frequent MCP draft revisions break downstream callers unless isolated behind a single internal trait boundary.
* **Double-proxy risk (pain point):** Chaining `rmcp` behind an uncoordinated external MCP proxy risks double PII masking and double-counted OTel token metrics.
* **Untrusted tool descriptions (pain point):** Malicious remote MCP servers can embed prompt injections inside tool schema descriptions during discovery.
* **Unpinned launcher risk (pain point):** Ecosystem configs often invoke `npx -y` or `uvx` over `transport-child-process`, which pulls unverified remote code on session start.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Official, Tokio-native `Apache-2.0` Rust MCP SDK that removes hand-rolled JSON-RPC framing and JSON Schema boilerplate.
* First-class `stdio` and Streamable HTTP transports aligned with `MCP 2026-07-28`.

### How Sharbh Outperforms or Uses It
* **Single-crate `Foundation` isolation:** Wraps `rmcp 3.x` behind Sharbh's first-party `srx-mcp` trait so `srxd`, `srx-kernel`, and UI crates never import raw `rmcp` types.
* **Single `AgentPolicyGate` hop:** Routes every tool invocation through one `AgentPolicyGate` (monotonic deny-wins `Cedar` plus optional OPA), which stamps `srx.policy_applied=true` to stop double masking and double counting.
* **Sandboxed `stdio` and trusted HTTP:** Spawns local `stdio` servers inside `srx-sandbox` with zero host API keys and pinned binaries (never `npx -y` or `uvx`); restricts remote URLs to user-global trust roots via the host egress proxy.
* **`TrustRank` taint tracking:** Tags external tool descriptions and responses as untrusted data before model context entry.

### Structural Weaknesses Sharbh Refuses to Inherit
* No raw `rmcp` types leak across Sharbh workspace boundaries.
* No duplicate standalone MCP proxy stack competes with `AgentPolicyGate`.
* No blind trust in external MCP tool descriptions or unpinned `npx`/`uvx` launchers.

---

## Primary Sources

* [modelcontextprotocol/rust-sdk GitHub repository](https://github.com/modelcontextprotocol/rust-sdk)
* [rmcp crate documentation on docs.rs](https://docs.rs/rmcp/latest/rmcp/)
* [Model Context Protocol specification](https://modelcontextprotocol.io/)
* [rmcp Releases (`rmcp-v3.16.0`)](https://github.com/modelcontextprotocol/rust-sdk/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8B, 17.1, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
