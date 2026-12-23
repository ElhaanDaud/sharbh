# Guidance

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [guidance-ai/guidance](https://github.com/guidance-ai/guidance) *(transferred from `microsoft/guidance`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python / Jupyter Notebook** constrained-generation DSL (`guidance/`, `client/`, `packages/`, pins **`llguidance==1.6.1`**)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Guidance** (`guidance-ai/guidance`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guidance-ai/guidance` | SPDX `MIT` | release `0.3.2` | stars `21,834` | pushed `2026-05-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python library package (`pip install guidance`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Partial | Interactive Jupyter notebook widget rendered via `guidance-stitch==0.1.5`. |
| **Web** | Partial | Notebook HTML widget inside Jupyter environments only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rust engine underneath:** `pyproject.toml` pins `llguidance==1.6.1` for token-level regex and context-free grammar (CFG) masking, paired with `guidance-stitch==0.1.5` for Jupyter widgets.
* **Immutable model handle:** Model objects (`Transformers`, `LlamaCpp`, OpenAI, Azure AI) behave as immutable values so `lm = phi_lm` branches generation state cleanly.
* **Interleaved control flow:** Lets Python `with system():`, `with user():`, `with assistant():`, `gen(regex=...)`, and `select()` interleave loops, conditionals, and tool calls directly inside one program.
* **Optional backend extras:** `pyproject.toml` defines optional dependency groups such as `azureai` (`openai>=1.0`, `azure-ai-inference`).

---

## Core Concepts and Technical Mechanisms

* **Constrained generation DSL:** Enforces valid syntax during token generation via regular expressions, context-free grammars (`CFG`), and `select()` choices instead of post-hoc retries.
* **Rust Earley token masking:** Delegates token-level grammar and regex logit masks to pinned `llguidance==1.6.1` (`MIT`) for low per-step mask latency.
* **Immutable `Model` state:** Treats model objects as immutable values so `lm = phi_lm` branches conversation and generation state without side effects.
* **Interleaved role blocks:** Combines Python control flow with `with system():`, `with user():`, `with assistant():`, and `gen(regex=...)` capture blocks via `lm["key"]`.
* **Multi-backend adapters:** Wraps local `Transformers` and `LlamaCpp` runtimes alongside cloud OpenAI and optional `azureai` (`azure-ai-inference`) backends.
* **Package directory structure:** Splits Python DSL modules in `guidance/`, frontend widget assets in `client/`, and helper packages in `packages/`.
* **Jupyter notebook widget:** Bundles `guidance-stitch==0.1.5` to render token highlights and trace views inside Jupyter HTML cells and `notebooks/` demos.
* **Python runtime dependencies:** Declares Python `>=3.10`, `jinja2>=2.10`, `numpy>=1.20`, `pydantic>=2`, `requests`, and `psutil>=5.0` inside `pyproject.toml`.
* **Grammar schema support:** Accepts regex patterns, JSON Schemas, and Lark-style grammar rules that compile directly inside the `llguidance` engine.
* **Governance and test suite:** Maintains automated tests under `tests/` alongside `GOVERNANCE.md` and `MAINTAINERS.md` after transfer from `microsoft/guidance`.
* **Why Sharbh supersedes it:** Pure-Rust `srx-llm` embeds `llguidance` directly (`ADR-0006`) with typed immutable snapshots, and drops `jinja2`, `numpy`, `psutil`, and `guidance-stitch`.

```mermaid
flowchart LR
    Py["Python DSL (gen / select / CFG)"] --> Guid["guidance 0.3.2"]
    Guid --> Engine["llguidance==1.6.1 (Rust Core)"]
    Guid --> Widget["guidance-stitch (Jupyter Widget)"]
    Engine --> Back["Transformers / llama.cpp / OpenAI"]
    Srx["Sharbh srx-llm (Pure Rust)"] --> Engine
```

---

## Release Notes and Feature Evolution

* **`0.3.2` (`2026-03-18`, pushed `2026-05-21`, `21,834` stars, `1,224` forks, `MIT`):** Consolidates the `guidance` Python DSL around pinned `llguidance==1.6.1`, `guidance-stitch==0.1.5`, immutable model handles, and Transformers/`llama.cpp`/OpenAI/Azure AI backends.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package layout:** Houses Python runtime in `guidance/`, JS/widget assets in `client/`, auxiliary packages in `packages/`, notebooks in `notebooks/`, tests in `tests/`, and governance docs (`GOVERNANCE.md`, `MAINTAINERS.md`).
* **Core dependencies:** `pyproject.toml` requires Python `>=3.10`, `jinja2>=2.10`, `numpy>=1.20`, `pydantic>=2`, `requests`, `psutil>=5.0`, `guidance-stitch==0.1.5`, and `llguidance==1.6.1`.

---

## Developer Workflow Analysis

1. **Install DSL:** Engineer runs `pip install guidance` plus backend extras for Transformers, `llama.cpp`, or OpenAI.
2. **Initialize model:** Code wraps a backend such as `Transformers("microsoft/Phi-4-mini-instruct")` into an immutable `Model` object.
3. **Constrained generation:** Script interleaves `with assistant():`, `gen(name=..., regex=...)`, and `select()` blocks to capture validated variables in `lm[...]`.
4. **Inspect widget:** In Jupyter notebooks, `guidance-stitch` renders live HTML token highlights.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python stack plus model backend; note the underlying Rust `llguidance` crate achieves ~50 us per-step token masking per Section 15).
* **GitHub traction:** `21,834` stars, `1,224` forks, and `361` open issues on `guidance-ai/guidance` (`MIT`), release `0.3.2`.

