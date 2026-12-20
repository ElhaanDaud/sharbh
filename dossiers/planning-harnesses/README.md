# Planning Harnesses and Loop Frameworks

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Access & License:** Primarily permissive `MIT` and `Apache-2.0` (several entries omit a license field in harvest data)
* **Language / Stack:** Rust, TypeScript, Python, JavaScript, and Shell across CLI tools, Markdown specs, MCP plugins, and proxy layers
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [mrlesk/backlog.md](https://github.com/mrlesk/backlog.md) | [frankbria/ralph-claude-code](https://github.com/frankbria/ralph-claude-code) | [cristianoliveira/funzzy](https://github.com/cristianoliveira/funzzy) | [plasma-ai/fractal](https://github.com/plasma-ai/fractal)
* **Scope:** 20 repositories for task ledgers, spec workflows, loop runners, and context compressors
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `20` repositories (`MIT / Apache-2.0` dominant + unverified harvest entries) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Most tools run as local CLI binaries, shell scripts, or agent slash commands. |
| **TUI** | Partial | Backlog.md, MoAI-ADK, and Funzzy provide terminal views or watch loops. |
| **Desktop GUI** | Partial | Razzant Ouroboros ships a desktop mode. Agy-fast integrates inside desktop IDEs. |
| **IDE** | Partial | Most skill packs load inside Claude Code, Codex, Cursor, or Antigravity sessions. |
| **Web** | Partial | Backlog.md renders a local web board for shared task review. |
| **Mobile** | None | No entry ships a native iOS or Android interface. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Exit-detection loops (`ralph-claude-code`):** Detects completion signals and stalls across repeated CLI agent turns so autonomous loops halt cleanly instead of spinning indefinitely.
* **Quality-ratchet delegation (`toryo`):** Commits incremental improvements and automatically reverts regressions across heterogeneous CLIs (Claude Code, Aider, Gemini CLI, Ollama).
* **Recursive bounded subtasks (`fractal`):** Delegates separable sub-problems with explicit depth, cost, and wall-clock caps to stop runaway fan-out.
* **Transcript search & handoff (`claude-code-tools`):** Indexes past agent sessions using Rust `Tantivy` for fast cross-session recall and compaction avoidance.

---

## Core Concepts and Technical Mechanisms

This group collects 20 planning harnesses, spec frameworks, and loop tools. Each project coordinates tasks, durable Markdown state, context recovery, or edit-verify loops around external coding agents.

```mermaid
flowchart LR
    Spec["Markdown Tasks / Goals (backlog.md / Goal)"] --> Loop["Loop Runner (ralph / fractal / toryo)"]
    Loop --> Agent["External CLI Agent"]
    Agent --> Watch["File Watcher / Tests (funzzy)"]
    Watch --> Ratchet{"Exit / Quality Ratchet"}
    Ratchet -- "Regress" --> Revert["Revert Commit"]
    Ratchet -- "Pass" --> Search["Session Handoff / Tantivy Search"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Backlog.md** | `mrlesk/backlog.md` | Unverified (not in harvest) | TypeScript, Markdown | Stores Git-native Markdown task files with shared CLI, TUI, and web board views. | `awesome-ade.md` |
| **Agent OS** | `buildermethods/agent-os` | Unverified (not in harvest) | Markdown | Defines structured team standards, specs, and workflow guides for consistent code output. | `awesome-ade.md` |
| **Planning with Files** | `othmanadi/planning-with-files` | `MIT` | Shell, Markdown | Saves task plans, test records, and parallel state in Markdown files for context resets. | `topic-coding-agent.json` (28,688 stars) |
| **Claude Code Spec Workflow** | `pimzino/claude-code-spec-workflow` | `MIT` | TypeScript | Enforces staged flows for features (requirements, design, tasks, code) and bug fixes. | `topic-ai-design.json` (3,846 stars) |
| **Loop Engineering** | `cobusgreyling/loop-engineering` | `MIT` | TypeScript | Structures repeatable loops with worktrees, skills, state, and a readiness score. | `awesome-agent-orchestrators.md`, `topic-ai-design.json` (11,943 stars) |
| **Ouroboros (q00)** | `q00/ouroboros` | `MIT` | Python, MCP | Adds interview gates, staged checks, and budgeted evolution loops across 14 runtimes. | `topic-ai-coding-agent.json`, `topic-coding-agent.json` (6,451 stars) |
| **Ouroboros (razzant)** | `razzant/ouroboros` | `MIT` | Python | Runs a general agent with durable identity, memory, reviewed self-edits, and multi-agent links. | `awesome-agent-orchestrators.md`, `awesome-cli-coding-agents.md`, `topic-coding-agent.json` (1,824 stars) |
| **MoAI-ADK** | `modu-ai/moai-adk` | `Apache-2.0` | Rust | Executes plan, code, verify, review, and land steps with parallel worktree lanes and safety hooks. | `topic-agentic-coding.json`, `topic-git-worktree-agent.json` (1,281 stars) |
| **Agent Feed** | `fqmyysjjd/agent-feed` | `MIT` | Python | Turns chat habits into versioned `AGENTS.md`, rules, verification gates, and tool adapters. | `topic-ade.json` (4 stars) |
| **SWE-ATLAS** | `syahiidkamil/ai-agent-software-engineer-atlas` | Unverified (not in harvest) | JavaScript | Shares role rules, background tests, prototype plans, and multi-project memory across CLIs. | `topic-ai-coding-agent.json` (411 stars) |
| **100x Engineer Skill** | `deadinternetstudios/100x-engineer-skill` | `MIT` | JavaScript | Converts prompts into workflows aimed at formal checks and production code output. | `topic-ai-coding-agent.json` (8,132 stars) |
| **Funzzy** | `cristianoliveira/funzzy` | `MIT` | Rust | Provides a deterministic file-watcher edit loop for developers and coding agents. | `topic-agentic-coding.json` (331 stars) |
| **TokenTamer** | `borhen68/tokentamer` | `MIT` | Python | Sits as a proxy that compacts code context in real time to lower API spend. | `topic-ai-coding-agent.json` (132 stars) |
| **agy-fast** | `ink-q/agy-fast` | `MIT` | TypeScript, MCP | Adds an MCP plugin that trims turns, token quota, and upload payloads for Antigravity. | `topic-coding-agent.json` (6,005 stars) |
| **claude-code-tools** | `pchalasani/claude-code-tools` | Unverified (not in harvest) | Rust, Tantivy, Python | Offers session handoff, compaction avoidance, and fast Tantivy search across agent histories. | `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **ralph-claude-code** | `frankbria/ralph-claude-code` | `MIT` | Shell | Development loop for Claude Code with exit detection that recognizes when the work is actually finished. | `awesome-agent-orchestrators.md` (9,751 stars) |
| **toryo** | `JesseRWeigel/toryo` | `MIT` | TypeScript | Trust-based delegation with quality ratcheting that commits improvements and reverts regressions. Chains Claude Code, Aider, Gemini CLI, Ollama. | `awesome-agent-orchestrators.md` (12 stars) |
| **fractal** | `plasma-ai/fractal` | `Apache-2.0` | Python | Loops that recursively delegate separable subtasks to child agents, bounded by configurable depth, cost, and time limits. | `awesome-agent-orchestrators.md` (805 stars) |
| **AgenC Core** | `tetsuo-ai/agenc-core` | `MIT` | TypeScript | Open source agent harness whose Goal mode drives one goal through implementation, testing and an independent review, with any model provider or a local... | `awesome-agent-orchestrators.md` (149 stars) |
| **jinka** | `yegor256/jinka` | `MIT` | JavaScript | 24x7 runner of multiple agents to make one wish to come true, mostly related to GitHub repositories maintenance, like issue triaging, PR reviewing and... | `awesome-agent-orchestrators.md` (22 stars) |

---

## Empirical Metrics and Benchmarks

* **Harvest adoption highlights:** `ralph-claude-code` (`9,751` stars), `agy-fast` (`6,005` stars), `fractal` (`805` stars), `funzzy` (`331` stars) reflect strong demand for deterministic loop control.
* **Loop token burn vs. `srx-kernel`:** Exact spend reduction comparing bounded Task DAG IR leases against repeated shell-loop restarts remains `Unmeasured`.
* **Context-compressor loss rate:** Blind proxy trimming (`tokentamer`) risks stripping type signatures or compiler spans (`Unmeasured` accuracy delta vs. Tree-sitter slicing).

---

## Security Posture, CVEs, and User Pain Points

* **Unbounded loop cost risk:** Shell-wrapped retry loops lacking SQLite circuit breakers burn provider quotas rapidly on stuck tasks.
* **Prompt-only review gates:** Self-declared completion phrases ("DONE") can be forged or hallucinated without external blind holdout verification (`srx-oracle`).
* **Markdown-to-worktree drift:** Plain text task boards desynchronize across concurrent Git branches and rebases.
* **Unverified license metadata:** Some harvest entries (`claude-code-tools`) omit explicit SPDX values, blocking direct code reuse.

---

## Architectural Trade-offs and Limitations

* **Markdown drift without schema checks:** Plain Markdown task files lose sync with Git branches, test runs, and worktree state when parallel agents edit the same repo.
* **No unified sandbox or authority gate:** Prompt-driven skill files rely on model compliance instead of OS-level isolation or Cedar policy enforcement.
* **Fragmented tool adapters:** Each harness maintains separate hooks, slash commands, and config layouts for Claude Code, Codex, Cursor, and Gemini CLI.
* **Self-modification risk:** Unbounded evolution loops and reviewed self-edits lack deterministic holdout proofs (`srx-oracle`) against reward hacking.
* **Proxy latency and blind compression:** External token compressors can drop critical type signatures or error lines when they lack AST awareness.

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **File-backed continuity:** Files store tasks, decisions, and test logs outside volatile chat buffers to survive context compaction.
* **Explicit stage gates:** Separate steps for requirements, design, tasks, execution, and independent review cut speculative code edits.
* **Fast local search and loops:** Rust tools such as `moai-adk`, `funzzy`, and Tantivy search keep iteration loops deterministic and responsive.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Typed task DAG in `srx-orchestrate`:** Sharbh replaces loose Markdown boards with a SQLite and `git`/`jj` backed task graph linked to `ChangeId` and worktrees.
* **AST-aware context compaction:** `srx-context` compresses repo context with Tree-sitter symbol slices instead of blind regex proxies.
* **Blind holdout verification:** `srx-oracle` runs staged, fail-closed verification gates outside agent write permissions so loops cannot game tests.
* **Built-in session search and handoff:** `srx-memory` indexes transcripts with local hybrid search and structured handoff packets across six surfaces.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero prompt-only safety gates that depend on LLM obedience instead of OS sandboxes.
* Zero unverified Markdown task files that diverge from actual worktree revisions.
* Zero multi-vendor script sprawl that duplicates hooks across incompatible CLI tools.
* Zero unverified license imports for tools that omit explicit `MIT` or `Apache-2.0` grants.

---

## Primary Sources

* [mrlesk/backlog.md](https://github.com/mrlesk/backlog.md)
* [frankbria/ralph-claude-code (`MIT`)](https://github.com/frankbria/ralph-claude-code)
* [cristianoliveira/funzzy (`MIT`)](https://github.com/cristianoliveira/funzzy)
* [plasma-ai/fractal (`Apache-2.0`)](https://github.com/plasma-ai/fractal)
* [tetsuo-ai/agenc-core (`MIT`)](https://github.com/tetsuo-ai/agenc-core)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [OpenSpec Dossier](../openspec/README.md)
* [GitHub Spec Kit Dossier](../github-spec-kit/README.md)
* [Superpowers Dossier](../superpowers/README.md)
* [Gas Town and Beads Dossier](../gas-town-beads/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
