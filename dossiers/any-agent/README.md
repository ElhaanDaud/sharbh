# any-agent

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [mozilla-ai/any-agent](https://github.com/mozilla-ai/any-agent)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python 3.11+** unified agent & eval library (`src/`, `demo/`, `docs/`, `pyproject.toml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **any-agent** (`mozilla-ai/any-agent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla-ai/any-agent` | SPDX `Apache-2.0` | release `1.18.0` | stars `1,269` | pushed `2026-12-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python library API; no standalone CLI workbench documented in the root README. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No native editor or IDE plugin. |
| **Web** | None | Documentation portal at `docs.mozilla.ai/any-agent` only; no web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Optional extras per framework:** Installs via `pip install any-agent` with extras defined in `pyproject.toml` for each wrapped framework.
* **Soft deprecation notice:** Root README states that `any-agent` is in soft deprecation; its minimal distilled loop graduated into `mozilla-ai/tinyagent` (`mozilla-ai-tinyagent` on PyPI).
* **Protocol topics and docs:** Documents unified `Agents`, `Tools` (`MCP`), `Tracing`, `Serving` (`A2A`), and `Evaluation` APIs.

---

## Core Concepts and Technical Mechanisms

* **Unified factory entry point:** Instantiates cross-framework agents through `AnyAgent.create()` and `AnyAgent.create_async()` from a framework name or `AgentFramework` enum and an `AgentConfig`.
* **Single facade over seven frameworks:** Wraps `TinyAgent`, `LangChain`, `LangGraph`, `LlamaIndex`, `Google ADK`, `OpenAI Agents SDK`, `smolagents`, and `Agno` under `src/`.
* **Typed configuration model:** Defines `AgentConfig` with `model_id`, `instructions`, `tools`, and an `agent_args` dictionary for framework-specific options.
* **Provider-agnostic model routing:** Resolves `model_id` strings across LLM backends through `any-llm` so evaluation runs swap models without code rewrites.
* **Optional framework extras:** Selects target framework dependencies inside `pyproject.toml` so `pip install any-agent` installs only required SDK extras.
* **Standardized execution trace:** Returns `AgentTrace` from `agent.run()` and `agent.run_async()` with `final_output` and `spans` serialized through `model_dump_json()`.
* **OpenTelemetry span alignment:** Maps LLM calls, tool invocations, token counts, and execution cost onto `OpenTelemetry` `gen_ai.*` trace spans across adapters.
* **Cross-framework evaluation harness:** Runs identical tasks across heterogeneous orchestrators and compares `AgentTrace` metrics through unified `Evaluation` suites in `tests/`.
* **Unified `MCP` tool hooks:** Binds Python callables and `MCP` tool servers through one `tools` list across all supported agent frameworks.
* **Standardized `A2A` serving:** Exposes uniform `A2A` server endpoints alongside `demo/` examples and `mkdocs.yml` documentation in `docs/`.
* **Distillation into `tinyagent`:** Proved that heavy adapter layers collapse into one lean core loop that graduated into `mozilla-ai/tinyagent` (`mozilla-ai-tinyagent`).

```mermaid
flowchart LR
    Api["any-agent Unified API (Python 3.11+)"] --> Fw["TinyAgent / ADK / LangGraph / LlamaIndex / OpenAI / smolagents / Agno"]
    Api --> Proto["MCP Tools + A2A Serving"]
    Api --> Eval["Unified Tracing + Evaluation"]
    Api --> Next["Graduated Successor: mozilla-ai/tinyagent"]
```

---

## Release Notes and Feature Evolution

* **`1.18.0` (`2026-02-18`, pushed `2026-12-01`, `1,269` stars, `108` forks, `Apache-2.0`):** Entered **soft deprecation** — security and bug-fix PRs continue while new feature development moved to `mozilla-ai/tinyagent`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Python manifest:** Requires Python `3.11+` and selects wrapped frameworks via optional extras inside `pyproject.toml`.
* **Docs and demos:** Ships `mkdocs.yml`, `docs/`, `demo/`, `scripts/`, and `tests/`.
* **Contributor guidance:** Includes `AGENTS.md`, `CLAUDE.md`, `CODE_OF_CONDUCT.md`, and `.pre-commit-config.yaml`.

---

## Developer Workflow Analysis

1. **Choose target frameworks:** Engineer inspects `pyproject.toml` and installs `any-agent` extras for the frameworks under evaluation.
2. **Define shared agent spec:** Developer configures tools (`MCP`), instructions, and tracing once against the `any-agent` interface.
3. **Execute comparative evals:** Operator runs identical tasks across `LangGraph`, `ADK`, `LlamaIndex`, `OpenAI Agents`, `smolagents`, `Agno`, or `TinyAgent`.
4. **Pick lean production loop:** Team adopts `mozilla-ai-tinyagent` (or Sharbh's native `srx-agent`) for minimal runtime overhead rather than keeping seven SDK trees.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python meta-wrapper loading one or more third-party framework trees).
* **GitHub traction:** `1,269` stars, `108` forks, and `34` open issues on `mozilla-ai/any-agent` (`Apache-2.0`), release `1.18.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Large transitive dependency surface:** Pulling up to seven external Python agent frameworks multiplies supply-chain exposure and version conflicts.
* **Soft deprecation maintenance limit:** No new features are planned; only security and bug-fix PRs land going forward.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Heavy multi-framework install matrix, Python 3.11+ requirement, and transition churn toward `tinyagent`.

---

## Architectural Trade-offs and Limitations

* **Lowest-common-denominator facade:** Abstracting seven divergent frameworks drops framework-specific strengths while retaining full dependency weight.
* **Evaluation adapter vs native runtime:** Useful for cross-framework comparison, yet its own authors recommend a minimal distilled loop for production.
* **No ADE runtime features:** Provides no Rust speed, OS sandbox, CoW worktrees, or code editor surface.

---

## SWOT Analysis

* **Strengths:** Clean comparative benchmark facade (`Apache-2.0`, `1,269` stars) unifying `MCP`, `A2A`, tracing, and evals across seven popular frameworks, backed by Mozilla AI's honest `tinyagent` distillation.
* **Weaknesses:** Soft-deprecated status (no new features), massive transitive Python dependency fan-out, and no native OS sandbox or CLI workbench.
* **Opportunities:** Validates Sharbh's core architectural choice: keep one tiny first-party Rust agent trait (`srx-agent`) with `MCP`/`ACP` interop instead of wrapping seven heavy SDKs.
* **Threats:** Ongoing evolution of upstream SDKs (`ADK`, `LangGraph`, `OpenAI Agents`) causes adapter drift once a facade enters bug-fix-only mode.

---

## Competitive Positioning and TCO

| Dimension | any-agent (`1.18.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Maintenance state | Soft deprecated (`tinyagent` successor) | Active first-party Rust workspace |
| Dependency model | Wraps 7 Python frameworks | Minimal pure-Rust `srx-agent` trait |
| Tool / agent protocols | `MCP` + `A2A` | `MCP`, `ACP v2`, `WASI 0.3` |
| Tracing / evals | Unified Python tracing | `OTLP` GenAI spans (`srx-telemetry`) |
| OS sandbox | None | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Skipping multi-framework Python meta-wrappers in favor of one minimal Rust trait eliminates dependency churn and matches `any-agent`'s own final lesson.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Eval engineer:** Wants one tracing and evaluation harness to compare task quality across multiple external agent frameworks.
* **Platform operator:** Wants proof that a lean, distilled agent loop outperforms heavy multi-SDK dependency trees in production.
* **Architecture team:** Needs open `MCP` and `A2A`/`ACP` interfaces plus `OTLP` tracing without locking into one vendor SDK.
* **Switching costs:** Low; `MCP` tool specs and `OTLP`-aligned trace checks transfer directly into `srx-telemetry` and `srx-agent`.

---

## STRIDE Threat Model

| Category | Risk in any-agent (`1.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unverified `A2A` peer impersonates trusted agent | Signed identity and capability grants in `srxd` |
| **Tampering** | Compromised transitive framework package alters execution | Minimal pure-Rust dependency tree + `cargo deny` |
| **Repudiation** | Divergent framework traces miss tool arguments | Typed `AdeSpanEvent` logs in `srx-telemetry` |
| **Information Disclosure** | Multi-SDK env vars expose keys across adapters | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Framework adapter loops hang evaluation runs | Hard timeouts and budget caps in `srxd` |
| **Elevation of Privilege** | Wrapped frameworks run tools without OS sandbox | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Upstream SDK breaks soft-deprecated adapter | Eval suite fails silently | Medium | CI contract test | Keep one minimal first-party `srx-agent` loop |
| Transitive dependency conflict across 7 SDKs | Install failure or CVEs | High | Lockfile + `cargo deny` | Avoid meta-wrappers; isolate optional `Interop` |
| Trace schema mismatch between frameworks | Uncomparable benchmark metrics | Low | `OTLP` schema validator | Emit canonical `gen_ai.*` spans natively |
| Soft deprecation stalls new protocol updates | Missing `ACP v2` / `MCP` features | Medium | Freshness audit | Target open specs directly in Sharbh core |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python `3.11+` ML engineers and eval researchers who compare agent behavior across `LangGraph`, `Google ADK`, `LlamaIndex`, `OpenAI Agents`, `smolagents`, and `Agno`. |
| **Positioning & Messaging** | Frames a single Python facade for cross-framework `MCP` tools, `A2A` serving, tracing, and evals before users graduate to `mozilla-ai/tinyagent`. |
| **Distribution & Acquisition Channels** | Distributes via PyPI (`pip install any-agent`), `docs.mozilla.ai/any-agent`, Mozilla AI announcements, and GitHub (`1,269` stars, `108` forks, release `1.18.0`). |
| **Pricing, Packaging & Monetization** | Ships completely free under `Apache-2.0` (`mozilla-ai/any-agent`) with zero commercial SaaS tier; teams pay downstream model API costs only. |
| **Sales Motion & Adoption Loop** | Developer evaluation funnel: install `pyproject.toml` framework extras, run shared eval suites, compare traces, and distill into `mozilla-ai-tinyagent`. |
| **Ecosystem, Partnerships & Moats** | Mozilla AI brand credibility plus uniform adapters spanning seven competing Python agent frameworks, `MCP` servers, and `A2A` endpoints. |
| **Retention, Expansion & Risks** | Entered soft deprecation (`1.18.0`, pushed `2026-12-01`) with no new features planned, `34` open issues, seven-framework dependency bloat, and zero OS sandboxing. |

### Sharbh Counter-GTM Playbook

* Capture teams that exit `any-agent`'s soft-deprecated evaluation facade and refuse to maintain seven heavy Python SDK trees in production.
* Replace Python meta-wrappers with Sharbh's lean pure-Rust `srx-agent` loop, `srx-telemetry` (`OTLP` `gen_ai.*` spans), `ByoProxyInjected`, and `Landlock`/`Seatbelt` confinement (`ADR-0007`).
* Message Sharbh as the production realization of `any-agent`'s own `tinyagent` insight: one minimal `MIT` Rust agent trait with `MCP`, `ACP v2`, and `WASI 0.3`.

---

## How Sharbh Surpasses or Uses This

### What Makes any-agent Effective Today

* Proves experimentally across seven Python frameworks (`1,269` stars, `Apache-2.0`) that a minimal common surface (`MCP`, `A2A`, tracing, evals) beats sprawling framework abstractions — a lesson crystallized in its own move to `tinyagent`.

### How Sharbh Outperforms or Uses It

* **Minimal pure-Rust core:** Builds directly on that distilled lesson with one lean `srx-agent` loop in Rust, avoiding seven transitive Python SDK trees.
* **Canonical observability:** Emits typed `OTLP` GenAI spans inside `srx-telemetry` for consistent benchmarking without adapter drift.
* **Default-deny execution:** Adds `Landlock`/`Seatbelt`/`Cedar` sandboxing and `ByoProxyInjected` keyring auth under clean-room `MIT` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Soft-deprecated adapter layers wrapping seven divergent third-party Python frameworks.
* Transitive dependency bloat and version conflict risk across external SDKs.
* Un-sandboxed tool execution during evaluation runs.

---

## Primary Sources

* [mozilla-ai/any-agent Repository (Apache-2.0)](https://github.com/mozilla-ai/any-agent)
* [any-agent Documentation](https://docs.mozilla.ai/any-agent)
* [Graduated Successor: mozilla-ai/tinyagent](https://github.com/mozilla-ai/tinyagent)

---

## Cross-References

* [smol developer Dossier](../smol-developer/README.md)
* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [OpenTelemetry GenAI Dossier](../opentelemetry-genai/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
