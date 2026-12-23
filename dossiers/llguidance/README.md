# `llguidance` (`guidance-ai/llguidance`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [guidance-ai/llguidance](https://github.com/guidance-ai/llguidance) | [crates.io/crates/llguidance](https://crates.io/crates/llguidance)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** constrained-decoding engine (JSON Schema, regex, Lark-like CFG) + C/Python/TS bindings (`toktrie`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guidance-ai/llguidance` | SPDX `MIT` | release `v1.11.0` | stars `936` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Benchmark and grammar test binaries; primary artifact is an embeddable Rust crate. |
| **TUI** | None | Library only. |
| **Desktop GUI** | Library | Embedded inside local LLM inference runtimes (`srx-llm`, `mistral.rs`, `llama.cpp`). |
| **IDE** | Library | Guarantees syntactically valid tool-call JSON payloads for agent loops. |
| **Web** | Library | Integrated into Chromium browser AI (`window.ai`) and WASM-compatible Rust builds. |
| **Mobile** | Library | Pure-Rust `toktrie` + parser core embeds cleanly on mobile targets. |
| **Tablet** | Library | Same mobile crate path. |
| **TV** | None | Inference-layer library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime integrations:** Ships native backends for `vLLM` (`--grammar-backend llguidance`), `SGLang`, `llama.cpp` (`-DLLAMA_LLGUIDANCE=ON`), `mistral.rs`, `onnxruntime-genai`, `TensorRT-LLM` (`LLGTRT`), and Chromium.
* **Grammar formats:** Accepts official JSON Schema subsets, regular expressions, and Lark-like Context-Free Grammars (`CFG`) that embed localized JSON schemas or regexes.
* **Companion benchmarks:** `JSONSchemaBench` (`10,000+` real-world schemas) and `MaskBench` micro-benchmark mask computation across tokenizers.

---

## Core Concepts and Technical Mechanisms

* **Per-token logit masking (`toktrie`):** Computes a boolean bitmask over the full vocabulary at each decode step and zeros invalid token logits before token selection.
* **Microsecond CPU mask speed:** Executes in pure Rust (`~50 µs` per token on a `128k` vocabulary) with minimal startup latency.
* **Async GPU/CPU overlap:** Computes the next token mask on `CPU` while the `GPU` runs the transformer forward pass to keep decode overhead near zero.
* **Fast-forward deterministic spans:** Emits mandatory literal tokens such as JSON braces, fixed keys, and colons directly without full `GPU` sample steps.
* **Earley-based CFG parser:** Parses context-free grammars (`CFG`) in `Lark` syntax and embeds localized `JSON Schema` rules or regular expressions (`regex`).
* **Byte-level `toktrie` alignment:** Maps tokenizer vocabulary tables to `UTF-8` byte prefixes so token masks enforce exact grammar boundaries across model families.
* **Broad JSON Schema coverage:** Supports nested objects, typed arrays, enums, conditionals, and string patterns validated in `MaskBench` and `10,000+` `JSONSchemaBench` schemas.
* **Multi-runtime integration:** Ships backends for `vLLM` (`--grammar-backend llguidance`), `SGLang`, `llama.cpp` (`-DLLAMA_LLGUIDANCE=ON`), `mistral.rs`, `onnxruntime-genai`, `TensorRT-LLM` (`LLGTRT`), and `window.ai`.
* **Cross-language FFI bindings:** Exposes the core Rust `llguidance` engine through C, Python, and TypeScript `toktrie` bindings without a Python runtime inside Rust hosts.
* **Bounded schema compilation:** Enforces memory and time limits against recursive `CFG` rules or pathological `regex` patterns from untrusted `MCP` tool schemas.
* **Zero-retry structured output:** Guarantees syntactic JSON conformance on the first pass so `srx-llm` eliminates wasted retry turns on local models.
* **Syntax-only security boundary:** Enforces structural validity only; every decoded payload still passes `serde` typing and `AgentPolicyGate` (`Cedar`) checks.

