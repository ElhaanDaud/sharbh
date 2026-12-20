# LMQL (`eth-sri/lmql`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [eth-sri/lmql](https://github.com/eth-sri/lmql)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** / SQL-superset query language + token-level logit-masking runtime
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LMQL** (`eth-sri/lmql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eth-sri/lmql` | SPDX `Apache-2.0` | release `v0.7.3` | stars `4,231` | pushed `2025-05-22` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LMQL embeds LLM prompting inside a SQL-like query DSL combining control flow with **token-level constraint-guided decoding** (regex, type, length, and stop-token logit masks evaluated during generation).

---

## Architectural Trade-offs & Limitations

* **Python runtime & custom query DSL:** Forces developers out of Rust into a Python DSL runtime that duplicates control flow, templating, and provider transport already owned by `srx-agent` and `srx-llm`.
* **Limited API compatibility:** Token-level logit masking requires direct sampler access unavailable on many closed remote endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early open-source proof that token-level constraint masking guarantees syntactically valid structured outputs without expensive retry loops.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust replacement (`Supersede`) via MIT `llguidance`:**
  * Inside `srx-llm`, Sharbh links **`llguidance` (MIT)** directly for **~50 µs per-step dynamic-schema token masking** over local inference (`mistral.rs` / `llama-server`)—zero Python, zero custom SQL-superset DSL.
  * For remote cloud endpoints lacking grammar APIs, pairs `baml-bridge` Schema-Aligned Parsing (`srx-agent`, offline-locked with `BAML_BRIDGE_DISABLE_DOWNLOAD=1`) with Rust `serde`/`schemars` contracts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds a Python query-language runtime to express prompt constraints achievable directly in Rust + `llguidance`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 15, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
