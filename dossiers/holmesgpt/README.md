# HolmesGPT (`HolmesGPT/holmesgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [HolmesGPT/holmesgpt](https://github.com/HolmesGPT/holmesgpt)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project; formerly `robusta-dev/holmesgpt`)
* **Language / Stack:** Python (FastAPI, Uvicorn, LiteLLM) with Kubernetes Operator CRDs and modular YAML/Python toolsets
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HolmesGPT** (`HolmesGPT/holmesgpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `HolmesGPT/holmesgpt` | SPDX `Apache-2.0` | release `0.50.0` | stars `4,173` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

HolmesGPT is a CNCF Sandbox SRE troubleshooting agent that correlates Kubernetes state, metrics, logs, traces, and operational runbooks to produce root-cause analysis reports.

* **Agentic ReAct loop:** Instead of running hardcoded diagnostic scripts, HolmesGPT reasons iteratively—selecting read-only tools, inspecting outputs, forming hypotheses, and querying additional telemetry until it isolates the root cause.
* **Read-only-by-design posture:** Ships read-only diagnostic toolsets by default so LLM reasoning cannot accidentally mutate production Kubernetes workloads.
* **Kubernetes core toolset (`kubectl`):** Fetches pod statuses, events, container logs, rollout histories, node conditions, and resource descriptions.
* **Observability correlation:** Combines Prometheus/Mimir metrics (CPU throttling, OOM spikes, error rates), Loki container logs (including cross-cluster VPC queries), and Tempo distributed traces in one investigation thread.
* **GitOps and platform toolsets:** Connects runtime symptoms with Argo CD and KubeVela delivery state to locate out-of-sync manifests or bad rollouts.
* **Markdown runbooks:** Loads repository- or team-authored Markdown runbooks with metadata headers (`scope`, `tools`, `caution`) early in an investigation to apply namespace-specific procedures.
* **Alert enrichment integrations:** Connects to PagerDuty, OpsGenie, Alertmanager, and Slack to post automated root-cause threads directly on incoming alerts.
* **Operator mode (24/7 SRE):** Deploys inside Kubernetes with `HealthCheck`, `ScheduledHealthCheck`, and `TriggeredHealthCheck` CRDs that run automatically on schedules or deployment rollouts.
* **Telemetry anonymization (`--anonymize`):** Masks cluster object names and labels before sending investigation payloads to external LLM providers.
* **Multi-provider LLM routing:** Routes requests through LiteLLM to OpenAI, Anthropic, AWS Bedrock, or local Ollama endpoints.
* **Optional remediation PRs:** Supports opt-in GitHub integration to draft pull requests for configuration fixes, plus opt-in alpha Kubernetes write actions.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary `holmes` CLI (`ask`, `investigate`, `toolset`) for interactive questions and alert triage. |
| TUI | None | Prints structured terminal output and Markdown reports; no full-screen TUI multiplexer. |
| Desktop GUI | None | No first-party desktop application. |
| IDE | None | No bundled IDE plugin; output feeds terminal or chat workflows. |
| Web | Partial | Exposes FastAPI HTTP server endpoints and integrates with external Robusta/Slack/alert dashboards. |
| Mobile | None | No mobile client; alert summaries arrive via Slack or paging apps. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Privacy and output flags:** `--anonymize` redacts Kubernetes names and labels; `--json` or file output options export machine-readable investigation results; `--no-interactive` supports CI and cron runs.
* **Toolset and runbook config:** `~/.holmes/config.yaml` and custom YAML toolset definitions configure LLM API keys, `--custom-runbooks`, `--additional-toolsets`, and read-only guardrails.
* **Server and Operator deployment:** Runs via Helm charts as a FastAPI/Uvicorn service or Kubernetes Operator; connects to Alertmanager webhooks and Slack Socket Mode tokens via environment variables.
* **Supply-chain note:** Depends on Python and `LiteLLM`; Sharbh Section 18.2 flags the 2026 LiteLLM package compromise as a key reason to isolate external Python LLM bundles outside the core runtime.

---

## Architecture

```mermaid
flowchart LR
  Trigger["CLI Query, Alert, or CRD Trigger"] --> Loop["HolmesGPT ReAct Loop (Python / FastAPI)"]
  Runbook["Markdown Runbooks"] --> Loop
  Loop --> LLM["LLM via LiteLLM (or Ollama)"]
  Loop --> K8s["kubectl Read-Only Toolset"]
  Loop --> Obs["Prometheus / Loki / Tempo"]
  Loop --> GitOps["Argo CD / GitHub"]
  Loop --> Out["RCA Report (CLI / Slack / PR)"]
```

* HolmesGPT centralizes alert correlation inside a Python ReAct service that fans out across read-only observability APIs before emitting structured reports.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,173` GitHub stars, release `0.50.0`, pushed `2026-12-20`, license `Apache-2.0` (CNCF Sandbox).
* **Investigation workflow:** Multi-step tool-calling loops invoke several observability APIs per incident; latency and token cost depend directly on cluster size, log verbosity, and chosen LLM.
* **Benchmark note:** No Sharbh-internal SRE accuracy benchmark or token-cost comparison is recorded in this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Python and LiteLLM supply-chain risk:** Pulling Python and LiteLLM introduces transitive PyPI exposure (flagged in Sharbh Section 18.2 regarding the 2026 LiteLLM supply-chain incident).
* **Cluster credential blast radius:** Even read-only `kubectl` access exposes secrets metadata, pod specs, and PII-adjacent logs unless RBAC and `--anonymize` rules are tightly scoped.
* **External LLM egress:** Sending raw logs, stack traces, or cluster manifests to cloud providers violates strict airgap or compliance requirements unless routed to local models.
* **Runtime footprint:** Hosting FastAPI, Uvicorn, Python, and LiteLLM consumes significantly more idle RSS than a native Rust CLI or MCP client.
* **Opt-in write risk:** Enabling alpha Kubernetes remediation tools breaks the read-only safety boundary and requires explicit human approval gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides CNCF Sandbox `Apache-2.0` Kubernetes root-cause correlation across metrics, logs, traces, GitOps state, and Markdown runbooks.
* Enforces read-only-by-default diagnostics with `--anonymize` masking for safer incident triage.
* Supports continuous Operator-mode health checks (`HealthCheck` CRDs) triggered by schedules or rollouts.

### How Sharbh Outperforms or Uses It
* **External CLI/MCP `Interop` only:** Discovers user-installed `holmes` via `srx doctor` and invokes it strictly out-of-process behind `srx-mcp` and `Cedar` read-only policy.
* **Zero Python/LiteLLM inside core:** Keeps Sharbh's `MIT` Rust workspace completely free of Python and LiteLLM dependencies.
* **Worktree debugging feedback:** Imports structured incident root-cause summaries into Sharbh worktree debugging tasks while preserving Sharbh egress proxy controls.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python or LiteLLM dependency inside Sharbh release archives or Cargo graphs.
* No unrestricted Kubernetes RBAC or unredacted log egress to cloud models.
* No silent write-mode remediation without explicit policy and user approval.

---

## Primary Sources

* [HolmesGPT/holmesgpt GitHub repository](https://github.com/HolmesGPT/holmesgpt)
* [HolmesGPT official documentation](https://holmesgpt.dev/)
* [CNCF Sandbox overview of HolmesGPT](https://www.cncf.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