```mermaid
flowchart LR
    Schema["Tool JSON Schema / CFG / Regex"] --> Comp["llguidance Parser Compiler (Rust)"]
    Comp --> Trie["toktrie Mask Engine (~50 us / token)"]
    Gpu["GPU Forward Pass (LLM Logits)"] --> Sample["Masked Token Sampler"]
    Trie --> Sample
    Sample --> Out["Guaranteed Valid Tool Call JSON"]
```

---

## Release Notes and Feature Evolution

* **`v1.11.0` (verified `2026-12-18`, `936` stars):** Sustains the pure-Rust `MIT` constrained-decoding engine alongside C, Python, and TypeScript `toktrie` bindings.
* **Broad runtime integration:** Powers native backends in `vLLM` (`--grammar-backend llguidance`), `SGLang`, `llama.cpp` (`-DLLAMA_LLGUIDANCE=ON`), `mistral.rs`, `onnxruntime-genai`, `TensorRT-LLM` (`LLGTRT`), and Chromium.
* **Hybrid grammar support:** Accepts JSON Schema subsets, regexes, and Lark-like CFGs with embedded localized schemas or patterns.
* **Benchmark validation:** Tests mask latency and schema fidelity against `JSONSchemaBench` (`10,000+` real schemas) and `MaskBench`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--grammar-backend llguidance` | `vLLM` flag | Selects Rust `llguidance` masking backend | Local server integration in `srx-llm` |
| `-DLLAMA_LLGUIDANCE=ON` | `llama.cpp` build | Links `llguidance` constrained sampler | Optional local `llama-server` build flag |
| `toktrie` tokenizer adapter | Engine config | Aligns vocabulary byte tables to target model | Validated per loaded model in `srx-llm` |
| Grammar compile timeout & cap | Safety policy | Bounds memory/time on recursive schemas | Mandatory cap for MCP-supplied schemas |
| Fast-forward deterministic spans | Decoder | Emits literal syntax tokens without GPU steps | Default optimization in `GrammarConstraint` |

---

## Developer Workflow Analysis

1. **Tool schema compilation:** When a local model loads, `srx-llm` compiles allowed tool JSON Schemas into `llguidance` automata with strict size caps.
2. **Async mask overlap:** While the GPU executes the forward pass, CPU `toktrie` computes the next `128k`-vocab bitmask in `~50 µs`.
3. **Zero-retry tool calls:** Masked sampling emits syntactically valid JSON tool calls on the first pass without retry turns.
4. **Policy validation:** Every decoded payload still crosses typed `serde` parsing and `AgentPolicyGate` (`Cedar`) before execution.

---

## Empirical Metrics and Benchmarks

* **Mask latency:** Upstream reports **`~50 µs` CPU time per token** for a `128k` tokenizer vocabulary.
* **Benchmark coverage:** Evaluated against **`JSONSchemaBench`** (`10,000+` real-world JSON schemas) and **`MaskBench`**.
* **Adoption:** `936` GitHub stars (`guidance-ai/llguidance`, `v1.11.0`, pushed `2026-12-18`); embedded in `vLLM`, `SGLang`, `llama.cpp`, `mistral.rs`, and Chromium.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-memory grammar engine with zero filesystem, network, or shell access. *Critical distinction:* Grammar compliance guarantees **syntactic shape only** — it does *not* guarantee semantic safety, safe file paths, or benign shell arguments.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `guidance-ai/llguidance` as of `2026-12-20`. Enforce grammar compilation timeouts and schema-size limits against pathological regex/CFG backtracking bombs from untrusted MCP tool schemas.
* **Semantic illusion (pain point):** Developers sometimes mistake valid JSON schema output for validated security invariants, skipping `Cedar` and semantic validators.
* **Tokenizer alignment (pain point):** Requires exact vocabulary byte-level alignment with the target model (`toktrie` adapter per tokenizer family).

---

## Architectural Trade-offs and Limitations

* **Syntax vs. semantics:** Still requires post-generation typed Rust deserialization (`serde` + semantic checks) and `AgentPolicyGate` (`Cedar`) enforcement.
* **Tokenizer coupling:** Wrong tokenizer tables cause silent grammar misalignment or illegal token stalls.
* **No remote API control:** Applies directly to local inference engines (`srx-llm`); hosted APIs enforce structured outputs server-side.
* **Complex schema edge cases:** Extreme recursive schemas or unbounded regexes require explicit compilation caps.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust `MIT` crate (`v1.11.0`, `936` stars); `~50 µs`/token CPU mask latency on `128k` vocab; async GPU/CPU overlap; validated on `10,000+` `JSONSchemaBench` schemas; embedded across `vLLM`, `SGLang`, `llama.cpp`, and `mistral.rs`. |
| **Weaknesses** | Guarantees syntax only (not semantic safety); requires exact `toktrie` byte-level tokenizer alignment; applies to local inference only; extreme recursive schemas need compile caps. |
| **Opportunities** | Eliminates malformed tool-call retry loops on small local coding models inside `srx-llm` with zero Python runtime. |
| **Threats** | Developers treating valid JSON as authorized actions; pathological regex/CFG schemas from untrusted MCP servers stalling compilation; tokenizer mismatch stalls. |

### Strategic Takeaways

* **SO:** Wrap `llguidance` behind `GrammarConstraint` (`ADR-0002`, `ADR-0004`, `FF-025`) inside `srx-llm` for fast local tool-call guarantees.
* **WO:** Pair local `llguidance` masking with `BAML` SAP parsing as a fallback for remote APIs lacking grammar endpoints.
* **ST:** Enforce schema-size and compile-time caps on every untrusted MCP tool schema before automaton construction.
* **WT:** Never skip `serde` validation and `AgentPolicyGate` (`Cedar`) checks after constrained decoding completes.

---

## Competitive Positioning and TCO

| Dimension | `llguidance` (`v1.11.0`) | Alternatives (`Outlines` Python, `XGrammar`, retry loops) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT`); eliminates failed retry tokens | Retry loops waste tokens; Python adds runtime cost | Zero fee; lower local token waste |
| **Idle Footprint** | Minimal Rust crate inside `srx-llm` worker | `Outlines` carries Python interpreter bloat | `0 MB` inside `<50 MB` `srxd` |
| **Offline / Air-Gap** | `100%` offline in-process decoding | Same for local C++/Python engines | `AirgapLocal` default |
| **Extensibility** | JSON Schema, regex, Lark-like CFG | Varied CFG/JSON subset coverage | Unified `GrammarConstraint` trait |
| **Governance / License** | `MIT` (zero Python deps) | `Apache-2.0` (`XGrammar`, `Outlines`) | `MIT` core (`Cargo.lock` pinned) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Local LLM Engineer** | Keep small models emitting valid tool JSON | Unconstrained decoding triggers costly retries | Low; standard JSON Schema input | `~50 µs` async CPU logit masking |
| **Runtime Architect** | Share one grammar engine across backends | Python FSA libs stall first-token latency | Low behind `GrammarConstraint` trait | Pure-Rust `toktrie` (`MIT`) |
| **Security Reviewer** | Prevent malformed or hostile tool payloads | Valid JSON syntax hides unsafe arguments | Low; pair with `Cedar` checks | Compile caps + `AgentPolicyGate` |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong tokenizer table shifts token boundaries | Validate `toktrie` mapping on model load | Unverified custom tokenizer files |
| **Tampering** | Untrusted MCP schema injects hostile regex/CFG | Schema-size cap and compilation timeout | Crafted edge case inside regex engine |
| **Repudiation** | Silent fallback drops constraint on error | Log constraint mode in `srx-audit.db` | Unlogged external server flags |
| **Information Disclosure** | Constrained output leaks secrets via valid fields | Redact outputs and enforce `Cedar` policies | Prompt-injected secret echo |
| **Denial of Service** | Recursive JSON Schema stalls automaton build | Hard compilation time and memory limits | Slow compile near cap boundary |
| **Elevation of Privilege** | Valid JSON tool call carries unsafe file path | Always run `AgentPolicyGate` after decode | Policy rule misconfiguration |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Tokenizer mismatch stalls output** | High | Medium | Active model decode | Load-time vocab hash check | Reload matching `toktrie` or reject model |
| **Unbounded MCP schema hangs compiler** | High | Medium | `srx-llm` worker | Compile timeout / size limit | Reject schema; fall back to `serde` check |
| **Syntactic pass hides unsafe args** | Critical | Low | Tool execution boundary | `AgentPolicyGate` (`Cedar`) | Deny call; audit offending args |
| **Unsupported JSON Schema keyword** | Low | Medium | One tool definition | Schema lint at registration | Simplify schema or use SAP fallback |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Inference runtime architects, local-LLM tool builders, and browser AI teams that need fast constrained tool-call decoding without Python dependencies. |
| **Positioning & Messaging** | Guidance-ai positions `llguidance` (`v1.11.0`) as a pure-Rust `toktrie` engine with `~50 µs` per-token CPU masking on `128k` vocabularies and async GPU overlap. |
| **Distribution & Acquisition Channels** | Acquires adopters via GitHub (`guidance-ai/llguidance`, `936` stars), `crates.io`, `JSONSchemaBench` (`10,000+` schemas), `MaskBench`, and Chromium (`window.ai`) adoption. |
| **Pricing, Packaging & Monetization** | Distributes as a `$0` `MIT` Rust crate with C, Python, and TypeScript `toktrie` bindings; commercial support or paid tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Runtime teams enable native backends in `vLLM` (`--grammar-backend llguidance`), `SGLang`, `llama.cpp` (`-DLLAMA_LLGUIDANCE=ON`), `mistral.rs`, or `TensorRT-LLM` (`LLGTRT`) and eliminate JSON retry loops. |
| **Ecosystem, Partnerships & Moats** | Deep embedding across major C++/Rust inference servers, Chromium, and `JSONSchemaBench` creates high technical trust against Python `Outlines` and `XGrammar`. |
| **Retention, Expansion & Risks** | Expands across JSON Schema, regex, and Lark-like CFGs; risks center on tokenizer byte-table mismatches and developers mistaking valid JSON for safe tool arguments (`Undisclosed` churn). |

