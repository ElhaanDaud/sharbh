# Argo Workflows

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [argoproj/argo-workflows](https://github.com/argoproj/argo-workflows) *(`argo-workflows.readthedocs.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) CNCF-graduated Kubernetes workflow engine (`api/`, `cmd/`, `config/`, `manifests/`, `persist/`, `pkg/`, `sdks/`, `server/`, `ui/`, `workflow/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Argo Workflows** (`argoproj/argo-workflows`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj/argo-workflows` | SPDX `Apache-2.0` | release `v4.1.8` | stars `17,172` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `argo` Go CLI (`cmd/`) for submitting, linting, watching, logging, and retrying workflows. |
| **TUI** | None | Streaming stdout logs and watch tables only. |
| **Desktop GUI** | None | Self-hosted `argo-server` web portal only. |
| **IDE** | None | YAML/CRD authoring and `sdks/` client libraries externally. |
| **Web** | Full | Built-in DAG visualization and workflow archive portal under `ui/` served by `argo-server`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `argoproj/argo` redirects to `argoproj/argo-workflows` on GitHub.
* **Standalone graduation (2 of 2):** Completes full standalone graduation from [Argo Workflows / Tekton](../argo-workflows-tekton/README.md) alongside [Tekton Pipelines](../tekton/README.md).
* **Strict template reference mode:** `templateReferencing` Strict/Secure mode aims to confine workflow templates, though `GHSA-f9x6-478v-8rxh` bypassed it via `configMapKeyRef`.
* **No embedded cluster workflow server:** Sharbh keeps Argo Workflows strictly external `Interop` and runs local agent DAGs inside pure-Rust `srxd`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes DAG and step CRDs (`api/`, `workflow/`):** Orchestrates multi-container jobs using `Workflow`, `CronWorkflow`, `WorkflowTemplate`, and `ClusterWorkflowTemplate` resources.
* **Controller and `argo-server` split (`cmd/`, `server/`):** Separates Kubernetes reconciliation from the REST/gRPC API and `ui/` portal.
* **Artifact persistence backends (`go.mod`, `persist/`):** Integrates `cloud.google.com/go/storage` (`v1.72.0`), `azure-sdk-for-go/sdk/storage/azblob` (`v1.8.4`), and SQL archive storage.
* **Template expression helpers (`go.mod`):** Uses `github.com/Masterminds/sprig/v3` (`v3.3.0`) and `github.com/Knetic/govaluate` for dynamic step parameters and conditionals.
* **Multi-language client SDKs (`sdks/`):** Provides generated client interfaces for programmatic workflow submission from batch and ML pipelines.
* **Event broadcaster leak (`GHSA-4xv9-fx75-9f9h`, `2026-12-18`):** High-severity advisory reports event requests leaking permanent recorder broadcasters per namespace.
* **Unauthenticated artifact route (`GHSA-vfvw-mv76-fgrf`, `2026-12-18`):** Medium-severity advisory discloses artifact `-by-uid` routes querying the archive and answering before authenticating.
* **Log options crash (`GHSA-rx8h-w2m5-r49r`, `2026-12-09`):** Medium-severity advisory reports omitted workflow log options crashing `argo-server`.
* **Cron cross-namespace delete (`GHSA-9qjj-jp9w-25g9`, `2026-12-23`):** Low-severity advisory reports forged `ownerReference` letting the Cron controller delete Workflows across namespaces.
* **ConfigMap read bypass (`GHSA-f9x6-478v-8rxh`, `2026-12-23`):** Low-severity advisory notes `templateReferencing` Strict/Secure lets a submitter read Parameter ConfigMaps via `arguments.parameters[].valueFrom.configMapKeyRef`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local agent DAG orchestration pure Rust (`srxd`, `srx-sandbox`, `srx-policy`, `srx-verify`, `ADR-0008`), invoking external `argo` (`Apache-2.0`) only for offline linting or human-gated cluster workflows.

```mermaid
flowchart LR
    WF["Workflow / CronWorkflow YAML"] --> Lint["Sharbh srx-verify + srx-policy (Offline Lint)"]
    Lint -.->|"Require v4.1.8+, Audit ownerRef/configMapKeyRef"| Argo["Argo Workflows v4.1.8 (Apache-2.0)"]
    Argo --> Store["Artifact Store (GCS / Azure Blob / S3)"]
```

---

## Release Notes and Feature Evolution

* **`v4.1.8` (`2026-12-18`, pushed `2026-12-23`, `17,172` stars, `3,793` forks, `Apache-2.0`):** Latest `4.1.x` release published alongside December `2026` security advisories (`GHSA-4xv9-fx75-9f9h`, `GHSA-vfvw-mv76-fgrf`).
* **`v4.0.17` (`2026-12-18`) and `v4.1.7` (`2026-11-25`):** Parallel `4.0.x` maintenance release and preceding `4.1.x` patch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/argoproj/argo-workflows/v4`, `go 1.27.5`, `cloud.google.com/go/storage v1.72.0`, `azblob v1.8.4`, `sprig/v3 v3.3.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.oss-scanner/`, `api/`, `cmd/`, `community/`, `config/`, `dev/`, `docs/`, `errors/`, `examples/`, `hack/`, `manifests/`, `persist/`, `pkg/`, `sdks/`, `server/`, `test/`, `ui/`, `util/`, `workflow/`.
* **Configuration surface:** `workflow-controller-configmap`, `templateReferencing` Strict/Secure mode, artifact repository configs, archive DB, and `argo-server` auth modes.
* **Keybindings:** Browser UI under `ui/` and CLI `argo` commands (no TUI).

---

## Developer Workflow Analysis

1. **Lint manifests offline first:** Validate `Workflow`, `CronWorkflow`, and `WorkflowTemplate` YAML with `argo lint` inside `srx-sandbox`.
2. **Audit `ownerReference` and `configMapKeyRef`:** Flag `arguments.parameters[].valueFrom.configMapKeyRef` and forged `ownerReference` fields (`GHSA-f9x6-478v-8rxh`, `GHSA-9qjj-jp9w-25g9`).
3. **Require authentication before archive reads:** Place `argo-server` behind SSO/network policy and patch past `v4.1.8` (`GHSA-vfvw-mv76-fgrf`).
4. **Keep local agent DAGs inside `srxd`:** Never deploy a Kubernetes workflow cluster just to coordinate local coding agents.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,172` stars and `3,793` forks on `argoproj/argo-workflows` (`Apache-2.0`), release `v4.1.8`.
* **DAG scheduling latency and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-4xv9-fx75-9f9h` (High, `2026-12-18`):** Event requests leak permanent recorder broadcasters per namespace, causing memory exhaustion.
* **`GHSA-vfvw-mv76-fgrf` (Medium, `2026-12-18`):** Artifact `-by-uid` routes query the archive and respond before authentication completes.
* **`GHSA-rx8h-w2m5-r49r` (Medium, `2026-12-09`):** Omitted workflow log options crash `argo-server`.
* **`GHSA-9qjj-jp9w-25g9` (Low, `2026-12-23`):** Cron controller cross-namespace Workflow deletion via forged `ownerReference`.
* **`GHSA-f9x6-478v-8rxh` (Low, `2026-12-23`):** `templateReferencing` Strict/Secure lets submitters read Parameter ConfigMaps through `arguments.parameters[].valueFrom.configMapKeyRef`.
* **User pain points:** Multi-tenant `argo-server` API hardening; heavy cloud artifact SDK footprint; frequent December `2026` auth/memory advisories across `v4.x`.

---

## Architectural Trade-offs and Limitations

* **Rich DAG portal vs. auth-order attack surface:** Bundling workflow archiving, artifact serving, and event APIs inside `argo-server` raises risk when routes answer before auth (`GHSA-vfvw-mv76-fgrf`).
* **Kubernetes pod orchestration vs. local Rust DAGs:** Argo Workflows fits massive ML/ETL batch pipelines across nodes, whereas Sharbh orchestrates local agents in pure Rust with millisecond startup.
* **Cloud SDK bloat:** Pulling GCP, Azure, and S3 SDKs belongs strictly outside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated Kubernetes DAG workflow leader (`17,172` stars, `3,793` forks, `Apache-2.0`) with rich `ui/` and `sdks/`. | Five December `2026` advisories spanning memory leaks, pre-auth archive reads, server crashes, forged `ownerReference`, and ConfigMap reads. |
| Active `v4.x` maintenance (`v4.1.8`, `v4.0.17`) and strong artifact/batch/ML ecosystem adoption. | Heavy cloud SDK footprint and multi-tenant `argo-server` hardening burden. |

| Opportunities | Threats |
| :--- | :--- |
| Cleanly complements `srx-verify` offline lint checks for ML/data teams submitting Kubernetes DAGs. | `Tekton` (`Apache-2.0`) and managed workflow services (`Step Functions`, `Cloud Workflows`) compete on CI and batch. |
| Auth-first API gateway patterns eliminate pre-auth route disclosure (`GHSA-vfvw-mv76-fgrf`). | Frequent advisories encourage strict network isolation around `argo-server`. |

* **Strategic takeaway:** Keep Argo Workflows strictly external `Apache-2.0` `Interop`, require `v4.1.8+` (and follow-up patches for December `23` advisories), and keep local agent DAGs inside `srxd`.

---

## Competitive Positioning and TCO

| Dimension | Argo Workflows (`v4.1.8`) | Tekton Pipelines (`Apache-2.0`) | Sharbh Local DAG (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.27.5`) K8s + `argo-server` | Go (`1.27.3`) K8s controller | Pure Rust (`Edition 2024`) |
| Pricing / cost | `$0` OSS + cluster compute | `$0` OSS + cluster compute | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pods) | `Unmeasured` (cluster pods) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted cluster + archive DB | Self-hosted cluster | Fail-closed local-first default |
| Extensibility | Templates, SDKs, artifacts | Resolvers, `CEL`, `StepAction` | Pure-Rust traits + `WASI` |

