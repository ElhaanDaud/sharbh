# Mirascope

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [Mirascope/mirascope](https://github.com/Mirascope/mirascope) *(`mirascope.com`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python + TypeScript** monorepo (`python/`, `typescript/`, `bun.lock`, Pydantic structured outputs)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Mirascope** (`Mirascope/mirascope`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Mirascope/mirascope` | SPDX `MIT` | release `v2.8.4` | stars `1,542` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Dual-language SDK (`uv add "mirascope[all]"` in Python; Bun/TS package in `typescript/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Editor-agnostic library. |
| **Web** | Partial | Documentation site and website built inside `website/` via `bun run website:dev`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **"The LLM Anti-Framework" posture:** Rejects opaque chains and hidden agent loops in favor of plain Python/TypeScript functions decorated with `@llm.call` and `@llm.tool`.
* **Explicit tool-execution loop:** Quickstart shows callers explicitly driving `while response.tool_calls: response = response.resume(response.execute_tools())` instead of hiding recursion inside a black-box runner.
* **Typed structured parsing:** Accepts Pydantic `BaseModel` via `format=` and exposes `.parse()` to return typed objects cleanly.
* **Cross-language monorepo:** Ships unified documentation (`docs/content`) across `python/` (`v2.8.4`, `requires-python >= 3.10`) and `typescript/` packages managed with Bun.

---

## Core Concepts and Technical Mechanisms

* **Minimalist provider string:** Uses one uniform `provider/model` identifier such as `anthropic/claude-sonnet-5-5` across frontier model APIs.
* **Function decorator interface:** Turns plain host functions into model calls and tool definitions with `@llm.call` and `@llm.tool`.
* **Explicit tool-execution loop:** Keeps multi-turn control flow in host code via `while response.tool_calls` and `response.resume()`.
* **Direct host tool callbacks:** Runs caller-supplied functions directly from `response.execute_tools()` without a hidden graph engine.
* **Typed schema outputs:** Accepts Pydantic `BaseModel` classes through the `format=` parameter and extracts objects via `.parse()`.
* **Automatic tool schemas:** Derives tool parameter schemas directly from typed Python signatures and TypeScript type annotations.
* **Dual-language monorepo:** Keeps API parity across `python/` (`requires-python >= 3.10`, `pyproject.toml`) and `typescript/` managed with `bun.lock`.
* **Unified documentation pipeline:** Publishes shared guides from `docs/content` and `content/` into the `website/` app via `bun run website:dev`.
* **Repository governance layout:** Ships `STRUCTURE.md`, `AGENTS.md`, `.gitguardian.yml`, `.codespellrc`, `.husky`, and `ci.yml` for contributor checks.
* **Caller-scoped trust boundary:** Relies on ambient environment keys and host callbacks without built-in `Cedar` or sandbox isolation.
* **Sharbh supersession target:** Implements explicit tool-resume loops inside pure-Rust `srx-llm` and `srx-orch` with `serde`, `schemars`, `llguidance`, `srx-policy`, `srx-sandbox`, and `ByoProxyInjected` (`ADR-0007`).

```mermaid
flowchart LR
    Fn["@llm.call + @llm.tool Function"] --> Mira["Mirascope v2.8.4 (Python / TS)"]
    Mira --> Api["Frontier LLM API (provider/model)"]
    Api --> Loop["Explicit Caller Tool Loop (.resume)"]
    Loop --> Parse["Typed Output (.parse)"]
```

---

## Release Notes and Feature Evolution

* **`v2.8.4` (`2026-12-16`, pushed `2026-12-19`, `1,542` stars, `186` forks, `MIT`):** Actively maintained `2.x` cross-language SDK (`Development Status :: 5 - Production/Stable`) spanning Python and TypeScript with unified docs and Bun-based website tooling.

---

## Application Settings, Keybindings, and Configuration Schema

* **Monorepo layout:** Houses `python/` (`pyproject.toml`, examples, `LICENSE`), `typescript/`, `website/`, `content/`, `STRUCTURE.md`, `AGENTS.md`, `bun.lock`, and `.gitguardian.yml`.
* **CI and quality config:** Uses `.codespellrc`, `.husky`, `.cursorrules`, `.claude`, `.vscode`, and GitHub Actions (`ci.yml`) with Codecov reporting.

---

## Developer Workflow Analysis

1. **Install SDK:** Engineer runs `uv add "mirascope[all]"` (Python) or installs the TypeScript package via Bun.
2. **Annotate call:** Developer decorates a typed function with `@llm.call("provider/model", format=..., tools=[...])`.
3. **Run explicit loop:** Application loops over `response.tool_calls` and calls `response.resume(response.execute_tools())`.
4. **Parse result:** Caller extracts a strongly typed object with `response.parse()`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python/TypeScript library SDK).
* **GitHub traction:** `1,542` stars, `186` forks, and `59` open issues on `Mirascope/mirascope` (`MIT`), release `v2.8.4`.

