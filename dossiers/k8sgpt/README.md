# `k8sgpt` (`k8sgpt-ai/k8sgpt`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [k8sgpt-ai/k8sgpt](https://github.com/k8sgpt-ai/k8sgpt)
* **Access & License:** CNCF Sandbox, **`Apache-2.0`**
* **Language / Stack:** **Go** (`Cobra`, `Viper`, deterministic Kubernetes analyzers, **`k8sgpt-operator`**, stdio/HTTP **MCP server**)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k8sgpt`** (`k8sgpt-ai/k8sgpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8sgpt-ai/k8sgpt` | SPDX `Apache-2.0` | release `v0.4.41` | stars `8,405` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `k8sgpt analyze`, `auth`, `filters`, `integration`, and `serve --mcp` (`Cobra`/`Viper`). |
| **TUI** | None | Plain and JSON CLI output; no interactive terminal dashboard. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Indirect | Connects to editors and agents through `k8sgpt serve --mcp`. |
| **Web** | Partial | Exposes HTTP `MCP` (`--mcp-port 8089`) and sinks; no standalone IDE UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **`MCP` flags (`v0.4.x`):** `k8sgpt serve --mcp` (`stdio` default), `--mcp-http`, and `--mcp-port 8089` (default port).
* **Analysis flags:** `--explain`, `--anonymize`, `--filter <names>`, `--namespace`, and `--output json`.
* **Operator CRD:** `k8sgpt-operator` reconciles `apiVersion: k8sgpt.ai/v1alpha1` (`kind: K8sGPT`) manifests with `secretRef` credentials.
* **Ecosystem integrations:** Reads findings from `Trivy` vulnerability reports and `Kyverno` policy violations.

---

## Core Concepts and Technical Mechanisms

`k8sgpt` (`v0.4.41`, CNCF Sandbox, `Apache-2.0`) is a `Go` diagnostic tool that runs deterministic Kubernetes analyzers first before optionally asking an LLM for plain-language explanations and fixes.

* **Deterministic-first analyzers:** Executes coded SRE checks across `Pods`, `Deployments`, `Services`, `PVCs`, `Ingresses`, and CRDs before calling any LLM.
* **Token-efficient `--explain`:** Sends compact structured error findings to `OpenAI`, `Anthropic`, `Ollama`, or compatible backends.
* **Built-in `MCP` server:** `k8sgpt serve --mcp` exposes cluster health, analyzers, and log triage over `stdio` or `HTTP`.
* **HTTP `MCP` mode (`v0.4.x`):** Adds `--mcp-http` and `--mcp-port 8089` for remote gateways and webhook automation.
* **Declarative `k8sgpt-operator`:** Reconciles `apiVersion: k8sgpt.ai/v1alpha1` (`kind: K8sGPT`) resources inside clusters.
* **Cron-scheduled scans:** Triggers recurring checks through `schedule: "*/15 * * * *"` with namespace and severity `filters`.
* **Security sink links:** Ingests `Trivy` vulnerability alerts and `Kyverno` policy violations into unified triage.
* **Multi-backend `auth` config:** Manages cloud APIs and offline `Ollama` profiles via `Viper` `YAML` configs.
* **Name anonymizer (`--anonymize`):** Masks resource names before outbound LLM calls (not a full secret scrubber).
* **Pipeline `JSON` output:** Emits structured findings with `--output json` for CI gates, `Slack`, or `Sharbh` ingestion.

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

## Release Notes and Feature Evolution

* **`v0.4.x` `MCP` + HTTP expansion:** Added `k8sgpt serve --mcp`, `--mcp-http`, and `--mcp-port 8089` beside `k8sgpt-operator`.
* **`v0.4.41` (`8,403` stars, pushed `2026-12-19`):** Active CNCF Sandbox `Apache-2.0` release with `Trivy`/`Kyverno` links and `--anonymize`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process SRE `MCP` **`Interop`**; deterministic-first rule adopted in `srx-verify`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `k8sgpt serve --mcp` | CLI cmd | Starts `stdio` `MCP` server | External `srx-mcp` target |
| `--mcp-http --mcp-port 8089` | CLI flag | Binds HTTP `MCP` listener | Avoid unauthenticated bind |
| `--explain` / `--anonymize` | CLI flag | Calls LLM on masked findings | Redact secrets in `srxd` first |
| `kind: K8sGPT` (`v1alpha1`) | Operator CR | Cron-scheduled cluster scans | Cluster-side optional |
| `--output json` | CLI flag | Machine-readable triage output | Parsed safely as untrusted |

---

## Developer Workflow Analysis

1. **Run deterministic analyzers first:** `k8sgpt analyze` catches broken `Pods`, `PVCs`, or `Ingresses` with zero tokens.
2. **Scrub secrets in `srxd`:** Before any `--explain` call leaves the host, `srxd` strips keys and tokens deterministically.
3. **Attach `stdio` `MCP` externally:** SRE teams invoke `k8sgpt serve --mcp` behind `AgentPolicyGate` and `Cedar` rules.
4. **Review proposed fixes:** Developers audit suggested `RBAC` or manifest patches before cluster application.
5. **Mirror pattern locally:** `srx-verify` runs Tier-0 `ast-grep-core`, compiler, and linter checks before LLM review.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v0.4.41` holds `8,403` GitHub stars with active commits pushed `2026-12-19`.
* **Default `MCP` port:** HTTP transport binds port `8089` (`--mcp-port 8089`).
* **Measured runtime benchmarks:** Upstream publishes no quantitative token-savings ratio or analyzer latency percentiles at `>1,000` pods (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Narrow Kubernetes-only `Go` binary:** Belongs outside Sharbh's core pure-Rust binary and desktop release archives.
* **Best-effort `--anonymize` limits:** Masking resource names does not catch leaked secrets inside raw event text or pod logs.
* **HTTP `MCP` exposure risk:** Running `--mcp-http --mcp-port 8089` without ingress auth exposes cluster diagnostics on reachable networks.
* **LLM hallucination on `RBAC`:** Explains simple faults well while sometimes proposing overly broad `RBAC` fixes.
* **Operator sprawl:** `k8sgpt-operator` adds controller memory, CRDs, and `secretRef` management overhead.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.4.41` as of `2026-12-20`; unauthenticated `:8089` and raw log leaks stay key risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Sandbox `Apache-2.0` (`8,403` stars, `v0.4.41`); deterministic-first analyzers; `stdio`/`HTTP` `MCP`; `Trivy`/`Kyverno` links. |
| **Weaknesses** | Kubernetes-only `Go` binary; best-effort `--anonymize`; unauthenticated `:8089` risk; `RBAC` fix hallucinations. |
| **Opportunities** | Reuse deterministic-before-LLM design inside `srx-verify` and attach `k8sgpt` externally for SRE teams (`FF-SRE-001`). |
| **Threats** | Secrets leaking past `--anonymize` to external LLMs and exposed `--mcp-http` endpoints. |

### Strategic Takeaways

* **SO:** Connect user-installed `k8sgpt serve --mcp` out-of-process behind `Cedar` `AgentPolicyGate` for SRE teams (`FF-SRE-001`).
* **WO:** Apply the deterministic-first pattern inside `srx-verify` (`ast-grep-core` + compiler + linter before LLM review) (`ADR-0001`, `ADR-0002`).
* **ST:** Scrub secrets deterministically in `srxd` pre-egress and block unauthenticated HTTP `MCP` listeners (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle Kubernetes-specific `Go` binaries inside Sharbh desktop installers (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `k8sgpt` (`Apache-2.0` `Interop`) | Ad-Hoc LLM Log Dump | `Sharbh srx-verify` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + LLM) | High token spend | `MIT` core (`$0` Tier-0) | Zero wasted tokens |
| **Idle Footprint** | `Go` CLI / optional operator | Zero extra binary | In-process Rust checks | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Works with local `Ollama` | Cloud-dependent | Full `AirgapLocal` default | Local-first |
| **Signal Quality** | Deterministic analyzers first | Noisy raw pod logs | Deterministic AST/lint first | Grounded errors |
| **Sharbh Status** | Optional SRE `MCP` `Interop` | Unsafe/wasteful | Built-in Tier-0 lane | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cluster SRE** | Triage broken K8s workloads fast. | Raw logs waste LLM tokens. | Zero; invoke `k8sgpt` `stdio`. | `Cedar`-gated `srx-mcp`. |
| **Security Engineer** | Stop secrets leaving clusters. | `--anonymize` misses log tokens. | Low; add `srxd` scrubber. | Deterministic redaction. |
| **ADE Architect** | Cut LLM review noise and cost. | Models hallucinate fake bugs. | Zero; Tier-0 rules built in. | Deterministic-first lane. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue listener answers on `:8089`. | `stdio` default mode. | Prefer `stdio` over unauth HTTP. |
| **Tampering** | Poisoned pod log steers LLM fix. | Analyzer summary filtering. | Tag outputs `UntrustedExternal`. |
| **Repudiation** | Disputed automated manifest patch. | Operator/CLI logs. | Record action in `VerificationEnvelope`. |
| **Information Disclosure** | Secret leaks past `--anonymize`. | Best-effort name masking. | Scrub secrets deterministically in `srxd`. |
| **Denial of Service** | Frequent cron burns LLM quota. | Analyzer `filters` scoping. | Rate-limit `--explain` calls. |
| **Elevation of Privilege** | Suggested `RBAC` grants `cluster-admin`. | Human review required. | Block broad `RBAC` via `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Secret leaks past `--anonymize`** | Critical | Medium | Cluster credential theft | Pre-egress scrubber | Rotate key; block raw log egress. |
| **Unauth HTTP `MCP` on `:8089`** | Critical | Medium | Public diagnostic leak | Port/flag policy check | Use `stdio` or TLS+auth proxy. |
| **Overly broad `RBAC` fix applied** | High | Medium | Cluster privilege escalation | `Cedar` / manifest lint | Require manual review on `RBAC`. |
| **Operator CRD sprawl on laptop** | Low | Medium | Extra memory/config | Deployment boundary | Keep operator cluster-side only. |
| **Noisy analyzer false positives** | Low | High | Alert fatigue | `--filter` tuning | Scope namespaces and severities. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes SREs and platform operators who triage broken `Pods`, `PVCs`, `Ingresses`, `Trivy` findings, and `Kyverno` violations with minimal token waste. |
| **Positioning & Messaging** | Deterministic-first CNCF Sandbox Go diagnostic engine (`v0.4.41`) that extracts compact cluster faults locally before optional `--explain` LLM triage or `MCP` serving. |
| **Distribution & Acquisition Channels** | CNCF Sandbox visibility, GitHub releases (`k8sgpt-ai/k8sgpt`, `8,405` stars), Homebrew/binary installs, `k8sgpt-operator` Helm charts, and `k8sgpt serve --mcp`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source CLI and operator (`$0`). Operators pay configured `OpenAI`, `Anthropic`, or local `Ollama` compute costs; commercial support remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Instant CLI triage hook: run `k8sgpt analyze` for zero-token diagnostics, add `--explain --anonymize` or `k8sgpt serve --mcp`, and graduate to cron-scheduled `kind: K8sGPT` CRDs. |
| **Ecosystem, Partnerships & Moats** | Built-in `Trivy` and `Kyverno` integrations, `stdio` and HTTP `:8089` `MCP` server modes, and CNCF Sandbox neutrality across `Kubernetes` distributions. |
| **Retention, Expansion & Risks** | Custom Go analyzers and operator CRDs retain SRE teams. Risks include `--anonymize` missing raw log secrets, unauthenticated `--mcp-http :8089`, and broad `RBAC` fixes. |

### Sharbh Counter-GTM Playbook

* Wire user-installed `k8sgpt serve --mcp` (`stdio`) as an optional out-of-process SRE `Interop` tool behind `Cedar` `AgentPolicyGate` (`FF-SRE-001`). Keep `Go` binaries out of Sharbh desktop archives (`ADR-0001`, `ADR-0006`).
* Mirror `k8sgpt`'s deterministic-before-LLM principle inside native `srx-verify` (Tier-0 `ast-grep-core`, compiler, and linter checks before cold-context LLM review). Add deterministic `srxd` secret scrubbing pre-egress (`ADR-0002`, `ADR-0004`, `ADR-0005`, `ADR-0007`).
* Maintain strict boundaries: treat `k8sgpt` as an optional cluster diagnostic skill rather than a general code ADE. Block unauthenticated `--mcp-http :8089` listeners by default (`ADR-0003`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Deterministic-analyzer-before-LLM design cuts token spend, lowers latency, and grounds explanations in cluster facts under `Apache-2.0`.
* Built-in `stdio`/`HTTP` `MCP` server and `k8sgpt-operator` CRD fit external SRE workflows cleanly.

### How Sharbh Outperforms or Uses It

* **External SRE `Interop`:** Kubernetes teams run user-installed `k8sgpt serve --mcp` out-of-process behind Sharbh's `Cedar` `AgentPolicyGate` and host egress proxy—never bundling `Go` binaries inside `srxd` (`ADR-0001`, `ADR-0006`, `FF-SRE-001`).
* **Core pattern adopted in `srx-verify`:** Applies the deterministic-first rule internally with Tier-0 `ast-grep-core`, compiler, and linter checks before cold-context LLM review (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Strict pre-egress redaction:** Scrubs secrets, keys, and tokens deterministically inside `srxd` before any payload reaches an external LLM (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding Kubernetes-specific `Go` binaries inside core desktop ADE installs.
* Sending unredacted cluster logs or trusting best-effort name anonymization as a secret scrubber.
* Exposing unauthenticated HTTP `MCP` listeners on port `8089`.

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
