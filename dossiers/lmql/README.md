# LMQL (`eth-sri/lmql`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [eth-sri/lmql](https://github.com/eth-sri/lmql) | [LMQL Docs](https://lmql.ai)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Python** / SQL-superset query language + token-level logit-masking runtime (ETH Zurich SRI Lab)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LMQL** (`eth-sri/lmql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eth-sri/lmql` | SPDX `Apache-2.0` | release `v0.7.3` | stars `4,231` | pushed `2025-05-22` | verified `2026-12-21` (`github-api`)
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
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Declarative `where` constraints:** Embeds regex, `len()`, `INT`, `STOPS_AT`, and set-membership (`in [...]`) clauses inside Python-superset prompts.
* **Eager logit masking:** Computes valid next-token follow sets during decoding to mask schema-violating tokens before sampling.
* **Stale maintenance signal:** Last release `v0.7.3` with last GitHub push `2025-05-22`, overtaken by fast Rust CFG/JSON-Schema engines (`llguidance`, `xgrammar`).
* **Local vs. remote gap:** Token-level masking runs fast only with direct local logit access; remote API wrappers fall back to retry/speculative calls.

---

## Core Concepts & Technical Mechanisms

* **Constrained decoding pioneer:** Combined prompt templates, scripted control flow, and token-level boolean constraints in one declarative language.
* **Partial-evaluation masks:** Compiles `where` clauses into incremental automata that prune invalid token IDs at each decode step.
* **Scripted multi-step prompting:** Embeds Python loops, conditionals, and variable bindings inside a single `.lmql` query block.
* **SQL-inspired query syntax:** Pairs `argmax` / `sample` decoder selectors with `from` model targets and `where` predicates.
* **Follow-map caching:** Reuses precomputed valid token prefixes across repeated prompt paths to trim `Python` overhead.
* **Interactive mask playground:** Visualizes pruned tokens and branching probabilities in a browser inspector for debugging `automata` constraints.
* **Decoding strategy pluggability:** Supports greedy `argmax`, temperature `sample`, and `beam` search strategies over supported backends.
* **Dual backend abstraction:** Connects directly to local `HuggingFace` / `llama.cpp` logits or wraps closed `HTTP` APIs with speculative batching.
* **Built-in primitive validators:** Ships `INT`, `STOPS_AT`, `REGEX`, `len()`, and list membership (`in [...]`) predicates out of the box.
* **Research-era trade-off:** `Python` runtime evaluation cannot match native Rust bitmask throughput such as `llguidance` (`~50 µs` class).

```mermaid
flowchart LR
    Query["LMQL Query (Python + where Clauses)"] --> Eval["Partial Evaluator (Automata)"]
    Eval --> Mask["Token Logit Mask (Valid Next Tokens)"]
    Mask --> Model["Local Model Logits (HF / llama.cpp)"]
    Model --> Out["Schema-Conforming Output"]
    Eval -. "Slow API fallback" .-> Api["Remote Hosted API"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **ETH Zurich SRI research launch** | Published SQL-superset prompt language with eager token logit masking. | Validated constrained decoding before modern CFG libraries matured. |
| **`v0.7.3` (last push `2025-05-22`)** | Latest verified release on GitHub (`4,231` stars). | No repository pushes for over 18 months as of December 2026. |
| **2026 ecosystem shift** | Rust `llguidance` and `xgrammar` replaced Python mask loops in production engines. | Left `.lmql` largely legacy for new pure-Rust ADE designs. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Clause | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.lmql` query files | Project | Python-superset files defining decoder, prompt, and `where` predicates. |
| `where` clause predicates | Query-level | Constrains outputs via regex, `INT`, `len()`, `STOPS_AT`, and `in [...]`. |
| Decoder selector (`argmax`/`sample`) | Query-level | Picks deterministic or stochastic sampling across model logits. |
| **Keybindings / ADE config** | None | Ships no TUI or desktop editor keybindings. |

---

## Developer Workflow Analysis

