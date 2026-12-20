# Kodo (`ikamensh/kodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ikamensh/kodo](https://github.com/ikamensh/kodo)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** CLI orchestrator wrapping external coding-agent CLIs (`Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, `Kimi`, `Kiro`) with Git worktree isolation
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kodo** (`ikamensh/kodo`) *(distinct from `OpenKodo/openkodo` desktop IDE and proprietary `.NET` `Kodo IDE`)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikamensh/kodo` | SPDX `MIT` | release `0.5.1` | stars `140` | pushed `2026-09-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kodo is an `MIT`-licensed Python CLI orchestrator built to turn unattended overnight windows into staged, multi-agent engineering cycles across isolated Git worktrees.

* **Overnight staged orchestration:** Splits multi-hour engineering goals into bounded sequential and parallel stages so unattended runs avoid monolithic context decay.
* **Three operating modes:** Ships `Goal`, `Improve`, and `Test` pipelines covering codebase survey, feature planning, implementation, and verification gates.
* **Role separation (Architect / Worker / Tester):** Assigns planning and diff rejection to an `Architect`, code edits to `Workers`, and execution validation to a `Tester`.
* **Architect diff rejection:** Surveys the repo before implementation and rejects worker diffs exhibiting leaks, missing cleanup, or incomplete requirements.
* **Tester simulation role (`kodo test`):** Runs automated test suites and user-simulation flows after implementation to catch functional regressions missed by review.
* **Multi-CLI backend routing:** Shells out to external harnesses including `Claude Code`, `Cursor` (Composer), `OpenAI Codex`, `Gemini CLI`, `Kimi`, and `Kiro`.
* **Git worktree isolation:** Executes parallel worker tasks inside separate Git worktrees on dedicated branches sharing one `.git` store to prevent collisions.
* **Resumable cycle logs:** Persists stage state and execution logs on disk so interrupted multi-hour runs resume without restarting from scratch.
* **Lower-cost director pattern:** Pairs a lighter orchestrator loop with specialized worker CLI calls per bounded stage.
* **Away-time review output:** Summarizes completed stages and rejected attempts for human inspection once the operator returns.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Python CLI (`kodo`) supporting `goal`, `improve`, and `test` workflows. |
| TUI | Not shipped | Streaming terminal logs only; no full-screen interactive TUI dashboard. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Wrapper target | Invokes `Cursor` CLI externally; no first-party editor extension. |
| Web | Not shipped | No hosted web dashboard. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Subcommands & modes:** `kodo test` drives verification suites; goal and improve workflows coordinate Architect/Worker/Tester stages over Git worktrees.
* **Backend credentials:** Inherits API keys and CLI logins directly from installed external binaries (`claude`, `codex`, `gemini`, `cursor`, `kimi`, `kiro`).
* **Name disambiguation:** Unrelated to `OpenKodo/openkodo` desktop IDE or commercial `.NET` `Kodo IDE`.

---

## Architecture

```mermaid
flowchart LR
    Goal["User Goal (Overnight Window)"] --> Dir["Kodo Python Orchestrator (0.5.1)"]
    Dir --> Arch["Architect Role (Survey & Diff Audit)"]
    Dir --> WT["Git Worktree Isolation"]
    WT --> Workers["External CLIs (Claude / Codex / Gemini / Cursor)"]
    Workers --> Test["Tester Role (kodo test)"]
    Test --> Arch
    Arch --> Logs["Resumable Stage Logs"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `0.5.1` carries `140` GitHub stars with commits pushed `2026-09-26`.
* **Measured runtime benchmarks:** Upstream publishes no quantitative token-spend ceiling, parallel-merge conflict rate, or wall-clock completion benchmarks (`unmeasured` overnight efficiency).
* **Supported CLI count:** Coordinates `6` named external agent backends (`Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, `Kimi`, `Kiro`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Python + CLI-wrapper fragility:** Shells out to 6 external CLIs whose flags, stdout formats, and exit codes drift unpredictably across updates.
* **No blind holdout separation:** Workers, Architects, and Testers share host OS credentials and filesystem visibility unless containerized externally, letting agents inspect or modify tests.
* **No transactional crash recovery:** Lacks single-writer WAL lease claiming, `idempotency_key` deduplication, or a verify-before-merge queue for parallel branches.
* **Unbounded API spend risk:** Unattended overnight retry loops across Architect/Worker/Tester cycles can exhaust budgets without persistent hard circuit breakers.
* **No egress or sandbox defaults:** Relies on external CLIs' own permission prompts without enforcing unified `Cedar` policy or OS-level sandboxes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Demonstrates clean separation between building (`Worker`), structural critique (`Architect`), and behavioral verification (`Tester`) on isolated Git worktrees.
* Keeps overnight context windows bounded by staging work into resumable cycles.

### How Sharbh Outperforms or Uses It

* **Native staged DAG engine (`srx-kernel`):** Compiles overnight goals into Sharbh's `MIT` SQLite **Task DAG IR** (`srx-kernel.db`) with `idempotency_key` + `request_sha256` deduplication, `UNIQUE WHERE released_at IS NULL` single-lease claiming, and 5 persistent circuit breakers.
* **Cryptographically separated verifiers:** Maps Architect review to cold-context `srx-verify` (`ast-grep-core`, `Z3`, EGM checks) and Tester checks to **`srx-oracle`** inside an isolated mount/process namespace emitting only `VerificationEnvelope` summaries.
* **CoW worktrees & Refinery queue:** Provisions stages using APFS `clonefile` / Linux `FICLONE` worktrees inside `srx-vcs` and lands passing branches sequentially through **Refinery**.
* **Optional `ACP` interop:** Retains BYO-subscription access to external CLIs solely via standardized `ACP` bridges rather than brittle stdout scraping.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python control planes scraping unstable stdout formats from external vendor CLIs.
* Shared-filesystem verifiers where coding agents read or tamper with acceptance tests.
* Unattended overnight loops lacking hard spend/doom-loop circuit breakers or `HolisticCheckpoint` rollback.

---

## Primary Sources

* [ikamensh/kodo GitHub repository](https://github.com/ikamensh/kodo)
* [BrightCoding overview of Kodo multi-agent orchestrator](https://brightcoding.dev)
* [Git worktree documentation](https://git-scm.com/docs/git-worktree)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