---

## Security Posture, CVEs, and User Pain Points

* **Caller-managed tool execution:** Explicit `response.execute_tools()` runs host functions directly; enforcing sandboxing, policy checks, and rate limits remains the caller's responsibility.
* **Ambient provider credentials:** Standard Python/TS SDK patterns rely on ambient environment variables rather than an OS-keyring proxy.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Smaller ecosystem than large frameworks (`1,542` stars); no built-in daemon, sandbox, audit database, or multi-surface UI; Python/TypeScript runtime dependency for native systems projects.

---

## SWOT Analysis

* **Strengths:** Cleanest anti-framework ergonomics (`MIT`, `v2.8.4`, active Dec 2026 releases), explicit tool loops, unified Python + TypeScript monorepo, and low issue backlog (`59` open).
* **Weaknesses:** SDK-only scope (no runtime isolation, policy engine, audit log, or UI) and Python/TS runtime requirements.
* **Opportunities:** Validates keeping Sharbh's `srx-llm` trait thin, explicit, and free of opaque graph magic.
* **Threats:** First-party provider SDKs and Rust-native multi-provider crates erode demand for thin Python/TS wrapper libraries.

---

## Competitive Positioning and TCO

| Dimension | Mirascope (`v2.8.4`) | Sharbh `srx-llm` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + TypeScript (Bun) | Pure-Rust static binary (`srx`) |
| Control flow | Explicit host-language loops | Explicit Rust async loop + bounded DAG |
| Structured output | Pydantic `format=` + `.parse()` | `serde` / `schemars` + `llguidance` |
| Tool security | Caller responsibility | `Cedar` `srx-policy` + `srx-sandbox` |
| Secret custody | Ambient env vars | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Implementing Mirascope's thin explicit-loop philosophy directly in Rust removes two extra runtimes (Python and Bun) and adds compile-time safety plus built-in security enforcement.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants thin, readable LLM calls with typed schemas and zero heavyweight framework magic.
* **TypeScript / Python team:** Wants identical API ergonomics across polyglot services without switching paradigms.
* **Sharbh architect:** Wants to mirror explicit tool-resume loops inside pure-Rust `srx-llm` without inheriting Python/Node dependencies.
* **Switching costs:** Low; explicit `provider/model` identifiers and JSON Schemas transfer trivially to `srx-llm` config contracts.

---

## STRIDE Threat Model

