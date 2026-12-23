# MLflow

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [mlflow/mlflow](https://github.com/mlflow/mlflow) *(`mlflow.org`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** AI engineering platform (`mlflow`, `mlflow-skinny`, `mlflow-tracing`, React UI, Docker/Kubernetes self-host)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MLflow** (`mlflow/mlflow`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mlflow/mlflow` | SPDX `Apache-2.0` | release `v3.19.0` | stars `29,320` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mlflow` CLI plus interactive setup wizard (`curl -LsSf https://mlflow.org/wizard/setup.sh | sh`) targeting coding agents. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Browser-served tracking UI only. |
| **IDE** | Partial | Agent-assisted tracing setup connects Claude Code, Codex, or OpenCode to an MLflow server. |
| **Web** | Full | Self-hosted web console for traces, evaluations, prompt registry, optimization, and AI Gateway. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Modular Python packaging:** Development `pyproject.toml` notes release packaging splits out lightweight `mlflow-skinny` and `mlflow-tracing` packages alongside full `mlflow`.
* **GenAI suite in `v3.x`:** Bundles LLM tracing, evaluation/monitoring, prompt registry, prompt optimization, and an AI Gateway under one platform.
* **Agent onboarding wizard:** Root README highlights a remote shell wizard that detects installed coding agents and wires tracing automatically.
* **Databricks heritage:** Root `LICENSE.txt` carries `Copyright 2018 Databricks, Inc.`; supports both self-hosted Docker/Kubernetes and managed Databricks workspaces.

---

## Core Concepts and Technical Mechanisms

* **Unified ML and GenAI lifecycle:** Combines classic experiment runs and model registries with `v3.19.0` agent traces, `LLM` judges, prompt versions, and gateway governance.
* **Modular Python distribution:** Splits full `mlflow` server dependencies from lightweight `mlflow-skinny` and `mlflow-tracing` client packages inside `pyproject.toml`.
* **Self-hosted tracking server:** Runs locally or inside `Docker` and `Kubernetes` clusters as an HTTP tracking service paired with a `React` web console.
* **Managed Databricks interoperability:** Connects self-hosted client SDKs to managed `Databricks` workspaces without application instrumentation changes.
* **GenAI trace and span capture:** Records nested tool calls, model latencies, token counts, and span attributes for multi-step agent runs.
* **Prompt registry and optimization:** Versions prompt templates centrally and tracks automated prompt optimization experiments across evaluation datasets.
* **Built-in AI Gateway:** Routes model provider requests through one Python gateway surface for rate limits, credential centralization, and usage accounting.
* **Agent setup wizard:** Ships a remote shell script (`setup.sh`) that detects `Claude Code`, `Codex`, or `OpenCode` and configures trace emission.
* **Repository agent metadata:** Includes `.agents`, `.claude`, `.claude-plugin`, `AGENTS.md`, and `CLAUDE.md` alongside `bin/`, `assets/`, and `changelogs/`.
* **OpenTelemetry (`OTLP`) compatibility:** Accepts standard `OTLP` trace exports so external runtimes forward spans without Python instrumentation packages.
* **Local-first Sharbh contrast:** Sharbh writes authoritative execution receipts to embedded `srx-audit.db` and manages credentials in host-side `srx-proxy` (`ByoProxyInjected`).
* **Why Sharbh uses it as Interop:** Enterprises standardize dashboards on `MLflow` `3.x`, so Sharbh scrubs secrets in `srx-trace` and exports optional `OTLP` spans (`ADR-0007`).

```mermaid
flowchart LR
    Srx["Sharbh srxd (Pure Rust)"] --> Otlp["Local OTLP Exporter (srx-trace)"]
    Otlp --> Store["Local SQLite Ledger (srx-audit.db)"]
    Otlp -.->|"Optional Interop"| Mlf["MLflow 3.x Server (Docker / K8s)"]
    Mlf --> Ui["MLflow Traces, Evals, Prompt Registry"]
```

---

## Release Notes and Feature Evolution

* **`v3.19.0` (`2026-12-21`, pushed `2026-12-21`, `29,320` stars, `6,777` forks, `Apache-2.0`):** Active high-velocity release train expanding GenAI agent tracing, evaluation, prompt registry, prompt optimization, and AI Gateway governance; upstream README cites over 60 million monthly downloads.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `.agents`, `.claude-plugin`, `assets`, `bin`, `changelogs`, `LICENSE.txt`, `AGENTS.md`, `CLAUDE.md`, and Python/JS packaging manifests.
* **Deployment surfaces:** Supports local Python install, Docker, Kubernetes, and managed Databricks workspaces.

---

## Developer Workflow Analysis

1. **Bootstrap server:** Operator starts a self-hosted MLflow `3.x` server in Docker/Kubernetes or points to a Databricks workspace.
2. **Instrument agent:** Developer runs the tracing setup wizard or imports `mlflow-tracing` inside Python applications.
3. **Evaluate and monitor:** Team runs LLM evaluation suites and tracks trace latency, token usage, and quality scores in the web UI.
4. **Govern prompts and models:** Platform team versions prompts in the registry and routes provider traffic through the AI Gateway.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python server + web UI; footprint scales with database and artifact backend).
* **GitHub traction:** `29,320` stars, `6,777` forks, and `1,291` open issues on `mlflow/mlflow` (`Apache-2.0`), release `v3.19.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Remote shell setup wizard:** Recommending `curl -LsSf ... | sh` introduces supply-chain risk for security-sensitive developer machines compared to verified signed binaries.
* **Historical server-side risk class:** Self-hosted tracking servers require strict authentication, network isolation, and artifact-store sandboxing because MLflow historically had high-severity path-traversal and deserialization CVEs across earlier `2.x` releases.
* **CVEs and advisories:** Always verify patch level against NVD advisories before exposing self-hosted MLflow servers beyond localhost.
* **User pain points:** `1,291` open issues; heavy Python dependency footprint when installing full `mlflow` instead of `mlflow-skinny` or `mlflow-tracing`; operational overhead of running a separate tracking database and UI.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`29,320` stars, claimed 60M+ monthly downloads), permissive `Apache-2.0` license, broad MLOps-to-LLMOps scope, and strong self-hosting support.
* **Weaknesses:** Heavy Python/server operational footprint, `1,291` open issues, and curl-pipe-shell onboarding pattern in quickstart docs.
* **Opportunities:** Validates exporting standard `OTLP` traces and structured eval summaries so Sharbh integrates cleanly with existing enterprise MLflow deployments.
* **Threats:** Lightweight pure-Rust `OTLP` collectors and specialized LLM observability stacks erode demand for monolithic ML platforms inside pure coding-agent workflows.

---

## Competitive Positioning and TCO

| Dimension | MLflow (`v3.19.0`) | Sharbh `srx-trace` + `srx-eval` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python server + React web UI + DB | Pure-Rust local `OTLP` + SQLite (`srx-audit.db`) |
| Offline UX | Needs local server process | Zero-daemon embedded ledger |
| Prompt governance | Web-based prompt registry | Git-versioned workspace files |
| Enterprise reach | Established Databricks/K8s footprint | Optional `OTLP` export to MLflow |
| Gateway posture | Built-in Python AI Gateway | Host-side `srx-proxy` + `ByoProxyInjected` |

* **Operational TCO:** Using MLflow purely as an optional `OTLP` sink avoids forcing every Sharbh developer to host a Python server, while letting enterprises preserve existing dashboards and audit retention.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform operator:** Wants one centralized registry for classic ML models, GenAI traces, prompts, and evals across teams.
* **Enterprise engineering team:** Wants Sharbh coding-agent traces to flow into an already deployed MLflow server without replacing corporate observability tooling.
* **Individual developer:** Wants local trace inspection and prompt diffing without running Docker or Python servers.
* **Switching costs:** Low for Sharbh (`OTLP` export is standard); high for enterprises migrating historical MLflow experiments and model registries off existing servers.

---

## STRIDE Threat Model

| Category | Risk in MLflow (`v3.19.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated self-hosted tracking endpoint | Require explicit TLS + token auth on `OTLP` export |
| **Tampering** | Compromised `curl | sh` wizard modifies agent config | Ship signed pure-Rust `srx` binaries, never curl-pipe |
| **Repudiation** | Missing link between git commit and eval trace | Tag `OTLP` spans with commit SHA and run ID |
| **Information Disclosure** | Prompt payloads and secrets leaked to remote server | Scrub secrets via `srx-trace` before export |
| **Denial of Service** | High-volume trace bursts saturate Python server | Buffer locally and apply bounded async backpressure |
| **Elevation of Privilege** | Unsafe model/artifact deserialization on server | Never deserialize remote MLflow artifacts in `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Remote MLflow server unreachable | Lost live telemetry | Low | Export timeout + queue metric | Keep authoritative ledger in local `srx-audit.db` |
| Secret token embedded in trace prompt | Credential exposure | High | Redaction scanner | Run mandatory secret scrubbing before `OTLP` emit |
| Unpatched self-hosted MLflow exposed | Server compromise | High | Network posture check | Keep `Interop` export outbound-only behind TLS |
| Wizard script drift breaks local agent hooks | Failed tracing setup | Medium | Hook check gate | Manage hooks via `cargo xtask flow agents check` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise ML platform teams, MLOps/LLMOps engineers, and Databricks organizations that standardize experiment tracking, evals, prompt registries, and AI Gateways. |
| **Positioning & Messaging** | End-to-end `Apache-2.0` ML and GenAI platform (`mlflow/mlflow`, `v3.19.0`) that unites agent tracing, LLM judges, prompt optimization, and gateway governance. |
| **Distribution & Acquisition Channels** | GitHub (`29,320` stars, `6,777` forks), `mlflow.org`, PyPI (`mlflow`, `mlflow-skinny`, `mlflow-tracing`), Docker/K8s Helm, `curl \| sh` wizard, and 60M+ monthly downloads. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` self-hosted Python platform (`$0`, Databricks heritage) paired with managed Databricks enterprise workspaces (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Teams instrument coding agents (`Claude Code`, `Codex`, `OpenCode`) via `mlflow-tracing` or setup wizard, then centralize evals on K8s or Databricks. |
| **Ecosystem, Partnerships & Moats** | Deep MLOps incumbency, multi-framework agent integrations (`.agents`, `.claude-plugin`), and unified classic-ML plus GenAI artifact governance. |
| **Retention, Expansion & Risks** | Heavy Python server/DB/UI overhead, `1,291` open issues, `curl \| sh` supply-chain risk, and historical `2.x` path-traversal/deserialization CVEs raise ops burden. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support `MLflow 3.x` strictly as an optional outbound `OTLP` `Interop` sink from `srx-trace` for enterprises with existing tracking servers.
* **Zero-lock-in land-and-expand:** Scrub secrets before `OTLP` emit over TLS, and keep authoritative tool receipts offline in `srx-audit.db`. Verify hooks through `cargo xtask flow agents check`.
* **Boundary messaging:** Never bundle Python, `mlflow-tracing`, React tracking servers, or `curl \| sh` scripts inside `srxd`, so local observability stays zero-server (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes MLflow Effective Today

* Leads open-source MLOps and LLMOps adoption (`29,320` stars, `Apache-2.0`, `v3.19.0`) by uniting tracing, evaluation, prompt registry, prompt optimization, and AI Gateway governance in one self-hostable platform.

### How Sharbh Outperforms or Uses It

* **Optional `OTLP` Interop target:** Exports scrubbed `OTLP` spans from `srx-trace` to an enterprise's existing MLflow tracking server without bundling Python or `mlflow-tracing`.
* **Local-first zero-server core:** Records traces, tool receipts, and cost ledgers directly inside embedded `srx-audit.db` for instant offline inspection.
* **No curl-pipe onboarding:** Uses signed, verified Rust CLI tooling rather than shell-piped setup wizards.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Python server runtime and external database requirements for basic local agent tracing.
* Supply-chain risk from remote `curl | sh` agent instrumentation scripts.
* Artifact-deserialization attack surface inside the core ADE daemon.

---

## Primary Sources

* [mlflow/mlflow Repository (Apache-2.0)](https://github.com/mlflow/mlflow)
* [mlflow/mlflow Releases (v3.19.0)](https://github.com/mlflow/mlflow/releases)
* [MLflow Documentation](https://mlflow.org/docs/latest)

---

## Cross-References

* [Ragas Dossier](../ragas/README.md)
* [DeepEval Dossier](../deepeval/README.md)
* [Helicone Dossier](../helicone/README.md)
* [Langfuse Dossier](../langfuse/README.md)
* [LiteLLM Dossier](../litellm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
