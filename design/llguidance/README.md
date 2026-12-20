# llguidance

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [guidance-ai/llguidance](https://github.com/guidance-ai/llguidance)
* **Access & License:** **MIT** (`guidance-ai/llguidance`, including companion derivative regex lexer crate **`derivre`**)
* **Language / Stack:** **Rust** core with C, C++, and Python FFI bindings
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`llguidance`** (`guidance-ai/llguidance`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guidance-ai/llguidance` | SPDX `MIT` | release `v1.11.0` | stars `936` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`llguidance` is a pure-Rust **grammar-constrained decoding** engine integrated into `llama.cpp`, vLLM, SGLang, and Chromium. It enforces strict JSON Schema, regex, or context-free grammar (CFG/Lark) compliance directly on LLM logit distributions so local models cannot emit malformed tool arguments or broken structured diffs:

* **Earley CFG parser + derivative regex lexer (`derivre`):** Unlike upfront FSM compilers (such as `outlines`), `llguidance` lazily compiles automata on demand and walks token prefix tries incrementally during decoding.
* **Latency profile:** Computes per-step vocabulary token masks in **~50 µs of single-core CPU time** for a 128k-token vocabulary, with minimal cold schema compilation delay (critical when dynamic per-turn MCP tool schemas change frequently).
* **Pure-Rust core:** Links straight into Rust inference workers without Python, PyTorch, or a C++ build toolchain.

---

## Architectural Trade-offs & Limitations

* **Strict JSON Schema keyword rules:** Rejects unsupported or ambiguous JSON Schema keywords rather than silently ignoring them, and requires explicit flags (such as `disable_additional_properties`) when enforcing tight object contracts.
* **Logit-access requirement:** Full token-level masking requires direct sampler access (local `llama.cpp`, `mistral.rs`, or servers supporting `llguidance` natively). Remote cloud APIs that omit grammar hooks still need post-generation validation and retry fallback.
* **Not a semantic validator:** Guarantees syntactic/schema conformance (valid JSON, required fields, enum values), not logical correctness (e.g., whether a referenced file path exists or compiles).
* **Licensing & supply-chain posture:** **MIT** (including `derivre`), fully inside Sharbh's core Cargo allowlist.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT**-licensed pure-Rust core avoiding C++ FFI (`xgrammar`) and Python dependencies (`outlines`).
* Lazy automaton compilation cuts time-to-first-token (TTFT) overhead on dynamic, per-request agent tool schemas compared with upfront FSM compilation.
* **~50 µs** single-core mask computation per token across 128k vocabularies keeps local GPU decoding un-stalled.
* Already aligned with upstream `llama.cpp`, vLLM, and SGLang.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default structured-output and grammar-constrained decoder inside `srx-llm`, isolated behind Sharbh's `ConstraintEngine` trait.
* **Dynamic MCP tool-schema compilation:** Because MCP tool sets shift per workspace and `Cedar` role grant, Sharbh compiles active tool JSON Schemas lazily via `llguidance` per turn without incurring upfront 20–50 ms cold FSM rebuild penalties (`xgrammar`) or large upfront state-table RAM spikes (`outlines`).
* **Unified local + typed contract pipeline:** Pairs `llguidance` syntax guarantees with `BAML`-style typed extraction and post-decode semantic checks (file-path/AST validation, `Cedar` policy checks) before executing any tool call.
* **Supersedes Python query languages:** Replaces Python-heavy constraint languages like `LMQL` (Section 8D) with native Rust masking inside the local inference path.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upfront FSM pre-compilation stalls on dynamic per-turn agent tool schemas (the reason `outlines` is `Disqualified`).
* Adding C++ FFI build complexity inside `srx-llm` just to compute token masks (`xgrammar` stays `Interop` via external vLLM/SGLang).
* Silently ignoring unsupported JSON Schema keywords during constrained decoding instead of failing loudly with actionable diagnostics.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
