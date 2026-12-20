# outlines

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [dottxt-ai/outlines](https://github.com/dottxt-ai/outlines)
* **Access & License:** **Apache-2.0** (`dottxt-ai/outlines` and `dottxt-ai/outlines-core`)
* **Language / Stack:** Python (`outlines`) backed by Rust (`outlines-core` with `pyo3` bindings)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`outlines` (`outlines-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dottxt-ai/outlines` | SPDX `Apache-2.0` | release `1.3.3` | stars `16,062` | pushed `2026-12-01` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Outlines (`dottxt-ai/outlines`) and its Rust engine (`outlines-core`) implement structured generation by compiling regular expressions, JSON Schemas, and CFG/Lark grammars **upfront into finite-state machine (FSM) transition indices** intersected with the full tokenizer vocabulary to mask logits at generation time.

---

## Architectural Trade-offs & Limitations

* **Upfront FSM compilation penalty:** Compiling full grammar-by-vocabulary index tables upfront causes noticeably higher **time-to-first-token (TTFT) latency** and **memory overhead** on unique, dynamically changing per-request tool schemas—the exact workload produced by coding agents whose available MCP tools and `Cedar` grants shift across turns and workspaces.
* **Python wrapper orientation:** Primary developer ergonomics center on the Python `outlines` package binding into `outlines-core` via `pyo3`.
* **Superseded for Rust ADE workloads:** **`llguidance`** (`MIT`, pure Rust) replaces upfront FSM compilation with an Earley CFG parser and lazy derivative regex lexer (`derivre`), computing per-step token masks in ~50 µs CPU time with minimal cold startup delay and native `llama.cpp` / vLLM / SGLang integration.
* **Licensing & supply-chain posture:** **Apache-2.0** (permissive, yet excluded because `llguidance` strictly outperforms it for Sharbh's dynamic schema workloads).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early **Apache-2.0** reference implementation establishing FSM-vocabulary intersection for reliable structured LLM outputs and niche Lark/regex grammar edge cases.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph and release archives; superseded directly by lazy-compiling pure-Rust **`llguidance`** (`MIT`) inside `srx-llm` (see [llguidance dossier](../llguidance/README.md)).
* **Reference-only edge cases:** Retained solely as an optional conceptual test reference if unusual Lark or regex grammar edge cases ever need comparative verification against `llguidance`.
* **Zero duplicate masking engines:** Standardizing on `llguidance` avoids maintaining two competing Rust grammar crates and keeps `pyo3`/Python bindings out of Sharbh's dependency tree.

### Structural Weaknesses Sharbh Refuses to Inherit
* Blocking first-token generation on upfront full-vocabulary FSM compilation whenever MCP tool schemas change per request.
* Carrying Python/`pyo3`-oriented dependency ergonomics inside a pure-Rust local inference worker.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
