# PR-Agent / Qodo

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Community repo (`The-PR-Agent/pr-agent`) **MIT** *(historical license churn: Apache-2.0 -> AGPL-3.0 -> MIT)*; Qodo platform / Merge Pro **Proprietary**
* **Language / Stack:** **Python** CLI & Git-host actions (PR-Agent); commercial multi-agent SaaS / on-prem platform (Qodo)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **PR-Agent / Qodo** (`The-PR-Agent/pr-agent`, fka `Codium-ai/pr-agent` / `qodo-ai/pr-agent`)

---

## Core Concepts & Technical Mechanisms

PR-Agent automates pull-request workflows over Git host APIs (GitHub, GitLab, Bitbucket, Azure DevOps) using Python prompt pipelines:

* **Command-oriented PR workflows:** Provides `/describe` (auto-generated PR summaries and labels), `/review` (diff commentary and risk grading), `/improve` (inline code suggestions), `/ask` (diff Q&A), and test generation hooks.
* **Token-budgeted diff compression:** Prioritizes changed hunks, trims lockfiles/generated outputs, and sorts files so large PRs fit inside fixed model context windows.
* **Org-wide compliance rules:** Qodo extends open PR-Agent with commercial "Rules and Skills" engines enforcing repository standards across multiple services.

---

## Architectural Trade-offs & Limitations

* **Severe historical license churn:** Moving Apache-2.0 -> **AGPL-3.0** -> community **MIT** means unpinned forks or historical commits carry copyleft risk unless exact commit licenses are audited and pinned.
* **Git-host API coupling:** Operates remotely on serialized PR diffs fetched over REST/GraphQL APIs rather than local worktrees, ASTs, or live LSP/SCIP symbol graphs.
* **Python runtime & latency:** Adds Python packaging/container overhead and ignores local compiler/test signals available immediately inside a developer ADE.
* **Open-core commercial boundary:** Advanced multi-repo indexing and compliance automation live behind proprietary Qodo Merge Pro licensing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical decomposition of review ergonomics into discrete actions (summary generation, risk review, concrete patch suggestion, test generation).
* Pragmatic diff-budgeting heuristics (excluding generated/lock files before prompting models).

### How Sharbh Outperforms or Uses It
* **Built natively in pure Rust inside `ade-sf-worker` + `ade-vcs`:**
  * Generates change summaries, risk scores, inline suggestions, and test-gap lists directly from local `git`/`jj` diffs and immutable `ChangeId` provenance—zero Python runtime, zero Git-host API round-trip required.
  * Replaces heuristic hunk truncation with exact Tree-sitter + SCIP/LSP symbol-subgraph extraction from `ade-index-worker`.
  * Replaces proprietary "Rules and Skills" SaaS with local CAS-pinned `SKILL.md` playbooks, `.ade/taste.md`, and `ast-grep-core` Tier 0 rules enforced uniformly pre-commit, pre-push, and in CI.
* **Direct diff-to-test & merge-queue closure:** Suggested tests run immediately inside an isolated worktree through `ade-oracle` and feed into Sharbh's Refinery merge queue instead of posting passive Markdown comments on a remote PR.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero code or prompt reuse from PR-Agent (eliminating any AGPL-3.0 historical-commit contamination risk).
* Never couples developer review feedback to remote Git-host webhooks or a Python service container.
* Never hides core repo-rule enforcement behind a proprietary enterprise SaaS tier.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
