# xgrammar

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mlc-ai/xgrammar](https://github.com/mlc-ai/xgrammar)
* **Access & License:** Open-source, **`Apache-2.0`** (`mlc-ai/xgrammar`)
* **Language / Stack:** **C++** core with **Python**, **JavaScript**, and **Swift** bindings (no official first-party Rust crate)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`xgrammar`** (`mlc-ai/xgrammar`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mlc-ai/xgrammar` | SPDX `Apache-2.0` | release `v0.2.9` | stars `2,063` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Embeddable library core used inside serving engines (`vLLM`, `SGLang`, `MLC-LLM`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No editor extension. |
| **Web** | Indirect | Official `JS`/`WASM` binding serves browser runtimes like `WebLLM`. |
| **Mobile** | Indirect | Official `Swift` binding targets iOS/macOS `MLC-LLM` deployments. |
| **Tablet** | Indirect | Same `Swift` library path as mobile. |
| **TV** | None | No TV target. |

### Hidden Flags, Environment Variables, and Wrappers

* **Core C++/Python API:** `TokenizerInfo`, `GrammarCompiler`, `CompiledGrammar`, and `fill_next_token_bitmask`.
* **Server activation:** Selected inside `vLLM` via `--structured-outputs-config.backend xgrammar` (or `auto`) and inside `SGLang` grammar flags.
* **Rust status:** Only unofficial community bindings exist; Sharbh avoids unofficial C++ FFI wrappers.
* **Schema subset care:** Keep JSON Schemas limited to portable subsets (`additionalProperties: false`) when switching between `xgrammar` and `llguidance`.

---

## Core Concepts and Technical Mechanisms

`xgrammar` (`v0.2.9`, `Apache-2.0`) is a `C++` constrained-decoding library built on a stack-based pushdown automaton (`PDA`) with vocabulary partitioning and persistent schema caching inside `vLLM`, `SGLang`, `TensorRT-LLM`, and `MLC-LLM`.

* **`PDA` grammar engine:** Pairs rule-level finite state machines with an execution stack to enforce recursive `JSON`, `EBNF`, `Lark`, and `GBNF` grammars.
* **Vocabulary partitioning:** Splits tokens into context-independent (prechecked once) and context-dependent (evaluated dynamically on the `PDA` stack).
* **Core compiler (`GrammarCompiler`):** Compiles raw schemas bound to `TokenizerInfo` into reusable `CompiledGrammar` artifacts.
* **Persistent compilation cache:** Reuses compiled grammars across high-QPS API requests for near-zero repeat compile delay.
* **Async prefill overlap:** Runs schema compilation concurrently with LLM prefill passes to prevent queue stalls.
* **CPU bitmask (`fill_next_token_bitmask`):** Builds allowed-token bitmasks on CPU cores overlapped with GPU forward passes.
* **Serving-stack adoption:** Embedded inside `vLLM` (default beside `llguidance`), `SGLang`, `TensorRT-LLM`, and `MLC-LLM`.
* **Polyglot bindings:** Ships official `Python`, `JavaScript`, and `Swift` wrappers atop the `C++` core.
* **No official Rust crate:** Rust callers face unofficial `C++` FFI glue rather than a first-party binding.
* **Static-schema bias:** Tuned for repeated batch-serving schemas rather than turn-by-turn dynamic agent `MCP` tool sets.

```mermaid
flowchart LR
    Schema["JSON Schema / EBNF / GBNF"] --> Comp["GrammarCompiler + TokenizerInfo"]
    Comp --> Cache["Persistent CompiledGrammar Cache"]
    Cache --> Part["Vocab Partition (Context-Free vs Dependent)"]
    Part --> Bitmask["fill_next_token_bitmask (CPU)"]
    Bitmask --> GPU["Overlapped GPU Forward Pass (vLLM / SGLang)"]
```

---

## Release Notes and Feature Evolution

* **Paper and `vLLM` default integration:** Published the `xgrammar` engine paper ([arXiv:2411.15100](https://arxiv.org/abs/2411.15100)) and replaced older backends in `vLLM` (`v0.35.0` onward beside `llguidance`).
* **`v0.2.9` (`2,062` stars, pushed `2026-12-17`):** Active `Apache-2.0` release with persistent caching, async prefill overlap, and `Python`/`JS`/`Swift` bindings.
* **Sharbh intake status (verified `2026-12-20`):** Indirect remote server **`Interop`**; local `srx-llm` standardizes on pure-Rust `llguidance` (`MIT`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / API | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--structured-outputs-config.backend` | `vLLM` flag | Picks `xgrammar` or `auto` | External server setting |
| `GrammarCompiler` | Library API | Compiles schema + `TokenizerInfo` | Handled server-side |
| `fill_next_token_bitmask` | Library API | CPU bitmask overlapped with GPU | External engine internal |
| `additionalProperties: false` | Schema rule | Keeps tool JSON strict | Enforced by `srx-llm` |
| `llguidance` local switch | Sharbh | Zero-FFI pure-Rust local default | Primary in `srx-llm` |

---

## Developer Workflow Analysis

1. **Normalize schemas once:** `srx-llm` restricts tool JSON Schemas to portable keywords supported by both `xgrammar` and `llguidance`.
2. **Decode locally in Rust:** Local workers call pure-Rust `llguidance` (`MIT`, zero C++ FFI) for dynamic per-turn `MCP` schemas.
3. **Route remote directly:** Requests sent to external `vLLM`/`SGLang` servers use `xgrammar` transparently when selected server-side.
4. **Avoid cold-compile thrash:** Keep dynamic tool catalogs local on `llguidance` to skip `20-50 ms` cold schema compiles.
5. **Validate output payloads:** Parse and verify returned tool-call JSON against `Cedar` and schema rules before dispatch.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v0.2.9` carries `2,062` GitHub stars with active commits pushed `2026-12-17`.
* **Compilation latency profile:** Cold compile takes roughly `20-50 ms`; cached hits approach `0` delay; CPU masking runs in microseconds overlapped with GPU work.
* **Dynamic-schema comparison:** Pure-Rust `llguidance` (`MIT`) skips the `20-50 ms` cold compile on turn-by-turn mutating `MCP` schemas (`~50 µs` single-core per-token masking).

---

## Security Posture, CVEs, and User Pain Points

* **`C++` FFI and toolchain overhead:** Linking directly into Rust needs `C++` compilers and unofficial FFI wrappers.
* **Cold-compile penalty on dynamic tools:** Coding agents mutate `MCP` schemas per workspace, turn, and `Cedar` grant, hitting cold `20-50 ms` paths often.
* **Superseded locally by `llguidance`:** `llguidance` (`MIT`) runs pure Rust with lazy Earley/derivative compilation and zero `C++` FFI.
* **Schema subset mismatch:** Subtle JSON Schema differences between `xgrammar` and `llguidance` break tool calls if un-normalized.
* **No official Rust commitment:** Upstream bindings focus on `Python`, `JS`, and `Swift`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.2.9` as of `2026-12-20`; `C++` memory-safety surface matters if linked directly.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Production `Apache-2.0` engine (`2,062` stars, `v0.2.9`); powers `vLLM`/`SGLang`/`TensorRT-LLM`/`MLC-LLM`; fast cached schemas; CPU/GPU overlap. |
| **Weaknesses** | `C++` core with no official Rust crate; `20-50 ms` cold compile on dynamic schemas; subtle JSON Schema subset diffs. |
| **Opportunities** | Transparent remote `Interop` when calling external `vLLM`/`SGLang` servers with normalized schemas (`FF-LLM-002`). |
| **Threats** | Memory-safety bugs if unofficial `C++` FFI enters `srx-llm` and silent schema drift between local and remote backends. |

### Strategic Takeaways

* **SO:** Consume `xgrammar` transparently behind external `vLLM`/`SGLang` servers via normalized JSON Schemas (`FF-LLM-002`).
* **WO:** Standardize local `srx-llm` decoding on pure-Rust `llguidance` (`MIT`) for low TTFT and zero `C++` FFI (`ADR-0001`, `ADR-0002`).
* **ST:** Validate every model-generated tool JSON on the host before `Cedar` policy evaluation (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never link unofficial `C++` FFI bindings for `xgrammar` inside Sharbh's pure-Rust workspace (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `xgrammar` (`Apache-2.0` `Interop`) | `llguidance` (`MIT` `Foundation`) | `Outlines` (Python) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | `MIT` (`$0` OSS) | `Apache-2.0` (`$0` OSS) | Pure-Rust `MIT` |
| **Idle Footprint** | Embedded inside `vLLM`/`SGLang` | Tiny in-process Rust lib | Heavy Python stack | Low idle RSS |
| **Offline / Air-Gap** | Remote/local C++ engine | Full local Rust default | Needs Python env | Local-first |
| **Cold Schema Compile** | `~20-50 ms` cold / `~0` cached | Lazy fast Earley/deriv | Slower cold compile | Fast dynamic tools |
| **Sharbh Status** | Indirect remote `Interop` | Built-in local choice | Separate dossier | Zero C++ FFI |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Serving Infra Eng** | Serve strict JSON at high QPS. | Cold compile stalls dynamic APIs. | Zero; runs inside `vLLM`. | Schema-normalized `Interop`. |
| **Rust ADE Dev** | Constrain dynamic `MCP` schemas. | No official `xgrammar` Rust crate. | Zero; use `llguidance` local. | Pure-Rust zero-FFI core. |
| **Security Engineer** | Avoid `C++` FFI memory risk. | Unofficial FFI wrappers rot fast. | Low; keep remote server-side. | Safe Rust host validation. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Remote server skips grammar flag. | Server config verification. | Re-validate JSON locally on host. |
| **Tampering** | Schema mismatch drops required field. | Normalized schema subset. | Enforce strict `serde` parse on return. |
| **Repudiation** | Disputed malformed tool call. | Request/response logs. | Record validation result in receipt. |
| **Information Disclosure** | Host schema leaks private enum names. | Minimal active `MCP` catalog. | Prune ungranted tools via `Cedar`. |
| **Denial of Service** | Pathological schema causes `50 ms+` stall. | Persistent cache / async prefill. | Bound schema depth/size pre-send. |
| **Elevation of Privilege** | Memory bug in `C++` FFI wrapper. | No direct FFI in `srx-llm`. | Keep `xgrammar` external only. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Schema subset mismatch** | Medium | High | Rejected remote tool call | Schema linter / HTTP `400` | Normalize subset inside `srx-llm`. |
| **Dynamic `MCP` cold-compile stall** | Low | High | Higher agent TTFT | Latency histogram | Use local `llguidance` for dynamic sets. |
| **Unofficial Rust FFI crash** | High | Medium | Worker abort / UB | Policy ban on FFI | Keep pure-Rust `llguidance` local. |
| **Unbounded recursive schema DoS** | Medium | Low | Serving thread hang | Schema complexity gate | Reject oversized schemas pre-compile. |
| **Backend skips strict JSON check** | High | Low | Invalid tool args | Host `serde` validation | Fail closed and request retry. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | LLM serving infrastructure teams and inference engine maintainers (`vLLM`, `SGLang`, `TensorRT-LLM`, `MLC-LLM`) who serve high-QPS structured JSON outputs. |
| **Positioning & Messaging** | Presents `xgrammar` (`v0.2.9`) as a fast `C++` pushdown automaton (`PDA`) constrained-decoding library with vocabulary partitioning and CPU/GPU overlap (`arXiv:2411.15100`). |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`mlc-ai/xgrammar`, `2,063` stars, pushed `2026-12-17`), academic paper citations, default `vLLM` backend flags, plus `Python`, `JS`/`WASM`, and `Swift` packages. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source library (`NO` commercial SaaS or enterprise tier disclosed in dossier). |
| **Sales Motion & Adoption Loop** | Infrastructure engineers enable `--structured-outputs-config.backend xgrammar` inside `vLLM` or `SGLang` and reuse `CompiledGrammar` caches across static API schemas. |
| **Ecosystem, Partnerships & Moats** | Deep integration across `vLLM`, `SGLang`, `TensorRT-LLM`, `MLC-LLM`, and `WebLLM`, backed by persistent schema caches and async prefill overlap. |
| **Retention, Expansion & Risks** | Serving-stack defaults sustain adoption, while missing first-party Rust bindings, `20-50 ms` cold compiles on dynamic `MCP` schemas, and `C++` FFI overhead limit embedded Rust ADE use. |

### Sharbh Counter-GTM Playbook

* **Transparent remote `Interop` positioning:** Consume `xgrammar` passively when `srx-llm` calls external `vLLM` or `SGLang` endpoints (`FF-LLM-002`). Normalize tool schemas to portable JSON subsets (`additionalProperties: false`).
* **Zero-lock-in local Rust decoding:** Standardize local tool decoding on pure-Rust `llguidance` (`MIT`, `~50 µs` per-token masking) inside `srx-llm` (`ADR-0001`, `ADR-0002`). Dynamic `Cedar`-filtered schemas avoid `20-50 ms` cold compiles.
* **Pure-Rust boundary messaging:** Exclude `xgrammar` from Cargo build graphs (`ADR-0006`, `ADR-0008`) to ship zero unofficial `C++` FFI wrappers. Validate all returned tool JSON via host `serde` checks (`ADR-0004`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Production-proven `Apache-2.0` constrained decoding inside `vLLM`, `SGLang`, `TensorRT-LLM`, and `MLC-LLM` with fast persistent schema caching and CPU/GPU overlap.

### How Sharbh Outperforms or Uses It

* **Indirect remote `Interop`:** Consumed transparently whenever Sharbh routes requests to external `vLLM` or `SGLang` servers running `xgrammar` (`ADR-0001`, `ADR-0006`, `FF-LLM-002`).
* **Pure-Rust `llguidance` locally:** Inside `srx-llm`, Sharbh uses `llguidance` (`MIT`) for low cold TTFT on dynamic per-turn `MCP` schemas and zero `C++` FFI (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Unified schema normalizer:** Enforces compatible JSON Schema subsets (`additionalProperties: false`) once inside `srx-llm` so tool calls match locally and remotely (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Adding unofficial `C++` FFI wrappers inside `srx-llm` to duplicate `llguidance`.
* Accepting `20-50 ms` cold-compile stalls whenever dynamic `Cedar`-filtered `MCP` schemas change.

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