| Category | Risk in Mirascope (`v2.8.4`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Prompt text coerces bogus tool call arguments | Validate arguments against strict Rust types |
| **Tampering** | Unbounded tool execution modifies host files | Run tools inside CoW worktree + `srx-sandbox` |
| **Repudiation** | Bare SDK omits persistent tool-call audit log | Record every call and receipt in `srx-audit.db` |
| **Information Disclosure** | Ambient env API keys exposed to dependencies | Host-side `ByoProxyInjected` OS-keyring proxy |
| **Denial of Service** | Caller `while response.tool_calls` lacks max cap | Enforce hard turn and token caps in `srxd` |
| **Elevation of Privilege** | `execute_tools()` runs unguarded host callbacks | Gate every tool action through `srx-policy` (`Cedar`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Caller forgets max iterations on `while` loop | Infinite tool-call spend | High | Turn counter | Build mandatory loop cap into `srx-orch` |
| Provider wire format changes | Parse or call failure | Medium | Contract tests | Isolate adapters behind `srx-llm` trait |
| Tool callback throws unhandled exception | Crashed turn | Low | Typed `Result` error | Convert tool failures to bounded model feedback |
| Malformed structured output on cloud API | `.parse()` error | Medium | Schema validator | Use `llguidance` locally + bounded cloud retries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python (`>=3.10`) and TypeScript application engineers who prefer explicit LLM tool loops over opaque graph or chain frameworks. |
| **Positioning & Messaging** | "The LLM Anti-Framework" (`Mirascope/mirascope`, `v2.8.4`) that pairs `@llm.call`/`@llm.tool` decorators with explicit `.resume()` loops and Pydantic `.parse()`. |
| **Distribution & Acquisition Channels** | GitHub (`1,542` stars, `186` forks), `mirascope.com/docs`, PyPI (`uv add "mirascope[all]"`), Bun TypeScript packages, and unified `docs/content`. |
| **Pricing, Packaging & Monetization** | Free `MIT` Python and TypeScript monorepo (`v2.8.4`, `$0`). Any hosted cloud or commercial revenue figures remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led adoption: install via `uv` or Bun, annotate one typed function with `provider/model`, and scale across polyglot backend services. |
| **Ecosystem, Partnerships & Moats** | Cross-language Python and TypeScript API parity, low issue backlog (`59` open issues), and clean Pydantic `BaseModel` structured outputs. |
| **Retention, Expansion & Risks** | Native provider SDKs erode thin wrapper demand. Caller-managed sandboxing, ambient env credentials, and missing loop caps block enterprise governance. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target systems and security teams that outgrow bare `execute_tools()` SDK loops without OS sandboxing, turn caps, `Cedar` gates, or audit logs.
* **Migration and proof-of-value:** Map `provider/model` configs and JSON Schemas into pure-Rust `srx-llm` and `srx-orch`. Enforce `serde`/`schemars`, `llguidance` decoding, `Cedar` `srx-policy`, `srx-sandbox`, `ByoProxyInjected`, and `srx-audit.db` (`ADR-0007`).
* **Counter-messaging:** Keep Mirascope's readable explicit-loop anti-framework clarity inside one `MIT` Rust binary with built-in loop ceilings, keyring auth, and zero Python/Bun dependencies.

---

## How Sharbh Surpasses or Uses This

### What Makes Mirascope Effective Today

* Earns developer loyalty (`1,542` stars, `MIT`, `v2.8.4`) by rejecting opaque framework bloat in favor of thin `@llm.call` / `@llm.tool` decorators, explicit `.resume()` tool loops, and clean cross-language Python/TypeScript parity.

### How Sharbh Outperforms or Uses It

* **Pure-Rust anti-framework design:** Preserves Mirascope's readable explicit-loop clarity inside `srx-llm` using Rust traits, `serde`, and compile-time type checks with zero Python or Bun runtime.
* **Built-in hardening:** Adds mandatory turn/spend ceilings, `Cedar` policy checks, `srx-sandbox` tool isolation, and `ByoProxyInjected` keyring custody around every tool loop (`ADR-0007`).
* **Grammar-level guarantees:** Pairs typed outputs with `llguidance` constrained decoding on local backends rather than relying solely on post-hoc parsing.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python and TypeScript/Bun runtime overhead for a core systems ADE.
* Delegating sandboxing, policy checks, audit trails, and loop termination limits entirely to callers.
* Ambient environment-variable provider key handling.

---

## Primary Sources

* [Mirascope/mirascope Repository (MIT)](https://github.com/Mirascope/mirascope)
* [Mirascope Releases (`v2.8.4`)](https://github.com/Mirascope/mirascope/releases)
* [Mirascope Documentation](https://mirascope.com/docs)

---

## Cross-References

* [Instructor Dossier](../instructor/README.md)
* [LlamaIndex Dossier](../llama-index/README.md)
* [CAMEL Dossier](../camel/README.md)
* [DSPy Dossier](../dspy/README.md)
* [BAML Dossier](../baml/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
