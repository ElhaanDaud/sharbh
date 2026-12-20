# ACP (`agentclientprotocol/agent-client-protocol`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [agentclientprotocol/agent-client-protocol](https://github.com/agentclientprotocol/agent-client-protocol) | [agentclientprotocol.com](https://agentclientprotocol.com)
* **Access & License:** Open-source, **Apache-2.0** (co-developed by Zed Industries and JetBrains)
* **Language / Stack:** JSON-RPC 2.0 wire specification over `stdio` / sockets + Rust/TS/Python SDKs (`schema-v1.39.0`, `ACP v2` preview)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentclientprotocol/agent-client-protocol` | SPDX `Apache-2.0` | release `schema-v1.39.0` | stars `4,912` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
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
