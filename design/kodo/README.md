# Kodo (`ikamensh/kodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [ikamensh/kodo](https://github.com/ikamensh/kodo)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python CLI orchestrator wrapping external coding-agent CLIs (Claude Code, Cursor, Codex, Gemini CLI) with Git worktree isolation
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kodo** (`ikamensh/kodo`) *(distinct from `OpenKodo/openkodo` desktop IDE and proprietary `.NET` `Kodo IDE`)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikamensh/kodo` | SPDX `MIT` | release `0.5.1` | stars `140` | pushed `2026-09-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Overnight Staged Orchestration
* Breaks large, multi-cycle engineering goals into sequential and parallel stages executed inside isolated Git worktrees so unattended overnight runs avoid working-directory races, lockfile collisions, and partial overwrites.
* Pairs a lower-cost orchestrator loop with specialized worker CLI invocations, keeping each turn focused on one bounded stage rather than degrading a single long context window.

### Role Separation: Architect & Tester Verification
* **Architect role:** Surveys the codebase before implementation and audits worker diffs afterward, rejecting incomplete changes or structural defects (such as leaked process pools or missing resource cleanup) and returning them for rework.
* **Tester role (`kodo test`):** Executes automated test suites and user-simulation flows after implementation to catch functional regressions that structural code review misses.

---

## Architectural Trade-offs & Limitations

* **Python runtime and CLI-wrapper fragility:** Requires a Python environment and shells out to multiple heterogeneous third-party CLIs whose flags, stdout formats, and exit codes drift across versions.
* **Same-host privilege & lack of blind holdouts:** Workers and Architect/Tester verifiers share host OS credentials and repository visibility unless externally containerized, letting a coding agent see or inadvertently modify verification tests.
* **No transactional crash recovery or merge queue:** Lacks persistent WAL lease claiming, idempotent stage retries, structured rollback checkpoints, or a sequential verify-before-merge queue for parallel branches.
* **Unbounded token spend risk:** Unattended overnight retry loops across Architect/Worker/Tester cycles can exhaust API budgets quickly without hard circuit breakers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves the value of splitting overnight autonomous goals into bounded sequential/parallel Git-worktree stages.
* Separates *building* from *critique* and *behavioral testing* via independent Architect and Tester agents that can reject worker diffs before completion.

### How Sharbh Outperforms or Uses It
* **Native staged DAG engine inside `srx-kernel`:** Compiles overnight goals directly into Sharbh's **Task DAG IR** backed by single-writer WAL `srx-kernel.db` with transactional `idempotency_key` + `request_sha256` deduplication, `UNIQUE WHERE released_at IS NULL` single-lease claiming, and 5 persistent SQLite circuit breakers (token spend, retry caps, doom-loop detection) — eliminating Python and fragile CLI scraping.
* **Cryptographically separated verifier roles:** Maps Kodo's Architect role to adversarial fresh-context reviewers in `srx-verify` (`ast-grep-core`, `Z3`, `EGM` drift checks) and maps the Tester role to **`srx-oracle`** in an isolated process/mount namespace returning only `VerificationEnvelope` requirement-ID summaries — preventing reward hacking or test tampering.
* **Deterministic CoW worktrees & Refinery merge queue:** Provisions parallel stages with APFS `clonefile` / Linux `FICLONE` CoW worktrees inside `srx-vcs` and integrates passing branches sequentially through the **Refinery** verify-before-merge queue.
* **Optional external CLI interop:** Retains BYO-subscription access to Claude Code, Codex, or Gemini CLI strictly via stdio **ACP** escape hatches rather than mandatory subprocess wrappers.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python control plane coupled to brittle stdout parsing of external vendor CLIs.
* Shared-filesystem verifiers where coding agents can inspect or alter acceptance tests.
* Unattended overnight loops lacking hard circuit breakers, lease fencing, `HolisticCheckpoint` rollback, or `Cedar` egress controls.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
