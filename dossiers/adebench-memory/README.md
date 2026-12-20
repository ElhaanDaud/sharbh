# `adebench` — Deterministic Memory Benchmark (`adecubed/adebench`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [adecubed/adebench](https://github.com/adecubed/adebench)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zero-dependency Python `3.11+` CLI benchmark harness using deterministic token matching (no LLM judge)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`adebench-memory`** (`adecubed/adebench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `adecubed/adebench` | SPDX `MIT` | stars `11` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`adebench` (`adecubed/adebench`, distinct from dbt Labs' analytics `ADE-bench`) is a deterministic, zero-dependency evaluation suite for AI agent memory systems (`Mem0`, `Cognee`, `Supermemory`, `Hindsight`, `gbrain`, and ADE Brain). It inspects the exact text delivered to an agent at query time without relying on noisy LLM-as-judge grading.

* **Door / retrieval content (25 points):** Checks that expected keywords and facts appear in delivered output while retired or deprecated values stay absent.
* **Updates and evolution (10 points):** Tests whether newer facts overwrite older values automatically without explicit ID prompts while unrelated facts survive.
* **Time sensitivity (10 points):** Measures whether stored facts preserve real event timestamps (not write-times alone) and honor date-filtered queries accurately.
* **Abstention (10 points):** Grades whether the memory store states it does not know about invented or absent entities instead of hallucinating nearest-neighbor hits.
* **Live-state checks:** Evaluates retrieval accuracy on short-lived mutable state alongside durable historical facts.
* **Native write-path ingestion:** Loads every tested memory backend with identical synthetic history through that system's real ingestion API.
* **Golden-set query playback:** Executes standardized agent-facing queries through each memory system's normal retrieval interface.
* **Zero LLM judge variance:** Scores responses purely via deterministic token and string matching, avoiding API costs, prompt bias, and non-reproducible judge drift.
* **Fast local regression runs:** Zero third-party Python dependencies let CI suites execute complete memory checks in minutes on local hardware.
* **Public leaderboard role:** Provides repeatable cross-system comparisons alongside heavier conversational benchmarks (`LoCoMo`, `LongMemEval`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Standalone zero-dependency Python `3.11+` harness driving ingestion, queries, and deterministic scoring. |
| TUI | None | Terminal summary scores and diff outputs; no interactive TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | No IDE extension. |
| Web | Partial | Public leaderboard published externally at `adebench.dev`; harness runs locally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Adapter contract:** Each target memory system supplies a thin ingestion/query adapter mapping native write/read calls into `adebench`'s golden-set harness.
* **Name disambiguation:** Separate project from dbt Labs' `ADE-bench` (which evaluates SQL/data-engineering tasks rather than agent memory recall).
* **Zero-dependency footprint:** Requires only Python `3.11+` standard library—no `LiteLLM`, `OpenAI`, or judge API keys required.
* **Regression CI use:** Teams run `adebench` locally after index, chunking, or decay changes to catch stale-fact leaks deterministically.

---

## Architecture

```mermaid
flowchart LR
  Hist["Synthetic History Corpus"] --> Adapter["Memory Adapter (Native Write Path)"]
  Adapter --> Store["Memory Store (Mem0 / Cognee / Sharbh SQLite FTS5)"]
  Queries["Golden-Set Queries"] --> Store
  Store --> Text["Exact Delivered Context Text"]
  Text --> Match["Deterministic Token Matcher (No LLM Judge)"]
  Match --> Score["55-Point Score (Door / Updates / Time / Abstention)"]
```

* Evaluating the exact serialized text returned to an agent catches stale-fact leaks and timestamp bugs that vector-similarity unit tests routinely miss.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `11` GitHub stars, pushed `2026-12-15`, license `MIT`.
* **Score breakdown:** Public README defines 55 core deterministic points (`Door` 25, `Updates` 10, `Time` 10, `Abstention` 10) plus live-state evaluations; Sharbh does not reproduce third-party leaderboard rankings inside this repo.
* **Execution cost:** Zero LLM API spend and minute-scale local runs due to exact token matching.

---

## Architectural Trade-offs, Security & User Pain Points

* **Exact token matching limits:** Deterministic string checks eliminate judge noise, yet can penalize valid paraphrases or semantic equivalents unless phrased tightly.
* **No security or injection grading:** Evaluates recall, updates, time handling, and abstention only—missing prompt-injection resistance, taint laundering, or privilege escalation.
* **Early adoption scale:** At `11` GitHub stars, community adapter coverage remains small compared to established suites like `LoCoMo` or `LongMemEval`.
* **External Python harness:** Runs outside Rust as a standalone Python `3.11+` script rather than inside `cargo nextest`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Zero-dependency, fast, deterministic scoring with zero LLM-judge API cost or stochastic variance.
* Explicitly catches stale-fact leaks, write-order vs event-time confusion, and forced nearest-neighbor hallucinations.
* Complements broader conversational memory benchmarks (`LoCoMo`, `LongMemEval`).

### How Sharbh Outperforms or Uses It
* **Out-of-process memory QA (`Interop`):** Executes `adebench` externally inside CI against Sharbh's native SQLite `FTS5` + `sqlite-vec` memory store and advisory sidecar—never bundled inside Sharbh binaries.
* **Security layered beyond recall:** Pairs `adebench` recall checks with `TrustRank` non-amplification policies so retrieved memories cannot escalate tool privileges or inject instructions.
* **Explicit temporal provenance:** Stores real event timestamps alongside `ChangeId` provenance inside `srx-kernel.db` so superseded facts drop cleanly from assembled prompts.

### Structural Weaknesses Sharbh Refuses to Inherit
* No stochastic LLM-judge scoring used as the sole regression gate for deterministic memory correctness.
* No forced nearest-neighbor vector returns on unknown queries lacking abstention thresholds.
* No Python harness bundled inside Sharbh's `MIT` pure-Rust release artifacts.

---

## Primary Sources

* [adecubed/adebench GitHub repository](https://github.com/adecubed/adebench)
* [adebench public leaderboard site](https://adebench.dev/)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
