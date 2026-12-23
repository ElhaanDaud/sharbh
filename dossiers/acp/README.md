# ACP (`agentclientprotocol/agent-client-protocol`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [agentclientprotocol/agent-client-protocol](https://github.com/agentclientprotocol/agent-client-protocol) | [agentclientprotocol.com](https://agentclientprotocol.com)
* **Access & License:** Open-source, **Apache-2.0** (co-developed by Zed Industries and JetBrains)
* **Language / Stack:** JSON-RPC 2.0 wire specification over `stdio` / sockets + Rust/TS/Python SDKs (`schema-v1.39.0`, `ACP v2` preview)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentclientprotocol/agent-client-protocol` | SPDX `Apache-2.0` | release `schema-v1.39.1` | stars `4,942` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary transport runs JSON-RPC 2.0 over `stdio` between host and external coding-agent binaries. |
| **TUI** | Partial | Any TUI host can drive external ACP agents (`codex`, `gemini-cli`, `claude-agent-acp`, `opencode acp`). |
| **Desktop GUI** | Full | Adopted by Zed, JetBrains IDEs, OpenCode Desktop, and multi-agent orchestrators. |
| **IDE** | Full | Core target surface decoupling IDE buffers/UI from vendor coding-agent runtimes. |
| **Web** | Partial | Schemas map over WebSocket bridges for remote browser hosts. |
| **Mobile** | Indirect | Driven remotely via host daemons (`srxd` / `srx-relay`). |
| **Tablet** | Indirect | Driven remotely via host daemons. |
| **TV** | None | Protocol layer only. |

### Hidden Flags, Environment Variables, and Wrappers

* **ACP v2 Preview shifts:** Removes the legacy Session Modes API in favor of dynamic **Session Config Options** and trims legacy `v1` client filesystem/terminal execution surfaces.
* **Background work and replay:** `ACP v2` preview adds formal semantics for background tasks, subagents, session close cleanup, and deterministic replay/retry rules.
* **Official adapter wrappers:** `@agentclientprotocol/claude-agent-acp` (Apache-2.0, formerly `@zed-industries/claude-code-acp`), `gemini-cli`, `opencode acp`, and `agy acp` bridge vendor CLIs into ACP hosts.

---

## Core Concepts and Technical Mechanisms

* **LSP-for-Agents boundary:** Applies the same decoupling LSP brought to compilers: any editor hosts any coding agent over typed JSON-RPC 2.0 messages instead of embedding custom vendor SDKs.
* **Session lifecycle and streaming turns:** Standardizes `initialize`, `session/new`, `session/prompt`, `session/cancel`, streaming tool-call updates, permission prompts, and explicit session close (`v2` preview).
* **Session Config Options (`ACP v2`):** Replaces rigid `v1` mode enums with declarative typed config options so agents advertise model selection, reasoning effort, and execution modes uniformly.
* **Permission and elicitation flows:** Routes sensitive tool executions back to the host for interactive approval or structured user input.
* **Hardened client execution boundary (`ACP v2`):** Cleans up legacy `v1` client-side filesystem/terminal delegation surfaces so hosts can tighten sandbox boundaries around untrusted external agents.
* **Schema-first multi-language codegen:** Tracks versioned JSON Schema contracts (`schema-v1.39.0`) generating typed Rust, TypeScript, and Python SDKs.
* **Core lifecycle RPCs:** Standardizes `initialize`, `session/new`, `session/prompt`, and `session/cancel` so editors swap external agents cleanly without custom glue.
* **Official adapter ecosystem:** Ships `@agentclientprotocol/claude-agent-acp` (`Apache-2.0`), `gemini-cli`, `opencode acp`, and `agy acp` wrappers for major vendor CLIs.
* **Background task and replay semantics (`v2`):** Formalizes background subagents, deterministic replay/retry rules, and explicit session-close cleanup inside `ACP v2` preview.
* **Protocol-only trust boundary:** Defines wire messages only — every host remains responsible for OS sandboxing, secret redaction, and orphan process reaping around spawned subprocesses.

```mermaid
flowchart LR
    Host["ADE Host (Zed / JetBrains / Sharbh srxd)"] --> Rpc["JSON-RPC 2.0 (stdio / socket)"]
    Rpc --> Agent1["srx-agent (Native)"]
    Rpc --> Agent2["claude-agent-acp (Apache-2.0)"]
    Rpc --> Agent3["gemini-cli / agy acp"]
    Rpc --> Perm["Host Permission Gate (Cedar)"]