1. **Author `.lmql` query:** Developer mixes Python control flow, prompt strings, and `where` constraints in a custom file.
2. **Select local or API backend:** Operator attaches `HuggingFace`/`llama.cpp` for direct logits or configures a hosted API fallback.
3. **Compile partial evaluator:** Runtime builds token-mask automata from constraint expressions.
4. **Inspect in playground:** Engineer views masked tokens and branch probabilities in the web debugger.
5. **Maintain bespoke DSL:** Team absorbs non-standard syntax friction because ordinary Python linters and formatters do not parse `.lmql`.

---

## Empirical Metrics and Benchmarks

* **Adoption and staleness:** `4,231` GitHub stars (`eth-sri/lmql`, last release `v0.7.3`, pushed `2025-05-22` — over 18 months inactive as of Dec 2026).
* **CPU masking overhead vs. `llguidance`:** Python mask evaluation trails pure-Rust `llguidance` (`~50 µs` class; `Unmeasured` head-to-head in Sharbh CI).
* **Token savings:** Eliminates format-drift retry turns with local logits (`Unmeasured` exact savings across Sharbh workloads).
* **API fallback overhead:** Speculative batching latency on closed APIs remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Stale upstream maintenance:** Last pushed `2025-05-22`, increasing exposure to unpatched Python CVEs and newer tokenizer incompatibilities.
* **Python `exec` / DSL surface:** Embedding arbitrary Python logic inside prompt files widens injection risk without external isolation.
* **Heavy Python/PyTorch stack:** Incompatible with Sharbh's zero-Python pure-Rust binary distribution.
* **Closed-API ergonomics gap:** Remote OpenAI/Anthropic APIs hide raw logit vectors, breaking eager token masking.
* **Tooling friction:** Custom SQL-plus-Python syntax degrades LSP navigation, code review, and formatting.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Pioneered declarative constrained decoding; clear playground visualization of token masks; `Apache-2.0` license; `4,231` GitHub stars. |
| **Weaknesses** | Inactive since `2025-05-22`; slow Python mask evaluator; custom `.lmql` DSL breaks standard tooling; heavy PyTorch dependency. |
| **Opportunities** | Developers value schema-guaranteed local outputs that remove JSON parse retries. |
| **Threats** | Actively maintained `MIT` pure-Rust engines (`llguidance`, `xgrammar`) and native API structured outputs completely supersede Python DSLs. |

### Strategic Takeaways

* Preserve the core idea of eager token-level masking and interactive mask inspection in `srx-llm`.
* Reject `.lmql` syntax and stale Python runtimes in favor of `llguidance` + standard JSON Schema from Rust types.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **LMQL (`v0.7.3`)** | `Apache-2.0` Python DSL | Heavy Python/PyTorch stack; `Unmeasured` RSS; works offline with local weights | Zero license fee; high maintenance risk due to stalled repo (`2025-05-22`) |
| **`llguidance` (`v1.11.0`)** | `MIT` pure-Rust crate | `~50 µs` class per-token mask; full offline `Airgap-Local` support | Zero license fee; uses standard JSON Schema/CFG (low lock-in) |
| **Sharbh (`srx-llm`)** | Pure-Rust **`MIT`** stack | Integrated inside `mistral.rs`; zero Python sidecar | Zero license fee; constraints generated directly from `serde`/`schemars` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **ML systems engineer** | Guarantee valid JSON/CFG outputs from local quantized models without retries. | Low switching cost: replace `.lmql` predicates with `schemars` JSON Schema fed into `llguidance`. |
| **Prompt/eval researcher** | Debug token probability shifts and mask pruning visually. | Low migration friction once mask trace exports move into `srx-ui` diagnostics. |
| **Production ADE maintainer** | Keep constrained decoding fast, safe, and free of unmaintained Python deps. | High churn away from stale `v0.7.3` toward actively maintained Rust CFG libraries. |

---

## STRIDE Threat Model