* **Operational TCO:** Excels for large Kubernetes ML/ETL batch DAGs; overkill for single-workstation coding workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML / data platform engineer:** Wants scalable Kubernetes DAGs, artifact passing, and visual step retry inside `ui/`.
* **Security engineer:** Wants auth-before-query enforcement (`GHSA-vfvw-mv76-fgrf`), bounded event broadcasters (`GHSA-4xv9-fx75-9f9h`), and blocked `configMapKeyRef` leaks.
* **Developer:** Wants fast offline `argo lint` validation inside Sharbh without cluster write credentials.
* **Switching costs:** High for teams with large `WorkflowTemplate` catalogs and archived DB pipelines; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Argo Workflows (`v4.1.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Pre-auth `-by-uid` archive query (`GHSA-vfvw-mv76-fgrf`) | Gate `argo-server` behind SSO; read-only default |
| **Tampering** | Forged `ownerReference` deletes cross-NS Workflow (`GHSA-9qjj-jp9w-25g9`) | Audit `ownerReference` fields in `srx-verify` |
| **Repudiation** | Ad-hoc workflow submits bypass GitOps | Log lint/submit approvals in `srxd` |
| **Information Disclosure** | `configMapKeyRef` read under Strict mode (`GHSA-f9x6-478v-8rxh`) | Flag `valueFrom.configMapKeyRef` in `srx-policy` |
| **Denial of Service** | Broadcaster leak (`GHSA-4xv9-fx75-9f9h`) + log crash (`GHSA-rx8h-w2m5-r49r`) | Require `v4.1.8+` and rate-limit APIs |
| **Elevation of Privilege** | Broad `ClusterWorkflowTemplate` submit rights | Scope RBAC per namespace; human-gate applies |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Event broadcaster memory leak (`GHSA-4xv9-fx75-9f9h`) | High | Medium | Controller / API OOM | Version + RSS alerts | Upgrade to `v4.1.8+`; restrict events |
| Pre-auth artifact archive read (`GHSA-vfvw-mv76-fgrf`) | High | Medium | Metadata / UID leak | API gateway auth logs | Upgrade to `v4.1.8+`; enforce auth proxy |
| Cross-NS delete via forged `ownerReference` | Medium | Low | Unrelated namespace Workflows | Manifest lint (`srx-verify`) | Track patch for `GHSA-9qjj-jp9w-25g9` |
| `configMapKeyRef` bypasses Strict mode | Medium | Low | Parameter ConfigMap read | Pre-apply CRD audit | Track patch for `GHSA-f9x6-478v-8rxh` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML, data-engineering, and Kubernetes platform teams running large DAG batch pipelines, CI jobs, and research workloads. |
| **Positioning & Messaging** | Markets the CNCF-graduated Kubernetes workflow engine (`argo-workflows.readthedocs.io`, `v4.1.8`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `argoproj/argo-workflows` (`17,172` stars), `argo` CLI releases, Helm charts, and Argo ecosystem adoption (`Argo CD`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial enterprise Argo distributions report `Undisclosed` revenue and ARR. |
| **Sales Motion & Adoption Loop** | Ecosystem pull alongside `Argo CD`: Kubernetes teams standardize on `argoproj` tools for GitOps plus batch orchestration. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated brand, `17,172`-star community, multi-language SDKs, and visual DAG `ui/`. |
| **Retention, Expansion & Risks** | Deep `WorkflowTemplate` and artifact-archive lock-in; December `2026` advisories demand prompt patching and auth proxies. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Argo Workflows strictly as external `Apache-2.0` Kubernetes workflow `Interop` without bundling cloud SDKs or `argo-server`.
* **Zero-lock-in land-and-expand path:** Run offline `argo lint` and `srx-verify` checks inside `srx-sandbox`, while executing local agent DAGs inside pure-Rust `srxd`.
* **Boundary messaging:** Mandate `v4.1.8+` (tracking patches for `GHSA-9qjj-jp9w-25g9` and `GHSA-f9x6-478v-8rxh`), flag `configMapKeyRef`/`ownerReference`, and require auth-first proxies (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Argo Workflows Effective Today

* Leads CNCF-graduated Kubernetes DAG orchestration (`17,172` stars, `Apache-2.0`, `v4.1.8`) with a rich web portal, artifact backends, and generated SDKs.

### 2. How Sharbh Outperforms or Uses It

* **Offline CRD security gate:** Audits `Workflow`, `CronWorkflow`, and `WorkflowTemplate` manifests inside `srx-sandbox` (`srx-verify`, `srx-policy`) before submission.
* **Fast pure-Rust local DAGs:** Runs local multi-agent orchestration inside `srxd` without Kubernetes pods or `argo-server`.
* **Auth-first invariant:** Never serves archive or metadata routes before authentication completes (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Querying backend archives or returning metadata before authentication completes (`GHSA-vfvw-mv76-fgrf`).
* Allowing forged `ownerReference` fields or `configMapKeyRef` escapes across namespaces.
* Bundling multi-cloud Go artifact SDKs inside the local ADE daemon.

---

## Primary Sources

* [argoproj/argo-workflows Repository (Apache-2.0)](https://github.com/argoproj/argo-workflows)
* [Argo Workflows Documentation](https://argo-workflows.readthedocs.io/)
* [Argo Workflows `v4.1.8` Release Notes](https://github.com/argoproj/argo-workflows/releases/tag/v4.1.8)
* [GHSA-4xv9-fx75-9f9h (Event Broadcaster Leak)](https://github.com/argoproj/argo-workflows/security/advisories/GHSA-4xv9-fx75-9f9h)
* [GHSA-vfvw-mv76-fgrf (Pre-Auth Artifact Archive Read)](https://github.com/argoproj/argo-workflows/security/advisories/GHSA-vfvw-mv76-fgrf)
* [GHSA-rx8h-w2m5-r49r (Log Options Server Crash)](https://github.com/argoproj/argo-workflows/security/advisories/GHSA-rx8h-w2m5-r49r)
* [GHSA-9qjj-jp9w-25g9 (Cron `ownerReference` Cross-NS Delete)](https://github.com/argoproj/argo-workflows/security/advisories/GHSA-9qjj-jp9w-25g9)
* [GHSA-f9x6-478v-8rxh (`configMapKeyRef` Strict-Mode Read)](https://github.com/argoproj/argo-workflows/security/advisories/GHSA-f9x6-478v-8rxh)

---

## Cross-References

* [Argo Workflows / Tekton Combined Dossier](../argo-workflows-tekton/README.md)
* [Tekton Pipelines Dossier](../tekton/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
