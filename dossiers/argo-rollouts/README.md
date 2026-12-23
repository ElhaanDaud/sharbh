# Argo Rollouts

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [argoproj/argo-rollouts](https://github.com/argoproj/argo-rollouts) *(`argo-rollouts.readthedocs.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.10`) Kubernetes progressive delivery controller (`analysis/`, `cmd/`, `controller/`, `experiments/`, `ingress/`, `metricproviders/`, `rollout/`, `rolloutplugin/`, `server/`, `ui/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Argo Rollouts** (`argoproj/argo-rollouts`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj/argo-rollouts` | SPDX `Apache-2.0` | release `v1.11.0` | stars `3,663` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectl argo rollouts` plugin (`cmd/`, `rolloutplugin/`) for status, watch, promote, abort, retry, and undo. |
| **TUI** | Partial | Terminal live watch view (`kubectl argo rollouts get rollout --watch`). |
| **Desktop GUI** | None | Self-hosted dashboard server/UI only. |
| **IDE** | None | CRD YAML authoring externally. |
| **Web** | Full | Built-in Rollouts dashboard served by `server/` and `ui/`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Self-service notifications flag (`v1.11.0`, `#5220`):** Controller now honors the self-service notification flag inside the event recorder (`#4865`).
* **CI trigger hardening (`v1.11.0`, `#5254`):** Moved the PR title check workflow off `pull_request_target` onto `pull_request`.
* **Cloud SDK footprint (`go.mod`):** Pulls `aws-sdk-go-v2` (`cloudwatch`, `elasticloadbalancingv2`) plus `argoproj/notifications-engine`.
* **No embedded cluster controller:** Sharbh keeps Argo Rollouts strictly external `Apache-2.0` Kubernetes `Interop` (`srx-sandbox`, `srx-verify`, `srx-policy`, `ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Progressive delivery CRDs (`rollout/`, `analysis/`):** Replaces standard `Deployment` rollouts with `Rollout`, `AnalysisTemplate`, `ClusterAnalysisTemplate`, and `Experiment` resources.
* **Canary and blue-green strategies:** Automates weighted traffic shifting, pause gates, header/shadow routing, and instant blue-green cutovers across `ingress/` and service meshes.
* **Metric-driven analysis (`metricproviders/`):** Queries external telemetry providers (including `CloudWatch` and Prometheus) to promote or abort rollouts automatically.
* **Canary weight cleanup (`v1.11.0`, `#5238`):** Clears leftover canary traffic weights after switching a `Rollout` strategy to `blueGreen` (`#4223`).
* **Targeted `ReplicaSet` patching (`v1.11.0`, `#5276`):** Patches `ReplicaSet` scale and ephemeral metadata directly rather than executing full object `Update` calls (`#5227`).
* **Notification engine integration (`go.mod`):** Uses `github.com/argoproj/notifications-engine` (`v0.5.1-0.20260503100631-0cff13b8a717`) for rollout state alerts.
* **Dependency CVE bumps (`v1.11.0`, `#5268`):** Updated indirect `golang.org/x/net` and `otel/trace` dependencies for CVE fixes (`#5249`).
* **PR workflow hardening (`v1.11.0`, `#5254`):** Eliminated `pull_request_target` usage for PR title checks.
* **Dashboard UI and plugin (`server/`, `ui/`, `rolloutplugin/`):** Exposes visual rollout progress graphs alongside the `kubectl argo rollouts` CLI plugin.
* **Why Sharbh uses it as Interop:** Sharbh reviews `Rollout` and `AnalysisTemplate` manifests offline inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), requiring human gates before live `promote`, `abort`, or traffic-weight changes.

```mermaid
flowchart LR
    CRD["Rollout / AnalysisTemplate YAML"] --> Audit["Sharbh srx-verify + srx-policy (Offline Audit)"]
    Audit -.->|"Human Gate Before promote / abort"| AR["Argo Rollouts v1.11.0 (Apache-2.0)"]
    AR --> Mesh["Ingress / Mesh Traffic Weights + Analysis"]
```

---

## Release Notes and Feature Evolution

* **`v1.11.0` (`2026-12-09`, pushed `2026-12-22`, `3,663` stars, `1,295` forks, `Apache-2.0`):** Honored self-service notification flag (`#5220`); cleared canary traffic weights after switching to `blueGreen` (`#5238`); moved PR title check off `pull_request_target` (`#5254`); bumped indirect `golang.org/x/net` and `otel/trace` for CVE fixes (`#5268`); patched `ReplicaSet` scale and ephemeral metadata instead of `Update` (`#5276`).
* **`v1.11.0-rc1` (`2026-11-05`) and `v1.10.2` (`2026-11-04`):** Release candidate and prior `1.10.x` patch release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/argoproj/argo-rollouts`, `go 1.26.10`, `notifications-engine`, `aws-sdk-go-v2`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `analysis/`, `cmd/`, `controller/`, `docs/`, `examples/`, `experiments/`, `ingress/`, `manifests/`, `metric/`, `metricproviders/`, `pkg/`, `rollout/`, `rolloutplugin/`, `server/`, `service/`, `test/`, `ui/`, `utils/`.
* **Configuration surface:** `argo-rollouts-config` ConfigMap, traffic-router plugins, `AnalysisTemplate` provider configs, and notification triggers.
* **Keybindings:** Interactive terminal watch (`--watch`) and browser dashboard (no modal TUI).

---

## Developer Workflow Analysis

1. **Validate CRDs offline first:** Check `Rollout`, `AnalysisTemplate`, and `Experiment` YAML inside `srx-sandbox` before cluster apply.
2. **Require `v1.11.0+`:** Pick up CVE bumps (`#5268`), `blueGreen` weight cleanup (`#5238`), and safer `ReplicaSet` patching (`#5276`).
3. **Human-gate traffic mutations:** Never let autonomous coding agents invoke `kubectl argo rollouts promote`, `abort`, or `undo` on live production rollouts.
4. **Verify metric queries read-only:** Audit `AnalysisTemplate` SQL/PromQL/CloudWatch targets to avoid embedding plaintext provider creds inside manifests.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,663` stars and `1,295` forks on `argoproj/argo-rollouts` (`Apache-2.0`), release `v1.11.0`.
* **Analysis latency, traffic cutover time, and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Production traffic blast radius:** Misconfigured canary weights (for example stale weights after switching to `blueGreen`, fixed in `#5238`) can route traffic unexpectedly during live deploys.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; track CVE dependency bumps (`#5268`) in release notes.
* **CI hygiene improvement (`v1.11.0`, `#5254`):** Removed `pull_request_target` from PR title check workflow.
* **User pain points:** Coupling `Rollout` specs tightly to specific ingress/mesh CRDs; debugging failed `AnalysisRun` queries; `Argo CD` health-check alignment during pauses.

---

## Architectural Trade-offs and Limitations

* **Advanced canary/blue-green control vs. CRD lock-in:** Replacing standard `Deployment` objects with `Rollout` CRDs gives rich automated rollback and `Experiment` support, at the cost of extra controller/mesh dependencies.
* **In-cluster `AnalysisTemplate` power vs. credential scope:** Metric providers require read credentials to observability backends; keep credentials strictly read-only and separate from agent prompts.
* **External scope:** Sharbh embeds zero Go progressive-delivery controllers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard `argoproj` progressive delivery controller (`3,663` stars, `1,295` forks, `Apache-2.0`) integrating tightly with `Argo CD` and major meshes/ingresses. | Replaces native `Deployment` objects with custom `Rollout` CRDs requiring ingress/mesh alignment. |
| Solid `v1.11.0` maintenance (`#5238` weight cleanup, `#5276` targeted patching, `#5268` CVE bumps, `#5254` CI fix). | High traffic-cutover blast radius if agents or CI trigger `promote`/`abort` without review. |

| Opportunities | Threats |
| :--- | :--- |
| Offline CRD validation inside `srx-verify` catches stale weights, bad analysis queries, and missing rollback rules early. | Gateway API traffic splitting and cloud-native deployment services reduce custom controller needs. |
| Pairs smoothly with [Argo CD](../argocd/README.md) and [Linkerd](../linkerd2/README.md)/[Istio](../istio/README.md) in enterprise GitOps stacks. | Teams running simple rolling updates avoid maintaining an extra rollout controller. |

* **Strategic takeaway:** Keep Argo Rollouts strictly external `Apache-2.0` `Interop`, validate manifests offline in `srx-sandbox`, and human-gate live traffic mutations.

---

## Competitive Positioning and TCO

| Dimension | Argo Rollouts (`v1.11.0`) | Native K8s `Deployment` | Sharbh Action Gate (`srx-policy`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Delivery model | Canary, blue-green, `AnalysisTemplate` | Rolling update only | Human-gated policy checks |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pod) | Built into control plane | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted in cluster | Built into cluster | Fail-closed local-first default |
| Extensibility | Traffic-router & metric plugins | None | `Cedar` checks + `srx-verify` |

* **Operational TCO:** Pays off for high-frequency production teams automating canary rollbacks alongside `Argo CD`; unneeded for local development workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / release engineer:** Wants automated canary analysis, instant blue-green rollback, and clean traffic weight resets (`#5238`).
* **Platform engineer:** Wants tight `Argo CD` integration and targeted `ReplicaSet` patching (`#5276`) with low conflict errors.
* **Security engineer:** Wants human approval gates before `promote`/`abort` and read-only metric credentials.
* **Switching costs:** Moderate for services converted from `Deployment` to `Rollout` CRDs across GitOps repositories; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Argo Rollouts (`v1.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Spoofed webhook/analysis response fakes green canary | Verify provider TLS and auth tokens |
| **Tampering** | Stale canary weight after strategy change (`#5238`) | Require `v1.11.0+` + CRD diff check |
| **Repudiation** | Ad-hoc `promote`/`abort` CLI command unlogged | Log approvals in `srxd` audit receipts |
| **Information Disclosure** | Metric provider credentials exposed in `AnalysisTemplate` | Reference Secrets only; redact values |
| **Denial of Service** | Bad metric query aborts valid production rollouts | Review `AnalysisTemplate` offline in `srx-sandbox` |
| **Elevation of Privilege** | Unsafe `pull_request_target` CI (`#5254` fixed) | Isolate PR checks; read-only agent RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale canary weights on `blueGreen` switch | High | Low | Misrouted live traffic | Version check (`#5238`) | Upgrade to `v1.11.0+`; clear weights |
| Agent runs `promote` on failing canary | Critical | Low | Bad release pushed to 100% | `srx-policy` gate | Block live verbs; rollback via `undo` |
| Unpatched `x/net` / `otel/trace` CVE | Medium | Medium | Controller vulnerability | Dependency audit | Upgrade to `v1.11.0+` (`#5268`) |
| Full `Update` clobbers `ReplicaSet` state | Medium | Medium | Rollout race conflict | Version check (`#5276`) | Upgrade to `v1.11.0+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise SRE and GitOps platform teams running `Argo CD` who need automated canary, blue-green, and metric-gated rollouts. |
| **Positioning & Messaging** | Markets progressive delivery for Kubernetes (`argo-rollouts.readthedocs.io`, `v1.11.0`) under CNCF `argoproj` (`Apache-2.0`). |
| **Distribution & Acquisition Channels** | Distributed via `argoproj/argo-rollouts` (`3,663` stars), `kubectl` plugin releases, Helm charts, and Argo ecosystem adoption. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial enterprise Argo distributions report `Undisclosed` ARR. |
| **Sales Motion & Adoption Loop** | Ecosystem pull alongside `Argo CD` when teams graduate from basic rolling updates to metric-gated progressive delivery. |
| **Ecosystem, Partnerships & Moats** | Tight `Argo CD` synergy, `1,295` forks, ingress/mesh router adapters, and CNCF governance. |
| **Retention, Expansion & Risks** | Converting `Deployment` to `Rollout` CRDs drives retention; native Gateway API features raise simplification pressure. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Argo Rollouts strictly as external `Apache-2.0` progressive-delivery `Interop` with zero Go controllers in Sharbh.
* **Zero-lock-in land-and-expand path:** Lint `Rollout` and `AnalysisTemplate` manifests offline inside `srx-sandbox` (`srx-verify`) before GitOps PR merges.
* **Boundary messaging:** Require `v1.11.0+` (`#5238`, `#5268`, `#5276`), keep agent kubeconfigs read-only, and human-gate live `promote`/`abort` commands (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Argo Rollouts Effective Today

* Leads `argoproj` progressive delivery (`3,663` stars, `Apache-2.0`, `v1.11.0`) with canary/blue-green traffic control, metric analysis, and `Argo CD` integration.

### 2. How Sharbh Outperforms or Uses It

* **Offline CRD verification:** Audits `Rollout` and `AnalysisTemplate` manifests inside `srx-sandbox` (`srx-verify`, `srx-policy`) before rollout merges.
* **Human-gated traffic changes:** Blocks autonomous `promote`, `abort`, or `undo` mutations on live clusters (`srxd`, `ADR-0008`).
* **Zero cloud-SDK bloat:** Keeps `aws-sdk-go-v2` and notification controllers outside Sharbh's pure-Rust workspace.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting unattended agents shift live production traffic weights or skip metric gates.
* Embedding multi-cloud Go rollout controllers inside the local ADE daemon.
* Running unisolated `pull_request_target` checks on contributor pull requests (`#5254`).

---

## Primary Sources

* [argoproj/argo-rollouts Repository (Apache-2.0)](https://github.com/argoproj/argo-rollouts)
* [Argo Rollouts Documentation](https://argo-rollouts.readthedocs.io/)
* [Argo Rollouts `v1.11.0` Release Notes](https://github.com/argoproj/argo-rollouts/releases/tag/v1.11.0)

---

## Cross-References

* [Argo CD Dossier](../argocd/README.md)
* [Argo Workflows Dossier](../argo-workflows/README.md)
* [Telepresence Dossier](../telepresence/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
