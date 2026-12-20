# `k8sgpt` (`k8sgpt-ai/k8sgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [k8sgpt-ai/k8sgpt](https://github.com/k8sgpt-ai/k8sgpt)
* **Access & License:** CNCF Sandbox, **`Apache-2.0`**
* **Language / Stack:** **Go** (`Cobra`, `Viper`, deterministic Kubernetes analyzers, **`k8sgpt-operator`**, stdio/HTTP **MCP server**)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k8sgpt`** (`k8sgpt-ai/k8sgpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8sgpt-ai/k8sgpt` | SPDX `Apache-2.0` | release `v0.4.41` | stars `8,403` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`k8sgpt` (`k8sgpt-ai/k8sgpt`) is a CNCF Sandbox **Go** diagnostic tool that runs **deterministic Kubernetes analyzers first** to isolate real resource faults before optionally calling an LLM for plain-language explanations and remediation steps.

* **Deterministic-first analyzer engine:** Executes coded SRE checks across `Pods`, `Deployments`, `Services`, `PVCs`, `Ingresses`, and custom resources before touching any LLM.
* **Token-efficient `--explain` step:** Sends only compact, structured diagnostic errors—optionally anonymized—to configured AI backends (`OpenAI`, `Anthropic`, `Ollama`, etc.).
* **Built-in MCP server (`k8sgpt serve --mcp`):** Exposes cluster-health queries, analyzer runs, and log triage directly to coding agents over `stdio` or `HTTP`.
* **HTTP MCP mode (`v0.4.x`):** Adds `--mcp-http` and `--mcp-port` (default `8089`) for remote proxies, team gateways, and webhook automation.
* **Declarative `k8sgpt-operator`:** Manages scheduled cluster scans inside Kubernetes using `apiVersion: k8sgpt.ai/v1alpha1` (`kind: K8sGPT`) custom resources.
* **Cron-scheduled scans:** Triggers recurring checks via CR fields such as `schedule: "*/15 * * * *"` with namespace and severity `filters`.
* **Security & policy integrations:** Pulls findings from ecosystem sinks including `Trivy` vulnerability reports and `Kyverno` policy violations.
* **Multi-backend AI config (`auth`):** Supports cloud APIs and offline local `Ollama` / OpenAI-compatible servers configured via `Viper` YAML profiles.
* **Built-in anonymization flag (`--anonymize`):** Masks cluster resource names and identifiers before sending diagnostic snippets to external LLM providers.
* **JSON output for pipelines:** Emits structured machine-readable findings ready for CI gates, Slack sinks, or Sharbh agent ingestion.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `k8sgpt analyze`, `auth`, `filters`, `integration`, and `serve --mcp` (`Cobra`/`Viper`). |
| TUI | Not shipped | Plain/JSON CLI output; no interactive terminal dashboard. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP target | Connects to editors and agents via `k8sgpt serve --mcp`. |
| Web | Operator / HTTP MCP | Exposes HTTP MCP (`--mcp-port 8089`) and metrics/sinks; no standalone IDE UI. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **MCP flags (`v0.4.x`):** `k8sgpt serve --mcp` (stdio default), `--mcp-http`, and `--mcp-port 8089` (default port).
* **Analysis flags:** `--explain`, `--anonymize`, `--filter <names>`, `--namespace`, and `--output json`.
* **Operator CRD:** `k8sgpt-operator` reconciles `apiVersion: k8sgpt.ai/v1alpha1` (`kind: K8sGPT`) manifests with `secretRef` credentials.

---

## Architecture

```mermaid
flowchart LR
    K8s["Kubernetes API / Trivy / Kyverno"] --> Analyzers["Deterministic Go Analyzers (Pods / Deploy / PVC)"]
    Analyzers --> Filter["Compact Findings + Optional --anonymize"]
    Filter --> Explain["Optional LLM Backend (OpenAI / Anthropic / Ollama)"]
    Analyzers --> MCP["k8sgpt serve --mcp (stdio / HTTP :8089)"]
    Op["k8sgpt-operator (CR v1alpha1 Cron)"] --> Analyzers
    MCP --> Agent["Sharbh Optional SRE Interop"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.4.41` carries `8,403` GitHub stars with active commits pushed `2026-12-19`.
* **Default MCP port:** HTTP transport binds port `8089` (`--mcp-port 8089`).
* **Measured runtime benchmarks:** Upstream publishes no quantitative token-savings ratio or analyzer latency percentiles across large clusters (`unmeasured` at >1,000 pods).

---

## Architectural Trade-offs, Security & User Pain Points

* **Narrow Kubernetes-only Go binary:** Belongs outside Sharbh's core pure-Rust multi-track ADE binary and desktop release archives.
* **Best-effort `--anonymize` limits:** String masking of resource names does not guarantee full redaction of leaked secrets embedded inside raw event messages or pod logs.
* **HTTP MCP exposure risk:** Running `--mcp-http --mcp-port 8089` without ingress auth exposes cluster diagnostics across reachable networks.
* **LLM hallucination on complex RBAC:** Explains isolated resource errors cleanly while sometimes proposing overly permissive RBAC fixes if unchecked.
* **Operator sprawl:** In-cluster `k8sgpt-operator` adds controller memory, CRDs, and secret management overhead.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Iconic **deterministic-analyzer-before-LLM** design minimizing token spend, cutting latency, and grounding explanations in real cluster facts under `Apache-2.0`.
* Built-in `stdio`/`HTTP` MCP server and `k8sgpt-operator` CRD integrate cleanly with external SRE tooling.

### How Sharbh Outperforms or Uses It

* **External SRE `Interop`:** Teams operating Kubernetes invoke user-installed `k8sgpt serve --mcp` out-of-process behind Sharbh's `Cedar` `AgentPolicyGate` and host egress proxy—never bundling Go binaries inside `srxd`.
* **Core pattern adopted in `srx-verify`:** Sharbh applies the exact deterministic-first rule internally—running Tier-0 `ast-grep-core`, compiler, and linter checks before invoking cold-context LLM reviewers.
* **Strict pre-egress redaction:** Scrubs secrets, keys, and tokens deterministically inside `srxd` before any diagnostic payload reaches an external LLM.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding Kubernetes-specific Go binaries inside core desktop ADE installs.
* Sending unredacted cluster logs or trusting best-effort name anonymization as a secret scrubber.
* Exposing unauthenticated HTTP MCP listeners on port `8089`.

---

## Primary Sources

* [k8sgpt-ai/k8sgpt GitHub repository](https://github.com/k8sgpt-ai/k8sgpt)
* [K8sGPT official documentation](https://docs.k8sgpt.ai)
* [K8sGPT MCP server guide](https://docs.k8sgpt.ai/reference/cli/serve/)
* [k8sgpt-operator GitHub repository](https://github.com/k8sgpt-ai/k8sgpt-operator)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
