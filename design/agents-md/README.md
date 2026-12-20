# `AGENTS.md`

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [agentsmd/agents.md](https://github.com/agentsmd/agents.md)
* **Access & License:** Open convention (AAIF ecosystem standard, no proprietary lock-in)
* **Language / Stack:** Hierarchical Markdown files (`AGENTS.md`) placed at repo root and subdirectories
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`AGENTS.md`**

---

## Core Concepts & Technical Mechanisms

`AGENTS.md` provides a tool-agnostic, version-controlled Markdown contract for repository instructions, architecture constraints, build/test commands, style rules, and safety boundaries. Its key mechanism is **hierarchical path-scoped inheritance**:

* **Root `AGENTS.md`:** Captures global repository posture, license boundaries, canonical build/test commands, and naming rules.
* **Subdirectory `AGENTS.md`:** Overrides or refines instructions strictly for files under that subtree (e.g., stricter rules inside `crates/srx-sandbox/` or frontend-specific test commands under `web/`).
* **Single neutral filename:** Replaces fragmented vendor-specific files (`CLAUDE.md`, `.cursorrules`, `.windsurfrules`, `COPILOT.md`) with one auditable file tracked in Git.

---

## Architectural Trade-offs & Limitations

* **Context bloat & silent truncation:** Deep monorepos with large `AGENTS.md` chains easily overflow prompt budgets or drown high-priority constraints in stale prose.
* **Prompt-injection vector:** External forks, vendored submodules, or PR branches can sneak malicious instructions into a nested `AGENTS.md` unless treated with explicit trust boundaries.
* **Zero programmatic enforcement:** Markdown statements like "never touch `srxd` from `kube-rs`" cannot enforce themselves; they require pairing with `cargo tree` CI gates, `Cedar` policies, or `ast-grep-core` rules.
* **Drift from live reality:** Commands and paths documented in `AGENTS.md` rot silently as repositories refactor.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Universal, zero-dependency, git-diffable convention readable by both humans and every major coding agent.
* Path-scoped hierarchy mirrors monorepo ownership boundaries cleanly.

### How Sharbh Outperforms or Uses It
* **Default hierarchical context loader (`Foundation`) inside `srx-agent`:**
  * Resolves `AGENTS.md` along the active target path chain, deduplicates overlapping rules, and caches parsed sections keyed by `(file_oid, path_scope)`.
  * **Token-budgeted assembly:** Enforces explicit per-level byte/token caps and separates immutable high-priority rules (license/safety boundaries) from lower-priority style notes so critical rules survive compaction.
  * **`TrustRank` tagging on untrusted subtrees:** Flags `AGENTS.md` files originating from forks, submodules, or third-party deps as untrusted data (`TrustRank` ceiling) so nested instructions cannot escalate autonomy, relax egress tiers, or disable `srx-oracle` gates.
  * **Drift verification:** Integrates `EGM`-style `egm-drift-report` checks in `srx-verify` to flag `AGENTS.md` commands, paths, or crate names that no longer match the live repository.
  * **One-way compatibility:** Optionally reads legacy vendor instruction files (`CLAUDE.md`, etc.) as read-only fallback aliases during migration without generating vendor-fragmented files.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never treats arbitrary nested `AGENTS.md` content as privileged security policy—`Cedar` policy and `srx-sandbox` always override Markdown text.
* Never concatenates unbounded directory Markdown trees into every LLM turn without budget caps.
* Never silently trusts instructions inside unreviewed external PRs or third-party submodules.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
