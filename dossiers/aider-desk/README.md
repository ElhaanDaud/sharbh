# AiderDesk

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [hotovo/aider-desk](https://github.com/hotovo/aider-desk)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript (Electron desktop app), Node.js, Git worktrees, MCP client, Python Aider runtime bridge
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hotovo/aider-desk` | SPDX `Apache-2.0` | stars `1,502` | release `v1.0.420-beta.185` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Adds CLI flags such as `--background` and `--project-dir` for task dispatch. |
| **TUI** | None | Desktop GUI wrapping terminal Aider sessions. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app with collapsible project tab groups. |
| **IDE** | Companion | Embedded diff and file review panel; pairs alongside external editors. |
| **Web** | None | Local desktop workspace. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI background flags:** `--background` and `--project-dir` launch tasks across projects without focusing the desktop window.
* **Worktree symlink sharing:** Configures path symlinks (`node_modules`, `vendor`) to map shared dependency trees into isolated worktrees.

---

## Core Concepts and Technical Mechanisms

* **Project and `Task` hierarchy:** Splits repositories into Projects and isolated Tasks executed on separate Git worktrees.
* **Updated Files inline review:** Centralizes changed files with `Side-by-Side`, `Unified`, and `Compact` diff views; clicking lines queues batch change requests.
* **MCP server and `Skills` discovery:** Connects `MCP` servers with OAuth flows, manifest verification, and automatic reusable `Skills` discovery.
* **Memory API and Extensions API:** Exposes cross-task memory persistence plus custom extension UI cards directly inside Settings.
* **Real-time tool streaming:** Migrated to AI SDK v7 for streaming bash output and tool-call execution live.
* **Broad provider catalog:** Native support for OpenAI, Anthropic, Mistral, LiteLLM, Synthetic, and OpenCode ZEN without manual OpenAI-compatible shims.

```mermaid
flowchart LR
    Gui["AiderDesk (Electron + TS)"] --> Proj["Projects and Tasks"]
    Proj --> Wt["Git Worktrees (symlinked node_modules)"]
    Proj --> Mem["Memory API + Extensions"]
    Proj --> Mcp["MCP Servers + Skills (OAuth)"]
    Wt --> Bridge["Python Aider Bridge + AI SDK v7"]
    Bridge --> Diff["Updated Files (Side-by-Side / Unified / Compact)"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.420-beta.185` (`2025-10-21`):** Latest tagged GitHub release on `hotovo/aider-desk`. Key milestones across `2025` beta discussions include AI SDK v7 streaming upgrade, background Python dependency initialization for faster startup, `Updated Files` batch line-comment requests, MCP Skills discovery with OAuth, worktree dependency symlinking, and direct provider support (Mistral, LiteLLM, OpenCode ZEN).

---

## Application Settings, Keybindings, and Configuration Schema

* **Global MCP config:** `~/.aider-desk/mcp-servers.json` defines user-wide MCP servers.
* **Project MCP config:** `<projectDir>/.aider-desk/mcp-servers.json` applies repository-scoped overrides suitable for Git tracking.
* **Worktree settings:** Configures shared symlinks (`node_modules`, `vendor`) per project.
* **Network and proxy settings:** Configures HTTP/HTTPS proxy routing for enterprise environments.
* **Voice and provider settings:** Selects audio inputs, STT models, LLM providers, and per-extension settings cards.

---

## Developer Workflow Analysis

1. **Fast startup:** App launches desktop UI immediately while initializing Python Aider dependencies in the background.
2. **Task creation:** Developer creates a Task inside a Project tab group; AiderDesk creates a Git worktree and symlinks `node_modules`.
3. **Live execution:** Developer watches real-time bash and tool-call streams while MCP servers supply project `Skills`.
4. **Batch diff review:** Developer opens `Updated Files`, switches between `Side-by-Side`, `Unified`, or `Compact`, clicks lines to request edits, and submits batch feedback.
5. **Cross-task recall:** Agent queries persistent Memory API across tasks.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Electron + Node.js + Python subprocess stack incurs high baseline RAM compared to pure Rust).
* **GitHub traction:** `1,502` stars on `hotovo/aider-desk` (`Apache-2.0`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Symlinks shared `node_modules` / `vendor` across worktrees and loads project-scoped `.aider-desk/mcp-servers.json`; OS kernel confinement for Aider Python subprocesses is not enforced by default.
* **CVEs and advisories:** No AiderDesk-specific CVEs disclosed as of `2026-12-20`.
* **User pain points:** Heavy Electron + Python runtime stack; tagged releases paused since `2025-10-21` beta; symlinked dependencies allow one task to mutate another task's `node_modules`.

---

## Architectural Trade-offs and Limitations

* **Three-runtime footprint:** Electron + Node.js + Python increases install size, memory usage, and startup fragility.
* **Shared mutable symlinks:** Symlinking `node_modules` breaks strict isolation if an agent runs package installs.
* **Project MCP trust risk:** Loading `<projectDir>/.aider-desk/mcp-servers.json` requires explicit fail-closed trust gating.

---

## How Sharbh Surpasses or Uses This

### What Makes AiderDesk Effective Today

* Clean `Updated Files` batch line-comment workflow (`Side-by-Side`, `Unified`, `Compact`).
* Dual global/project MCP files plus extension configuration cards and background dependency warmup.

### How Sharbh Outperforms or Uses It

* **Single pure-Rust binary (`srxd` + `srx-ui`):** Replaces Electron + Node + Python with one native `Rust` stack under `<50 MB` idle RSS (`ADR-0001`, `ADR-0002`).
* **CoW worktrees instead of mutable symlinks (`srx-vcs`):** Replaces writable `node_modules` symlinks with APFS/Btrfs/ReFS Copy-on-Write clones (`FF-009`).
* **Fail-closed project MCP trust (`srx-sandbox` + `srx-policy`):** Never auto-starts repo-defined MCP servers before cryptographic trust approval (`ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-runtime Electron + Node + Python desktop bloat.
* Mutable symlinked dependency trees shared across parallel agent tasks.
* Auto-trusting repository-committed MCP server configurations.

---

## Primary Sources

* [hotovo/aider-desk Repository](https://github.com/hotovo/aider-desk)
* [hotovo/aider-desk Releases](https://github.com/hotovo/aider-desk/releases)
* [Hotovo AiderDesk Overview](https://hotovo.com)

---

## Cross-References

* [Aider Dossier](../aider/README.md)
* [GitKraken Kepler Dossier](../gitkraken-kepler/README.md)
* [Conductor Dossier](../conductor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
