# xgrammar

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mlc-ai/xgrammar](https://github.com/mlc-ai/xgrammar)
* **Access & License:** Open-source, **`Apache-2.0`** (`mlc-ai/xgrammar`)
* **Language / Stack:** **C++** core with **Python**, **JavaScript**, and **Swift** bindings (no official first-party Rust crate)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`xgrammar`** (`mlc-ai/xgrammar`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mlc-ai/xgrammar` | SPDX `Apache-2.0` | release `v0.2.9` | stars `2,062` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`xgrammar` (`mlc-ai/xgrammar`) is a C++ structured/constrained-decoding engine using a **stack-based pushdown automaton (`PDA`)** with vocabulary partitioning and persistent schema caching. It serves as a primary constrained-decoding backend inside **vLLM**, **SGLang**, **TensorRT-LLM**, and **MLC-LLM**.

* **Pushdown automaton (`PDA`) CFG engine:** Combines rule-level finite state machines with an execution stack to evaluate recursive JSON, EBNF, Lark, and GBNF grammars strictly.
* **Vocabulary partitioning:** Splits tokenizer tokens into *context-independent* tokens (prechecked once) and *context-dependent* tokens (evaluated dynamically against the PDA stack).
* **Core compiler (`GrammarCompiler`):** Compiles raw schemas or grammars tied to `TokenizerInfo` into reusable `CompiledGrammar` artifacts.
* **Persistent compilation cache:** Caches compiled grammar objects across requests so repeated high-QPS production API schemas pay near-zero compile cost.
* **Asynchronous prefill overlap:** Runs schema compilation asynchronously alongside LLM prefill passes to avoid stalling serving queues.
* **CPU bitmask generation (`fill_next_token_bitmask`):** Populates compact allowed-token bitmasks on CPU cores concurrently with GPU forward passes to hide masking latency.
* **Wide serving-stack adoption:** Embedded directly inside `vLLM` (default backend alongside `llguidance` after `lm-format-enforcer` removal in `v0.35.0`), `SGLang`, `TensorRT-LLM`, and `MLC-LLM`.
* **Polyglot bindings:** Ships official Python, JavaScript, and Swift wrappers over the native C++ core.
* **No official Rust binding:** Rust callers rely on unofficial C++ FFI glue rather than a first-party crate.
* **Static-schema throughput focus:** Tuned for repeated batch-serving schemas rather than turn-by-turn dynamic agent tool sets.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Embeddable library core consumed inside serving engines (`vLLM`, `SGLang`, `MLC-LLM`). |
| TUI | Not shipped | No terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Indirect (JS binding) | Official JavaScript/WASM binding available for browser runtimes like WebLLM. |
| Mobile | Indirect (Swift binding) | Official Swift binding targets iOS/macOS MLC-LLM deployments. |
| Tablet | Indirect (Swift binding) | Same library path as mobile. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core C++/Python API:** `TokenizerInfo`, `GrammarCompiler`, `CompiledGrammar`, and `fill_next_token_bitmask`.
* **Server activation:** Selected inside `vLLM` via `--structured-outputs-config.backend xgrammar` (or `auto`) and inside `SGLang` grammar flags.
* **Rust status:** Only unofficial community bindings exist; Sharbh avoids unofficial C++ FFI wrappers.

---

## Architecture

```mermaid
flowchart LR
    Schema["JSON Schema / EBNF / GBNF"] --> Comp["GrammarCompiler + TokenizerInfo"]
    Comp --> Cache["Persistent CompiledGrammar Cache"]
    Cache --> Part["Vocab Partition (Context-Free vs Dependent)"]
    Part --> Bitmask["fill_next_token_bitmask (CPU)"]
    Bitmask --> GPU["Overlapped GPU Forward Pass (vLLM / SGLang)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.2.9` carries `2,062` GitHub stars with active commits pushed `2026-12-17`.
* **Compilation latency profile:** Cold schema compilation takes roughly `20`–`50 ms`; cached schema hits approach `0` compilation delay; per-token CPU masking operates in the microsecond band overlapped with GPU execution.
* **Dynamic-schema comparison:** Pure-Rust **`llguidance`** (`MIT`) avoids the `20`–`50 ms` cold compile on turn-by-turn mutating MCP schemas (`~50 µs` single-core per-token masking).

---

## Architectural Trade-offs, Security & User Pain Points

* **C++ FFI & toolchain overhead:** Linking directly into a Rust worker requires C++ compiler/linker toolchains and unofficial FFI wrappers.
* **Cold-compile penalty on dynamic tools:** Coding agents mutate MCP tool schemas per workspace, turn, and `Cedar` grant—hitting cold `20`–`50 ms` compile paths more often than static SaaS APIs.
* **Superseded locally by `llguidance`:** `llguidance` (`MIT`) runs in pure Rust with lazy Earley/derivative compilation and zero C++ FFI.
* **Schema subset mismatches:** Subtle JSON Schema keyword differences between `xgrammar` and `llguidance` require normalization before switching local and remote backends.
* **No direct Rust maintenance commitment:** Official bindings prioritize Python, JS, and Swift.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Production-proven `Apache-2.0` constrained decoding powering `vLLM`, `SGLang`, `TensorRT-LLM`, and `MLC-LLM` with fast persistent schema caching and CPU/GPU overlap.

### How Sharbh Outperforms or Uses It

* **Indirect remote `Interop`:** Consumed transparently whenever Sharbh routes inference requests to external `vLLM` or `SGLang` servers running `xgrammar`.
* **Pure-Rust `llguidance` locally:** Inside `srx-llm`, Sharbh standardizes on **`llguidance`** (`MIT`) for minimal cold TTFT on dynamic per-turn MCP schemas and zero C++ FFI.
* **Unified schema normalizer:** Enforces compatible JSON Schema subsets (`additionalProperties: false`, supported keywords) once inside `srx-llm` so tool calls behave identically locally and remotely.

### Structural Weaknesses Sharbh Refuses to Inherit

* Adding unofficial C++ FFI wrappers inside `srx-llm` to duplicate `llguidance` capabilities.
* Accepting `20`–`50 ms` cold-compile stalls whenever dynamic `Cedar`-filtered MCP schemas change.

---

## Primary Sources

* [mlc-ai/xgrammar GitHub repository](https://github.com/mlc-ai/xgrammar)
* [XGrammar official documentation](https://xgrammar.mlc.ai/docs/)
* [XGrammar paper: Flexible and Efficient Structured Generation Engine (arXiv)](https://arxiv.org/abs/2411.15100)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [llguidance Dossier](../llguidance/README.md)
* [Outlines Dossier](../outlines/README.md)
* [vLLM Dossier](../vllm/README.md)
* [Design Directory Index](../README.md)
