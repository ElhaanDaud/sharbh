# DSPy

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [stanfordnlp/dspy](https://github.com/stanfordnlp/dspy) (`dspy.ai`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** declarative LM programming framework (`dspy/`, `pyproject.toml`, `uv.lock`, bundled native `lm15` engines)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DSPy** (`stanfordnlp/dspy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stanfordnlp/dspy` | SPDX `MIT` | release `3.5.1` | stars `39,603` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python library framework; no standalone terminal workbench. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Editor-agnostic Python package. |
| **Web** | None | Documentation site at `dspy.ai` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dropped LiteLLM runtime:** Current LM integration runs on bundled native `lm15` engines with zero LiteLLM runtime dependency or fallback.
* **Modern Python packaging:** Uses `pyproject.toml` and `uv.lock`, installed via `pip install dspy`.
* **Agent guidance files:** Ships root `.agents/`, `SECURITY.md`, `CHANGELOG.md`, and `docs/`.

---

## Core Concepts and Technical Mechanisms

* **Programming, not prompting, language models:** Replaces brittle hand-tuned prompt strings with declarative Python modules (`Declarative Self-improving Python`).
* **Automated prompt and weight compilation:** Compiles multi-stage pipelines and optimizes instructions, demonstrations, and weights from evaluation metrics.
* **Landmark research lineage:** Builds on [the DSPy compiler paper](https://arxiv.org/abs/2310.03714), [DSPy Assertions](https://arxiv.org/abs/2312.13382), and [GEPA reflective prompt evolution](https://arxiv.org/abs/2507.19457).
* **Native `lm15` transport migration:** Replaced LiteLLM with normalized native LM engines (`docs/docs/community/normalized-lm-api-migration.md`) for options, completions, and embeddings.
* **Package install and layout:** Installs via `pip install dspy` and organizes modules under `dspy/`, `tests/`, `docs/`, and `scripts/`.
* **Build and lock manifests:** Declares packages in `pyproject.toml` and locks versions in `uv.lock` through release `3.5.1` (`stanfordnlp/dspy`).
* **Agent and repo metadata:** Maintains `.agents/`, `SECURITY.md`, and `CHANGELOG.md` under `MIT` license (`dspy.ai`).
* **Sharbh transport boundary:** Maps normalized provider calls to the native Rust `LlmTransport` trait inside `srx-llm` and `srxd`.
* **Local optimization contrast:** Connects future offline prompt checks to `srx-dream`, `srx-agent`, and `srx-audit.db` under `llguidance` constraints.
* **Runtime isolation posture:** Protects host execution with `Cedar`, `Landlock`, `Seatbelt`, and `WASI 0.3` per `ADR-0006` and `ADR-0007`.

```mermaid
flowchart LR
    Prog["Declarative Python Modules (Signatures)"] --> Comp["DSPy Optimizer / Compiler (GEPA / MIPRO)"]
    Comp --> Eval["Metric-Driven Tuning (Prompts + Weights)"]
    Eval --> Lm["Bundled Native lm15 Engines (No LiteLLM)"]
```

---

## Release Notes and Feature Evolution

* **`3.5.1` (`2026-12-18`, pushed `2026-12-19`, `39,603` stars, `3,635` forks, `MIT`):** Mature declarative framework migrating off LiteLLM onto bundled native `lm15` engines while integrating [GEPA reflective prompt evolution](https://arxiv.org/abs/2507.19457) across classifiers, RAG pipelines, and agent loops.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package layout:** Houses library source in `dspy/`, tests in `tests/`, docs in `docs/`, and scripts in `scripts/`.
* **LM API migration:** Documents breaking provider and embedding changes inside `docs/docs/community/normalized-lm-api-migration.md`.

---

## Developer Workflow Analysis

1. **Install library:** Engineer runs `pip install dspy` inside a Python environment.
2. **Declare signatures and modules:** Developer writes typed compositional modules instead of raw concatenated prompt templates.
3. **Compile against eval metric:** Operator runs an optimizer (such as GEPA or instruction/demonstration tuning) to maximize task metrics.
4. **Deploy normalized LM calls:** Runtime invokes bundled native `lm15` engines without LiteLLM fallback overhead.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python ML/LM library; out-of-scope as primary Rust ADE runtime).
* **GitHub traction:** `39,603` stars, `3,635` forks, and `941` open issues on `stanfordnlp/dspy` (`MIT`), release `3.5.1`.

---

## Security Posture, CVEs, and User Pain Points

* **LiteLLM removal lesson:** Dropping LiteLLM validates Sharbh's own disqualification of LiteLLM in favor of a single clean-room native `LlmTransport` (`srx-llm`).
* **Opaque compiled prompts:** Auto-evolved prompt artifacts require provenance tracking and human diff review before landing in production systems.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `941` open issues; breaking provider migration onto `lm15`; Python runtime incompatible with Sharbh's pure-Rust core.

---

## Architectural Trade-offs and Limitations

* **Python research ecosystem vs pure-Rust ADE:** Strong for offline prompt optimization experiments, yet too heavy and dynamic for an interactive `srx`/`srxd` binary.
* **Prompt compilation cost:** Iterative optimizer runs consume substantial token budgets without strict circuit breakers.
* **Structured decoding alternative:** Sharbh achieves deterministic typed outputs natively via Rust types plus `llguidance` grammar constraints.

---

## SWOT Analysis

* **Strengths:** Category-defining declarative paradigm (`39,603` stars, `MIT`), strong Stanford research backing, GEPA optimizer, and decisive removal of LiteLLM in favor of native `lm15`.
* **Weaknesses:** Python-only runtime, `941` open issues, breaking LM API migrations, and high token cost during optimization sweeps.
* **Opportunities:** Reinforces two core Sharbh decisions: drop LiteLLM completely, and prefer typed contracts plus constrained decoding (`llguidance`) over brittle prompt strings.
* **Threats:** Fast constrained-decoding runtimes in pure Rust replace ad-hoc Python prompt-retry loops in latency-sensitive developer tools.

---

## Competitive Positioning and TCO

| Dimension | DSPy (`3.5.1`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + native `lm15` engines | Pure-Rust `srx-llm` + `srx-agent` |
| Structured output | Signature compilation + assertions | Typed Rust contracts + `llguidance` |
| LiteLLM dependency | Removed (`lm15` migration) | Disqualified from day one |
| Prompt optimization | Offline iterative optimizers | Eval-gated clean untainted `srx-dream` |
| OS sandbox | Caller-managed Python process | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Implementing typed Rust contracts and grammar-constrained decoding inside `srx-llm` captures DSPy's reliability without Python runtime overhead or optimization bill spikes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants typed, composable, metric-optimized LM pipelines instead of fragile hand-crafted prompt strings.
* **Platform operator:** Wants zero LiteLLM dependency risk and reproducible provider behavior across models.
* **Evaluation team:** Needs provenance-tracked prompt/skill updates verified against deterministic eval metrics before promotion.
* **Switching costs:** Medium; Python DSPy modules do not run natively inside Rust, though evaluation specs and typed schemas port cleanly.

---

## STRIDE Threat Model

| Category | Risk in DSPy (`3.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Auto-optimized demos inject untrusted examples | Gate promotion with untainted provenance checks |
| **Tampering** | Eval-set poisoning skews compiled instructions | Seal grading datasets (`Blind Oracle`) |
| **Repudiation** | Compiled prompt blobs obscure source metric run | Store signed receipts inside `srx-audit.db` |
| **Information Disclosure** | Traces or few-shot demos memorize secrets | Scrub secrets before saving optimization artifacts |
| **Denial of Service** | Optimization sweeps burn massive API budgets | Hard token and cost circuit breakers in `srxd` |
| **Elevation of Privilege** | Custom Python module executes un-sandboxed tools | Isolate runtime tools via `WASI 0.3` / `Landlock` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Optimizer overfits public eval set | Regresses real-world coding tasks | High | Holdout test split | Pair public metrics with private holdout checks |
| Breaking `lm15` migration hits consumers | Provider call errors | Medium | Contract test | Pin `srx-llm` `LlmTransport` trait boundary |
| Secret leaks into compiled few-shot prompt | Credential exposure to LLM | High | Secret scrubbing scan | Redact secrets before storing examples |
| Unbounded compilation loop drains budget | Unexpected API bill | High | Cost circuit breaker | Enforce strict per-run spend ceilings |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets Python ML engineers, applied AI researchers, and evaluation teams who replace fragile prompt strings with metric-tuned LM pipelines. |
| **Positioning & Messaging** | Positions DSPy (`3.5.1`, `dspy.ai`) as an `MIT` declarative Python framework to program, rather than hand-prompt, language models (`arXiv:2310.03714`, `arXiv:2507.19457`). |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`stanfordnlp/dspy`, `39,603` stars, `3,635` forks), PyPI (`pip install dspy`), `uv.lock` setups, and Stanford academic papers. |
| **Pricing, Packaging & Monetization** | Ships `MIT` OSS at `$0` (`Undisclosed` sponsorship or commercial ecosystem revenue); consumers pay upstream LM provider API bills directly. |
| **Sales Motion & Adoption Loop** | Wins teams when declarative signatures and `GEPA` or `MIPRO` optimizers lift eval scores, then expands across classifiers, RAG pipelines, and agent loops. |
| **Ecosystem, Partnerships & Moats** | Anchors on Stanford NLP research credibility, `GEPA` reflective prompt evolution, `DSPy Assertions`, and bundled native `lm15` engines free of LiteLLM. |
| **Retention, Expansion & Risks** | Faces drag from Python runtime lock-in, `941` open issues, breaking `lm15` API migrations, unbounded optimizer token spend, and opaque compiled prompt blobs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Rust ADE and platform teams who want DSPy reliability without Python runtime overhead, breaking `lm15` migrations, or runaway optimizer token bills.
* **Migration and proof-of-value motion:** Port structured signature contracts to typed Rust schemas with `llguidance` grammar constraints inside `srx-llm` `LlmTransport` (`ADR-0006`). Gate updates with `Blind Oracle` holdouts, `srx-dream`, and `srxd` cost circuit breakers (`ADR-0007`).
* **Counter-messaging:** Match DSPy's LiteLLM removal on day one while Sharbh ships a single `MIT` pure-Rust binary with secret-scrubbed `srx-audit.db` provenance and `WASI 0.3` / `Landlock` tool isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes DSPy Effective Today

* Pioneered declarative LM programming (`39,603` stars, `MIT`) backed by [the DSPy compiler paper](https://arxiv.org/abs/2310.03714), [DSPy Assertions](https://arxiv.org/abs/2312.13382), and [GEPA reflective prompt evolution](https://arxiv.org/abs/2507.19457), and decisively dropped LiteLLM for native `lm15` engines.

### How Sharbh Outperforms or Uses It

* **Zero-Python typed Rust core:** Replaces Python signatures and retries with Rust types, `llguidance` grammar-constrained decoding, and one native `srx-llm` transport (`ADR-0006`).
* **Untainted bounded evolution:** Caps optimization spend inside `srxd` and scrubs secrets/taint before promoting any learned skill or prompt artifact.
* **No LiteLLM from day one:** Aligns directly with DSPy's own migration away from LiteLLM toward native normalized LM clients.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python runtime dependency unsuitable for low-RSS single-binary ADE cores.
* Unbounded iterative optimization sweeps lacking hard cost circuit breakers.
* Opaque serialized prompt artifacts promoted without provenance or secret scrubbing.

---

## Primary Sources

* [stanfordnlp/dspy Repository (MIT)](https://github.com/stanfordnlp/dspy)
* [DSPy Documentation (dspy.ai)](https://dspy.ai/)
* [DSPy: Compiling Declarative Language Model Calls](https://arxiv.org/abs/2310.03714)
* [GEPA: Reflective Prompt Evolution](https://arxiv.org/abs/2507.19457)

---

## Cross-References

* [LiteLLM Dossier](../litellm/README.md)
* [LMQL Dossier](../lmql/README.md)
* [BAML Dossier](../baml/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