---

## Security Posture, CVEs, and User Pain Points

* **Dynamic Python execution:** Interleaving arbitrary Python control flow and `jinja2` templates with LLM programs increases template-injection and runtime sandboxing surface.
* **Notebook widget dependency:** Bundled Jupyter HTML widgets (`guidance-stitch`) widen frontend attack surface when rendering untrusted model outputs inside notebooks.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `361` open issues; Python-only runtime and `numpy`/`psutil`/`jinja2` dependency weight even though token masking already runs in Rust (`llguidance`); limited updates relative to standalone `llguidance`.

---

## SWOT Analysis

* **Strengths:** Pioneered ergonomic constrained generation (`21,834` stars, `MIT`, `0.3.2`), clean immutable state semantics, and spun out the high-speed Rust `llguidance` crate.
* **Weaknesses:** Python/Jupyter dependency footprint (`jinja2`, `numpy`, `pydantic`, `psutil`, `guidance-stitch`), no CLI/TUI, and slower release cadence after extracting `llguidance`.
* **Opportunities:** Validates adopting `llguidance` directly as a pure-Rust `Foundation` crate inside `srx-llm` plus immutable generation state snapshots.
* **Threats:** Direct consumption of `llguidance` from Rust/C++/serving engines (`vLLM`, `llama.cpp`, `srx-llm`) bypasses the Python DSL layer entirely.

---

## Competitive Positioning and TCO

| Dimension | Guidance (`0.3.2`) | Sharbh `srx-llm` (`llguidance` Foundation) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + Jupyter + `llguidance` FFI | Pure-Rust `srx-llm` + direct `llguidance` crate |
| Constraint engine | `llguidance==1.6.1` | Direct Rust `llguidance` dependency |
| State model | Immutable Python `Model` copy | Typed immutable Rust context snapshots |
| Notebook widget | `guidance-stitch` HTML widget | Native Sharbh diff/trace view (`srx-ui`) |
| Extra deps | `jinja2`, `numpy`, `pydantic`, `psutil` | Zero Python interpreter overhead |

* **Operational TCO:** Embedding `llguidance` directly in Rust eliminates the Python FFI hop, removes `numpy`/`jinja2`/`psutil` packaging drag, and preserves single-binary deployment.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML researcher:** Wants rapid Jupyter experimentation combining regex/CFG constraints with Python loops and live token highlighting.
* **Inference engineer:** Wants fast, guaranteed-valid structured decoding inside local or hosted serving loops without Python GIL overhead.
* **Sharbh architect:** Wants immutable prompt/state branching semantics implemented natively in Rust over `llguidance`.
* **Switching costs:** Low; regexes, JSON Schemas, and Lark/CFG grammars authored for Guidance load directly into `srx-llm`'s `llguidance` engine.

---

## STRIDE Threat Model

