# Blood (`anomalyco/blood`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anomalyco/blood](https://github.com/anomalyco/blood)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Self-hosting memory-safe systems language compiling to native code + WebAssembly (no garbage collector)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Blood** (`anomalyco/blood`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/blood` | SPDX `MIT` | stars `2,605` | pushed `2026-12-13` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Blood is an MIT-licensed systems programming language designed for safe, deterministic compilation across native and WebAssembly targets:

* **Zero `unsafe` escape hatch:** Enforces memory safety without `unsafe` blocks and without a tracing garbage collector, relying on value semantics and static checking.
* **Typed algebraic effects & refinement types:** Models I/O, errors, state, and external capabilities explicitly inside function signatures—making side effects auditable before execution.
* **Content-addressed hashed definitions (Unison-style):** Keys functions and types by cryptographic AST/semantic hash rather than fragile text paths, eliminating naming drift and redundant recompilation.
* **Millisecond-scale incremental re-checks:** Targets rapid feedback loops suitable for interactive editors and iterative AI agent editing.

---

## Architectural Trade-offs & Limitations

* **Ecosystem & crate maturity:** Cannot replace Rust's mature library ecosystem (`tokio`, `rustls`, `wasmtime`, `tree-sitter`, `cedar-policy`, `rusqlite`, `iroh`, `gpui`/`wgpu`).
* **Tooling & debugger gap:** Fewer IDE integrations, profilers, and production battle-testing than stable Rust `1.88.0`.
* **External compiler lifecycle:** Hosting a new self-hosting compiler inside Sharbh's core build pipeline would stall cross-platform maintenance and onboarding.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines three rare properties in one MIT-licensed toolchain: zero `unsafe`, typed algebraic effects, and content-addressed definition hashing—all directly relevant to verifiable AI-written code and sandboxed WASI execution.

### How Sharbh Outperforms or Uses It
* **Optional target language & WASI guest (`Interop`), plus architectural concept reuse:**
  * Users developing Blood projects run the external Blood compiler/LSP inside Sharbh worktrees and execute Blood-compiled WASM modules inside `srx-wasm` (`wasmtime 48.0.x` LTS) under explicit `fuel` and linear-memory caps.
  * **Clean-room proof-cache insight:** Blood's Unison-style content-addressed definition hashing directly informs Sharbh's **`srx-oracle.db` verification cache keys**—`(ast_hash, spec_hash, solver_version, flags)`—preventing unnecessary re-verification when comments, whitespace, or unrelated module names change.
  * **Effect-boundary alignment:** Mirrors Sharbh's capability-passing model in `srx-sandbox` and `psychoscript`, where every external effect must be declared and gated through `Cedar` / `AgentPolicyGate`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never replaces stable Rust (`1.88.0`) as Sharbh's host implementation language or sacrifices Rust's audited security/crypto/UI crate ecosystem.
* Never links an external self-hosting compiler into `srxd`.
* Never assumes memory-safe source language alone replaces OS sandboxing when executing compiled guests.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