```

---

## Release Notes and Feature Evolution

* **`schema-v1.39.0` (`pushed 2026-12-16`, `4,912` stars, `Apache-2.0`):** Co-developed by Zed Industries and JetBrains, maintaining versioned JSON Schema contracts that generate Rust, TypeScript, and Python SDKs.
* **`ACP v2` preview shifts:** Removes the legacy Session Modes API in favor of typed **Session Config Options**, trims legacy `v1` client filesystem and terminal delegation surfaces, and formalizes background tasks, subagents, session close cleanup, and deterministic replay/retry rules.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | RPC / Field / Adapter | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Wire transport** | JSON-RPC 2.0 over `stdio`, sockets, WebSocket bridge | Primary IDE-to-agent boundary | Optional BYO escape hatch only |
| **Lifecycle RPCs** | `initialize`, `session/new`, `session/prompt`, `session/cancel` | Adds `v2` session close and deterministic replay | Wrapped inside `srx-agent` adapter |
| **Config selectors** | `ACP v2` Session Config Options | Replaces `v1` mode enums with typed model, effort, and mode fields | Mapped to `srx-ui` model/mode bar |
| **Official adapters** | `@agentclientprotocol/claude-agent-acp`, `gemini-cli`, `opencode acp`, `agy acp` | Bridges external CLIs into ACP hosts | Isolated behind `ByoProxyInjected` |
| **Permission & sandbox** | Host permission prompt + OS sandbox | ACP provides wire contract only; host enforces confinement | `srx-sandbox` + `AgentPolicyGate` |

---

## Developer Workflow Analysis

1. **Adapter launch and handshake:** ADE host spawns an external ACP binary inside `srx-sandbox` over `stdio` and runs `initialize`.
2. **Dynamic option discovery:** Host reads `ACP v2` Session Config Options to populate model, reasoning effort, and execution mode selectors uniformly across vendors.
3. **Turn streaming and gating:** Host sends `session/prompt`, renders streaming tool updates, and pauses sensitive calls at its own permission prompt (`Cedar`).
4. **Subagents, cancel, and cleanup:** Agent spawns background subagents under `v2` rules, stops immediately on `session/cancel`, and terminates cleanly on session close so zero orphan processes remain.

---

## Empirical Metrics and Benchmarks

* **Adoption and schema velocity:** `4,912` GitHub stars (`agentclientprotocol/agent-client-protocol`, `schema-v1.39.0`, pushed `2026-12-16`).
* **Transport overhead:** Local `stdio` JSON-RPC 2.0 adds negligible sub-millisecond framing latency compared to multi-second LLM streaming turns; exact Sharbh framing benchmarks remain `Unmeasured` until Checkpoint `0C`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** ACP is a wire protocol only — it does *not* confine the spawned agent subprocess. A malicious or compromised ACP agent runs with whatever OS privileges, env vars, and filesystem mounts the host passes.
* **CVEs and advisories:** No standalone CVE assigned directly to the `agent-client-protocol` schema repo as of `2026-12-20`. Real-world exploits occur in host permission-bypass bugs (for example, shell allowlist bypasses inside Zed) or wrapped vendor CLIs.
* **`v1` -> `v2` migration churn (pain point):** Removing Session Modes API and tightening `v1` client filesystem/terminal surfaces forces host and adapter authors to maintain dual compatibility during the `v2` preview transition.
* **Uneven vendor support (pain point):** Proprietary CLIs vary widely in compaction, replay, elicitation, and permission fidelity behind ACP adapters.
* **Bun/Node adapter weight (pain point):** Wrapping proprietary CLIs often requires an extra Node/TS shim process beside the agent binary.

---

## Architectural Trade-offs and Limitations

* **Protocol without enforcement:** Cannot replace `Landlock`/`Seatbelt`/microVM sandboxing or `Cedar` policy authorization.
* **Lowest-common-denominator capabilities:** Native agent loops expose richer state (KV-cache markers, hash-anchored edits, blind oracle envelopes) than generic ACP messages capture.
* **Subprocess lifecycle management:** Hosts must handle orphan cleanup, stdout corruption from noisy child logs, and protocol skew across third-party adapters.
* **Preview status of `ACP v2`:** Schema fields in `v2` preview continue evolving ahead of final freeze.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Industry-standard `Apache-2.0` protocol co-developed by Zed Industries and JetBrains (`4,912` stars, `schema-v1.39.0`). | Wire contract only — provides zero built-in OS sandbox, `Cedar` policy engine, or secret isolation. |
| Decouples editors from vendor agents cleanly (LSP-for-Agents) with typed Rust, TypeScript, and Python SDKs. | Lowest-common-denominator messages miss native KV-cache markers, hash-anchored edits, and blind oracle envelopes. |
| `ACP v2` preview adds Session Config Options, background tasks, subagents, replay rules, and session-close cleanup. | `v1` -> `v2` transition forces dual compatibility shims across hosts and adapter maintainers. |
| Official adapters (`claude-agent-acp`, `gemini-cli`, `opencode acp`, `agy acp`) preserve BYO-subscription access. | Proprietary CLI wrappers vary in fidelity and often introduce extra Node/Bun shim processes. |

| Opportunities | Threats |
| :--- | :--- |
| Use `ACP v2` inside Sharbh strictly as an optional BYO-subscription escape hatch behind `srx-sandbox`. | Host permission-bypass bugs (not protocol flaws) allow malicious or tricked ACP agents to hit host shells. |
| Pair every external ACP subprocess with `ByoProxyInjected` (`ToolGate: OsSandboxOnly`) or `ByoOAuthEscrow`. | `ACP v2` preview schema churn may break third-party adapters before final freeze. |
| Map `ACP v2` Session Config Options cleanly into `srx-ui` / `srx-tui` model, effort, and mode selectors. | Vendor lock-in pressures could weaken fidelity of official CLI adapters over time. |
| Standardize stdout/stderr separation and process-group cleanup across all Rust ACP host crates. | High-frequency internal daemon-to-UI loops suffer if teams misuse JSON-RPC `stdio` instead of binary IPC. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `ACP v2` (with `v1` adapter fallback) as Sharbh's `Foundation` BYO-subscription interop boundary inside `srx-agent`.
* **WO (Weaknesses + Opportunities):** Keep Sharbh's native `srx-agent` (`NativeCedar`) and binary `srx-proto` IPC (`postcard` over `UDS`) primary so zero fidelity or speed is lost.
* **ST (Strengths + Threats):** Confine every external ACP subprocess inside `srx-sandbox` + `AgentPolicyGate` so host shell-allowlist bugs cannot escalate.
* **WT (Weaknesses + Threats):** Never run Node/TS ACP shims on Sharbh's default pure-Rust path or trust child stdout logs without strict framing isolation.

## Competitive Positioning and TCO

| Dimension | ACP (`schema-v1.39.0` / `v2` preview) | Direct Rivals (`mcp` / `a2a`) | Sharbh (`srx-agent` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` open spec; \$0 royalty. BYO vendor subscriptions billed by respective providers. | `mcp`: `MIT`/`CC-BY-4.0` tool spec. `a2a`: open agent-to-agent spec. | `MIT` pure-Rust core; zero license fee with native `srx-llm` or optional BYO ACP. |
| **Idle Footprint** | Protocol spec only; `stdio` framing overhead inside Sharbh remains `Unmeasured` until Checkpoint `0C`. | JSON-RPC 2.0 wire contracts; extra Node/Bun shim adds overhead when wrapping CLIs. | Native `srx-agent` avoids shim overhead; internal IPC uses binary `postcard` (`srx-proto`). |
| **Offline / Air-Gap** | Transport works 100% offline over local `stdio` or Unix sockets. | `mcp`: offline over `stdio`. `a2a`: mostly HTTP networked. | Full air-gapped native loop; optional local ACP agents run offline. |
| **Extensibility** | `initialize`, `session/*`, `ACP v2` Session Config Options, background tasks, replay rules. | `mcp`: Tools/Resources/Prompts/`MCP Apps`. `a2a`: multi-agent task handoffs. | Combines native `NativeCedar` loop + `MCP` + optional `ACP v2` escape hatch. |
| **Governance / License** | `Apache-2.0` co-developed by Zed Industries and JetBrains. | Open ecosystem governance specs. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **BYO-Subscription Developer** | Use existing Claude, Gemini, or OpenCode subscriptions inside a preferred ADE without vendor lock-in. | Uneven replay/permission fidelity and extra Node/Bun wrapper processes per vendor CLI. | Low: open `ACP` JSON-RPC 2.0 runs inside any compliant host. | Attach existing subscriptions behind `srx-sandbox` (`ByoProxyInjected`) while keeping `srx-ui`. |
| **ADE / Editor Maintainer** | Support multiple coding agents cleanly without maintaining custom proprietary SDK forks. | Must handle `v1` -> `v2` migration churn, noisy stdout logs, and orphan cleanup. | Low: generated Rust/TS/Python SDKs track `schema-v1.39.0` cleanly. | Reuse Sharbh's hardened `srx-agent` ACP host adapter with `Cedar` permission gates. |
| **Security Architect** | Allow external vendor CLIs inside corporate laptops without granting ambient filesystem or secret access. | ACP defines zero sandbox rules; host allowlist bugs expose local shells. | Low: wrap existing CLI adapters without modifying vendor binaries. | Three-tier BYO confinement (`Tier2OsSandbox` / `Tier1MicroVm` + host credential proxy). |

