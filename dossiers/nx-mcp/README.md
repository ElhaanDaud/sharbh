# Nx + nx-mcp

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nrwl/nx](https://github.com/nrwl/nx)
* **Access & License:** Core framework and `nx-mcp` **MIT** (optional Nx Cloud distributed cache, Nx Agents, and self-healing CI are commercial SaaS)
* **Language / Stack:** TypeScript CLI and plugin ecosystem paired with a Rust core daemon for task scheduling, file hashing, and computation caching
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nx + `nx-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nrwl/nx` | SPDX `MIT` | release `24.1.1` | stars `29,503` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Nx (`24.1.1`) is a polyglot monorepo build and task orchestrator combining a TypeScript plugin layer with a Rust daemon and the official `MIT` `nx-mcp` server.

* **In-memory project graph:** Tracks workspace dependencies and module-boundary lint rules in a background daemon for affected-only execution (`nx affected`).
* **Local and remote computation cache:** Hashes inputs, task flags, and outputs to skip redundant test, lint, and build steps.
* **Lean `nx-mcp` minimal mode:** Exposes dynamic workspace and CI tools (`nx_docs`, `nx_available_plugins`, project graph queries, and Nx Cloud CI failure logs) while keeping static conventions outside MCP tool schemas.
* **Portable agent skills split:** `npx nx configure-ai-agents` writes static workspace instructions into agent skill files instead of bloating dynamic MCP prompt payloads.
* **Transport flexibility:** `nx-mcp` runs over `stdio` by default and supports `--sse --port` HTTP transports for external clients.
* **Affected graph gating:** Limits verification queues to packages impacted by a git diff rather than rebuilding untouched subprojects.
* **Rust core acceleration:** Offloads filesystem hashing, graph calculation, and daemon IPC from Node.js into native Rust modules.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `nx` CLI (`run`, `run-many`, `affected`, `graph`, `configure-ai-agents`) and `nx-mcp` binary. |
| TUI | Partial | Interactive task-runner terminal UI displaying parallel task status and logs. |
| Desktop GUI | None | No standalone desktop app; relies on IDE extensions and browser views. |
| IDE | Full | Official Nx Console extensions for VS Code and JetBrains IDEs with graph explorer. |
| Web | Partial | Interactive local `nx graph` web viewer plus commercial Nx Cloud SaaS dashboard. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Minimal mode toggle:** `--no-minimal` enables additional legacy `nx-mcp` tool definitions beyond the compact default toolset.
* **SSE server mode:** `--sse --port <n>` exposes `nx-mcp` over HTTP SSE instead of local `stdio`.
* **Daemon disable switch:** `NX_DAEMON=false` bypasses the persistent background daemon in constrained CI containers.
* **Cloud opt-out:** `NX_NO_CLOUD=true` disables commercial Nx Cloud communication for offline or air-gapped builds.
* **AI agent setup:** `npx nx configure-ai-agents` generates static convention files and MCP wiring for supported coding agents.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> MCP["nx-mcp (stdio / minimal mode)"]
  Gate --> CLI["nx affected / nx run-many"]
  MCP --> Daemon["Nx Rust Daemon + Project Graph"]
  CLI --> Daemon
  Daemon --> Cache["Local Cache (Offline) / Optional Nx Cloud"]
```

* Out-of-process `stdio` execution keeps Node.js and TypeScript plugins outside `srxd` while adopting Nx's lean-MCP plus static-skill split natively.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `29,503` GitHub stars, release `24.1.1`, pushed `2026-12-19`, SPDX license `MIT` (`nrwl/nx`).
* **Runtime footprint:** Requires Node.js alongside the Rust daemon; adds substantial RAM overhead on pure-Rust repos compared with native Cargo.
* **Benchmark note:** Sharbh contains no measured task-cache latency comparison between `nx affected` and Cargo workspace target caching.

---

## Architectural Trade-offs, Security & User Pain Points

* **Node.js dependency weight:** Even with a Rust core daemon, plugin execution relies heavily on Node.js and `npx`.
* **SaaS coupling for AI CI features:** Self-healing CI loops, distributed task execution, and managed remote caches require commercial Nx Cloud subscriptions.
* **Secondary Rust ergonomics:** Pure-Rust Cargo workspaces rely on community plugins rather than first-class native Cargo scheduling parity.
* **Persistent daemon drift:** Stale background daemon caches occasionally require `nx reset` after branch switches or tool upgrades.
* **Remote cache egress risk:** Misconfigured cloud tokens can push build logs or artifacts externally unless blocked by `NX_NO_CLOUD=true` and host egress rules.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` core and `nx-mcp` server offering accurate affected-only dependency queries for JS/TS and polyglot monorepos.
* Disciplined separation between compact dynamic MCP tools and static portable agent skill files (`configure-ai-agents`).

### How Sharbh Outperforms or Uses It
* **Out-of-process CLI and MCP `Interop`:** For JS/TS or hybrid workspaces using Nx, Sharbh runs `nx` and `nx-mcp` over `stdio` without bringing Node.js into `srxd`.
* **Policy-gated cloud egress:** Routes optional Nx Cloud calls through Sharbh's credential-injecting egress proxy and `Cedar` rules while preserving offline local cache runs.
* **Design lesson adopted natively:** Sharbh mirrors Nx's lean-MCP plus static-skill split inside `srxd` to keep dynamic tool lists compact and token-efficient.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Node.js or TypeScript plugin runtime linked or bundled inside pure-Rust Cargo workflows.
* No commercial SaaS dependency for affected-task execution or local verification queues.
* No bloated MCP tool schemas carrying static documentation that belongs in skill stubs.

---

## Primary Sources

* [nrwl/nx GitHub repository](https://github.com/nrwl/nx)
* [Nx official documentation](https://nx.dev/docs)
* [Nx MCP and AI agents guide](https://nx.dev/features/enhance-ai)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
