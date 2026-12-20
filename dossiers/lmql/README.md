# LMQL (`eth-sri/lmql`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [eth-sri/lmql](https://github.com/eth-sri/lmql) | [LMQL Docs](https://lmql.ai)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Python** / SQL-superset query language + token-level logit-masking runtime (ETH Zurich SRI Lab)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LMQL** (`eth-sri/lmql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eth-sri/lmql` | SPDX `Apache-2.0` | release `v0.7.3` | stars `4,231` | pushed `2025-05-22` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `lmql` CLI runs playground servers and executes `.lmql` query scripts via Python. |
| **TUI** | None | No terminal ADE ships. |
| **Desktop GUI** | None | Browser playground only. |
| **IDE** | Partial | Community VS Code syntax extension highlights embedded SQL-like clauses. |
| **Web** | Partial | Ships a local/web playground for inspecting token masks and branching probabilities. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Declarative `where` constraints:** Embeds regex, `len()`, `INT`, `STOPS_AT`, and set-membership (`in [...]`) constraints directly inside Python-superset prompts.
* **Eager logit masking:** Computes valid next-token follow sets during decoding to mask out schema-violating tokens *before* sampling.
* **Stale maintenance signal:** Last release `v0.7.3` with last GitHub push `2025-05-22` — overshadowed in 2026 by fast Rust CFG/JSON-Schema engines (`llguidance`, `xgrammar`).
* **Local vs. remote gap:** Token-level masking runs fast only with direct local logit access; remote API wrappers fall back to costly retry/speculative calls.

---

## Core Concepts and Technical Mechanisms

* **Constrained decoding pioneeer:** Formalized intertwining prompt templates, scripted control flow, and token-level boolean constraints inside one declarative language.
* **Partial-evaluation masks:** Compiles `where` clauses into incremental automata that prune invalid token IDs at every decoding step.
* **Scripted multi-step prompting:** Supports Python loops, conditionals, and variable bindings inside one query block.

```mermaid
flowchart LR
    Query["LMQL Query (Python + where Clauses)"] --> Eval["Partial Evaluator (Automata)"]
    Eval --> Mask["Token Logit Mask (Valid Next Tokens)"]
    Mask --> Model["Local Model Logits (HF / llama.cpp)"]
    Model --> Out["Schema-Conforming Output"]
    Eval -. "Slow API fallback" .-> Api["Remote Hosted API"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and staleness:** `4,231` GitHub stars (`eth-sri/lmql`, last release `v0.7.3`, pushed `2025-05-22` — over 18 months without pushes as of Dec 2026).
* **CPU masking overhead vs. `llguidance`:** Python mask evaluation is orders of magnitude slower per token than pure-Rust `llguidance` (`~50 µs` class; `Unmeasured` side-by-side inside Sharbh CI).
* **Token savings:** Eliminates format-drift retry turns when paired with local logits (`Unmeasured` exact savings across Sharbh workloads).

---

## Security Posture, CVEs, and User Pain Points

* **Stale upstream maintenance:** Last pushed `2025-05-22`, risking dependency CVEs and incompatibility with modern tokenizer/model families.
* **Python `exec` / DSL surface:** Embedding arbitrary Python logic inside prompt files expands injection risk unless sandboxed externally.
* **Heavy Python/PyTorch runtime:** Requires Python stacks incompatible with Sharbh's zero-Python pure-Rust binary.
* **Poor API-only ergonomics:** Logit masking cannot run directly over closed OpenAI/Anthropic APIs that hide raw logit vectors.

---

## Architectural Trade-offs and Limitations

* **Superseded performance tier:** Pure-Rust `llguidance` (`MIT`) delivers faster CFG and JSON-Schema masking natively without Python DSL lock-in.
* **Custom syntax onboarding cost:** Non-standard SQL-plus-Python syntax breaks ordinary LSP, formatting, and code-review tooling.
* **No ADE/agent security model:** Lacks sandboxes, `Cedar` policies, worktrees, or Task DAG durability.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved declarative constrained decoding eliminates JSON/syntax drift and wasted retry turns on local models.
* Clear visual playground concepts showing token mask pruning step by step.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `llguidance` (`srx-llm`):** Adopts actively maintained `MIT` `llguidance` (`v1.11.0`) directly inside `mistral.rs` for fast CFG and JSON-Schema masking with zero Python DSL (`ADR-0001`, `ADR-0005`, `FF-LLM-002`).
* **Standard Rust types + JSON Schema:** Generates constraints straight from native Rust structs (`serde`/`schemars`) instead of bespoke SQL-superset `.lmql` files (`ADR-0002`, `ADR-0003`).
* **Sandboxed PTC (`psychoscript` / `WASI 0.3`):** Replaces arbitrary Python prompt scripting with capability-bounded sandboxed execution (`ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed stale Python-based logit-masking runtimes when pure-Rust `llguidance` is faster and maintained.
* Never require custom non-standard `.lmql` syntax where Rust types and JSON Schema suffice.
* Never execute unisolated Python expressions inside prompt templates.

---

## Primary Sources

* [eth-sri/lmql Repository (`Apache-2.0`)](https://github.com/eth-sri/lmql)
* [LMQL Official Documentation](https://lmql.ai)
* [llguidance Dossier](../llguidance/README.md)

---

## Cross-References

* [llguidance Dossier](../llguidance/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