| Category | Risk in Guidance (`0.3.2`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| --- | --- | --- |
| **Spoofing** | Prompt text mimics special role tokens (`<|system|>`) | Enforce typed role framing inside `srx-llm` |
| **Tampering** | Untrusted Jinja2 template alters prompt logic | Avoid dynamic template eval on untrusted inputs |
| **Repudiation** | Ad-hoc notebook state drops exact grammar used | Hash and log active grammar spec in `srx-audit.db` |
| **Information Disclosure** | Ambient OpenAI/Azure keys inside notebook env | Use host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Pathological CFG stalls token mask compilation | Enforce compile-time budget caps around `llguidance` |
| **Elevation of Privilege** | Python tool callback executes unsanitized output | Route every tool call through `Cedar` policy gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Complex CFG hits mask timeout | Generation stall | Medium | Per-step mask latency metric | Bound grammar complexity and fail closed |
| Backend lacks logit-mask API | Grammar silently dropped | High | Capability probe on init | Require explicit fallback mode for cloud APIs |
| Special control token injected in text | Role boundary confusion | High | Tokenizer sanitization | Escape/strip reserved chat delimiters |
| Python dependency conflict (`numpy`/`pydantic`) | Broken runtime environment | Low | Not applicable in Rust | Embed `llguidance` directly in Cargo workspace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML researchers and Python LLM developers who prototype regex, CFG, and `select()` constrained generation inside Jupyter notebooks. |
| **Positioning & Messaging** | Markets `Guidance` (`0.3.2`) as programmable constrained decode with immutable model state handles that guarantee valid syntax on the first pass. |
| **Distribution & Acquisition Channels** | PyPI (`pip install guidance`), GitHub (`guidance-ai/guidance`, `21,834` stars, transferred from `microsoft/guidance`), example notebooks, and `guidance-stitch` Jupyter widgets. |
| **Pricing, Packaging & Monetization** | Pure open-source `MIT` library (`$0`) with user-supplied `Transformers`, `llama.cpp`, `OpenAI`, or `Azure AI` inference compute. Commercial revenue is `Undisclosed` (`None`). |
| **Sales Motion & Adoption Loop** | Zero-friction notebook install (`pip install guidance`) drives rapid prototypes, then points production inference teams toward the underlying Rust `llguidance` crate (`1.6.1`). |
| **Ecosystem, Partnerships & Moats** | Early Microsoft Research origin, `21,834` stars, and the fast `llguidance` Earley-parser Rust engine (`~50 us` per step per Section 15) build broad mindshare. |
| **Retention, Expansion & Risks** | Heavy `jinja2`/`numpy`/`pydantic`/`psutil` deps, `361` open issues, and direct `llguidance` adoption inside `vLLM` and `llama.cpp` erode Python DSL retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target inference and agent teams tired of Python GIL overhead, `numpy`/`jinja2` dependency conflicts, and notebook HTML widget risks over `llguidance`.
* **Migration & proof-of-value motion:** Load Guidance regexes, JSON Schemas, and Lark/CFG grammars straight into pure-Rust `srx-llm` over the `MIT` `llguidance` `Foundation` crate. Pair them with `srx-ui` diff views, `ByoProxyInjected`, `Cedar`, and `srx-audit.db` (`ADR-0006`).
* **Counter-messaging:** Keep Guidance's immutable branch model and first-pass grammar guarantees without Python FFI hops, ambient API keys, or `jinja2` template surfaces under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Guidance Effective Today

* Popularized programmable constrained decoding (`21,834` stars, `MIT`, `0.3.2`) with regex/CFG/select primitives, immutable model branching, and spun out the fast Rust `llguidance` core engine.

### How Sharbh Outperforms or Uses It

* **Direct Rust `llguidance` embedding:** Uses `llguidance` as `Foundation` inside `srx-llm` (Section 15), cutting out the Python DSL, FFI hop, and Jupyter widget stack.
* **Typed immutable state:** Carries Guidance's clean immutable branching idea into pure-Rust typed context snapshots with zero dynamic `jinja2` eval.
* **Strict fail-closed fallback:** Flags backends lacking native logit-masking instead of silently loosening grammar guarantees.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python interpreter, `numpy`, `jinja2`, and `psutil` runtime weight wrapping a Rust core engine.
* Interactive notebook HTML widget surface for untrusted generated output.
* Ambient environment-variable credentials for hosted API backends.

---

## Primary Sources

* [guidance-ai/guidance Repository (MIT)](https://github.com/guidance-ai/guidance)
* [guidance-ai/guidance Releases](https://github.com/guidance-ai/guidance/releases)
* [llguidance Rust Crate (MIT)](https://github.com/guidance-ai/llguidance)

---

## Cross-References

* [llguidance Dossier](../llguidance/README.md)
* [outlines Dossier](../outlines/README.md)
* [LMQL Dossier](../lmql/README.md)
* [DSPy Dossier](../dspy/README.md)
* [Instructor Dossier](../instructor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