## STRIDE Threat Model

| Threat Category | Attack Vector in ACP | Current Mitigation (`schema-v1.39.0` / `v2`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue or replaced adapter binary impersonates a trusted vendor CLI over `stdio`. | Host configures explicit binary path; no built-in signature scheme. | Pin expected binary digests and isolate adapters inside explicit `Cedar` policy profiles. |
| **Tampering** | Noisy or malicious child writes corrupt bytes to `stdout` or bypasses host shell allowlist. | `ACP v2` trims legacy `v1` client filesystem/terminal delegation surfaces. | Strict frame parser with bounded buffers, `stderr` separation, and `Landlock`/`Seatbelt` jails. |
| **Repudiation** | External ACP agent performs hidden internal tool calls outside host permission prompts. | Streaming tool-call updates and explicit `v2` session close. | Log all RPC frames, permissions, and diff receipts in hash-chained `srx-audit` WAL. |
| **Information Disclosure** | Host passes full environment variables and secrets into spawned ACP adapter subprocess. | None inside protocol specification; relies on host process setup. | Strip host env completely; route egress through `ByoProxyInjected` or `ByoOAuthEscrow`. |
| **Denial of Service** | Cancelled turn leaves orphaned subagents running or hangs `session/cancel`. | `ACP v2` formalizes background task semantics and explicit session close. | Supervise adapters inside OS process groups/cgroups with hard timeout reaping. |
| **Elevation of Privilege** | Compromised ACP subprocess executes arbitrary host commands with user UID. | Protocol relies on host permission prompt and external sandbox. | Enforce mandatory `Tier2OsSandbox` (`ToolGate: OsSandboxOnly`) or `Tier1MicroVm` wall. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Host shell-allowlist bypass with ACP agent** | Critical | Medium | Prompt-injected agent executes unapproved host commands. | Unexpected file write or `Cedar` audit denial alert. | Confine entire ACP process inside `srx-sandbox` writable-path jail + CoW worktree. |
| **`v1` -> `v2` schema mismatch breaks adapter** | Medium | High | Session initialization fails after host or CLI update. | JSON-RPC parse error or missing `Session Config Options`. | Maintain version-negotiated `v2`/`v1` fallback adapter inside `srx-agent`. |
| **Orphaned adapter subprocess lingers after close** | Medium | High | Leaked RAM/CPU and stale file locks after closing tab. | OS process monitor shows detached child after session exit. | Reap entire process group / Job Object atomically on session close or crash. |
| **Child logs pollute JSON-RPC `stdout` stream** | Medium | Medium | Framing parser aborts active agent turn mid-stream. | Invalid JSON line error on `stdio` reader. | Reject malformed frames cleanly, log to `stderr` buffer, and offer turn restart. |
| **Missing native features degrade loop quality** | Low | High | Loss of KV-cache markers, hash-anchored edits, or blind oracle. | Adapter capability matrix flags missing extensions. | Keep pure-Rust `srx-agent` (`NativeCedar`) default; reserve ACP for optional BYO. |
| **Ambient `.env` secrets leak to external adapter** | High | Medium | Vendor CLI uploads unrelated local API keys or SSH paths. | Egress filter or env-sanitization check before spawn. | Clear child env before launch; inject only scoped session credentials via host proxy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ADE and editor maintainers, BYO-subscription developers, and security architects who decouple IDE buffers from external coding-agent runtimes across vendor CLIs. |
| **Positioning & Messaging** | Open `Apache-2.0` "LSP-for-Agents" JSON-RPC 2.0 wire spec (`schema-v1.39.0`, `ACP v2` preview) co-developed by Zed Industries and JetBrains with Session Config Options and background task rules. |
| **Distribution & Acquisition Channels** | GitHub repo (`agentclientprotocol/agent-client-protocol`, `4,923` stars), `agentclientprotocol.com`, generated Rust/TS/Python SDKs, and adapters (`claude-agent-acp`, `gemini-cli`, `opencode acp`, `agy acp`). |
| **Pricing, Packaging & Monetization** | `Apache-2.0` open specification at zero royalty. Developers continue paying respective model vendors directly for BYO subscriptions (`Undisclosed` adapter or host revenues). |
| **Sales Motion & Adoption Loop** | Editors adopt one JSON-RPC 2.0 host contract to unlock multiple vendor agents without custom SDK forks. Users bring existing subscriptions across Zed, JetBrains, and OpenCode Desktop. |
| **Ecosystem, Partnerships & Moats** | Joint Zed and JetBrains stewardship, schema-first multi-language codegen, and official CLI adapters preserving BYO-subscription access for major coding agents. |
| **Retention, Expansion & Risks** | Multi-editor reach sustains adoption. Risks include `v1`-to-`v2` preview schema churn, uneven vendor replay fidelity, extra Node/Bun shim processes, and host shell-allowlist bypass bugs. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Adopt `ACP v2` (with `v1` fallback) as a `Foundation` BYO-subscription boundary inside `srx-agent` with attribution to Zed and JetBrains stewardship.
* **Permissive fork and supply-chain hedge:** Isolate every external ACP binary behind `srx-sandbox`, `AgentPolicyGate`, `ByoProxyInjected` (`ToolGate: OsSandboxOnly`), or `ByoOAuthEscrow`. Pin adapter digests, reap process groups, and separate `stdout`/`stderr` strictly.
* **Boundary messaging:** Sharbh wraps `ACP` only for optional external BYO agents rather than inventing a custom vendor bridge. Sharbh keeps native `srx-agent` (`NativeCedar`) and binary `srx-proto` (`postcard` over `UDS`) primary inside its `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes ACP Effective Today

* Industry-standard `Apache-2.0` protocol jointly backed by Zed and JetBrains that lets developers keep existing BYO subscriptions inside third-party ADEs.
* `ACP v2` preview adds subagents, background jobs, replay rules, and cleaner security boundaries via Session Config Options.

### How Sharbh Outperforms or Uses It

* **`Foundation` interop contract (`srx-agent` / `srx-proto`):** Sharbh adopts `ACP v2` (with `v1` adapter fallback) strictly as an optional BYO-subscription escape hatch — never as its primary internal IPC (`srx-proto` uses framed binary `postcard` over `UDS`).
* **Three-tier BYO confinement:** Every external ACP agent runs behind `srx-sandbox` and `AgentPolicyGate` (`ByoProxyInjected` badged `ToolGate: OsSandboxOnly`, or explicit `ByoOAuthEscrow`), blocking ambient secret exposure.
* **Native Rust engine stays first-class:** `srx-agent` (`NativeCedar`) retains full Task DAG IR, `HolisticCheckpoint`, `TrustRank` memory rules, and `srx-oracle` blind holdouts directly. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Treating external ACP adapters as trusted host processes without OS sandboxing.
* Relying on JSON-RPC `stdio` as the high-frequency internal daemon-to-UI bus.
* Mandatory Node/TS adapter shims on Sharbh's default pure-Rust execution path.

---

## Primary Sources

* [Agent Client Protocol GitHub Repository](https://github.com/agentclientprotocol/agent-client-protocol)
* [Agent Client Protocol Official Docs](https://agentclientprotocol.com)
* [ACP v2 Preview Migration Notes](https://agentclientprotocol.com)
* [JetBrains ACP Overview](https://www.jetbrains.com)

---

## Cross-References

* [MCP Dossier](../mcp/README.md)
* [Zed Dossier](../zed/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [Gemini CLI Dossier](../gemini-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
