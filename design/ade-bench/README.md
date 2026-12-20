# ADE-bench (`dbt-labs/ade-bench`)

* **Category:** Track 8C — Memory, QA/Browser, SRE, and Evaluation Harnesses (cross-references Track 10 Domain B)
* **Source Repository:** `https://github.com/dbt-labs/ade-bench`
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** Python harness (`ade run`) with Docker / Docker Compose sandboxes, `dbt` projects, `DuckDB`, and `Snowflake` backends.
* **Sharbh Verdict:** **`Interop`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/ade-bench` | SPDX `Apache-2.0` | release `databases` | stars `129` | pushed `2026-09-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Overview

ADE-bench is an open-source analytics and data-engineering benchmark by dbt Labs and Benn Stancil. It adapts Terminal-bench concepts to real `dbt` projects, layered SQL warehouses, and semantic layers. It tests agents on messy tickets instead of isolated text-to-SQL prompts.

### Core Capabilities

* **Isolated container environments:** Runs each task inside a temporary Docker sandbox with real `dbt` project layouts and data engines (`DuckDB` or `Snowflake`).
* **Ticket-shaped prompts:** Tests debugging broken models, SQL refactors, schema errors, and semantic-layer changes under vague user requests.
* **Deterministic test grading:** Marks a task as pass only when all underlying `dbt` tests and warehouse assertions pass after agent edits.
* **Context-protocol measurement:** Evaluates how much `MCP` servers (`dbt-mcp`) and agent skills improve task completion over raw prompts.

---

## Architectural Trade-offs and Limitations

* **Container dependency:** Requires Docker / Docker Compose and external Python tooling (`ade run`).
* **Domain specificity:** Targets `dbt` and warehouse analytics engineering rather than general Rust compilation, terminals, or UI work.
* **Cloud warehouse cost:** Local runs use `DuckDB`, but full Snowflake scenarios need external cloud credentials and budget.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces subjective LLM judges with deterministic `dbt test` and warehouse assertion grading.
* Mirrors real data-team workflows with multi-file `dbt` graphs, macros, and ambiguous tickets.
* Pairs directly with `Apache-2.0` `dbt-mcp` and local `DuckDB` databases for reproducible offline runs.

### How Sharbh Outperforms or Uses It

* **Out-of-process Domain B evaluation (`Interop`):** Sharbh runs ADE-bench from CI or `srx-verify` Tier 2 evals to verify Domain B workflows (`duckdb`, `dbt-mcp`, and `DbBranchProvider`).
* **Local-first storage isolation:** Sharbh pairs `ade-bench` `DuckDB` tasks with read-only analytical connections and worktree database branching (`HolisticCheckpoint`).
* **Zero Python in core:** Sharbh invokes `dbt-labs/ade-bench` strictly as an external test harness, keeping Python and Docker out of Sharbh's `<50 MB` idle daemon.

### Structural Weaknesses Sharbh Refuses to Inherit

* **Mandatory Docker daemon for daily work:** Solo Sharbh users run local `DuckDB` checks without Docker.
* **Subjective grading:** Sharbh keeps ADE-bench's deterministic `Bucket D` test rule across all evaluation suites.
* **Coupled credential handling:** Snowflake eval runs use short-lived proxy credentials, never plaintext environment keys.

---

## References

* [ADE Landscape Matrix](../landscape.md)
* [dbt OSS Dossier](../dbt-oss/README.md)
* [Design Directory Index](../INDEX.md)
