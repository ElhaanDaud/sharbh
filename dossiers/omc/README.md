# OMC (`oh-my-claudecode`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-claudecode](https://github.com/Yeachan-Heo/oh-my-claudecode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js CLI wrapper orchestrating Claude Code subagents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMC (`oh-my-claudecode`)** (`Yeachan-Heo/oh-my-claudecode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-claudecode` | SPDX `MIT` | release `v5.24.0` | stars `41,402` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMC layers zero-config multi-agent role orchestration on top of Claude Code around an explicit staged pipeline:

```mermaid
flowchart LR
    A["team-plan"] --> B["team-exec"]
    B --> C["team-verify"]
    C -- "Pass" --> D["Complete / Merge"]
    C -- "Fail" --> E["team-fix"]
    E --> C
```

* **Role specialization:** Separates planner/architect, parallel executor, and QA/reviewer/security verifier prompts so no single turn conflates architecture with implementation and self-grading.
* **Bounded fix loop:** Routes verification failures through `team-fix` and back into `team-verify` rather than terminating with half-finished diffs.
* **Zero-config onboarding:** Wraps existing CLI sessions with ready-made hooks, prompts, and role definitions.

---

## Architectural Trade-offs & Limitations

* **Node.js/TS wrapper overhead:** Adds an extra runtime layer and process hops around an already external proprietary CLI (Claude Code).
* **Vendor lock-in:** Deeply tied to Claude Code CLI hooks, invocation flags, and prompt idioms rather than a model-agnostic Rust runtime.
* **Unbounded retry burn:** Without kernel-level SQLite circuit breakers, `team-fix <-> team-verify` loops can spin indefinitely and burn API budgets on stuck tasks.
* **Shared mutable state:** Prompt-coordinated agent teams lack transactional leasing and strict OS-enforced read/write separation between executor and verifier.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, intuitive four-stage operational vocabulary (`plan -> exec -> verify -> fix`) that lowers variance compared to free-form single-agent coding loops.
* Demonstrates that explicit verify/fix state transitions catch defects missed by single-pass generation.

### How Sharbh Outperforms or Uses It
* **Compiled pure-Rust `team-plan -> team-exec -> team-verify -> team-fix` state machine in `srx-kernel`:**
  * Removes the Node.js wrapper and Claude Code dependency entirely; works identically with local models (`srx-llm` / `llama-server`), BYO APIs (`genai` / `opencode-ai`), or optional external `ACP` agents.
  * **Hard retry & cost circuit breakers:** Enforces the 5 SQLite-backed circuit breakers in `srx-kernel.db` (non-rewound by rollback manifests) so `team-fix` loops halt deterministically on repeated fault signatures, budget exhaustion, or stalled progress.
  * **Process-level verifier isolation:** Executes `team-verify` inside `srx-verify` + `srx-oracle` with read-only mounts and fresh Goldfish context—eliminating executor/verifier collusion.
  * **Parallel CoW execution:** Runs independent `team-exec` subtasks in isolated `APFS clonefile` / Linux `FICLONE` worktrees joined via Refinery merge checks.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never stacks a Node.js orchestration wrapper on top of a closed-source coding CLI as the primary runtime.
* Never allows unbounded `verify <-> fix` loops without persistent circuit breakers and probe caps.
* Never couples workflow definitions to one model vendor's proprietary CLI flags.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
