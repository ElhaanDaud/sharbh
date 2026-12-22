# Instructor

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [567-labs/instructor](https://github.com/567-labs/instructor) *(transferred from `jxnl/instructor`; `python.useinstructor.com`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** Pydantic v2 structured extraction library (`instructor/`, `benchmarks/`, `pyproject.toml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Instructor** (`567-labs/instructor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `567-labs/instructor` | SPDX `MIT` | release `v1.18.0` | stars `14,205` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python library package (`pip install instructor`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Editor-agnostic Python library. |
| **Web** | None | Documentation site at `python.useinstructor.com` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified provider factory:** Exposes `instructor.from_provider(...)` (example: `openai/gpt-6-luna`) across multiple LLM backends.
* **Validation retry loop:** Feeds Pydantic v2 validation errors back to the model automatically until responses match `response_model`.
* **Decision models (`v1.18.0`):** Adds classification and scoring through the OpenAI Decisions API and Jev.
* **Companion handoff:** Root README recommends **PydanticAI** when applications need full agent runs, observability, or replayable datasets.

---

## Core Concepts and Technical Mechanisms

* **Schema-first structured extraction:** Defines target output shapes as Pydantic v2 `BaseModel` classes instead of raw JSON Schema and manual parser glue.
* **Automatic validation retries:** Parses tool or JSON responses, validates types and constraints, and retries with structured error feedback on mismatch.
* **Streaming iterable records:** Streams validated lists of structured records incrementally as tokens arrive.
* **Why Sharbh supersedes it:** Pure-Rust `srx-llm` enforces schemas during token generation via `llguidance` grammar-constrained decoding, `serde`, and `schemars`.
* **Primary Python API:** Uses `from_provider` (`instructor.from_provider(...)`) and `client.chat.completions.create(response_model=...)` with `response_model`.
* **Install and layout:** Installs via `pip install instructor` (`v1.18.0`) with source under `instructor/`, `examples/`, `benchmarks/`, `docs/`, and `scripts/`.
* **Build and lint tooling:** Configures repository checks with `pyproject.toml`, `.ruff.toml`, `.grit/`, `ellipsis.yaml`, and `mkdocs.yml`.
* **Repository provenance:** Tracks `567-labs/instructor` (formerly `jxnl/instructor`) and documentation at `python.useinstructor.com` under `MIT`.
* **Peer ecosystem context:** Compares alongside Python structured-output peers `Outlines` and `PydanticAI` with `OPENAI_API_KEY` defaults (`openai/gpt-6-luna`).
* **Sharbh security boundary:** Replaces post-hoc retries inside `srxd`, `srx-agent`, and `srx-audit.db` under `Cedar` (`ADR-0006`, `ADR-0007`).

```mermaid
flowchart LR
    Model["Pydantic v2 response_model"] --> Inst["instructor.from_provider(...) (Python)"]
    Inst --> Llm["Multi-Provider LLM API"]
    Llm --> Val["Pydantic Validation + Retry Feedback"]
    Val --> Out["Validated Python Object / Stream"]
```

---

## Release Notes and Feature Evolution

* **`v1.18.0` (`2026-11-26`, pushed `2026-12-14`, `14,205` stars, `1,487` forks, `MIT`):** Mature extraction library adding OpenAI Decisions API and Jev decision models, streaming iterables, unified `from_provider` factory, and explicit guidance pairing extraction (`Instructor`) with agent runs (`PydanticAI`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package layout:** Houses source in `instructor/`, benchmarks in `benchmarks/`, docs in `docs/`, examples in `examples/`, and scripts in `scripts/`.
* **Tooling configs:** Uses `pyproject.toml`, `.ruff.toml`, `.grit/`, `mkdocs.yml`, and `ellipsis.yaml`.

---

## Developer Workflow Analysis

1. **Install library:** Engineer installs `instructor` and configures a provider key such as `OPENAI_API_KEY`.
2. **Define Pydantic model:** Developer writes a typed `BaseModel` schema for extracted fields.
3. **Call `from_provider`:** Code invokes `client.chat.completions.create(response_model=...)` for validated extraction or streaming iterables.
4. **Retry on mismatch:** Library feeds validation failures back to the LLM until output satisfies the schema or exhausts retries.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python library; repository includes a `benchmarks/` directory).
* **GitHub traction:** `14,205` stars, `1,487` forks, and `192` open issues on `567-labs/instructor` (`MIT`), release `v1.18.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Retry token amplification:** Post-hoc validation retry loops resend full prompts on malformed outputs, amplifying latency and API spend compared to grammar-constrained decoding.
* **Provider API key env handling:** Examples rely on ambient `OPENAI_API_KEY` environment variables rather than an OS-keyring proxy.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `192` open issues; Python-only runtime; cannot guarantee valid structure on the first token pass for arbitrary local grammars without logit masking.

---

## Architectural Trade-offs and Limitations

* **Post-hoc retry vs constrained decoding:** Retrying after generation works across closed cloud APIs, yet `llguidance` grammar masking guarantees valid syntax in one pass locally.
* **Python Pydantic vs Rust serde/schemars:** Sharbh achieves compile-time schema safety directly in pure Rust with zero Python interpreter overhead.
* **Single-purpose extraction vs full ADE:** Focused strictly on extraction rather than multi-agent orchestration, worktrees, or sandboxing.

---

## SWOT Analysis

* **Strengths:** Cleanest Python structured-extraction DX (`14,205` stars, `MIT`, `v1.18.0`), Pydantic v2 integration, low issue count (`192`), and multi-provider `from_provider` API.
* **Weaknesses:** Python-only runtime, retry-loop latency/cost overhead compared to constrained decoding, and ambient API key env vars.
* **Opportunities:** Validates keeping schema-first typed extraction simple and ergonomic inside Sharbh's pure-Rust `srx-llm` trait.
* **Threats:** Native grammar-constrained decoding (`llguidance`, `Outlines`) and first-party structured-output APIs erode the need for retry wrappers.

---

## Competitive Positioning and TCO

| Dimension | Instructor (`v1.18.0`) | Sharbh `srx-llm` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + Pydantic v2 | Pure-Rust `serde` + `llguidance` |
| Guarantee method | Post-hoc validation + retry loop | Grammar-constrained decoding (local) / schema API |
| Latency / retries | Extra round-trips on invalid JSON | Single-pass token masking where supported |
| Secret custody | Ambient env vars | OS keyring + `ByoProxyInjected` |
| Agent scope | Extraction only (points to PydanticAI) | Full `srx-agent` + `MCP` + CoW worktrees |

* **Operational TCO:** Typed Rust schemas paired with `llguidance` remove Python runtime overhead and cut wasted retry tokens.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants strongly typed structured records extracted from unstructured LLM output with zero manual JSON parsing.
* **ML operator:** Wants automatic validation retries or grammar constraints so downstream pipelines never crash on malformed JSON.
* **Platform team:** Wants single-pass constrained decoding and OS-keyring auth inside a pure-Rust binary instead of Python retry wrappers.
* **Switching costs:** Low; JSON Schemas generated from Pydantic v2 models import cleanly into Rust `llguidance` / `schemars` contracts.

---

## STRIDE Threat Model

| Category | Risk in Instructor (`v1.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Prompt injection coerces valid-typed bogus fields | Validate semantics and frame untrusted inputs |
| **Tampering** | Custom Pydantic validator runs unsafe code | Avoid executing arbitrary validators on untrusted text |
| **Repudiation** | Silent retries hide how many attempts occurred | Log attempt count and cost in `srx-audit.db` |
| **Information Disclosure** | Ambient env API keys visible to Python deps | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded validation retries burn token budgets | Cap retry count and spend in `srxd` |
| **Elevation of Privilege** | Extracted fields passed unsanitized to shell/SQL | Strict parameterized execution + `Cedar` checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Model repeatedly fails schema validation | High latency and retry cost | Medium | Retry counter | Enforce hard retry cap + use `llguidance` |
| Schema-valid output holds malicious string | Downstream SQLi or cmd injection | High | Output sanitizer | Never interpolate LLM output into shell/SQL |
| Ambient `OPENAI_API_KEY` leaked via traceback | Provider key exposure | High | Secret scrubbing | Use `ByoProxyInjected` OS keyring |
| Breaking provider API change | Extraction call failure | Low | Contract tests | Keep single `srx-llm` transport boundary |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python backend engineers and ML application developers who extract validated `Pydantic` v2 structured records from unstructured LLM responses. |
| **Positioning & Messaging** | Markets `Instructor` (`v1.18.0`, formerly `jxnl/instructor`) as a schema-first Python extraction library (`from_provider`, `response_model`) that pairs with `PydanticAI` for full agents. |
| **Distribution & Acquisition Channels** | PyPI (`pip install instructor`), GitHub (`567-labs/instructor`, `14,205` stars, `1,487` forks), `python.useinstructor.com` docs, and cookbook examples (`benchmarks/`, `examples/`). |
| **Pricing, Packaging & Monetization** | Pure open-source `MIT` (`$0`) Python library. Users pay upstream LLM API providers (`OPENAI_API_KEY`) and commercial SaaS or support revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction `pip install instructor` onboarding converts manual JSON-parse scripts to `BaseModel` validation retries, and directs teams that need full agent runs to `PydanticAI`. |
| **Ecosystem, Partnerships & Moats** | Early Pydantic v2 mindshare, low issue backlog (`192` open issues), stream iterables, and OpenAI Decisions API / Jev support sustain strong Python developer loyalty. |
| **Retention, Expansion & Risks** | Typed `BaseModel` contracts anchor codebase adoption. Post-hoc retry token amplification, ambient API key env vars, and native grammar decode erode library necessity. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target platform teams that cut wasted retry tokens, high Python latency, and ambient `OPENAI_API_KEY` exposure in structured extraction pipelines.
* **Migration & proof-of-value motion:** Import JSON Schemas exported from `Pydantic` v2 `response_model` definitions into `MIT` `srx-llm` (`serde`, `schemars`, `llguidance`). Pair with `srx-agent`, `srxd` retry circuit breakers, `srx-audit.db`, `Cedar`, and `ByoProxyInjected` (`ADR-0006`, `ADR-0007`).
* **Counter-messaging:** Replace multi-round Python retry loops and single-purpose extraction wrappers with single-pass Rust grammar guarantees, OS-keyring proxy custody, and full `MCP` plus CoW worktree execution.

---

## How Sharbh Surpasses or Uses This

### What Makes Instructor Effective Today

* Popularized clean schema-first LLM extraction (`14,205` stars, `MIT`, `v1.18.0`) with Pydantic v2 validation, streaming iterables, validation retry feedback, and honest separation from full agent frameworks.

### How Sharbh Outperforms or Uses It

* **Single-pass Rust constraints:** Replaces Python post-hoc retries with native Rust types (`serde`/`schemars`) plus `llguidance` grammar-constrained decoding inside `srx-llm` (`ADR-0006`).
* **Bounded cloud fallback:** Caps schema-retry loops and token budgets strictly inside `srxd` for remote APIs lacking raw logit masking.
* **Zero-Python hardened auth:** Keeps credentials out of ambient env vars behind `ByoProxyInjected` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python runtime dependency and Pydantic retry-loop latency spikes.
* Unbounded validation retries without hard cost circuit breakers.
* Ambient environment-variable API key handling.

---

## Primary Sources

* [567-labs/instructor Repository (MIT)](https://github.com/567-labs/instructor)
* [Instructor Documentation](https://python.useinstructor.com/)

---

## Cross-References

* [DSPy Dossier](../dspy/README.md)
* [BAML Dossier](../baml/README.md)
* [LMQL Dossier](../lmql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
