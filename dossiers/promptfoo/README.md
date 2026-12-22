# Promptfoo

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [promptfoo/promptfoo](https://github.com/promptfoo/promptfoo)
* **Access & License:** Open-source core, **MIT** *(acquired by OpenAI on March 9, 2026; repo remains MIT and multi-provider)*
* **Language / Stack:** TypeScript / Node.js CLI (`promptfoo`), YAML eval specs, local SQLite result store, local web viewer (`promptfoo view`), `ModelAudit` (`SARIF`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Promptfoo**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `promptfoo/promptfoo` | SPDX `MIT` | release `0.128.0` | stars `28,685` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Promptfoo (`0.128.0`) is a local-first, YAML-driven CLI for side-by-side LLM evaluation matrices, assertion checks, and automated adversarial red-teaming.

* **Declarative YAML eval matrices (`promptfooconfig.yaml`):** Tests combinations of prompts, datasets, and providers (`OpenAI`, `Anthropic`, `Gemini`, `Bedrock`, `Azure`, `Ollama`, custom HTTP) in one reproducible config.
* **Deterministic and LLM-graded assertions:** Scores outputs using `equals`, `contains`, `regex`, `json-schema`, semantic similarity, custom JS/Python assertions, and model-graded rubrics.
* **Automated red-teaming (`promptfoo redteam`):** Generates adversarial probes covering 50+ vulnerability classes including prompt injection, jailbreaking, PII leaks, `BOLA`/`BFLA`, and `SSRF`.
* **Custom safety policies:** Accepts organization-specific rules directing adversarial prompt generation toward domain-specific failure modes.
* **Local-first execution:** Runs assertions and provider calls directly from the developer machine or CI runner without uploading prompts to a mandatory cloud service.
* **Interactive local viewer (`promptfoo view`):** Serves a browser UI to diff outputs across models, filter assertion failures, and inspect token costs locally.
* **CI regression gating:** Returns non-zero exit codes on threshold or red-team failures so pull requests block regressions automatically.
* **v0.128 `/v1/responses` default:** Shifts default OpenAI text-generation routing toward the `/v1/responses` API and makes OpenCode and Docker npm integrations opt-in.
* **`ModelAudit` `0.3.0` + `SARIF` baselines:** Integrates model-artifact scanning and `SARIF` baseline reporting directly inside `0.128.0`.
* **Expanded provider fixtures:** Adds `Claude Managed Agents` workflows and additional multimodal/speech/video test fixtures in `0.128.0`.
* **Governance watch item:** Acquired by OpenAI on March 9, 2026; upstream keeps `MIT` licensing and multi-provider support, though long-term roadmap neutrality warrants monitoring.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `promptfoo` binary (`eval`, `redteam`, `view`, `share`, `init`, `cache`). |
| TUI | Partial | Formatted terminal summary tables and progress bars during `eval` runs. |
| Desktop GUI | None | No standalone desktop app; uses local browser dashboard. |
| IDE | Partial | Integrates indirectly through YAML schemas and CI checks. |
| Web | Full | Local `promptfoo view` web UI plus optional cloud/sharing endpoints. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Offline and caching flags:** `--no-cache`, `--cache`, `--env-file`, `--output` (`json`, `yaml`, `html`, `csv`), and `PROMPTFOO_DISABLE_TELEMETRY=1` harden deterministic CI runs.
* **Opt-in integrations (`0.128.0`):** `OpenCode` and Docker npm helpers changed to opt-in to shrink default install surface.
* **Provider override:** Points at local zero-egress `Ollama`, `vLLM`, `llama-server`, or `mistral.rs` endpoints using standard OpenAI-compatible provider entries.
* **Pinning rule:** Avoid floating `npx promptfoo@latest`; pin exact versions in CI/lockfiles to mitigate npm supply-chain risk.

---

## Architecture

```mermaid
flowchart LR
  YAML["promptfooconfig.yaml + Datasets"] --> CLI["promptfoo CLI (Node.js / TypeScript)"]
  CLI --> Prov["Providers (OpenAI /v1/responses / Anthropic / Local)"]
  CLI --> Red["Red-Team Generator (50+ Risk Probes)"]
  Red --> Prov
  Prov --> Assert["Deterministic + LLM-Graded Assertions"]
  Assert --> Store["Local Results + SARIF / JSON / HTML"]
  Store --> View["promptfoo view (Local Web UI)"]
```

* Declarative matrix execution separates dataset definitions from provider transport, letting CI evaluate local zero-egress models alongside hosted APIs.

---

## Release Notes and Feature Evolution

* **`0.128.0` (`pushed 2026-12-20`, `28,643` stars, `MIT`, acquired by OpenAI on March 9, 2026):** Shifts default OpenAI routing to `/v1/responses`, changes OpenCode and Docker npm integrations to opt-in, integrates `ModelAudit` `0.3.0` plus `SARIF` baselines, and expands `Claude Managed Agents` fixtures.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Env Var | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Eval spec** | `promptfooconfig.yaml` | Defines prompts, datasets, providers, assertions | Pinned external CI fixture |
| **Core CLI** | `promptfoo eval`, `redteam`, `view`, `cache` | Runs matrices, 50+ probes, and local web UI | Out-of-process `Interop` only |
| **Cache & output** | `--no-cache`, `--cache`, `--env-file`, `--output` | Exports `json`, `yaml`, `html`, or `csv` | Reproducible CI artifacts |
| **Telemetry opt-out** | `PROMPTFOO_DISABLE_TELEMETRY=1` | Disables outbound telemetry pings | Mandatory under `AirgapLocal` |
| **Model artifact scan** | `ModelAudit` `0.3.0` + `SARIF` | Emits baseline findings for CI gates | Unified `srx-verify` ingest |

---

## Developer Workflow Analysis

1. **Author matrix spec:** Developer writes `promptfooconfig.yaml` targeting local `mistral.rs` or approved cloud endpoints.
2. **Run offline evals:** CI runs `PROMPTFOO_DISABLE_TELEMETRY=1 promptfoo eval` (or `redteam`) using a pinned binary version.
3. **Inspect output diffs:** Developer opens `promptfoo view` locally to compare assertion passes and token spend.
4. **Gate merge:** Pull requests block on non-zero exit codes and `ModelAudit` `SARIF` baseline regressions.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `28,643` GitHub stars, release `0.128.0`, pushed `2026-12-20`, license `MIT`.
* **CI token cost:** Exhaustive matrix evals and red-team sweeps multiply LLM API calls (`prompts * test_cases * providers`); local caching and small smoke subsets control spend.
* **Benchmark note:** Sharbh has not run an internal eval comparing Promptfoo's red-team recall against native `srx-verify` security probes.

---

## Architectural Trade-offs, Security & User Pain Points

* **Node.js/npm runtime dependency:** Requires Node.js outside Sharbh's pure-Rust workspace; floating `npx` calls violate Sharbh supply-chain pinning rules.
* **Post-acquisition neutrality risk:** OpenAI ownership (March 2026) introduces future governance, default-route (`/v1/responses`), and telemetry watch items despite current `MIT` licensing.
* **Offline batch orientation:** Built for pre-merge YAML evaluation suites rather than live runtime authorization or `VerificationEnvelope` sealing.
* **Telemetry opt-out hygiene:** CI environments must explicitly disable telemetry and lock versions to avoid accidental outbound network traffic.
* **High API spend risk:** Misconfigured red-team concurrency can spike cloud LLM costs without strict budget caps.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `MIT` CLI (`0.128.0`, `28,643` stars), declarative `promptfooconfig.yaml`, 50+ probe red-teaming (`BOLA`/`BFLA`/`SSRF`/injection), `ModelAudit` `0.3.0` + `SARIF`, and local `promptfoo view`. |
| **Weaknesses** | Node.js/npm runtime outside pure Rust, OpenAI acquisition neutrality watch (March 2026), batch-only focus (not live policy enforcement), and API spend multiplication on large matrices. |
| **Opportunities** | Run pinned user-installed `promptfoo` strictly out-of-process (`Interop`) targeting local `mistral.rs` endpoints while keeping runtime authorization (`Cedar`) and `srx-oracle` in vendor-neutral Rust. |
| **Threats** | Floating `npx promptfoo@latest` pulls risk supply-chain drift; omitting `PROMPTFOO_DISABLE_TELEMETRY=1` triggers accidental outbound pings in CI. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Promptfoo` (`0.128.0`)** | `MIT` (`$0` OSS CLI; OpenAI-owned) | YAML multi-provider eval matrices, red-team sweeps, and `ModelAudit` `SARIF`. | Node.js dependency; watch OpenAI neutrality (`0.128.0` `/v1/responses` default). |
| **`Sharbh srx-oracle` + `Cedar`** | `MIT` (`$0` core software) | Vendor-independent pure-Rust runtime policy gates and `VerificationEnvelope` sealing. | Live runtime gate rather than batch YAML matrix runner. |
| **`Langfuse` (`v4.101.0`)** | `MIT` core + `/ee/` | Live `OTLP` tracing and team datasets at `ClickHouse` scale. | Heavy 5+ service stack vs. local CLI. |

* **Operational TCO:** Software is free (`MIT`); CI cost scales as `prompts * test_cases * providers`. Exact red-team recall vs. native `srx-verify` probes remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AI Eval Engineer Persona:** Authors `promptfooconfig.yaml` matrices comparing `OpenAI`, `Anthropic`, `Gemini`, `Ollama`, or `mistral.rs` side by side.
* **AppSec Red-Teamer:** Runs 50+ vulnerability probes (`promptfoo redteam`) and `ModelAudit` `0.3.0` `SARIF` baselines inside CI gates.
* **Airgap CI Maintainer:** Executes `PROMPTFOO_DISABLE_TELEMETRY=1` with pinned binaries against local zero-egress endpoints.
* **Switching costs:** Low for declarative YAML datasets and `SARIF`/`JSON`/`CSV` outputs; minimal lock-in while sticking to open `MIT` multi-provider configs.

---

## STRIDE Threat Model

| Threat | Mechanism in `Promptfoo` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Floating `npx promptfoo@latest` pulls tampered npm releases into CI. | Block floating `npx`; require explicit version-pinned user-installed binaries. |
| **Tampering** | Mutated eval dataset or cache file masks failing prompt regressions. | Run deterministic CI sweeps with `--no-cache` and checksummed datasets. |
| **Repudiation** | Unrecorded matrix runs detach CI pass verdicts from exact model versions. | Export `json`/`yaml`/`SARIF` artifacts linked to `srx-verify` receipts. |
| **Information Disclosure** | Outbound telemetry or cloud eval calls expose sensitive test prompts. | Set `PROMPTFOO_DISABLE_TELEMETRY=1` and route strictly via host egress proxy. |
| **Denial of Service** | Uncapped red-team matrix concurrency multiplies API bills or hits rate limits. | Use small smoke subsets, `--cache`, and explicit budget caps in CI. |
| **Elevation of Privilege** | Custom JS/Python assertions execute untrusted code inside CI runners. | Isolate `promptfoo` out-of-process behind `AgentPolicyGate` and `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Runaway API bill from matrix sweep** | High | Medium | Budget alarm / rate-limit 429 | Cap concurrency, use smoke subsets, and test local `mistral.rs`. |
| **Accidental telemetry egress in CI** | Medium | Medium | Proxy egress audit | Mandate `PROMPTFOO_DISABLE_TELEMETRY=1` under `AirgapLocal`. |
| **Supply-chain drift via `npx @latest`** | High | Low | Lockfile / pin check | Block floating `npx` inside Sharbh workers. |
| **Roadmap drift post-OpenAI acquisition** | Low | Medium | Release / license review | Keep core runtime policy gates and `srx-oracle` pure Rust (`MIT`). |
| **Node.js unavailable on solo machine** | Low | Medium | `srx doctor` check | Keep offline Sharbh workflows complete without Promptfoo. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI evaluation engineers, AppSec red-teamers, and air-gapped CI maintainers who gate prompt regressions and `BOLA`/`BFLA`/`SSRF` flaws pre-merge. |
| **Positioning & Messaging** | Local-first `MIT` YAML eval matrix and adversarial red-team CLI (`0.128.0`) with `50+` vulnerability probes, `ModelAudit` `0.3.0`, and `SARIF` baselines. |
| **Distribution & Acquisition Channels** | `promptfoo/promptfoo` GitHub repo (`28,685` stars), `npm`/`npx` CLI distribution, `promptfoo.dev/docs`, and CI/CD SARIF security pipelines. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source CLI and local `promptfoo view` UI; acquired by OpenAI on March 9, 2026, with commercial enterprise details `Undisclosed` in the OSS repo. |
| **Sales Motion & Adoption Loop** | Five-minute `promptfooconfig.yaml` init and local SQLite `promptfoo view` diffs spread bottom-up across engineering teams into mandatory PR exit-code gates. |
| **Ecosystem, Partnerships & Moats** | Multi-provider fixtures (`OpenAI`, `Anthropic`, `Gemini`, `Bedrock`, `Ollama`, `Claude Managed Agents`) and `SARIF` exports anchor CI habits; `/v1/responses` defaults show OpenAI gravity. |
| **Retention, Expansion & Risks** | Post-acquisition vendor-neutrality concerns, `Node.js` dependency weight, floating `npx` supply-chain risk, and high `prompts * test_cases * providers` API spend threaten adoption. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Invoke a user-installed, version-pinned `promptfoo` CLI strictly out-of-process behind `AgentPolicyGate` and host egress proxies with `PROMPTFOO_DISABLE_TELEMETRY=1` against local `mistral.rs` endpoints.
* **Zero-lock-in path:** Ingest `SARIF` and `json`/`yaml` outputs into `srx-verify` while keeping live runtime policy gates (`Cedar`), `srx-sandbox`, and `srx-oracle` `VerificationEnvelope` sealing vendor-independent.
* **Boundary messaging:** Keep `Node.js` and npm binaries out of Sharbh's `MIT` installer, block floating `npx @latest`, and keep solo offline workflows complete without Promptfoo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Concise YAML syntax for multi-provider regression testing, assertion grading, and CI gating.
* Broad 50+ probe adversarial red-team suite and `ModelAudit` `SARIF` baseline support.
* Local-first CLI workflow with zero mandatory cloud upload.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs a user-installed, version-pinned `promptfoo` CLI strictly behind `AgentPolicyGate` and the host egress proxy (for example targeting local `mistral.rs` endpoints).
* **Vendor-independent Rust verification core:** Keeps all runtime prompt-injection defenses, tool authorization (`Cedar` policies), and task verification (`srx-oracle` + `VerificationEnvelope`) in pure Rust with zero reliance on OpenAI-owned tooling.
* **No floating `npx` execution:** Blocks automatic downloads or unpinned `npx` invocations inside Sharbh workers.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Node.js/npm dependency bundled inside Sharbh release archives.
* No single-vendor control over Sharbh's core eval, red-team, or policy-gate roadmap.
* Solo offline workflows stay complete without Promptfoo installed.

---

## Primary Sources

* [promptfoo/promptfoo GitHub repository](https://github.com/promptfoo/promptfoo)
* [Promptfoo releases (0.128.0)](https://github.com/promptfoo/promptfoo/releases)
* [Promptfoo official documentation](https://www.promptfoo.dev/docs/intro/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
