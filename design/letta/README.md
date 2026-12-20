# Letta (fka MemGPT)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [letta-ai/letta](https://github.com/letta-ai/letta)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** server/runtime (typically backed by Postgres/`pgvector`) + Python/TypeScript SDKs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Letta** (fka MemGPT) (`letta-ai/letta`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `letta-ai/letta` | SPDX `Apache-2.0` | release `0.16.8` | stars `25,777` | pushed `2026-10-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Letta applies an **OS-inspired virtual memory hierarchy** to stateful LLM agents, giving the model explicit tools to manage what stays inside its finite context window:

| Memory Tier | Analogy | Behavior |
| :--- | :--- | :--- |
| **Core Memory** | RAM / registers | Small named text blocks pinned inside the live system prompt; self-edited by the agent via bounded replace/append tools. |
| **Recall Memory** | Page cache / history log | Searchable chronological transcript of prior messages and tool events outside the live window. |
| **Archival Memory** | Disk / database | Long-term semantic vector + keyword store written and queried explicitly via memory-search tools. |

### Surfaces and Agent Harness Update

* **`Letta Code` CLI and harness:** Upstream added `Letta Code` as the active CLI and agent harness surface.
* **Archived `lettabot`:** `Letta Code` replaced the archived `lettabot` surface for local terminal code tasks.

---

## Architectural Trade-offs & Limitations

* **Heavy server duplication:** Running Letta's Python server + Postgres/`pgvector` stack duplicates agent-loop orchestration, tool execution, and state persistence outside a local-first Rust ADE.
* **Self-edit poisoning risk:** Giving an agent unrestricted write access to its own pinned **Core Memory** lets untrusted web/PR/file text persist across sessions and silently rewrite future behavior ("memory injection").
* **No epistemic trust lattice:** Standard Letta blocks do not attach `TrustRank` metadata or require signed declassification before untrusted observations influence privileged actions.
* **Background latency & token spend:** Extra memory-editing tool calls add round-trips and tokens inside tight coding inner loops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean three-tier mental model (`Core` / `Recall` / `Archival`) gives even small-context local models predictable working memory over long engineering projects.
* Explicit tool-driven memory reads/writes are more auditable than opaque black-box RAG pipelines.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust tiered memory inside `srx-agent` + `srx-index`:**
  * Stores **Core** blocks, **Recall** transcripts (FTS5), and **Archival** vectors (`sqlite-vec` / rebuildable index) over local SQLite—zero Python daemon, zero Postgres required.
  * **`TrustRank × ActionRisk` non-amplification lattice:** Every memory record carries `rank = min(source_ranks)`. Content originating from external PRs, web fetches, or untrusted MCP outputs cannot escalate into high-trust Core instructions or authorize privileged actions without a signed, scoped human declassification receipt.
  * **Separate taint-clean compaction & distillation:** Prompt/tool secrets are scrubbed before archival writes; `holdout_derived` entries never enter reusable memory stores or LoRA distillation exports.
  * **Read-only sidecar nudging (`Kibitzer`-style):** Pairs explicit memory tools with a lightweight read-only sidecar that injects concise conflict/staleness reminders without mutating agent prompts silently.
  * **Optional external interop:** Users running an external Letta server can still attach it as an opt-in MCP memory backend.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never runs a persistent Python + Postgres/`pgvector` server just to store local developer/agent memory.
* Never lets untrusted observations write unrestricted text into pinned Core Memory blocks across sessions.
* Never mixes append-only audit/breaker ledgers with mutable agent memory blocks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
