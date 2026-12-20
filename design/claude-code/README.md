# Claude Code (Anthropic)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary / closed-source** (Anthropic Commercial Terms; requires Claude subscription or Console API billing; locked to Anthropic Claude models). Open companion specs: `CLAUDE.md`, MCP. **ACP** wrapper `@agentclientprotocol/claude-agent-acp` (formerly `@zed-industries/claude-code-acp`) is **Apache-2.0**.
* **Language / Stack:** TypeScript/Node ecosystem distributed as a **Bun native binary** (platform packages) + `@anthropic-ai/claude-agent-sdk` (TS/Python)
* **Sharbh Verdict:** **Interop** *(optional BYO-subscription ACP/MCP escape hatch via Apache-2.0 `claude-agent-acp`; never Sharbh's primary engine)*
* **Source Entry:** **Claude Code**

---

## Core Concepts & Technical Mechanisms

### Shell-Only OS Sandboxing & Domain-Filtered Proxy
* Confines shell subprocesses using macOS **Seatbelt** and Linux/WSL2 **bubblewrap (`bwrap`)** paired with a `socat`-based domain-filtered network proxy.
* **Important boundary asymmetry:** Native file tools (`Read`/`Edit`/`Write`), local MCP servers, and lifecycle command hooks execute *outside* the shell sandbox, governed by interactive permission modes rather than OS kernel confinement.

### Hooks, Isolated Subagents, Compaction & MCP/ACP
* Provides deterministic lifecycle hooks (`command`, HTTP, `mcp_tool`, prompt hooks in `settings.json`).
* Spawns isolated subagents; plugin-scoped subagents strip raw `hooks` and `mcpServers` frontmatter to prevent privilege escalation from third-party plugins.
* Runs multi-tier **compaction** (budgeting, microcompaction, full compaction) tuned to preserve **prompt caching**, re-injecting essential runtime state post-compaction.
* Native **MCP** client (`stdio`, HTTP/SSE). Connected to ACP hosts via the Apache-2.0 `@agentclientprotocol/claude-agent-acp` adapter while keeping the underlying CLI binary/SDK proprietary.

### Surfaces and Unofficial / Power-User Variations
* **Claude Desktop `Code` tab:** Runs on macOS, Windows, and Linux beta. It provides parallel sessions, diffs, a terminal, and a browser preview.
* **Cloud, IDE, and mobile surfaces:** Includes `claude.ai/code` cloud VMs plus VS Code and JetBrains extensions. Mobile and Remote Control use `--remote-control`, `--rc`, and `BRIDGE_MODE`. Session handoff uses `/teleport` (`--teleport`).
* **Unofficial compile-time flags (npm source-map):** Bun dead-code elimination disclosed five hidden flags. `KAIROS` defines an always-on proactive daemon with `KAIROS_BRIEF`, `KAIROS_CHANNELS` (inbound MCP push), `KAIROS_GITHUB_WEBHOOKS`, and `KAIROS_PUSH_NOTIFICATION`.
* **Hidden agent modes:** `AUTO_DREAM` (`KAIROS_DREAM`) runs idle memory consolidation and self-prune tasks. `ULTRAPLAN` starts a 30-minute subagent for deep plan work. `VOICE_MODE` enables Spacebar push-to-talk input. `BUDDY` adds the `/buddy` companion.
* **Sharbh clean-room equivalents:** Sharbh builds these patterns natively as the `srxd` proactive inbox, the `srx-dream` sleep-time worker, and `srx-voice`.

---

## Architectural Trade-offs & Limitations

* **Closed source & single-vendor lock-in:** Proprietary binary tied strictly to Anthropic Claude models, subscriptions, and commercial terms; zero reusable crates or source auditing.
* **Shell-only sandbox gap:** Leaving native file tools, local MCP servers, and command hooks outside the `bwrap`/Seatbelt boundary exposes host user privileges to confused-deputy or malicious-hook escalation.
* **External ACP shim & Bun binary weight:** Requires an external Node/TS ACP wrapper process (`claude-agent-acp`) driving a bundled Bun executable.
* **No local multi-worktree control plane or blind holdouts:** Focuses on single-session CLI execution (or agent-team prompts) rather than a persistent Rust Task DAG IR, single-lease claiming, sequential Refinery merge queue, or isolated `srx-oracle`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical domain-filtered network egress proxy for shell commands (`bwrap` + `socat` / Seatbelt) and deterministic lifecycle hooks (`settings.json`).
* Stripping raw `hooks`/`mcpServers` from plugin-scoped subagents blocks a real privilege-escalation vector; multi-tier compaction preserves hot prompt caches.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Attached out of process via the Apache-2.0 **`@agentclientprotocol/claude-agent-acp`** stdio adapter behind `srx-sandbox` and Sharbh's single **`AgentPolicyGate`** hop — allowing users with existing Claude subscriptions to run tasks inside Sharbh worktrees without tying Sharbh's core to proprietary binaries.
* **Uniform confinement covering *every* tool, hook, and MCP server:** Eliminates Claude Code's shell-only sandbox asymmetry by confining file tools, local MCP servers, hooks, *and* shell commands inside `srx-sandbox` (`Landlock` + `seccompiler` / `bwrap` / Seatbelt / microVM) with Z3-analyzable `Cedar` policies and a host credential-injecting egress proxy — keeping bearer tokens out of child environments entirely.
* **Vendor-neutral pure-Rust primary engine:** Runs `srx-agent` (`<40 MB` idle RSS) over local models (`srx-llm`) or any BYOK API with multi-tier cache-safe compaction, `SKILL.md` / `AGENTS.md` compatibility, `TrustRank × ActionRisk` memory non-amplification, Task DAG IR, **Refinery** merge queues, and `srx-oracle` blind holdouts.
* **Native daemon, memory, and voice modules:** Sharbh delivers clean-room replacements through the `srxd` proactive inbox, the `srx-dream` sleep-time worker, and `srx-voice`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, closed-source, Anthropic-only primary runtime inside an open `MIT OR Apache-2.0` ADE.
* Shell-only sandboxing that leaves file tools, MCP servers, and command hooks running with ambient host privileges.
* Bundled Bun executable + external Node ACP wrapper as mandatory baseline RAM overhead.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Claude Desktop / Cowork Dossier](../claude-desktop-cowork/README.md)
* [Sandbox Runtime](../sandbox-runtime/README.md)
* [CI Agent Runners (`claude-code-action`)](../ci-agent-runners/README.md)
* [Skill Catalogs (`anthropics/skills`)](../skill-catalogs/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
