# Plandex (`plandex-ai/plandex`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [plandex-ai/plandex](https://github.com/plandex-ai/plandex)
* **Access & License:** Open-source, **MIT** *(not `AGPL`; Plandex Cloud wound down starting October 3, 2025; repo remains open for local/self-hosted BYOK)*
* **Language / Stack:** Go CLI + local Go REST server (60+ endpoints), `Docker Compose` + `PostgreSQL`, `Tree-sitter` project maps (30+ languages)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Plandex** (`plandex-ai/plandex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `plandex-ai/plandex` | SPDX `MIT` | release `cli/v2.2.1` | stars `15,938` | pushed `2025-10-03` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Plandex (`cli/v2.2.1`) is an `MIT`-licensed Go terminal coding engine designed for large multi-file software engineering tasks. Its signature innovation—a cumulative diff review sandbox—isolates AI edits until developers inspect, branch, rewind, or selectively apply them.

* **Cumulative diff review sandbox:** Quarantines multi-file LLM edits inside a staging sandbox separate from working files until explicitly reviewed and applied.
* **Selective apply, rewind, and branching:** Lets developers inspect cumulative diffs, cherry-pick hunks/files, branch alternative plans, or rewind execution states cleanly.
* **`Tree-sitter` project maps (30+ languages):** Extracts classes, signatures, and imports to index large repositories (upstream cites 20M+ token repos) and load targeted slices into an effective context window up to 2M tokens.
* **Configurable model packs:** Pairs different models per role (for example `Claude` for planning and another provider or local `Ollama` for coding/summarization) via JSON model packs.
* **Multi-provider `BYOK` support:** Connects to `Anthropic`, `OpenAI`, `Google AI Studio`/`Vertex`, `Azure`, `AWS Bedrock`, `DeepSeek`, `Perplexity`, and local `Ollama`.
* **Graduated autonomy levels:** Runs from step-by-step confirmation through full-auto command execution and automated build/test debugging loops.
* **Interactive REPL:** Provides fuzzy auto-complete, plan versioning, command shortcuts, and streaming status inside the terminal.
* **Client-server Go architecture:** Splits the terminal CLI from a local Go REST server exposing 60+ HTTP endpoints backed by `PostgreSQL` inside `Docker Compose`.
* **License clarification (`MIT`, not `AGPL`):** Official repository license is permissive `MIT`; Plandex Cloud wound down in October 2025 while local/self-hosted mode stays open.
* **Low post-cloud momentum:** Last pushed commit matches the October 3, 2025 cloud wind-down (`cli/v2.2.1`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary Go `plandex` CLI (`tell`, `diff`, `apply`, `rewind`, `branch`, `repl`) talking to local server. |
| TUI | Partial | Interactive REPL with fuzzy completion and streaming status; no full-screen IDE TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | Terminal-only workflow with no native IDE extension. |
| Web | None | Hosted Plandex Cloud wound down in October 2025; no active SaaS web app. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Self-host stack:** Local deployments run `Docker Compose` bringing up the Go API server plus `PostgreSQL` storage before the CLI connects.
* **Autonomy settings:** Built-in config modes toggle granular human confirmation versus full-auto execution and automatic debug retries on failing shell commands.
* **Model pack selection:** Built-in and custom JSON model packs assign distinct models to planner, coder, builder, and summarizer stages.
* **External protocol gap:** Lacks verified upstream native `MCP` or `ACP` servers (mostly community patches/forks).

---

## Architecture

```mermaid
flowchart LR
  Dev["Developer CLI / REPL (Go)"] --> API["Local Go REST Server (60+ Endpoints)"]
  API --> PG["PostgreSQL (via Docker Compose)"]
  API --> TS["Tree-sitter Project Maps (30+ Languages)"]
  API --> Pack["Model Packs (Claude / OpenAI / DeepSeek / Ollama)"]
  API --> Stage["Cumulative Diff Review Sandbox"]
  Stage --> Apply["Selective Apply / Rewind / Branch"]
```

* Requiring `Docker Compose`, `PostgreSQL`, and a 60-endpoint Go REST server just to stage multi-file edits creates heavy operational friction for solo local developers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `15,938` GitHub stars, release `cli/v2.2.1`, pushed `2025-10-03`, license `MIT`.
* **Context claims:** Upstream advertises indexing 20M+ token repos via `Tree-sitter` maps with effective ~2M token working contexts; Sharbh has not independently reproduced those limits.
* **Daemon weight:** `Go` server + `Docker Compose` + `PostgreSQL` exceeds Sharbh's `<50 MB` idle pure-Rust `srxd` budget substantially.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy local infrastructure:** Demands `Docker Compose` and `PostgreSQL` just to maintain plan state and diff staging on one developer laptop.
* **Stalled post-cloud maintenance:** No upstream pushes recorded after `2025-10-03`, leaving provider adapters, security updates, and protocol standards aging.
* **Missing native `MCP`/`ACP`:** Lacks first-class `MCP` tool server/client parity and `ACP v2` IDE interoperability.
* **Zero OS kernel sandboxing:** Automated debugging executes shell commands without `Landlock`, `seccomp`, Seatbelt, or microVM containment.
* **Disconnected staging state:** Staging buffers sit inside `PostgreSQL` outside Git object storage, audit ledgers, and DB-branch checkpoint manifests.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Cumulative diff review sandbox** protects working trees during large multi-file refactors with selective apply, plan branching, and rewinding.
* `Tree-sitter` structural maps and role-based model packs curb token waste across large codebases.
* Permissive `MIT` license makes the workflow design cleanly inspectable.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust staging sandbox (`srx-vcs`):** Reimplements cumulative diff staging with APFS `clonefile` / Linux `FICLONE` CoW worktrees, shadow-Git pre-turn trees, `ChangeId`-keyed history, and two-phase `HolisticCheckpoint` manifests on single-writer `SQLite` WAL (`srx-kernel.db`)—zero `Go`, `Docker`, or `PostgreSQL`.
* **In-process diff and Refinery apply:** Surfaces staged worktree diffs directly inside Sharbh's `ropey` + `Tree-sitter` editor for selective hunk/file apply and sequential Refinery verify-before-merge gating.
* **Complete isolation and protocol stack:** Pairs `srx-index` (`Tree-sitter` + `SCIP`/`PageRank`) and `srx-llm` routing with native `MCP` (`rmcp`), `ACP`, OS-level `srx-sandbox`, and `srx-oracle` blind holdouts.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Docker Compose` or `PostgreSQL` requirement just to stage local edits.
* No stalled post-cloud Go codebase lacking `MCP`, `ACP`, and kernel sandboxing.
* No disconnected staging buffers outside SQLite session history, audit logs, and DB branch checkpoints.

---

## Primary Sources

* [plandex-ai/plandex GitHub repository](https://github.com/plandex-ai/plandex)
* [plandex-ai/plandex releases (cli/v2.2.1)](https://github.com/plandex-ai/plandex/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
