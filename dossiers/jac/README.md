# Jac (`jaseci-labs/jac`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [jaseci-labs/jac](https://github.com/jaseci-labs/jac)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Object-Spatial Programming (`OSP`) language superseding Python/JS with `by llm()` Meaning-Typed Programming (`MTP`), graph runtime (`.jac/`), and multi-target compiler
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jac** (`jaseci-labs/jac`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jaseci-labs/jac` | SPDX `MIT` | release `v0.40.4` | stars `950` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Jac (`v0.40.4`) is an MIT-licensed, AI-native programming language from Jaseci Labs that embeds Object-Spatial Programming (`OSP`), graph persistence, HTTP API serving, and LLM calls directly into syntax.

* **Object-Spatial Programming (`OSP`):** Replaces traditional pull-based OOP method calls with a graph-traversal model where computation moves to data across typed topologies.
* **Typed graph `nodes` and `edges`:** Models persistent domain objects as `node` entities joined by explicit typed `edge` declarations rather than external ORM tables.
* **Mobile `walkers`:** Defines agentic `walker` units that traverse graph topologies, run local logic on visited nodes, and adapt itineraries dynamically.
* **Meaning-Typed Programming (`MTP`):** Lets developers write typed signatures ending in `by llm()` (for example `def translate(text: str) -> str by llm();`) so the compiler infers prompts from names and types.
* **Automated output validation:** Runtime parses and validates LLM responses against declared return types, reducing manual schema glue code.
* **Python and JS superset:** Interoperates directly with existing Python packages and JavaScript ecosystems while compiling down to Python bytecode, JS, or native/LLVM targets.
* **Built-in graph persistence (`.jac/`):** Persists node/edge state automatically without manual SQL migrations or connection pooling boilerplate.
* **Direct API projection:** Exposes `walker` entrypoints straight as REST/HTTP endpoints via the built-in Jac server runtime.
* **Full-stack unification:** Targets backend logic, agent workflows, database graph state, and client rendering inside one unified language syntax.
* **Compiler/LSP toolchain:** Provides CLI tooling for checking, formatting, building, serving, and language-server diagnostics in editors.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `jac` CLI runs, compiles, checks, formats, tests, and serves `.jac` projects. |
| TUI | None | Standard CLI diagnostics; no full-screen TUI multiplexer. |
| Desktop GUI | None | No standalone desktop ADE. |
| IDE | Full | Official VS Code extension backed by Jac language server (`LSP`) support. |
| Web | Full | Compiles JS client targets and serves built-in HTTP APIs for full-stack web apps. |
| Mobile | None | No native mobile IDE or compiler target. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime persistence directory:** Local graph storage defaults under `.jac/` inside the workspace; reset or inspect this directory carefully between test runs.
* **LLM provider configuration:** `by llm()` backends read provider API keys and model names from environment variables or Jac runtime config files.
* **Server mode:** Built-in serving exposes typed `walker` endpoints directly over HTTP with OpenAPI-style metadata.
* **Python ecosystem bridge:** Imports standard PyPI libraries directly inside `.jac` modules, which inherits Python runtime memory and packaging constraints.

---

## Architecture

```mermaid
flowchart LR
  Src["Jac Source (.jac)"] --> Compiler["Jac Compiler (OSP + MTP)"]
  Compiler --> Py["Python Bytecode / PyPI Interop"]
  Compiler --> JS["JavaScript / Web Client"]
  Compiler --> Runtime["Walker + Node/Edge Graph Runtime (.jac/)"]
  Runtime --> LLM["by llm() Validated Model Call"]
  Runtime --> HTTP["Projected HTTP / API Endpoints"]
```

* Embedding both graph persistence and LLM calls inside language syntax speeds prototyping while hiding explicit transaction, egress, and cost boundaries.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `950` GitHub stars, release `v0.40.4`, pushed `2026-12-18`, license `MIT`.
* **Runtime footprint:** Python/JS execution and hidden `by llm()` network calls fall far outside Sharbh's `<50 MB` idle RSS and `<16 ms` editor latency budgets.
* **Benchmark note:** Sharbh contains no independent benchmark comparing Jac `by llm()` token overhead against explicit Rust structured-output calls (`llguidance`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Hidden LLM egress:** Inline `by llm()` expressions obscure cost accounting, token budgets, `TrustRank` taint flow, and `Airgap-Local` enforcement unless intercepted by an egress proxy.
* **Implicit persistence magic:** Automatic `.jac/` graph storage hides SQL/transaction boundaries, lock contention, and schema-migration behavior that systems tools keep explicit.
* **Python/JS host dependency:** Cannot satisfy Sharbh's zero-Python pure-Rust systems core guarantees.
* **Smaller ecosystem maturity:** At `950` stars and `v0.40.4`, third-party libraries, static analyzers, and debugging tools remain much smaller than standard Python, TypeScript, or Rust ecosystems.
* **Non-determinism inside pure-looking calls:** Functions styled like ordinary typed definitions silently depend on external stochastic LLMs, complicating unit testing and replay.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Concise `MIT`-licensed syntax unifying graph modeling (`OSP`), typed LLM calls (`MTP`), and HTTP API projection.
* Smooth PyPI and JS interop lowers friction for teams prototyping full-stack AI applications.
* Automatic return-type validation removes repetitive manual JSON parsing boilerplate.

### How Sharbh Outperforms or Uses It
* **Optional external LSP/CLI target (`Interop`):** Developers writing Jac apps get normal editing, `LSP`, terminal, and worktree support in Sharbh with `jac` discovered externally via `srx doctor`.
* **Credential-injecting egress proxy:** Routes outbound `by llm()` calls from Jac test runs through Sharbh's host egress proxy so raw API keys stay out of worker processes and `Airgap-Local` remains enforceable.
* **Explicit core boundaries:** Sharbh keeps graph state (`srx-kernel.db`), model transport (`srx-llm`), audit logs (`srx-audit.db`), and authorization (`Cedar`) strictly explicit rather than hiding network calls inside syntax.

### Structural Weaknesses Sharbh Refuses to Inherit
* No hidden `by llm()` network side effects inside pure kernel or business-logic functions.
* No Python or JS Jac runtime bundled inside Sharbh's `MIT` Rust release archives.
* No implicit graph persistence hiding transaction, lock, or egress boundaries.

---

## Primary Sources

* [jaseci-labs/jac GitHub repository](https://github.com/jaseci-labs/jac)
* [Jac language official documentation](https://www.jaclang.org/)
* [Jaseci Labs project portal](https://www.jaseci.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
