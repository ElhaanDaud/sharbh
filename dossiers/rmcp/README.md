# `rmcp`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk)
* **Access & License:** Open-source, **Apache-2.0** (transitioned from MIT under the Model Context Protocol organization; verify exact `LICENSE` tag per crate release via `cargo-deny`)
* **Language / Stack:** Rust (`rmcp` `3.x` / `rmcp-v3.16.0`, upstream crate MSRV `1.88.0`, Tokio async, `rmcp-macros`, `schemars`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rmcp`** (`modelcontextprotocol/rust-sdk`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/rust-sdk` | SPDX `NOASSERTION` | release `rmcp-v3.16.0` | stars `4,264` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Modular Cargo feature graph:** Splits `server`, `client`, `macros`, `transport-io`, `transport-child-process`, and Streamable HTTP transports so client-only builds skip unused code.
* **Single-hop adapter boundary:** Wraps `rmcp` exclusively inside `srx-mcp` so frequent minor-version MCP draft changes never ripple into `srxd`, `srx-kernel`, or UI crates.
* **Pinned binary launch discipline:** Pairs `transport-child-process` with explicit executable paths inside `srx-sandbox`, forbidding unverified `npx -y` or `uvx` auto-downloads.
* **Deduplicated policy stamping:** Routes every outbound MCP call through one `AgentPolicyGate` tagged `srx.policy_applied=true` to stop double PII masking and double token counting.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official Tokio-native `Apache-2.0` Rust MCP SDK (`4,259` stars, `rmcp-v3.16.0`) aligned to `MCP 2026-07-28`. | Protocol codec only — omits `Cedar` authorization, egress proxy, taint tracking, PII masking, and sandboxing. |
| `rmcp-macros` (`#[tool]`, `#[prompt]`) and `schemars` eliminate hand-rolled JSON-RPC and schema drift. | Rapid minor-version MCP draft churn breaks callers unless quarantined behind one internal trait. |
| Clean Cargo feature gates isolate `server`, `client`, `stdio`, and Streamable HTTP transports. | Ecosystem configs push unsafe `npx -y` / `uvx` launchers through `transport-child-process`. |
| Upstream MSRV `1.88.0+` fits smoothly beneath Sharbh's `Edition 2024` / rolling MSRV `1.92.0+` baseline. | GitHub SPDX reports `NOASSERTION` due to layout, requiring per-release `cargo-deny` license checks. |

| Opportunities | Threats |
| :--- | :--- |
| Isolate `rmcp 3.x` strictly inside `srx-mcp` as Sharbh's `Foundation` typed wire codec. | Malicious remote MCP servers inject prompt payloads inside tool schema descriptions during discovery. |
| Route every call through one `AgentPolicyGate` hop (`srx.policy_applied=true`) to eliminate double proxies. | Chaining `rmcp` behind separate uncoordinated MCP proxies causes double PII masking and metric skew. |
| Enforce pinned local binaries inside `srx-sandbox` and trusted HTTPS URLs via the host egress proxy. | Frequent `MCP` OAuth, Streamable HTTP, and elicitation updates increase adapter maintenance load. |
| Tag all returned MCP payloads with `TrustRank` metadata before entering model context windows. | SSRF and transport auth flaws across third-party HTTP MCP servers threaten host credentials. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Wrap `rmcp 3.16.x` behind Sharbh's first-party `srx-mcp` trait so zero raw `rmcp` types leak into `srxd`, `srx-kernel`, or UI crates.
* **WO (Weaknesses + Opportunities):** Enforce single-hop `AgentPolicyGate` (`Cedar` + optional `OPA`), `TrustRank` tagging, and `srx-sandbox` wrapping around every transport.
* **ST (Strengths + Threats):** Keep typed `schemars` validation while banning `npx -y` / `uvx` auto-downloads and untrusted HTTP URLs outside user trust roots.
* **WT (Weaknesses + Threats):** Never deploy a duplicate standalone MCP proxy stack beside `AgentPolicyGate` or trust external tool descriptions as instructions.

## Competitive Positioning and TCO

| Dimension | `rmcp` (`rmcp-v3.16.0`) | Direct Rivals (hand-rolled JSON-RPC / TS SDK) | Sharbh (`srx-mcp` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` Rust crate; \$0 license with minimal boilerplate maintenance. | Hand-rolled: high drift bugs. TS SDK: requires Node/Bun runtime. | `MIT` pure-Rust `srx-mcp` isolating `rmcp 3.x` behind one trait. |
| **Idle Footprint** | Framing latency vs. `postcard` IPC `Unmeasured` until Checkpoint `0E`. | TS SDK: Node/V8 heap overhead per client. | Zero Node sidecar; client-only feature subset inside `srx-mcp`. |
| **Offline / Air-Gap** | 100% offline over `transport-io` and `transport-child-process`. | Offline `stdio` possible, heavier runtime deps in TS/Python. | 100% offline sandboxed `stdio` MCP servers with pinned binaries. |
| **Extensibility** | `#[tool]`, `#[prompt]`, `schemars`, `stdio`, Streamable HTTP (`axum`/`hyper`). | Equivalent wire specs with higher runtime coupling. | Pairs `rmcp` codec with `MCP Apps`, `tui_fallback`, and `Cedar`. |
| **Governance / License** | `Apache-2.0` (crate check via `cargo-deny`; repo `NOASSERTION`). | Mixed MIT/Apache/custom licenses across ecosystems. | `MIT` core repository with strict `cargo-deny` license gate. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Agent Author** | Call and expose typed `MCP 2026-07-28` tools over `stdio` and Streamable HTTP without boilerplate. | Frequent minor-version spec breaks ripple through code if raw `rmcp` types spread. | Low: trait wrapper confines upgrades to one `srx-mcp` crate. | Ready-made `srx-mcp` adapter isolating `rmcp` behind stable internal traits. |
| **Platform Security Lead** | Run external MCP servers without `npx -y` supply-chain pulls, double masking, or SSRF. | Ecosystem docs encourage unpinned launchers and stacked MCP proxy hops. | Low: `.srx/mcp.yaml` pins approved local binaries and URLs cleanly. | Single-hop `AgentPolicyGate` (`srx.policy_applied=true`) + `srx-sandbox`. |
| **IDE Integration Engineer** | Keep tool schemas, Rust types, and elicitation dialogs strictly synchronized across releases. | Prompt-injected descriptions inside discovery payloads threaten model safety. | Low: `schemars` derives standard JSON Schema automatically. | Typed `rmcp-macros` paired with `TrustRank::ToolOutput` taint tracking. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `rmcp` | Current Mitigation (`rmcp-v3.16.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unpinned `npx -y` / `uvx` pulls rogue remote package over `transport-child-process`. | Transport API only; accepts caller-supplied command paths. | Ban auto-downloaders; launch pinned absolute paths verified inside `srx-sandbox`. |
| **Tampering** | Malicious remote MCP server embeds prompt injection inside tool schema description. | `schemars` validates JSON types only, not semantic intent. | Tag all tool descriptions and outputs `TrustRank::ToolOutput` in `Cedar`. |
| **Repudiation** | Double-proxy chain misattributes tool calls or double-counts OTel token metrics. | JSON-RPC notifications and structured error payloads. | Single `AgentPolicyGate` hop stamps `srx.policy_applied=true` into `srx-audit`. |
| **Information Disclosure** | Unredacted tool args send PII/secrets over `transport-streamable-http-*` or SSRF. | Transport decoupling lets host wrap HTTP backend (`reqwest`). | Route HTTP exclusively through host egress proxy with secret/PII redaction. |
| **Denial of Service** | Oversized tool response or stalled HTTP stream ties up Tokio worker tasks. | Async cancellation support and structured protocol errors. | Enforce RPC timeouts, byte caps, and `srx-flow` circuit breakers in `srx-mcp`. |
| **Elevation of Privilege** | Local `stdio` child server inherits host env keys and filesystem write access. | Codec spawns subprocess without OS confinement or policy engine. | Confine every child server in `Tier2OsSandbox` with zero ambient host API keys. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Minor `rmcp` bump breaks workspace builds** | Medium | High | Multiple crates fail to compile after MCP spec update. | Cargo compilation error on changed `rmcp` API. | Confine `rmcp` strictly inside `srx-mcp` so only one adapter updates. |
| **Double proxy causes duplicate masking/billing** | Medium | Medium | Corrupted redacted payloads and inflated OTel token counts. | Missing or duplicate `srx.policy_applied=true` span tag. | Route all calls through single `AgentPolicyGate` hop only. |
| **`npx -y` / `uvx` executes unverified code** | Critical | High | Supply-chain malware runs on developer workstation start. | `.srx/mcp.yaml` static validator rejects auto-downloaders. | Require explicit pinned binary path + SHA-256 inside `srx-sandbox`. |
| **Poisoned tool description hijacks model plan** | High | High | Agent executes unintended destructive tool sequence. | `TrustRank::ToolOutput` check and `Cedar` policy denial. | Quarantine server, surface warning, and require explicit human approval. |
| **Repo `NOASSERTION` hides license drift** | Medium | Low | Non-allowlisted crate enters build during version bump. | `cargo-deny` crate-level `Cargo.toml` license audit failure. | Block release until crate `LICENSE` verifies `Apache-2.0` or allowlisted SPDX. |
| **Remote HTTP MCP triggers SSRF to internal host** | High | Medium | Local metadata or loopback APIs exposed to remote tool. | Host egress proxy blocks private/loopback IP target. | Restrict remote URLs strictly to user-global trust-root allowlist. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust ADE, agent-runtime, and MCP tool-server authors who implement `MCP 2026-07-28` JSON-RPC 2.0 sessions without Node.js or Python sidecars. |
| **Positioning & Messaging** | Official Tokio-native Rust SDK (`rmcp` `3.x`) under `modelcontextprotocol/rust-sdk` that pairs `#[tool]`/`#[prompt]` macros and `schemars` with `stdio` and Streamable HTTP. |
| **Distribution & Acquisition Channels** | `crates.io` (`rmcp`, `rmcp-macros`), `docs.rs`, `modelcontextprotocol/rust-sdk` GitHub (`4,264` stars, `rmcp-v3.16.0`), and official `modelcontextprotocol.io` specs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source SDK crates (moved from `MIT`; repo SPDX reports `NOASSERTION`, verified per release via `cargo-deny`). |
| **Sales Motion & Adoption Loop** | Spec-driven Rust adoption: crate authors enable `server`/`client`/`transport-*` Cargo feature gates beneath `MSRV 1.88.0+` to ship compliant MCP servers and hosts. |
| **Ecosystem, Partnerships & Moats** | Official MCP organization stewardship and tight `axum`/`hyper`/`schemars` integration make `rmcp` the canonical Rust MCP wire codec. |
| **Retention, Expansion & Risks** | Frequent minor-version MCP draft churn breaks raw callers, `NOASSERTION` SPDX needs CI checks, and unpinned `npx -y`/`uvx` examples risk supply-chain and double-proxy bugs. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait attribution:** Adopt `rmcp 3.16.x` as `Foundation` strictly behind Sharbh's `srx-mcp` adapter trait with full `Apache-2.0` attribution verified per release by `cargo-deny`.
* **Supply-chain and fallback hedge:** Isolate `stdio` subprocesses in `Tier2OsSandbox` with pinned executable paths and no `npx -y` or `uvx`. Route every call through single-hop `AgentPolicyGate` (`srx.policy_applied=true`) and tag payloads `TrustRank::ToolOutput`.
* **Boundary messaging:** Wrap `rmcp` inside `srx-mcp` instead of an early fork. Keep rapid MCP OAuth, Streamable HTTP, and elicitation updates quarantined away from `srxd`, `srx-kernel`, and UI crates.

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
