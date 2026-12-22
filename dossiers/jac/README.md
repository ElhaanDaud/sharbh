# Jac (`jaseci-labs/jac`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [jaseci-labs/jac](https://github.com/jaseci-labs/jac)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Object-Spatial Programming (`OSP`) language superseding Python/JS with `by llm()` Meaning-Typed Programming (`MTP`), graph runtime (`.jac/`), and multi-target compiler
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jac** (`jaseci-labs/jac`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jaseci-labs/jac` | SPDX `MIT` | release `v0.40.4` | stars `950` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `jac` CLI runs, compiles, checks, formats, tests, and serves `.jac` projects. |
| **TUI** | None | Standard CLI diagnostics; no full-screen TUI multiplexer. |
| **Desktop GUI** | None | No standalone desktop ADE. |
| **IDE** | Full | Official VS Code extension backed by Jac language server (`LSP`) support. |
| **Web** | Full | Compiles JS client targets and serves built-in HTTP APIs for full-stack web apps. |
| **Mobile** | None | No native mobile IDE or compiler target. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime persistence directory:** Local graph storage defaults under `.jac/` inside the workspace; reset or inspect this directory carefully between test runs.
* **LLM provider configuration:** `by llm()` backends read provider API keys and model names from environment variables or Jac runtime config files.
* **Server mode:** Built-in serving exposes typed `walker` endpoints directly over HTTP with OpenAPI-style metadata.
* **Python ecosystem bridge:** Imports standard PyPI libraries directly inside `.jac` modules, inheriting Python runtime memory and packaging constraints.

---

## Core Concepts and Technical Mechanisms

`Jac` (`v0.40.4`, `MIT`, `950` stars) is an AI-native programming language from Jaseci Labs that embeds Object-Spatial Programming (`OSP`), graph persistence, HTTP API serving, and LLM calls directly into syntax.

* **Object-Spatial Programming (`OSP`):** Replaces traditional pull-based OOP method calls with a graph-traversal model where computation moves to data across typed topologies.
* **Typed graph `nodes` and `edges`:** Models persistent domain objects as `node` entities joined by explicit typed `edge` declarations rather than external ORM tables.
* **Mobile `walkers`:** Defines agentic `walker` units that traverse graph topologies, run local logic on visited nodes, and adapt itineraries dynamically.
* **Meaning-Typed Programming (`MTP`):** Lets developers write typed signatures ending in `by llm()` (for example `def translate(text: str) -> str by llm();`) so the compiler infers prompts from names and types.
* **Automated output validation:** Runtime parses and validates LLM responses against declared return types, reducing manual schema glue code.
* **Python and JS superset:** Interoperates directly with existing Python packages and JavaScript ecosystems while compiling down to Python bytecode, JS, or native/LLVM targets.
* **Built-in graph persistence (`.jac/`):** Persists `node`/`edge` state automatically without manual SQL migrations or connection pooling boilerplate.
* **Direct API projection:** Exposes `walker` entrypoints straight as REST/HTTP endpoints via the built-in Jac server runtime.
* **Full-stack unification:** Targets backend logic, agent workflows, database graph state, and client rendering inside one unified language syntax.
* **Compiler/`LSP` toolchain:** Provides CLI tooling for checking, formatting, building, serving, and language-server diagnostics in editors.

```mermaid
flowchart LR
  Src["Jac Source (.jac)"] --> Compiler["Jac Compiler (OSP + MTP)"]
  Compiler --> Py["Python Bytecode / PyPI Interop"]
  Compiler --> JS["JavaScript / Web Client"]
  Compiler --> Runtime["Walker + Node/Edge Graph Runtime (.jac/)"]
  Runtime --> LLM["by llm() Validated Model Call"]
  Runtime --> HTTP["Projected HTTP / API Endpoints"]
```

---

## Release Notes and Feature Evolution

* **`v0.40.4` (`950` stars, pushed `2026-12-18`):** Active `MIT` release line combining `OSP` graph execution, `MTP` (`by llm()`), JS client targets, and built-in HTTP serving.
* **Compiler/`LSP` maturation:** Expanded VS Code `LSP` checks, formatter tooling, and Python/JS superset interop.
* **Sharbh intake status (verified `2026-12-20`):** External language/LSP **`Interop`** only; never embedded inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.jac/` | Workspace dir | Implicit local graph persistence | Exclude from Git / isolate per worktree |
| `by llm()` | Language syntax | Compiler-inferred LLM call & validation | Route through `srx-llm` egress proxy |
| `jac` CLI | Host binary | Check, format, build, test, serve | Discovered via `srx doctor` |
| Jac `LSP` | Editor plugin | Diagnostics & completion for `.jac` | Standard `LSP` `Interop` |
| Provider env vars | Env | API keys & model selection | Host egress proxy injects keys |

---

## Developer Workflow Analysis

1. **Modeling and coding:** Developer declares `node`, `edge`, and `walker` types plus typed `by llm()` functions in `.jac` files with `LSP` diagnostics.
2. **Local serving and testing:** Developer runs the built-in Jac server against local `.jac/` state while `by llm()` calls external APIs.
3. **Sharbh editing path:** Sharbh edits `.jac` projects cleanly over external `LSP`, runs `jac` via `srx doctor`, and intercepts outbound model traffic via the host egress proxy.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `950` GitHub stars, release `v0.40.4`, pushed `2026-12-18`, license `MIT`.
* **Runtime footprint:** Python/JS execution and hidden `by llm()` network calls fall far outside Sharbh's `<50 MB` idle RSS and `<16 ms` editor latency budgets (`Unmeasured` RSS in repo).
* **Benchmark note:** Sharbh contains no independent benchmark comparing Jac `by llm()` token overhead against explicit Rust structured-output calls (`llguidance`).

---

## Security Posture, CVEs, and User Pain Points

* **Hidden LLM egress:** Inline `by llm()` expressions obscure cost accounting, token budgets, `TrustRank` taint flow, and `Airgap-Local` enforcement unless intercepted by an egress proxy.
* **Implicit persistence magic:** Automatic `.jac/` graph storage hides SQL/transaction boundaries, lock contention, and schema-migration behavior that systems tools keep explicit.
* **Python/JS host dependency:** Cannot satisfy Sharbh's zero-Python pure-Rust systems core guarantees.
* **Smaller ecosystem maturity:** At `950` stars and `v0.40.4`, third-party libraries, static analyzers, and debugging tools remain much smaller than standard Python, TypeScript, or Rust ecosystems.
* **Non-determinism inside pure-looking calls:** Functions styled like ordinary typed definitions silently depend on external stochastic LLMs, complicating unit testing and replay.
* **CVE status:** `Undisclosed` in repo snapshot; inherited risks come from PyPI packages and unguarded `by llm()` calls.

---

## SWOT Analysis

* **Strengths:** Concise `MIT` syntax unifying `OSP` graphs, typed `by llm()` calls, and HTTP projection; smooth PyPI/JS interop; automatic return-type validation.
* **Weaknesses:** Hidden LLM egress and cost; implicit `.jac/` persistence; Python/JS host deps; small ecosystem (`950` stars); stochastic calls disguised as typed functions.
* **Opportunities:** Support `.jac` authoring cleanly in Sharbh via standard `LSP` and proxy-controlled test runs.
* **Threats:** Unmonitored `by llm()` calls violate `Airgap-Local` or blow token budgets; breaking language changes in pre-1.0 `v0.40.x`.

### Strategic Takeaways

* Treat `Jac` as an external user language (`Interop`), never as an implementation language for Sharbh internals.
* Keep model calls, persistence, and policy checks strictly explicit inside pure-Rust `srx-llm`, `srx-kernel.db`, and `Cedar`.

---

## Competitive Positioning and TCO

| Dimension | `Jac` (`MIT` `v0.40.4`) | Plain Python + `Pydantic` | Rust + `llguidance` + `SQLite` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS + API tokens) | `MIT` (`$0` OSS + API tokens) | `MIT` / permissive (`$0`) | Core strictly `MIT` |
| **Runtime Deps** | Python / JS + `.jac/` | Python | Single pure-Rust binary | Zero Python in `srxd` |
| **LLM Call Visibility** | Hidden (`by llm()` syntax) | Explicit SDK calls | Explicit `srx-llm` boundary | Explicit & budgeted |
| **Ecosystem Size** | Small (`950` stars) | Massive | Growing systems crate graph | Mature `Foundation` |
| **Persistence Model** | Implicit `.jac/` graph | Explicit ORM / SQL | Explicit `SQLite` schemas | Auditable state |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AI App Prototyper** | Ship full-stack AI demos fast. | Prompt/JSON glue slows iteration. | Low; keep `.jac` in Sharbh. | External `LSP` + egress proxy. |
| **Security Architect** | Track every outbound LLM call. | `by llm()` hides network egress. | Zero; proxy intercepts calls. | `Airgap-Local` enforcement. |
| **Systems Engineer** | Debug deterministic failures. | Stochastic syntax breaks replay. | High if rewriting core app. | Explicit `srx-audit.db` logs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious PyPI import impersonates helper. | Standard Python packaging. | Enforce lockfile pinning per workspace. |
| **Tampering** | Prompt injection alters `by llm()` output. | Return-type schema validation. | Valid JSON still carries tainted semantics. |
| **Repudiation** | Unlogged stochastic model response. | App-level logging only. | Capture all calls inside `srx-audit.db`. |
| **Information Disclosure** | `by llm()` ships local `.jac/` data offsite. | Env key control. | Enforce `Airgap-Local` in egress proxy. |
| **Denial of Service** | Recursive `walker` loops spam model APIs. | Manual iteration bounds. | Cap spend/rate in host egress proxy. |
| **Elevation of Privilege** | Exposed `walker` HTTP endpoint lacks auth. | App-level guards. | Bind local dev servers to loopback only. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent `Airgap-Local` egress** | Critical | Medium | Data sent to cloud LLM | Egress proxy block log | Fail closed; point to local model. |
| **Stale `.jac/` test state** | Low | High | Flaky test assertions | Repeated test diff | Isolate `.jac/` per CoW worktree. |
| **Token burn in `walker` loop** | High | Medium | Unplanned API spend | Proxy budget alert | Kill run via rate/budget cap. |
| **Pre-1.0 compiler breaking change** | Medium | Medium | Broken `.jac` build | CI `jac check` fail | Pin `jac` version per repo. |
| **Non-deterministic replay fail** | Medium | High | Unreproducible bugs | Test flake telemetry | Record responses at egress proxy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI application prototypers and full-stack Python or TypeScript teams who build graph-backed agents and HTTP APIs without manual LLM schema glue. |
| **Positioning & Messaging** | AI-native Object-Spatial Programming (`OSP`) language that unifies `node`/`edge`/`walker` persistence, `by llm()` Meaning-Typed Programming, and web API projection. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`jaseci-labs/jac`, `v0.40.4`, `950` stars), official VS Code `LSP` extension, PyPI library compatibility, and Jaseci Labs documentation. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` compiler and runtime (`$0`). Developers pay external LLM API token bills directly; enterprise cloud pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up language adoption: write `.jac` files with VS Code `LSP`, run built-in server over `.jac/` storage, and reuse existing PyPI modules. |
| **Ecosystem, Partnerships & Moats** | Python/JS superset reach, automatic `by llm()` output validation, and built-in REST projection reduce boilerplate relative to standalone ORM plus SDK stacks. |
| **Retention, Expansion & Risks** | Graph state inside `.jac/` creates workflow stickiness. Risks include hidden `by llm()` egress, non-deterministic test replay, Python runtime weight, and small ecosystem size. |

### Sharbh Counter-GTM Playbook

* Support `.jac` projects as an optional external language `Interop` target via standard `LSP` diagnostics and `srx doctor` binary discovery (`ADR-0001`, `ADR-0006`, `FF-LNG-002`).
* Route `jac` test runs through Sharbh's credential-injecting host egress proxy. Teams gain `Airgap-Local` enforcement, budget caps, and `srx-audit.db` call logs without rewrites (`ADR-0003`, `ADR-0008`).
* Keep Sharbh's own `MIT` kernel (`srx-kernel.db`, `srx-llm`, `Cedar`) strictly explicit and pure Rust (`ADR-0004`, `ADR-0005`), and keep external Python/JS runtimes optional.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Concise `MIT`-licensed syntax unifying graph modeling (`OSP`), typed LLM calls (`MTP`), and HTTP API projection.
* Smooth PyPI and JS interop lowers friction for teams prototyping full-stack AI applications.
* Automatic return-type validation removes repetitive manual JSON parsing boilerplate.

### How Sharbh Outperforms or Uses It

* **Optional external LSP/CLI target (`Interop`):** Developers writing Jac apps get normal editing, `LSP`, terminal, and worktree support in Sharbh with `jac` discovered externally via `srx doctor` (`ADR-0001`, `ADR-0006`, `FF-LNG-002`).
* **Credential-injecting egress proxy:** Routes outbound `by llm()` calls from Jac test runs through Sharbh's host egress proxy so raw API keys stay out of worker processes and `Airgap-Local` stays enforceable (`ADR-0003`, `ADR-0008`).
* **Explicit core boundaries:** Sharbh keeps graph state (`srx-kernel.db`), model transport (`srx-llm`), audit logs (`srx-audit.db`), and authorization (`Cedar`) strictly explicit rather than hiding network calls inside syntax (`ADR-0004`, `ADR-0005`).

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
