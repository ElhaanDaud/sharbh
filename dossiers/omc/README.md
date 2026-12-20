# OMC (`oh-my-claudecode`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-claudecode](https://github.com/Yeachan-Heo/oh-my-claudecode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript and Node.js orchestration wrapper registering lifecycle hooks (`hooks/hooks.json`), `.omc` persistent state, and multi-provider CLI workers (`claude`, `codex`, `gemini`) inside `tmux`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMC (`oh-my-claudecode`)** (`Yeachan-Heo/oh-my-claudecode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-claudecode` | SPDX `MIT` | release `v5.24.0` | stars `41,402` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMC (`v5.24.0`) layers zero-config multi-agent role orchestration over Claude Code using a staged pipeline, specialized personas, `.omc` disk state, and event-driven Node.js hooks.

* **Staged team pipeline:** Enforces `team-plan`, optional `team-prd`, `team-exec`, `team-verify`, and `team-fix` loops so single turns do not conflate planning, coding, and self-grading.
* **Bounded fix cycle concept:** Routes failures from `team-verify` back into `team-fix` before retrying verification rather than stopping with broken diffs.
* **Specialized agent personas:** Ships preset roles covering architect, executor, debugger, designer, QA tester, and security reviewer prompts.
* **Multi-provider CLI workers:** Launches external worker CLIs (`codex`, `gemini`, `claude`) in isolated `tmux` panes for cross-model execution and review.
* **Persistent `.omc` state:** Stores workflow plans, artifacts, and transition logs outside transient chat context to survive auto-compaction.
* **Alternative execution modes:** Offers `Autopilot` (automated end-to-end pipelines), `Execute` (single-agent verified loops), and `Ralph` (persistence retry loops).
* **Lifecycle hooks (`hooks/hooks.json`):** Registers `UserPromptSubmit`, `SessionStart`, and checkpoint scripts executing Node.js helpers automatically on session events.
* **Zero-config onboarding:** Wraps existing Claude Code setups via slash commands such as `/oh-my-claudecode:team` or `/team`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Slash commands and Node.js wrapper scripts running atop Claude Code and `tmux` workers. |
| TUI | Partial | Coordinates multi-pane `tmux` layouts for parallel worker CLIs; no native TUI binary. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Available indirectly wherever Claude Code runs in integrated terminals. |
| Web | None | No web IDE workspace. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Team slash trigger:** `/oh-my-claudecode:team` (or `/team`) launches the staged `team-plan` through `team-fix` workflow.
* **Workspace marker:** `SessionStart` hooks detect `.omc-workspace` markers and perform background npm registry version checks.
* **Hook manifest:** `hooks/hooks.json` wires `UserPromptSubmit`, `SessionStart`, and state-persistence callbacks into Node.js scripts.
* **Companion ecosystem:** Shares design lineage with `oh-my-openagent` (`OmO`) and `tmux`-based multi-CLI orchestration patterns.

---

## Architecture

```mermaid
flowchart LR
  Plan["team-plan + team-prd"] --> Exec["team-exec (Parallel Worktrees)"]
  Exec --> Verify["team-verify (srx-verify + srx-oracle)"]
  Verify -- "Pass" --> Done["Refinery Merge"]
  Verify -- "Fail" --> Fix["team-fix (Circuit Breakers)"]
  Fix --> Verify
```

* Sharbh compiles the four-stage state machine directly inside `srx-kernel` with persistent SQLite circuit breakers and process-isolated verification.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `41,402` GitHub stars, release `v5.24.0`, pushed `2026-12-20`, SPDX license `MIT` (`Yeachan-Heo/oh-my-claudecode`).
* **Runtime footprint:** Adds Node.js hook scripts and `tmux` panes atop external vendor CLIs, raising idle RAM and spawn latency above pure-Rust workers.
* **Benchmark note:** Sharbh contains no measured pass-rate or token-cost comparison between OMC's Node.js loop and `srx-kernel`'s compiled state machine.

---

## Architectural Trade-offs, Security & User Pain Points

* **Wrapper stack overhead:** Layers Node.js scripts and `tmux` panes over proprietary external CLIs (Claude Code), multiplying failure modes and startup cost.
* **Vendor lock-in:** Hooks, flags, and prompt formats depend tightly on Claude Code's CLI contract rather than a model-agnostic daemon.
* **Unbounded retry burn:** Without persistent SQLite circuit breakers, `team-fix` / `team-verify` loops can spin and exhaust API budgets on stuck defects.
* **Prompt-level role separation:** Shared mutable workspace files allow executor and verifier collusion unless isolated by OS mounts and fresh contexts.
* **Unwanted network checks:** `SessionStart` hooks querying the npm registry violate strict offline or air-gapped developer defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear four-stage operational vocabulary (`plan`, `exec`, `verify`, `fix`) that cuts variance compared with free-form single-agent coding loops.
* Proven multi-provider worker delegation across architect, executor, QA, and security roles with persistent `.omc` disk state.

### How Sharbh Outperforms or Uses It
* **Compiled pure-Rust state machine:** Implements `team-plan`, `team-exec`, `team-verify`, and `team-fix` natively inside `srx-kernel` with zero Node.js or Claude Code dependency.
* **5 persistent circuit breakers:** Enforces SQLite-backed fault-signature, retry, stall, and budget breakers inside `srx-kernel.db` (never rewound by rollback manifests).
* **Process-level verifier isolation:** Executes `team-verify` inside `srx-verify` and `srx-oracle` with read-only mounts and fresh context — blocking executor/verifier collusion.
* **CoW parallel worktrees:** Runs `team-exec` subtasks in isolated `APFS clonefile` / Linux `FICLONE` worktrees joined by Refinery merge checks.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Node.js orchestration wrapper stacked atop closed-source vendor CLIs as primary runtime.
* No unbounded verify/fix loops lacking persistent circuit breakers and probe caps.
* No offline-breaking npm registry checks fired automatically on session start.

---

## Primary Sources

* [Yeachan-Heo/oh-my-claudecode GitHub repository](https://github.com/Yeachan-Heo/oh-my-claudecode)
* [OMC official site and documentation](https://ohmyclaudecode.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 7, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
