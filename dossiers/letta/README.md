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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `letta server` backend plus `@letta-ai/letta-code` terminal coding harness. |
| **TUI** | Partial | Interactive terminal coding loop through `@letta-ai/letta-code`. |
| **Desktop GUI** | None | No standalone native desktop ADE ships. |
| **IDE** | Indirect | Connects to coding agents through CLI or optional MCP memory tools. |
| **Web** | Partial | Local server API and companion dashboard (`http://localhost:8283`). |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Server startup flags:** `letta server --host 0.0.0.0 --port 8283` starts the Python memory server (prefer `127.0.0.1` loopback for local safety).
* **Persistence env var:** `LETTA_PG_URI="postgresql://user:pass@localhost:5432/letta_db"` connects Postgres/`pgvector` archival storage.
* **Client target env var:** `LETTA_BASE_URL="http://localhost:8283"` points `@letta-ai/letta-code` (replacing archived `lettabot`) at a running server.

---

## Core Concepts & Technical Mechanisms

Letta applies an **OS-inspired virtual memory hierarchy** to stateful LLM agents, giving the model explicit tools to manage what stays inside its finite context window:

| Memory Tier | Analogy | Behavior |
| :--- | :--- | :--- |
| **Core Memory** | RAM / registers | Small named text blocks pinned inside the live system prompt; self-edited by the agent via bounded replace/append tools. |
| **Recall Memory** | Page cache / history log | Searchable chronological transcript of prior messages and tool events outside the live window. |
| **Archival Memory** | Disk / database | Long-term semantic vector + keyword store written and queried explicitly via memory-search tools. |

* **Explicit memory paging:** Models call bounded replace, append, and search tools to swap context across `Core`, `Recall`, and `Archival` tiers.
* **Self-edited pinned blocks:** `Core Memory` lives directly inside the system prompt so preferences persist across turns without full transcript replay.
* **Postgres/`pgvector` backing:** Self-hosted servers persist transcripts and embeddings via `LETTA_PG_URI` behind port `8283`.
* **`@letta-ai/letta-code` harness:** Replaces archived `lettabot` as the active Node.js CLI connecting to `LETTA_BASE_URL`.
* **Missing trust lattice:** Memory blocks lack `TrustRank` taint tags, exposing `Core Memory` to cross-session poisoning.

```mermaid
flowchart LR
    Cli["Letta Code CLI (LETTA_BASE_URL)"] --> Srv["letta server (Python, Port 8283)"]
    Srv --> Core["Core Memory (Pinned Prompt)"]
    Srv --> Rec["Recall Memory (Transcripts)"]
    Srv --> Arch["Archival Memory (Postgres / pgvector)"]
```

### Surfaces and Agent Harness Update

* **`Letta Code` CLI and harness:** Upstream added `Letta Code` as the active CLI and agent harness surface.
* **Archived `lettabot`:** `Letta Code` replaced the archived `lettabot` surface for local terminal code tasks.

---

## Release Notes and Feature Evolution

* **`0.16.8` (`pushed 2026-10-18`, `25,777` stars, `Apache-2.0`):** Consolidated terminal coding workflows onto `@letta-ai/letta-code` after archiving `lettabot`, backed by the Python `letta server` (`8283`) and Postgres/`pgvector`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Env Var | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Server bind** | `letta server --host --port 8283` | Defaults to port `8283` | Zero-daemon local SQLite `srx-agent` |
| **Database URI** | `LETTA_PG_URI` | Postgres + `pgvector` connection string | Embedded `FTS5` + `sqlite-vec` |
| **CLI endpoint** | `LETTA_BASE_URL` | `http://localhost:8283` | Native `srx-proto` UDS IPC |
| **Coding harness** | `npm install -g @letta-ai/letta-code` | Replaces archived `lettabot` | First-party pure-Rust `srx` |
| **Memory tiers** | `Core`, `Recall`, `Archival` | Self-edited prompt plus vector/log DB | `TrustRank` `min(source_ranks)` lattice |

---

## Developer Workflow Analysis

1. **Start persistence & server:** Developer sets `LETTA_PG_URI` and launches `letta server --port 8283`.
2. **Connect coding CLI:** Developer exports `LETTA_BASE_URL="http://localhost:8283"` and runs `@letta-ai/letta-code`.
3. **Page memory explicitly:** Agent edits `Core Memory` blocks and queries `Recall`/`Archival` stores across long projects.
4. **Prevent memory injection:** Teams guard against untrusted PR or web text writing persistent instructions into `Core Memory`.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `25,777` GitHub stars (`letta-ai/letta`, release `0.16.8`, pushed `2026-10-18`).
* **Infrastructure weight:** Python server plus Postgres/`pgvector` RSS and memory-edit token overhead versus local SQLite `srx-memory` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Core Memory poisoning:** Unrestricted self-edits let untrusted web or PR text persist silently across future sessions.
* **No declassification gate:** Standard blocks lack `TrustRank × ActionRisk` receipts.
* **Server duplication (pain point):** Duplicates agent loop and Postgres state outside a local-first single binary.
* **LAN bind exposure:** Binding `--host 0.0.0.0` exposes port `8283` across untrusted local networks.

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

## Primary Sources

* [letta-ai/letta GitHub Repository](https://github.com/letta-ai/letta)
* [Letta Releases (`0.16.8`)](https://github.com/letta-ai/letta/releases)
* [Letta Official Documentation](https://docs.letta.com)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
