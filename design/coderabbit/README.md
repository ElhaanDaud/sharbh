# CodeRabbit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** commercial SaaS, CLI binaries, and IDE extensions (`.coderabbit.yaml` / config schemas and templates published separately under permissive terms; free tier for OSS/limited local runs)
* **Language / Stack:** Cloud ingress/workers (e.g., Cloud Run + Cloud Tasks), TypeScript/YAML configuration, sandboxed Rust `ast-grep` + ecosystem linters (`clippy`, `golangci-lint`, `eslint`) + LLM reasoning agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeRabbit** (Platform, IDE Extension, CodeRabbit CLI)

---

## Core Concepts & Technical Mechanisms

CodeRabbit combines deterministic static tooling with sandboxed LLM reasoning over a repository-wide code graph, exposed both as a Git host PR bot and as a local pre-push CLI.

* **Hybrid deterministic + agentic pipeline:** Executes `ast-grep` structural rules, language linters, and security scanners inside a sandbox first, then passes findings alongside a repo shell (`cat`, `grep`, `ast-grep`) to LLM review agents to filter noise and check logic issues.
* **Cross-file repository graph:** Resolves symbol dependencies, call sites, and commit history beyond the raw PR diff hunk so behavioral regressions in callers surface during review.
* **Local pre-push CLI (`coderabbit review --uncommitted` / `--committed` / `--agent`):** Runs reviews before `git push` and emits structured findings consumable by CLI coding agents and MCP clients.
* **Configurable repo rules:** Reads `.coderabbit.yaml` / `.coderabbit.config.ts` path instructions and tone/strictness filters.

---

## Architectural Trade-offs & Limitations

* **Closed-source & cloud-egress dependent:** Source diffs and repository graph context leave the developer machine unless running paid enterprise self-hosted deployments.
* **Rolling rate limits:** Frequent `commit -> push` or local `--uncommitted` loops hit per-developer quotas and block inner-loop iteration.
* **Linter-config sensitivity:** Review depth drops sharply on repositories lacking pre-configured linters or on very large diffs that exceed cloud context budgets.
* **No unified ADE provenance:** Findings live as external PR comments or transient CLI text rather than linking directly into worktree `ChangeId` attestations, blind holdout checks, or local merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated the hybrid formula of pairing Rust `ast-grep` and native linters with a tool-using review agent over a cross-file code graph.
* Pre-push `--agent` mode catches defects before CI round-trips and feeds structured remediation back to coding agents.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust replacement inside `ade-sf-worker` + `ade-index-worker`:**
  1. **Tier 0 (`<200 ms`, zero tokens):** Links MIT `ast-grep-core` directly in-process alongside workspace linters (`clippy`, compiler diagnostics, custom repo rules).
  2. **Cross-file impact graph (local, offline):** Queries `ade-index-worker` (Tree-sitter + SCIP/LSP + PageRank symbol subgraphs) without uploading the repository to a SaaS cloud.
  3. **Tier 1 adversarial subagent review:** Spawns a fresh-context EGM Goldfish reviewer (`ade-agent-worker`) against the minimal symbol subgraph and Tier 0 diagnostics, outputting structured findings attached to immutable `ChangeId` + patch hashes.
  4. **One-click worktree fix handoff:** Findings open directly in an isolated worktree fix task tracked by the Refinery merge queue—zero external PR round-trip.
* **Zero rate limits & offline-ready:** Runs against local models (`ade-llm-worker` / `llama-server`) or BYO endpoints through Sharbh's host egress proxy.
* **Optional external interop:** Teams with paid CodeRabbit seats can still invoke the user-installed `coderabbit` CLI externally via `MCP`/CLI hooks without coupling Sharbh's review pipeline to CodeRabbit.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never uploads private source code or git history to a proprietary review SaaS by default.
* Never gates local pre-push reviews on rolling cloud quotas or external internet connectivity.
* Never copies CodeRabbit's closed backend, prompts, or proprietary CLI binaries (clean-room design grounded in public CLI behavior and `ast-grep-core`).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
