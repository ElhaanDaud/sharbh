# outlines

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [dottxt-ai/outlines](https://github.com/dottxt-ai/outlines) (core engine: [dottxt-ai/outlines-core](https://github.com/dottxt-ai/outlines-core))
* **Access & License:** **`Apache-2.0`** (`dottxt-ai/outlines` and `dottxt-ai/outlines-core`)
* **Language / Stack:** **Python** (`outlines`) + **Rust** core (`outlines-core` with `pyo3` bindings)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`outlines` (`outlines-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dottxt-ai/outlines` | SPDX `Apache-2.0` | release `1.3.3` | stars `16,066` | pushed `2026-12-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python/Rust library stack only; no standalone developer CLI. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No editor extension or `LSP` integration. |
| **Web** | None | Server-side/inference library component only. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rust crate:** `outlines-core` on `crates.io` ships the FSM compiler standalone, though primary ergonomics target Python via `pyo3`.
* **Caching controls:** Outlines caches compiled FSM indices on disk (`OUTLINES_CACHE_DIR`) to mask repeated upfront compile latency.
* **Backend ecosystems:** Historically bundled inside `vLLM` and `SGLang` alongside newer `xgrammar` and `llguidance` backends.

---

## Core Concepts & Technical Mechanisms

Outlines (`dottxt-ai/outlines`) and its Rust engine (`outlines-core`, built with Hugging Face) implement **FSM-based structured generation** by compiling JSON Schemas, regexes, and grammars upfront into finite-state automata intersected with the model vocabulary.

* **Upfront `FSM` index compilation:** Precomputes transition tables mapping every grammar state to allowed tokenizer IDs before token generation starts.
* **`JSON Schema` to regex lowering:** Translates `Pydantic` models and `JSON Schemas` into regular expressions consumed by the Rust `FSM` builder.
* **Context-free grammar (`Lark`) support:** Accepts custom `CFG` rules alongside regex and `JSON` constraints for `DSL` output generation.
* **Rust core (`outlines-core`):** Ports heavy `FSM`-vocabulary intersection algorithms from `Python` into `Rust` for faster compilation and cross-language bindings.
* **`pyo3` Python bindings:** Exposes `outlines-core` indices to the `Python` `outlines` library powering local `transformers`, `vLLM`, and `llama.cpp` integrations.
* **Zero-failure logit masking:** Masks disallowed token logits to `-inf` on every decoding step, preventing malformed `JSON` or schema violations.
* **Caching for repeated schemas:** Amortizes upfront index construction (`OUTLINES_CACHE_DIR`) cleanly only when identical schemas repeat across thousands of batch calls.
* **Multiple backend wrappers:** Ships `Python` adapters targeting `transformers`, `llama-cpp-python`, `MLX`, `vLLM`, `SGLang`, and `OpenAI`-compatible clients.
* **Portable state-machine index:** Serializes precompiled `FSM` indices for reuse across inference workers serving static extraction schemas.
* **Superseded for dynamic tool schemas:** Contrasts sharply with lazy `Earley`/derivative engines (`llguidance`, `derivre`) built specifically for per-turn dynamic `MCP` tool sets.

```mermaid
flowchart LR
    Schema["JSON Schema / Pydantic / Regex / Lark"] --> Regex["Schema-to-Regex Compiler"]
    Vocab["Model Tokenizer Vocabulary"] --> Core["outlines-core (Rust FSM Intersection)"]
    Regex --> Core
    Core --> Cache["Static FSM Transition Table Cache"]
    Cache --> Mask["Per-Step Logit Mask (-inf)"]
    Mask --> Engine["Python Backend (transformers / vLLM / llama.cpp)"]
```

---

## Release Notes and Feature Evolution

* **`outlines-core` Rust port:** Extracted heavy `FSM`-vocabulary intersection into a `crates.io` Rust crate with `pyo3` bindings alongside Hugging Face.
* **`1.3.3` (pushed `2026-12-01`, `16,062` stars):** Mature `Apache-2.0` structured-output library for static batch extraction schemas.
* **Dynamic-schema shift (verified `2026-12-20`):** Modern serving stacks (`llama.cpp`, `vLLM`, `SGLang`) increasingly favor lazy `llguidance` (`MIT`) and `XGrammar` for turn-by-turn mutating agent tool lists.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OUTLINES_CACHE_DIR` | Env var | Disk cache for compiled `FSM` tables | Lazy compilation in `llguidance` |
| `pyo3` bindings | Packaging | Python wrapper over `outlines-core` | Pure-Rust `llguidance` (`MIT`) in `srx-llm` |
| `Pydantic` / `Lark` | Schema input | Static JSON/CFG grammar sources | Per-turn `Cedar`-filtered `MCP` schemas |
| `vLLM` / `SGLang` / `MLX` | Backends | Inference-server adapter hooks | Single-crate `srx-llm` integration |
| `Apache-2.0` license | Compliance | Permissive (excluded as redundant) | Standardized on `llguidance` (`MIT`) |

---

## Developer Workflow Analysis

1. **Define static schema:** Python developer authors a `Pydantic` model, `JSON Schema`, regex, or `Lark` grammar.
2. **Precompile `FSM`:** `outlines-core` intersects the schema with the tokenizer vocabulary and caches the table in `OUTLINES_CACHE_DIR`.
3. **Decode masked tokens:** Inference loop applies `-inf` logit masks on every decoding step to enforce valid output.
4. **Sharbh approach:** Standardizes on lazy-compiling pure-Rust **`llguidance`** (`MIT`) inside `srx-llm` so dynamic per-turn `Cedar`-filtered `MCP` schemas start without upfront `FSM` pauses.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `1.3.3` carries `16,062` GitHub stars with commits pushed `2026-12-01`.
* **Competitive latency gap:** Competing lazy engine **`llguidance`** (`MIT`) computes per-step masks in `~50 µs` CPU time without upfront full-vocabulary `FSM` compilation; upfront Outlines compilation spikes `TTFT` and memory on unique per-request schemas (`Unmeasured` exact Sharbh dynamic-MCP TTFT table).
* **Caching assumption:** Performs best on static schemas reused across batches rather than turn-by-turn mutating agent tool lists.

---

## Security Posture, CVEs, and User Pain Points

* **High `TTFT` on dynamic agent schemas (pain point):** Coding agents alter available `MCP` tools and `Cedar`-granted capabilities every turn—triggering repeated full-vocabulary `FSM` compilation pauses.
* **Memory spike per unique grammar (pain point):** Storing full state-by-vocabulary transition indices inflates RAM when serving dozens of distinct schemas concurrently.
* **Python/`pyo3` orientation:** Ergonomics, docs, and examples center on `Python` rather than idiomatic zero-Python pure-Rust inference workers.
* **Duplicate masking crate risk:** Keeping both `outlines-core` and `llguidance` inside `srx-llm` duplicates tokenizer/grammar plumbing and bloats builds.
* **Strictly superseded by `llguidance`:** `llguidance` (`MIT`) delivers faster cold startup via `Earley` `CFG` parsing + lazy derivative regex lexing (`derivre`) with native `llama.cpp`, `vLLM`, and `SGLang` support.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `dottxt-ai/outlines` `1.3.3` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pioneered `Apache-2.0` `FSM`-vocabulary structured outputs (`16,062` stars, `1.3.3`); fast amortized reuse on static batch schemas; broad `Python` backend wrappers. |
| **Weaknesses** | Upfront full-vocabulary `FSM` compile spikes `TTFT` and RAM on dynamic per-turn `MCP` schemas; `Python`/`pyo3` focus; duplicates `llguidance` plumbing. |
| **Opportunities** | Standardizing exclusively on `llguidance` (`MIT`) in `srx-llm` for `~50 µs` per-step lazy masking across dynamic `Cedar`-filtered tool schemas. |
| **Threats** | Build bloat, duplicate tokenizer bugs, and cold-start stalls if both `outlines-core` and `llguidance` coexist inside `srx-llm`. |

### Strategic Takeaways

* **SO:** Run lazy pure-Rust `llguidance` (`MIT`) inside `srx-llm` for `~50 µs` masking with zero upfront `FSM` stalls (`FF-LLM-002`).
* **WO:** Eliminate `Python`/`pyo3` bindings and duplicate grammar engines from pure-Rust inference workers.
* **ST:** Exclude `outlines` and `outlines-core` from Sharbh's Cargo graph strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Bound disk/RAM grammar caches so per-turn dynamic `MCP` tool lists never spike worker memory.

---

## Competitive Positioning and TCO

| Dimension | `outlines` / `outlines-core` | `llguidance` (Foundation) | `Sharbh` (`srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (excluded) | `MIT` (`Foundation`) | `MIT` core (`$0`) | Single engine |
| **Dynamic Schema RAM** | High (full `FSM` table) | Low (lazy `derivre`) | Bounded worker cache | Low RSS |
| **Per-Step Mask Cost** | Fast once cached; slow compile | `~50 µs` CPU lazy | `~50 µs` CPU lazy | Fast `TTFT` |
| **Offline / Air-Gap** | Fully local | Fully local | Full `AirgapLocal` default | Zero Python |
| **Sharbh Status** | **Disqualified** (superseded) | Adopted `Foundation` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Runtime Eng** | Constrain dynamic per-turn `MCP` calls. | Upfront `FSM` compile stalls `TTFT`. | Low; swap trait to `llguidance`. | `~50 µs` lazy `llguidance` in `srx-llm`. |
| **Rust Inference Dev** | Avoid `Python`/`pyo3` bloat in builds. | `outlines` targets `Python` ergonomics. | Zero; pure-Rust crate directly. | Idiomatic `MIT` pure-Rust stack. |
| **Batch Data Scientist** | Extract identical static JSON schemas. | Outside dynamic ADE agent loop. | Low; keep `outlines` externally. | Use `outlines` outside Sharbh. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Poisoned cached `FSM` file alters allowed tokens. | Local `OUTLINES_CACHE_DIR`. | Eliminate persistent cross-run `FSM` files. |
| **Tampering** | Schema regex triggers malformed tool call. | Strict `-inf` logit masking. | Post-decode `Cedar` + typed Rust parser. |
| **Repudiation** | Disputed tool schema version on failed turn. | None in mask layer. | Log schema hash inside `srx-audit.db`. |
| **Information Disclosure** | Cache leaks dynamic tool names across sessions. | Shared cache directory. | Per-session lazy memory in `srx-llm`. |
| **Denial of Service** | ReDoS / giant dynamic `FSM` exhausts RAM/`TTFT`. | Disk caching (static only). | Lazy `Earley` + Broker timeout caps. |
| **Elevation of Privilege** | Masked schema permits disallowed `MCP` tool. | Grammar matches input schema. | Enforce `Cedar` filter before decoding. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`TTFT` stall on dynamic `MCP` tool change** | High | High | Sluggish agent turns | Latency metric | Use lazy `llguidance` (`derivre`). |
| **RAM spike from unique grammar cache** | High | High | Worker OOM kill | RSS alert | Bound cache / skip full `FSM` tables. |
| **Duplicate tokenizer/grammar crate bug** | Medium | Medium | Build bloat + drift | Cargo audit | Standardize on one crate (`llguidance`). |
| **Untrusted schema regex complexity** | Medium | Medium | Compile hang | Timeout guard | Bounded `Earley` compile budget. |
| **Unwanted Python/`pyo3` build dep** | Low | Medium | Broken cross-OS builds | CI check | Pure-Rust `srx-llm` dependency graph. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python LLM application developers and batch extraction teams enforcing `Pydantic`, `JSON Schema`, regex, or `Lark` `CFG` outputs. |
| **Positioning & Messaging** | Positions as a zero-failure structured-generation library using `outlines-core` finite-state automata (`FSM`) intersected upfront with model tokenizers. |
| **Distribution & Acquisition Channels** | Distributes `Apache-2.0` packages (`1.3.3`, `16,066` stars) via `dottxt-ai/outlines`, `dottxt-ai/outlines-core`, PyPI, `crates.io`, and `vLLM`/`SGLang` integrations. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source Python and Rust libraries backed by `.txt` (`dottxt-ai`); commercial platform pricing and revenue stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer library funnel: wrap `transformers`, `MLX`, `llama-cpp-python`, or `vLLM` with `Pydantic` schemas and cache compiled `FSM` tables in `OUTLINES_CACHE_DIR`. |
| **Ecosystem, Partnerships & Moats** | Early category recognition (`16,066` stars), Hugging Face collaboration on `outlines-core`, and broad Python backend adapters drive inertia. |
| **Retention, Expansion & Risks** | Static batch reuse stays fast, while per-turn dynamic `MCP` schemas spike `TTFT` and RAM (`Unmeasured` dynamic table), driving `vLLM` and `SGLang` toward `llguidance` and `XGrammar`. |

### Sharbh Counter-GTM Playbook

* Disqualify `outlines` and `outlines-core` from Sharbh's Cargo graph (`ADR-0001`, `ADR-0006`) to eliminate upfront full-vocabulary `FSM` `TTFT` stalls, `OUTLINES_CACHE_DIR` cache leaks, and `pyo3` bloat.
* Route all structured decoding in `srx-llm` onto pure-Rust `llguidance` (`MIT` `Foundation`, `FF-LLM-002`, `ADR-0002`, `ADR-0004`), delivering `~50 µs` CPU lazy masking via `Earley` and `derivre`.
* Counter static-schema libraries with `Cedar`-filtered dynamic per-turn `MCP` schemas, bounded worker RAM, `srx-audit.db` schema hashes (`ADR-0003`–`ADR-0008`), and a single `MIT` dependency tree.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pioneered `Apache-2.0` FSM-vocabulary intersection for reliable structured LLM outputs and remains useful as a reference for static batch extraction schemas.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Excluded from Sharbh's `MIT` Cargo graph and release archives; replaced directly by lazy-compiling pure-Rust **`llguidance`** (`MIT`) inside `srx-llm` (`ADR-0001`, `ADR-0006`).
* **Dynamic MCP schema speed:** `llguidance` compiles per-turn `Cedar`-filtered MCP tool schemas lazily with `~50 µs` CPU per-step masking and minimal cold startup delay (`ADR-0002`, `ADR-0004`, `FF-LLM-002`).
* **Zero Python/`pyo3` clutter:** Standardizing on one pure-Rust grammar engine removes redundant crates and Python binding overhead (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Blocking first-token generation on upfront full-vocabulary FSM compilation whenever MCP tool schemas change.
* Carrying Python/`pyo3`-oriented dependencies inside a pure-Rust inference worker.

---

## Primary Sources

* [dottxt-ai/outlines GitHub repository](https://github.com/dottxt-ai/outlines)
* [dottxt-ai/outlines-core Rust crate repository](https://github.com/dottxt-ai/outlines-core)
* [outlines-core API docs on docs.rs](https://docs.rs/outlines-core)
* [Hugging Face collaboration blog on outlines-core](https://huggingface.co/blog)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [llguidance Dossier](../llguidance/README.md)
* [XGrammar Dossier](../xgrammar/README.md)
* [Design Directory Index](../README.md)
