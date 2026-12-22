# HolmesGPT (`HolmesGPT/holmesgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [HolmesGPT/holmesgpt](https://github.com/HolmesGPT/holmesgpt)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project; formerly `robusta-dev/holmesgpt`)
* **Language / Stack:** Python (FastAPI, Uvicorn, LiteLLM) with Kubernetes Operator CRDs and modular YAML/Python toolsets
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HolmesGPT** (`HolmesGPT/holmesgpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `HolmesGPT/holmesgpt` | SPDX `Apache-2.0` | release `0.50.0` | stars `4,180` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **0.50.0 (`2026-12-20` snapshot):** Maintains the CNCF Sandbox `Apache-2.0` Python SRE agent (`4,173` stars) with ReAct diagnostics across Kubernetes and observability stacks.
* **Read-only-by-default toolsets:** Separates `kubectl`, Prometheus, Loki, Tempo, and Argo CD inspection from opt-in alpha remediation writes.
* **Operator CRD mode:** Adds `HealthCheck`, `ScheduledHealthCheck`, and `TriggeredHealthCheck` CRDs for continuous rollout and scheduled triage.
* **Markdown runbooks:** Loads repository-authored procedures with `scope`, `tools`, and `caution` headers early in alert investigations.
* **Telemetry privacy and routing:** Provides `--anonymize` redaction plus `LiteLLM` multi-provider routing (flagged for the 2026 supply-chain incident in Section 18.2).

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `~/.holmes/config.yaml` | User config | Declares LLM endpoints, API keys, toolsets, and read-only guardrails. | Kept external; Sharbh rejects raw keys inside child worker env vars. |
| `--anonymize` | Privacy flag | Masks Kubernetes object names and labels before external LLM calls. | Forced on whenever outbound cloud model egress is permitted. |
| `--json` / `--no-interactive` | CI flags | Emits machine-readable RCA payloads without interactive prompts. | Used by `srx-mcp` to parse structured root-cause summaries. |
| `--custom-runbooks` | Runbook path | Loads Markdown runbooks holding `scope`, `tools`, and `caution` headers. | Mounted read-only inside the external `holmes` sandbox. |
| `--additional-toolsets` | Toolset config | Extends diagnostics with custom YAML or Python inspection plugins. | Audited under `Cedar`; blocks opt-in alpha Kubernetes write actions. |
| `HealthCheck` CRDs | Operator mode | Runs scheduled or rollout-triggered checks inside Kubernetes clusters. | External cluster concern; never linked into `srxd`. |
| `LiteLLM` provider env | Model router | Connects to OpenAI, Anthropic, Bedrock, or local Ollama endpoints. | Isolated outside Sharbh's Rust graph per Section 18.2 supply-chain risk. |

## Developer Workflow Analysis

1. **Discover external `holmes`:** `srx doctor` checks for a user-installed `holmes` binary so zero Python or `LiteLLM` packages enter Sharbh archives.
2. **Enforce read-only investigation:** Sharbh invokes `holmes ask` or `investigate` with `--anonymize`, `--json`, `--no-interactive`, and read-only `Cedar` rules.
3. **Correlate telemetry safely:** External read-only `kubectl`, Prometheus, Loki, Tempo, and Argo CD queries assemble one incident summary without mutating workloads.
4. **Feed worktree debugging:** Sharbh imports the structured root-cause report into a task worktree for patch authoring and human-reviewed PR verification.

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

## SWOT Analysis

* **Strengths:** CNCF Sandbox `Apache-2.0` project (`4,173` stars) with read-only-by-default diagnostics, Markdown runbooks, `--anonymize`, and Operator CRDs.
* **Weaknesses:** Heavy Python/FastAPI/Uvicorn/`LiteLLM` stack, elevated idle RSS, cloud log egress risk, and PyPI supply-chain exposure.
* **Opportunities:** Structured `--json` RCA output imports cleanly into Sharbh worktree debugging tasks without embedding Python in `srxd`.
* **Threats:** The 2026 `LiteLLM` supply-chain compromise exposes LLM API keys and cluster telemetry if run unsandboxed with broad RBAC.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Forged Alertmanager webhook or rogue `LiteLLM` endpoint. | Triggers unauthorized cluster scans or exfiltrates prompts. | Pin webhook origins and route model traffic through host egress proxy. |
| Tampering | Malicious Markdown runbook or alpha Kubernetes write action. | Steers agent to execute destructive cluster mutations. | Enforce read-only toolsets and deny alpha write actions in `Cedar`. |
| Repudiation | Ad-hoc `holmes` CLI runs without archived query logs. | Teams cannot audit which logs left the cluster boundary. | Record `--json` reports and redaction status inside Sharbh receipts. |
| Information Disclosure | Unredacted pod logs, labels, or secret metadata sent to cloud LLMs. | Leaks PII, internal hostnames, or credential fragments externally. | Force `--anonymize`, strict read-only RBAC, and local Ollama in air-gap mode. |
| Denial of Service | ReAct loop fans out expensive Loki or Prometheus queries. | Overloads observability backends and burns LLM token budgets. | Cap tool-call steps, query windows, and per-run token budgets. |
| Elevation of Privilege | Compromised `LiteLLM` dependency reads host `kubeconfig`. | Grants attacker full access to connected Kubernetes clusters. | Run `holmes` out-of-process with scoped namespace RBAC only. |

## Competitive Positioning and TCO

| Tool | License | Core Runtime | Primary Integration | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **HolmesGPT (`0.50.0`)** | `Apache-2.0` | Python / FastAPI / `LiteLLM` | K8s, Prometheus, Loki, Tempo, Argo CD | Zero license cost; high Python RSS footprint; token cost scales with logs. |
| **`k8sgpt`** | `Apache-2.0` | Go CLI + Operator | K8s cluster analyzers | Lower RSS footprint; narrower log/trace correlation than HolmesGPT. |
| **Robusta SaaS** | Commercial | Hosted platform + agent | Alert routing + UI dashboards | Subscription pricing; sends telemetry outside air-gap boundaries. |
| **Manual `kubectl` + PromQL** | `Apache-2.0` | Go CLI + web UIs | Direct operator queries | Zero LLM cost; highest on-call toil and incident MTTR. |
| **Sharbh `Interop` lane** | `MIT` | Pure-Rust `srxd` + external `holmes` | `srx-mcp` read-only wrapper | Zero Python in `srxd`; offline Ollama path avoids cloud API pricing. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **On-call SRE engineer:** Needs fast root-cause correlation across metrics, logs, and traces; Markdown runbooks reduce onboarding friction for new services.
* **Platform operator:** Runs scheduled `HealthCheck` CRDs in Kubernetes; switching from Helm operators entails alert-routing migration cost.
* **Security team:** Blocks `LiteLLM` from core workstations after the 2026 incident; out-of-process isolation lowers compliance friction.
* **Rust ADE team:** Refuses Python and FastAPI inside release archives; `srx-mcp` consumes `--json` reports with zero runtime lock-in.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| PyPI supply-chain hijack | Compromised `LiteLLM` release executes inside `holmes` process. | Steals API keys or queries unauthorized cluster secrets. | Critical | Keep zero Python in `srxd`; isolate `holmes` with minimal RBAC. |
| Sensitive log exfiltration | Run omits `--anonymize` while routing to cloud LLM APIs. | Sends PII or private manifests outside network boundary. | Critical | Force `--anonymize` and block cloud egress in `Airgap-Local` mode. |
| Unapproved cluster mutation | User enables alpha Kubernetes write toolset on production cluster. | Modifies or deletes live deployments during triage. | High | `Cedar` blocks write-mode toolsets without explicit human sign-off. |
| Runaway observability load | Unbounded ReAct loop queries multi-day Loki logs repeatedly. | Degrades cluster monitoring and spikes inference bills. | Medium | Enforce query timeouts and step budgets in `srx-mcp` wrapper. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-call SREs and Kubernetes platform operators who triage cluster incidents across `kubectl`, `Prometheus`, `Loki`, `Tempo`, and `Argo CD` with Markdown runbooks. |
| **Positioning & Messaging** | Positions `HolmesGPT` (`0.50.0`, formerly `robusta-dev/holmesgpt`) as a CNCF Sandbox `Apache-2.0` read-only-by-default AI triage agent to cut incident MTTR. |
| **Distribution & Acquisition Channels** | CNCF Sandbox ecosystem, GitHub (`HolmesGPT/holmesgpt`, `4,180` stars), `holmes` CLI (`holmesgpt.dev`), Helm Operator CRDs (`HealthCheck`), and `Alertmanager`/`Slack`/`PagerDuty` webhooks. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` (`$0`) CLI and Kubernetes Operator alongside commercial Robusta SaaS (`Undisclosed` subscription tiers) and user-paid `LiteLLM` or local `Ollama` tokens. |
| **Sales Motion & Adoption Loop** | Engineers install `holmes ask` locally for read-only diagnostics, deploy `HealthCheck` CRDs via Helm for 24/7 Slack alert threads, and upsell into Robusta SaaS dashboards. |
| **Ecosystem, Partnerships & Moats** | CNCF Sandbox neutrality, deep observability adapters (`Mimir`, `Loki`, `Tempo`, `Argo CD`, `KubeVela`, `OpsGenie`), and scoped Markdown runbooks create strong SRE distribution. |
| **Retention, Expansion & Risks** | Team runbooks and Operator CRDs anchor retention. `LiteLLM` supply-chain risk (2026 incident in Section 18.2), heavy FastAPI/Uvicorn RSS, and unredacted cloud log egress trigger blocks. |

### Sharbh Counter-GTM Playbook

* **Optional read-only SRE bridge:** Position `HolmesGPT` strictly as an out-of-process `Interop` diagnostic tool discovered by `srx doctor` and called via `srx-mcp` with `--anonymize`, `--json`, and `--no-interactive` (`specs/verify.md`, `specs/kernel.md`).
* **Zero-lock-in worktree expansion:** Feed structured `holmes` RCA payloads into `MIT` Sharbh task worktrees for human-reviewed patch creation, while `Cedar` blocks opt-in alpha Kubernetes write actions (`ADR-0006`, `ADR-0007`).
* **Boundary counter-messaging:** Keep Python, FastAPI, and `LiteLLM` completely outside `srxd` release binaries to avoid PyPI supply-chain exposure, while `Airgap-Local` preserves cluster privacy on-premise.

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
* [Transport Protocol ADR](../../adr/0006-transport.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Verification Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