| Threat | Mechanism in LMQL | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Remote API wrappers rely on caller-managed bearer keys inside Python env. | Keep provider credentials isolated inside `srx-sandbox` egress proxy. |
| **Tampering** | Untrusted `.lmql` prompt templates run arbitrary Python control flow. | Forbid executable prompt DSLs; run PTC inside `WASI 0.3` sandboxes. |
| **Repudiation** | Query logs lack immutable `ChangeId` provenance bindings. | Record structured constraint traces alongside `ChangeId` task receipts. |
| **Information Disclosure** | Speculative remote API calls transmit extra prompt prefixes externally. | Prefer local `mistral.rs` + `llguidance` inside `Airgap-Local` mode. |
| **Denial of Service** | Slow Python regex automata stall decoding or exhaust memory. | Use bounded Rust `llguidance` state machines with step/time caps. |
| **Elevation of Privilege** | Embedded Python `exec` inherits host filesystem and network access. | Execute tool scripts only behind `Cedar` policies and OS confinement. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Tokenizer mismatch on new 2026 models** | High | High | Mask compile error | Use actively maintained `llguidance` (`v1.11.0`) tokenizer bridges. |
| **Unpatched Python dependency CVE** | High | Medium | Supply-chain scan | Eliminate Python runtime from core `srx-llm` decoding path. |
| **Closed API rejects logit masking** | Medium | High | Provider capability check | Fall back to API native JSON Schema validation in `srx-llm`. |
| **Malicious `.lmql` template runs host code** | Critical | Low | Static review / policy | Ban arbitrary host-Python prompt templates entirely. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Academic prompt researchers and early constrained-decoding adopters writing scripted Python-plus-SQL queries with declarative `where` predicates. |
| **Positioning & Messaging** | ETH Zurich SRI Lab positioned LMQL (`v0.7.3`) as an LLM-native programming language combining scripted prompting, eager logit masking, and a visual mask playground. |
| **Distribution & Acquisition Channels** | Built visibility via `eth-sri/lmql` (`4,231` stars), `lmql.ai` documentation, browser playground demos, research papers, and a community VS Code syntax extension. |
| **Pricing, Packaging & Monetization** | Distributed at `$0` open-source (`Apache-2.0`); commercial licensing, enterprise support, or revenue figures remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer writes `.lmql` files with `argmax`/`sample` and `where` constraints (`INT`, `REGEX`, `STOPS_AT`), attaches local `HuggingFace`/`llama.cpp` logits, and inspects masks in browser. |
| **Ecosystem, Partnerships & Moats** | Early academic citation authority and visual probability debugging created mindshare before modern Rust CFG libraries. |
| **Retention, Expansion & Risks** | Repository stalled after `2025-05-22` (`v0.7.3`), custom syntax breaks standard Python linters/LSPs, closed APIs reject logit masking, and `llguidance` beats Python speed (`Undisclosed` retention). |

### Sharbh Counter-GTM Playbook

* Trigger displacement when stalled `v0.7.3` tokenizer tables break on 2026 models, PyTorch bloat blocks lean installs, or custom `.lmql` files fail team IDE and CI linting.
* Replace `.lmql` constraints with `serde`/`schemars` JSON Schemas enforced by `MIT` `llguidance` (`v1.11.0`) in `srx-llm` + `mistral.rs` (`ADR-0001`, `ADR-0005`, `FF-LLM-002`). Isolate scripted loops inside `WASI 0.3` `psychoscript` (`ADR-0007`).
* Counter bespoke DSL lock-in with standard Rust types, `~50 µs` pure-Rust masking, native remote API JSON Schema fallback, and live token-mask inspection inside `srx-ui`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved declarative constrained decoding removes JSON/syntax drift and wasted retry turns on local models.
* Clear visual playground concepts show token mask pruning step by step.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `llguidance` (`srx-llm`):** Adopts actively maintained `MIT` `llguidance` (`v1.11.0`) inside `mistral.rs` for fast CFG and JSON-Schema masking with zero Python DSL (`ADR-0001`, `ADR-0005`, `FF-LLM-002`).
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