### Sharbh Counter-GTM Playbook

* Wrap `MIT`-licensed `llguidance` (`v1.11.0`) with full attribution behind Sharbh's `GrammarConstraint` trait (`ADR-0002`, `ADR-0004`, `FF-025`) inside `srx-llm`.
* Pin `Cargo.lock` hashes and bound schema size on untrusted MCP inputs. Keep `BAML` SAP parsing as a fallback while preserving `MIT` fork rights.
* Frame the boundary clearly: `llguidance` enforces syntactic structure at `~50 µs` per token, while `serde` parsing and `AgentPolicyGate` (`Cedar`) govern semantic tool authorization.

---

## How Sharbh Surpasses or Uses This

### What Makes `llguidance` Effective Today

* `~50 µs`/token pure-Rust `MIT` mask engine running asynchronously alongside GPU passes with zero Python dependency.
* First-class integration across `mistral.rs`, `llama.cpp`, `vLLM`, and `SGLang`, validated on `10,000+` real schemas (`JSONSchemaBench`).

### How Sharbh Outperforms or Uses It

* **`Foundation` structured-output layer (`srx-llm`):** Embeds `llguidance` behind Sharbh's `GrammarConstraint` trait (`ADR-0002`, `ADR-0004`, `FF-025`) to constrain local tool calls, edit payloads, and Task DAG IR updates cleanly inside `srx-llm` worker processes.
* **Enforces schema caps + semantic `Cedar` gates:** Caps compilation size/time for MCP-supplied JSON schemas and validates every decoded payload through `AgentPolicyGate` (`Cedar`) before execution. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Legacy Python constrained-decoding libraries (`Outlines`) adding interpreter overhead and slow first-token latency.
* Treating syntactic JSON validity as sufficient security authorization.
* Compiling unbounded untrusted MCP schemas without resource caps.

---

## Primary Sources

* [llguidance GitHub Repository](https://github.com/guidance-ai/llguidance)
* [llguidance Releases (`v1.11.0`)](https://github.com/guidance-ai/llguidance/releases)
* [Generating Structured Outputs from Language Models (`JSONSchemaBench`)](https://arxiv.org/abs/2501.10868)
* [vLLM Structured Outputs Docs](https://docs.vllm.ai)

---

## Cross-References

* [mistral.rs Dossier](../mistral-rs/README.md)
* [Outlines Dossier](../outlines/README.md)
* [XGrammar Dossier](../xgrammar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
