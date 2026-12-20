# xgrammar

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mlc-ai/xgrammar](https://github.com/mlc-ai/xgrammar)
* **Access & License:** **Apache-2.0** (`mlc-ai/xgrammar`)
* **Language / Stack:** C++ backend with Python, JavaScript, and Swift bindings *(no official first-party Rust binding; community ports exist)*
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`xgrammar`** (`mlc-ai/xgrammar`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mlc-ai/xgrammar` | SPDX `Apache-2.0` | release `v0.2.9` | stars `2,062` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`xgrammar` (`mlc-ai/xgrammar`) is a C++ structured/grammar-constrained decoding engine built around a **stack-based pushdown CFG/JSON/GBNF parser** with persistent schema compilation caching and single-token fast-pathing. It serves as the default constrained-decoding backend inside high-throughput serving stacks like **vLLM** and **SGLang**:

* **Cold compile:** ~**20–50 ms** for a new schema.
* **Cached hit:** Near-zero compilation overhead when the exact same JSON Schema or grammar is reused repeatedly across high-QPS batch serving.

---

## Architectural Trade-offs & Limitations

* **C++ FFI & toolchain overhead:** Embedding `xgrammar` directly inside a Rust worker requires C++ FFI glue (no official first-party Rust crate) and a C++ compiler/linker toolchain.
* **Slower cold compile on dynamic agent schemas:** Coding agents dynamically compose MCP tool definitions per workspace, turn, and `Cedar` permission grant—hitting `xgrammar`'s ~20–50 ms cold-compilation path more often than static production APIs.
* **Superseded locally by `llguidance`:** Pure-Rust **MIT** `llguidance` delivers ~50 µs single-core per-token masking with lazy compilation and minimal startup delay—with zero C++ FFI.
* **Licensing & supply-chain posture:** **Apache-2.0**, clean permissive license when used indirectly inside external servers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** production-tested constrained decoding inside **vLLM** and **SGLang** with persistent caching for repeated high-QPS schemas.
* Low per-token runtime masking cost once schemas are compiled and cached.

### How Sharbh Outperforms or Uses It
* **Indirect `Interop` only:** Consumed transparently whenever Sharbh routes inference requests to external **vLLM** or **SGLang** servers that already bundle `xgrammar` behind OpenAI-compatible structured-output endpoints.
* **Pure-Rust `llguidance` locally:** Inside `srx-llm`, Sharbh standardizes on pure-Rust **`llguidance`** (`MIT`) for lower cold TTFT on dynamic per-turn MCP tool schemas and zero extra C++ build dependencies.
* **Uniform schema adapter:** Sharbh normalizes JSON Schema subset restrictions (`additionalProperties: false`, supported keywords) inside one schema layer so tool definitions behave identically across local `llguidance` and remote `xgrammar`-backed servers.

### Structural Weaknesses Sharbh Refuses to Inherit
* Adding an unofficial C++ FFI wrapper inside `srx-llm` solely to duplicate capabilities already covered in pure Rust by `llguidance`.
* Paying ~20–50 ms cold-compile penalties on every dynamic per-turn agent tool-schema mutation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
