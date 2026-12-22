# Taskmaster

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [eyaltoledano/claude-task-master](https://github.com/eyaltoledano/claude-task-master)
* **Access & License:** Source-available, **MIT with Commons Clause** (GitHub SPDX `NOASSERTION`; **non-OSI restriction** forbidding commercial resale, bundling in competing products, or paid SaaS hosting)
* **Language / Stack:** **Node.js / JavaScript** CLI (`task-master`, `npx task-master-ai`) and MCP server
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Taskmaster**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eyaltoledano/claude-task-master` | SPDX `NOASSERTION` | release `task-master-ai@0.43.1` | stars `28,641` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Node.js `task-master` binary invoked directly or via `npx task-master-ai`. |
| **TUI** | None | Standard CLI output; no full-screen interactive terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Connects to Cursor, Windsurf, Claude Code, and Roo Code via `stdio` `MCP`. |
| **Web** | None | No hosted web app. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Environment variables:** `TASK_MASTER_TOOLS` switches between `core` (`7` tools), `standard` (`15` tools), and `all` (`36` tools); reads provider keys for Anthropic, OpenAI, Gemini, Perplexity, and Ollama.
* **CLI flags:** `--setup`, `--set-main`, `--set-fallback`, `--codex-cli`, `--claude-code`, `--sandbox`, and `--dangerously-skip-permissions`.
* **State directory:** `.taskmaster/tasks.json` stores mutable dependency state; community wrappers add VS Code Kanban viewers and shell loop scripts.

---

## Core Concepts & Technical Mechanisms

Taskmaster (`task-master-ai`) parses Product Requirements Documents (`PRDs`) into structured `JSON` subtask graphs consumed by coding agents in `Cursor`, `Claude Code`, `Windsurf`, and `Roo Code` through `CLI` commands and `MCP` tools.

* **Flat `JSON` task store (`.taskmaster/tasks.json`):** Stores task IDs, titles, descriptions, `status`, `priority`, `dependencies`, and nested `subtasks` arrays as plain `JSON` on disk.
* **Tiered `MCP` tool loading (`TASK_MASTER_TOOLS`):** Exposes 3 presets to trim context-window bloat: `Core` (`7` tools), `Standard` (`15` tools), and `All` (`36` tools).
* **Core `MCP` tool surface:** Ships `get_tasks`, `next_task`, `get_task`, `set_task_status`, `update_subtask`, `parse_prd`, and `expand_task` for baseline loops.
* **Complexity analysis tools:** Standard preset adds `analyze_project_complexity`, `complexity_report`, `expand_all`, `add_subtask`, `remove_task`, `generate`, and `add_task`.
* **Three-role model routing:** Assigns separate `main`, `research`, and `fallback` LLM providers (`Anthropic`, `OpenAI`, `Gemini`, `Perplexity`, `Vertex AI`, or `Ollama`) via `task-master models --setup`.
* **Interactive CLI overrides:** Supports `--set-main=<model>`, `--set-fallback=<model>`, `--codex-cli`, and `--claude-code` flags for `OAuth`-backed CLI execution.
* **Loop execution runner:** Provides `task-master loop --sandbox` for iterative task progression with optional unattended permission flags.
* **Sequential dependency unlocking:** Queries `next_task` to select pending items whose `dependencies` array reports completed status across sessions.
* **Cross-IDE workflow bridge:** Works uniformly across `MCP`-capable editors without locking task state inside one vendor's chat transcript.
* **Tag & research extensions:** Full `36`-tool mode adds task tags, dependency validation, and external research connector calls.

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

## Release Notes and Feature Evolution

* **`task-master-ai@0.43.1` (pushed `2026-12-15`, `28,641` stars):** Ships tiered `7`/`15`/`36` `MCP` presets, 3-role model routing, and `loop --sandbox`.
* **License status (`MIT` + `Commons Clause`):** GitHub SPDX reports `NOASSERTION` due to the non-OSI `Commons Clause` commercial-bundling restriction.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from code, prompt, template, and runtime reuse.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `TASK_MASTER_TOOLS` | Env var | `core` (`7`), `standard` (`15`), `all` (`36`) | Progressive disclosure in `srx-mcp` |
| `.taskmaster/tasks.json` | Storage | Mutable flat `JSON` task graph | Transactional `SQLite` `srx-kernel.db` |
| `task-master models --setup` | Routing | `main` / `research` / `fallback` LLMs | Multi-provider `srx-llm` router |
| `--dangerously-skip-permissions` | CLI flag | Bypasses tool permission prompts | Fail-closed `Cedar` + `srx-sandbox` |
| `task-master loop --sandbox` | Runner | Iterative unattended task progression | Worktree DAG + `srx-oracle` gate |

---

## Developer Workflow Analysis

1. **Parse PRD:** Developer runs `parse_prd` to populate `.taskmaster/tasks.json` with dependency edges and subtasks.
2. **Select preset:** Operator sets `TASK_MASTER_TOOLS` (`7`, `15`, or `36` tools) to manage prompt schema token overhead.
3. **Execute tasks:** Agents in `Cursor`, `Claude Code`, or `Windsurf` query `next_task`, edit files, and update flat JSON state.
4. **Sharbh approach:** Tracks tasks, edges, single-lease ownership, and idempotency keys transactionally in `srx-kernel.db` with CoW worktrees (`srx-vcs`), progressive `srx-mcp` schemas, and blind `srx-oracle` checks.

---

## Empirical Metrics and Benchmarks

* **MCP tool budget:** Ships explicit tool-count presets of `7` (`Core`), `15` (`Standard`), and `36` (`All`) `MCP` tools to bound prompt schema overhead.
* **Adoption baseline:** `task-master-ai@0.43.1` holds `28,641` GitHub stars with active commits pushed `2026-12-15`.
* **Measured runtime benchmarks:** Upstream publishes no multi-agent contention, latency, or completion-accuracy benchmarks (`Unmeasured` concurrency safety).

---

## Security Posture, CVEs, and User Pain Points

* **Non-OSI `Commons Clause` restriction:** Explicitly forbids bundling Taskmaster into competing commercial tools or offering it as a hosted service, violating Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1).
* **Flat-JSON concurrency races (pain point):** Parallel coding agents editing `.taskmaster/tasks.json` simultaneously risk lost updates, stale reads, and corrupted `JSON` without transactional locking.
* **No worktree or lease isolation:** Tracks logical task IDs without CoW Git worktree leases, idempotency keys, or crash-recovery ownership heartbeats.
* **MCP schema token bloat (pain point):** Loading the full `36`-tool preset consumes substantial context tokens on every turn before work begins.
* **Unsafe unattended flag pattern:** Offering `--dangerously-skip-permissions` inside `loop` runs bypasses least-privilege tool gating.
* **CVEs and advisories:** No specific NVD CVE entries verified for `task-master-ai@0.43.1` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`28,641` stars, `@0.43.1`); practical `7`/`15`/`36` `MCP` tool tiering; cross-IDE portability over `stdio` `MCP`. |
| **Weaknesses** | Non-OSI `Commons Clause` blocks bundling/SaaS; flat-JSON `.taskmaster/tasks.json` race conditions; zero worktree leases; `--dangerously-skip-permissions` bypasses. |
| **Opportunities** | Delivering transactional `SQLite` Task DAG IR (`srx-kernel.db`) with dynamic progressive tool disclosure in `srx-mcp` under pure `MIT`. |
| **Threats** | Legal breach from `Commons Clause` reuse and corrupted shared task graphs under parallel multi-agent edits. |

### Strategic Takeaways

* **SO:** Store tasks, edges, leases, and idempotency keys inside WAL-transactional `srx-kernel.db` with CoW worktree isolation (`FF-ORC-001`).
* **WO:** Expose minimal role-scoped tool schemas dynamically in `srx-mcp` without manual `TASK_MASTER_TOOLS` env tuning.
* **ST:** Exclude `Commons Clause` code, prompts, and packages strictly via `cargo-deny` and review gates (`ADR-0001`, `ADR-0006`).
* **WT:** Never coordinate concurrent agents over unguarded flat `JSON` files or bypass permissions globally.

---

## Competitive Positioning and TCO

| Dimension | `Taskmaster` (`Commons Clause`) | `Flat YAML/MD` Plan | `Sharbh` (`srx-kernel`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` + `Commons Clause` | Plain text | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `Node.js` CLI + `MCP` proc | Zero daemon | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | With `Ollama` local URL | Local files | Full `AirgapLocal` default | Local-first |
| **Concurrency Safety** | Unguarded flat `JSON` | Manual git merge | WAL `SQLite` leases | Crash-safe DAG |
| **Sharbh Status** | **Disqualified** | Limited | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Lead** | Coordinate parallel subtasks safely. | Flat `JSON` races corrupt state. | Low; import PRD specs directly. | WAL `SQLite` leases + CoW worktrees. |
| **Commercial ADE Builder** | Bundle task planning permissively. | `Commons Clause` bans bundling. | Zero; excluded from Cargo graph. | Unrestricted `MIT` `srx-kernel`. |
| **Cost-Focused Dev** | Trim `MCP` tool-schema token bloat. | `36`-tool preset drains context. | Zero; built-in progressive mode. | Dynamic role-scoped `srx-mcp`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Worker claims task already leased by peer. | None in flat `JSON`. | Atomic single-lease SQLite claim. |
| **Tampering** | Concurrent write corrupts `.taskmaster/tasks.json`. | Manual serialization. | WAL transactions + integrity checks. |
| **Repudiation** | Disputed task status flip without proof. | Mutable `status` field. | Signed `srx-audit.db` + `srx-oracle` gate. |
| **Information Disclosure** | Provider keys leaked in `.env`/logs. | Standard env hygiene. | OS keychain + `srx-redact` masking. |
| **Denial of Service** | `36`-tool schema + retries exhaust context. | Manual preset env var. | Progressive `srx-mcp` + circuit breakers. |
| **Elevation of Privilege** | `--dangerously-skip-permissions` runs bad shell. | User opt-in flag. | Fail-closed `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Commons Clause` contamination in `MIT` core** | Critical | Low | Legal compliance breach | License audit | Reject PR; keep clean-room `MIT` core. |
| **Flat-JSON race loses parallel task updates** | High | High | Duplicate or dropped work | JSON parse error | Transactional `SQLite` DAG (`srx-kernel.db`). |
| **Unsafe `--dangerously-skip-permissions` run** | Critical | Medium | Host file/secret loss | Post-run diff | Default-deny `Cedar` + `srx-sandbox`. |
| **Unbounded `36`-tool schema token tax** | Medium | High | Slow expensive turns | Token monitor | Progressive disclosure in `srx-mcp`. |
| **Premature task marked done without tests** | High | Medium | Broken downstream deps | Build/test fail | Mandatory blind `srx-oracle` gate. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets solo and team developers inside `Cursor`, `Claude Code`, `Windsurf`, and `Roo Code` turning PRDs into structured subtask plans. |
| **Positioning & Messaging** | Positions as an `MCP`-native PRD-to-task planner (`task-master-ai@0.43.1`, `28,641` stars) featuring tiered `7`/`15`/`36` tool presets and 3-role `main`/`research`/`fallback` routing. |
| **Distribution & Acquisition Channels** | Distributes via `eyaltoledano/claude-task-master` on `GitHub`, `npx task-master-ai` on `npm`, `task-master.dev`, and community `VS Code` Kanban wrappers. |
| **Pricing, Packaging & Monetization** | Uses source-available `MIT with Commons Clause` (`SPDX NOASSERTION`), granting `$0` CLI use while barring commercial resale, bundling, or paid SaaS hosting (`Undisclosed` revenue). |
| **Sales Motion & Adoption Loop** | Developers run `npx task-master-ai`, call `parse_prd` to seed `.taskmaster/tasks.json`, tune `TASK_MASTER_TOOLS`, and run `next_task` loops across `MCP` editors. |
| **Ecosystem, Partnerships & Moats** | Built on cross-IDE `stdio` `MCP` portability and multi-provider routing (`Anthropic`, `OpenAI`, `Gemini`, `Perplexity`, `Vertex AI`, `Ollama`). |
| **Retention, Expansion & Risks** | Expands via `36`-tool tag and research workflows; risks include `Commons Clause` legal blocks for ADE builders, flat-JSON parallel races, and `--dangerously-skip-permissions` loops. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Disqualify `Taskmaster` on non-OSI `Commons Clause` bundling bans (`SPDX NOASSERTION`), unguarded `.taskmaster/tasks.json` concurrency races, and `36`-tool schema token bloat.
* **Migration to `MIT` Rust crates:** Import Markdown PRDs into WAL-transactional `srx-kernel.db` Task DAG IR (`FF-ORC-001`) backed by `srx-vcs` CoW worktrees (`ADR-0002`), role-scoped `srx-mcp` discovery (`ADR-0003`), and blind `srx-oracle` gates.
* **Auditability & governance counter-messaging:** Enforce `cargo-deny` exclusion of `Commons Clause` code (`ADR-0001`, `ADR-0006`), replace `--dangerously-skip-permissions` with fail-closed `Cedar` and `srx-sandbox` (`ADR-0007`), and log leases in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers need structured PRD-to-task dependency graphs exposed directly to coding agents across sessions.
* Pioneered practical `MCP` tool-tiering (`7` / `15` / `36` tools) to manage prompt token budgets.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero source, prompt, template, or package reuse from `eyaltoledano/claude-task-master` (`ADR-0001`, `ADR-0006`).
* **Transactional SQLite Task DAG IR:** Sharbh tracks tasks, edges, leases, and idempotency keys inside `srx-kernel.db` with WAL transactions, CoW worktree isolation, and `srx-oracle` completion verification (`ADR-0002`, `ADR-0004`, `FF-ORC-001`).
* **Progressive tool disclosure:** `srx-mcp` exposes minimal task-scoped tool schemas dynamically per agent role without manual `TASK_MASTER_TOOLS` env tuning (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Introducing `Commons Clause` source-available restrictions into an `MIT` ecosystem.
* Coordinating concurrent parallel agents over unguarded flat `JSON` files (`.taskmaster/tasks.json`).
* Relying on `--dangerously-skip-permissions` instead of policy-gated sandboxes.

---

## Primary Sources

* [eyaltoledano/claude-task-master GitHub repository](https://github.com/eyaltoledano/claude-task-master)
* [Task Master official website](https://www.task-master.dev)
* [Task Master license (MIT with Commons Clause)](https://github.com/eyaltoledano/claude-task-master/blob/main/LICENSE)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
