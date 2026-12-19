# Closed PR Review Bots

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** commercial SaaS platforms (Bito offers a limited free tier + IDE/CLI plugins; Sourcery offers free tier for OSS; Greptile, Cursor BugBot, Cubic, and Ellipsis are closed commercial products)
* **Language / Stack:** Closed cloud code-graph indexers, vector stores, proprietary AST engines, and Git-host PR bots / autonomous cloud PR agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito**

---

## Core Concepts & Technical Mechanisms

This group covers six proprietary PR review bots whose strongest technical ideas inform Sharbh's native clean-room reviewer:

| Tool | Distinct Mechanism | Trade-off |
| :--- | :--- | :--- |
| **Greptile** | Clones and indexes full repository into cloud vector + code-graph storage to flag cross-file PR impact and architectural drift. | Closed SaaS; requires uploading full repository state. |
| **Cursor BugBot** | Single-pass PR logic, concurrency, and state-mutation bug detector paired with one-click handoff back into Cursor IDE for auto-fix. | Locked to Cursor subscriptions and GitHub PRs. |
| **Sourcery** | Deterministic AST refactoring rules (historically Python-deep) layered with LLM review comments. | Closed engine; weaker outside Python. |
| **Cubic** | Low-noise, concise PR diff review tuned to avoid comment spam. | Cloud-only SaaS with no open core or local mode. |
| **Ellipsis** | Asynchronous cloud agent that responds to PR review threads and pushes follow-up fix commits. | Proprietary cloud runner; no local sandbox custody. |
| **Bito** | Fast PR summaries, inline security checks, and companion IDE chat plugins. | Closed SaaS platform with no reusable open runtime. |

---

## Architectural Trade-offs & Limitations

* **Mandatory cloud code ingestion:** Requires sending full repositories or diffs to third-party servers, conflicting with Sharbh's `Airgap-Local` egress posture and solo offline mode.
* **Editor & VCS lock-in:** Features like BugBot's one-click fix handoff trap developers inside a single proprietary IDE and GitHub PR workflow.
* **No cryptographic provenance or holdout gate:** Comment bots emit advisory prose without linking findings to `ChangeId`, `EvidenceTier`, or reproducible local test failures.
* **Opaque prompts & pricing:** Credit/seat pricing and silent cloud prompt updates prevent reproducible CI quality gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Greptile** shows cross-file graph impact outperforms diff-only prompting.
* **Cursor BugBot** shows one-click transition from a high-signal concurrency/logic finding to a local IDE fix session removes review friction.
* **Sourcery** confirms deterministic AST transforms complement LLM checks, while **Cubic** shows concise, deduplicated noise budgets keep developers reading findings.

### How Sharbh Outperforms or Uses It
* **Clean-room pure-Rust synthesis inside `ade-sf-worker` + `ade-index-worker`:**
  * Replicates **Greptile-style** cross-file impact analysis locally using Tree-sitter + SCIP/LSP + PageRank symbol graphs inside `ade-index.db`—zero cloud cloning.
  * Replicates **BugBot-style** logic/concurrency/state-mutation inspection via focused adversarial subagent lenses backed by `EGM` fresh-context rules and deterministic static checks.
  * Replicates **Sourcery-style** deterministic rewrites cross-language via MIT `ast-grep-core` (`Tier 0 <200 ms`) and LSP code actions.
  * Implements **BugBot/Ellipsis-style** finding-to-fix handoff natively inside Sharbh's workspace: clicking any finding spawns an isolated CoW worktree task (`APFS clonefile` / Linux `FICLONE`), verifies the fix in `ade-oracle`, and queues it in Refinery.
  * Enforces **Cubic-style** signal budgets by deduplicating against Tier 0 hits and suppressing unverified speculative prose outside explicit confidence/evidence thresholds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero proprietary SaaS dependencies, mandatory accounts, or cloud repository mirrors.
* Zero IDE lock-in or GitHub-only review triggers—Sharbh reviews local uncommitted diffs, `jj` revisions, stacked branches, and CI patches identically.
* Zero opaque comment-spam pipelines lacking structured `SARIF 2.1.0` / `EvidenceTier` backing.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
