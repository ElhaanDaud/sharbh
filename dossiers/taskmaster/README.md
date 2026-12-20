# Taskmaster

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [eyaltoledano/claude-task-master](https://github.com/eyaltoledano/claude-task-master)
* **Access & License:** Source-available, **MIT with Commons Clause** (GitHub SPDX `NOASSERTION`; **non-OSI restriction** forbidding commercial resale, bundling in competing products, or paid SaaS hosting)
* **Language / Stack:** **Node.js / JavaScript** CLI (`task-master`, `npx task-master-ai`) and MCP server
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Taskmaster**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eyaltoledano/claude-task-master` | SPDX `NOASSERTION` | release `task-master-ai@0.43.1` | stars `28,641` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Taskmaster (`task-master-ai`) parses Product Requirements Documents (PRDs) into structured JSON subtask graphs consumed by coding agents in Cursor, Claude Code, Windsurf, and Roo Code through CLI commands and MCP tools.

* **Flat JSON task store (`.taskmaster/tasks.json`):** Stores task IDs, titles, descriptions, `status`, `priority`, `dependencies`, and nested `subtasks` arrays as plain JSON on disk.
* **Tiered MCP tool loading (`TASK_MASTER_TOOLS`):** Exposes 3 presets to trim context-window bloat: `Core` (`7` tools), `Standard` (`15` tools), and `All` (`36` tools).
* **Core MCP tool surface:** Ships `get_tasks`, `next_task`, `get_task`, `set_task_status`, `update_subtask`, `parse_prd`, and `expand_task` for baseline loops.
* **Complexity analysis tools:** Standard preset adds `analyze_project_complexity`, `complexity_report`, `expand_all`, `add_subtask`, `remove_task`, `generate`, and `add_task`.
* **Three-role model routing:** Assigns separate `main`, `research`, and `fallback` LLM providers (Anthropic, OpenAI, Gemini, Perplexity, Vertex AI, or Ollama) via `task-master models --setup`.
* **Interactive CLI overrides:** Supports `--set-main=<model>`, `--set-fallback=<model>`, `--codex-cli`, and `--claude-code` flags for OAuth-backed CLI execution.
* **Loop execution runner:** Provides `task-master loop --sandbox` for iterative task progression with optional unattended permission flags.
* **Sequential dependency unlocking:** Queries `next_task` to select pending items whose `dependencies` array reports completed status across sessions.
* **Cross-IDE workflow bridge:** Works uniformly across MCP-capable editors without locking task state inside one vendor's chat transcript.
* **Tag & research extensions:** Full `36`-tool mode adds task tags, dependency validation, and external research connector calls.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Node.js `task-master` binary invoked directly or via `npx task-master-ai`. |
| TUI | Not shipped | Standard CLI output; no full-screen interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP integration | Connects to Cursor, Windsurf, Claude Code, and Roo Code via stdio MCP. |
| Web | Not shipped | No hosted web app. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Environment variables:** `TASK_MASTER_TOOLS` switches between `core` (`7` tools), `standard` (`15` tools), and `all` (`36` tools); reads provider keys for Anthropic, OpenAI, Gemini, Perplexity, and Ollama.
* **CLI flags:** `--setup`, `--set-main`, `--set-fallback`, `--codex-cli`, `--claude-code`, `--sandbox`, and `--dangerously-skip-permissions`.
* **State directory:** `.taskmaster/tasks.json` stores mutable dependency state; community wrappers add VS Code Kanban viewers and shell loop scripts.

---

## Architecture

```mermaid
flowchart LR
    PRD["PRD Markdown File"] --> CLI["task-master CLI / MCP (Node.js)"]
    CLI --> Mode["TASK_MASTER_TOOLS (7 / 15 / 36)"]
    CLI --> Models["main / research / fallback LLMs"]
    CLI --> Store[".taskmaster/tasks.json (Flat JSON)"]
    Mode --> IDE["Cursor / Claude Code / Windsurf / Roo"]
    IDE --> Store
```

---

## Empirical Metrics & Benchmarks

* **MCP tool budget:** Ships explicit tool-count presets of `7` (`Core`), `15` (`Standard`), and `36` (`All`) MCP tools to bound prompt schema overhead.
* **Adoption baseline:** `task-master-ai@0.43.1` holds `28,641` GitHub stars with active commits pushed `2026-12-15`.
* **Measured runtime benchmarks:** Upstream publishes no multi-agent contention, latency, or completion-accuracy benchmarks (`unmeasured` concurrency safety).

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI Commons Clause restriction:** Explicitly forbids bundling Taskmaster into competing commercial tools or offering it as a hosted service, violating Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1).
* **Flat-JSON concurrency races:** Parallel coding agents editing `.taskmaster/tasks.json` simultaneously risk lost updates, stale reads, and corrupted JSON without transactional locking.
* **No worktree or lease isolation:** Tracks logical task IDs without CoW Git worktree leases, idempotency keys, or crash-recovery ownership heartbeats.
* **MCP schema token bloat:** Loading the full `36`-tool preset consumes substantial context tokens on every turn before work begins.
* **Unsafe unattended flag pattern:** Encouraging `--dangerously-skip-permissions` inside `loop` runs bypasses least-privilege tool gating.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers need structured PRD-to-task dependency graphs exposed directly to coding agents across sessions.
* Pioneered practical MCP tool-tiering (`7` / `15` / `36` tools) to manage prompt token budgets.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero source, prompt, template, or package reuse from `eyaltoledano/claude-task-master`.
* **Transactional SQLite Task DAG IR:** Sharbh tracks tasks, edges, leases, and idempotency keys inside `srx-kernel.db` with WAL transactions, CoW worktree isolation, and `srx-oracle` completion verification.
* **Progressive tool disclosure:** `srx-mcp` exposes minimal task-scoped tool schemas dynamically per agent role without manual `TASK_MASTER_TOOLS` env tuning.

### Structural Weaknesses Sharbh Refuses to Inherit

* Introducing `Commons Clause` source-available restrictions into an `MIT` ecosystem.
* Coordinating concurrent parallel agents over unguarded flat JSON files (`.taskmaster/tasks.json`).
* Relying on `--dangerously-skip-permissions` instead of policy-gated sandboxes.

---

## Primary Sources

* [eyaltoledano/claude-task-master GitHub repository](https://github.com/eyaltoledano/claude-task-master)
* [Task Master official website](https://www.task-master.dev)
* [Task Master license (MIT with Commons Clause)](https://github.com/eyaltoledano/claude-task-master/blob/main/LICENSE)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
