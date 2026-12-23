# Tekton Pipelines

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [tektoncd/pipeline](https://github.com/tektoncd/pipeline) *(`tekton.dev`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`) cloud-native Kubernetes CI/CD pipeline engine (`cmd/`, `config/`, `internal/`, `optional_config/`, `pkg/`, `skills/`, `tekton/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Tekton Pipelines** (`tektoncd/pipeline`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tektoncd/pipeline` | SPDX `Apache-2.0` | release `v1.19.0` | stars `9,133` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Kubernetes CRDs managed via `kubectl` and companion `tkn` CLI (separate repo). |
| **TUI** | None | Streaming pod logs and CRD status via external tools. |
| **Desktop GUI** | None | Headless Kubernetes controller. |
| **IDE** | Partial | External YAML/CRD editor plugins; no bundled IDE. |
| **Web** | Partial | Companion Tekton Dashboard lives in a separate repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Standalone graduation:** Split out cleanly from the combined [Argo Workflows / Tekton](../argo-workflows-tekton/README.md) cluster dossier.
* **Sigstore Rekor attestations (`v1.19.0`):** Every release publishes a Rekor UUID (`108e9186e8c5677a4bc94b057c6b11db44e9f9a2e3781c053ccf47bd906fb066fe757804c61909be` for `v1.19.0`) to match container image digests inside `release.yaml`.
* **Agent config directories in repo:** Upstream tracks `.agents/`, `.claude/`, `.codex/`, `.cursor/`, and `skills/` directories alongside Go code.
* **No embedded CI controller:** Sharbh keeps Tekton strictly external Kubernetes `Interop` and runs local builds cleanly inside `srx-sandbox`.

---

## Core Concepts and Technical Mechanisms

* **Declarative CI/CD CRDs (`pkg/`, `config/`):** Models reusable build graphs using `Task`, `Pipeline`, `TaskRun`, `PipelineRun`, and `StepAction` resources inside Kubernetes.
* **CEL expression evaluation (`go.mod`):** Embeds `cel.dev/cel-go` (`v0.33.5`) for conditional `when` guards and safe parameter expressions.
* **CloudEvents emission (`go.mod`):** Integrates `github.com/cloudevents/sdk-go/v2` (`v2.16.2`) for event-driven pipeline lifecycle triggers.
* **Remote task/pipeline resolvers:** Fetches external definitions via Git, HTTP, OCI bundle, and cluster resolvers before execution.
* **Rekor release provenance (`v1.19.0`):** Pairs `release.yaml` manifests (`infra.tekton.dev`) with verifiable Rekor attestation subjects (`@sha256:`).
* **Git resolver RCE fix (`CVE-2026-40938`):** `GHSA-94jr-7pqp-xhcq` (`2026-04-21`, High) documents unsanitized `revision` parameters enabling `git` argument injection leading to RCE.
* **Git resolver token leak (`CVE-2026-40161`):** `GHSA-wjxp-xrpv-xpff` (`2026-04-21`, High) documents Git resolver API mode leaking a system-configured API token to a user-controlled `serverURL`.
* **`VolumeMount` path bypass (`CVE-2026-40923`):** `GHSA-rx35-6rhx-7858` (`2026-04-21`, Medium) reports missing `filepath.Clean` in the `/tekton/` path restriction check.
* **HTTP resolver DoS and panic (`CVE-2026-40924`, `CVE-2026-33022`):** `GHSA-m2cx-gpqf-qf74` (`2026-04-21`) reports unbounded HTTP body reads, and `GHSA-cv4x-93xx-wgfj` (`2026-03-16`) reports controller panics from long resolver names.
* **Why Sharbh uses it as Interop:** Sharbh validates Tekton CRDs, Rekor attestations, and resolver parameters offline inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), keeping local CI automation pure Rust (`cargo xtask`).

```mermaid
flowchart LR
    Pipe["Pipeline / TaskRun YAML + Resolvers"] --> Audit["Sharbh srx-verify + srx-policy (Offline Audit)"]
    Audit -.->|"Pin Digests + Verify Rekor UUID"| Tek["Tekton Pipelines v1.19.0 (Apache-2.0)"]
    Tek --> Pods["Kubernetes TaskRun Pods"]
```

---

## Release Notes and Feature Evolution

* **`v1.19.0` `"Munchkin Metal Sonic"` (`2026-11-30`, `9,133` stars, `1,991` forks, `Apache-2.0`):** Latest feature release with published `release.yaml` and Sigstore Rekor attestation UUID (`108e9186e8c5677a4bc94b057c6b11db44e9f9a2e3781c053ccf47bd906fb066fe757804c61909be`).
* **Maintenance releases (`2026-12-14`):** Shipped parallel patches `v1.18.1`, `v1.15.7`, and `v1.12.5` across active supported branches.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/tektoncd/pipeline`, `go 1.27.3`, `cel-go v0.33.5`, `go-jose/v4 v4.1.9`, `cloudevents/sdk-go/v2 v2.16.2`, `code.gitea.io/sdk/gitea v0.22.1`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.tekton/`, `cmd/`, `config/`, `docs/`, `examples/`, `hack/`, `internal/`, `optional_config/`, `pkg/`, `skills/`, `tekton/`, `test/`, `vendor/`.
* **Configuration surface:** Feature-flag ConfigMaps, resolver enablement flags, default ServiceAccounts, and verification policies.
* **Keybindings:** None (Kubernetes CRD workflow).

---

## Developer Workflow Analysis

1. **Author and lint CRDs locally:** Review `Pipeline`, `Task`, and `StepAction` manifests inside `srx-sandbox` before cluster apply.
2. **Pin remote bundles by digest:** Require `@sha256:` image and bundle pins and verify release Rekor UUIDs via `srx-verify`.
3. **Restrict Git and HTTP resolvers:** Audit `serverURL`, `revision`, and resolver name lengths (`CVE-2026-40938`, `CVE-2026-40161`, `CVE-2026-40924`).
4. **Keep local builds native:** Execute local workspace tests with `cargo xtask` rather than spinning up Kubernetes CI pods for single-repo edits.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,133` stars and `1,991` forks on `tektoncd/pipeline` (`Apache-2.0`), release `v1.19.0`.
* **Pod scheduling overhead and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-94jr-7pqp-xhcq` / `CVE-2026-40938` (High, `2026-04-21`):** Git resolver unsanitized `revision` parameter enables `git` argument injection leading to RCE.
* **`GHSA-wjxp-xrpv-xpff` / `CVE-2026-40161` (High, `2026-04-21`):** Git resolver API mode leaks system API token to a user-controlled `serverURL`.
* **`GHSA-rx35-6rhx-7858` / `CVE-2026-40923` (Medium, `2026-04-21`):** `VolumeMount` path restriction bypass via missing `filepath.Clean` in `/tekton/` check.
* **`GHSA-m2cx-gpqf-qf74` / `CVE-2026-40924` (Medium, `2026-04-21`):** HTTP resolver unbounded response body read enables memory-exhaustion DoS.
* **`GHSA-cv4x-93xx-wgfj` / `CVE-2026-33022` (Medium, `2026-03-16`):** Controller panic via long resolver name in `TaskRun`/`PipelineRun`.
* **User pain points:** Verbose Kubernetes YAML boilerplate; debugging ephemeral pod workspaces and sidecars; securing remote resolver parameters across shared clusters.

---

## Architectural Trade-offs and Limitations

* **Kubernetes-native CI vs. local build speed:** Tekton gives strong cluster isolation, CRDs, and Rekor provenance, but pod startup latency and YAML verbosity make it heavy compared to local `cargo xtask` or `BuildKit` loops.
* **Resolver extensibility vs. SSRF/injection surface:** Fetching remote definitions via Git/HTTP introduces argument-injection (`CVE-2026-40938`), token-leak (`CVE-2026-40161`), and body-DoS (`CVE-2026-40924`) vectors.
* **External scope:** Sharbh treats Tekton strictly as external `Apache-2.0` CI/CD `Interop` and embeds zero controller code.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature CDF/CNCF-aligned Kubernetes CI/CD standard (`9,133` stars, `1,991` forks, `Apache-2.0`). | Heavy YAML authoring burden and remote resolver attack surface (`CVE-2026-40938`, `CVE-2026-40161`). |
| Built-in Sigstore Rekor release attestations (`v1.19.0`), `cel-go`, and multi-branch LTS maintenance (`v1.18.1`, `v1.15.7`, `v1.12.5`). | Pod-per-step scheduling adds latency and cluster operational complexity. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs naturally with `srx-verify` attestation checks for regulated supply-chain pipelines. | SaaS CI (`GitHub Actions`) and programmable engines (`Dagger`) reduce YAML fatigue for smaller teams. |
| Sharbh offline CRD policy checks block unsafe resolver inputs before cluster execution. | Repeated resolver advisories push teams toward stricter digest-pinned OCI bundles only. |

* **Strategic takeaway:** Keep Tekton strictly external `Apache-2.0` CI/CD `Interop`, verify Rekor attestations, and audit remote resolver fields in `srx-policy`.

---

## Competitive Positioning and TCO

| Dimension | Tekton Pipelines (`v1.19.0`) | Argo Workflows (`Apache-2.0`) | Sharbh Local Gate (`cargo xtask`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.27.3`) K8s controller | Go (`1.27.5`) K8s controller | Pure Rust (`Edition 2024`) |
| Pricing / cost | `$0` OSS + cluster compute | `$0` OSS + cluster compute | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pods) | `Unmeasured` (cluster pods) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Self-hosted cluster + mirrors | Self-hosted cluster | Fail-closed local-first default |
| Extensibility | Resolvers, `CEL`, `StepAction` | Templates, artifacts, SDKs | Pure-Rust xtask + `WASI` |

* **Operational TCO:** Strong for Kubernetes-standardized enterprises (such as OpenShift Pipelines); excessive overhead for local developer CI checks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / CI engineer:** Wants Kubernetes-native CI/CD CRDs with Sigstore Rekor release provenance (`v1.19.0`) and multi-branch patches.
* **Security engineer:** Wants blocked Git `revision` injection (`CVE-2026-40938`), zero system-token leaks to arbitrary `serverURL` (`CVE-2026-40161`), and clean `/tekton/` mount checks.
* **Developer:** Wants offline YAML checks and Rekor verification without hand-running `rekor-cli` + `jq` pipelines.
* **Switching costs:** High for orgs with large shared `Task`/`Pipeline` catalogs and OpenShift Pipelines; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Tekton Pipelines (`v1.19.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unverified remote `release.yaml` images | Verify Rekor UUID and `@sha256:` digests in `srx-verify` |
| **Tampering** | Git `revision` argument injection (`CVE-2026-40938`) | Lint and constrain resolver params in `srx-policy` |
| **Repudiation** | Unsigned pipeline outputs or ad-hoc runs | Require Rekor/attestation receipts |
| **Information Disclosure** | System token sent to user `serverURL` (`CVE-2026-40161`) | Flag untrusted `serverURL` overrides before apply |
| **Denial of Service** | Unbounded HTTP resolver read (`CVE-2026-40924`) + long-name panic (`CVE-2026-33022`) | Enforce size limits; require patched releases |
| **Elevation of Privilege** | `/tekton/` `VolumeMount` bypass (`CVE-2026-40923`) | Audit mount paths offline in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Git resolver RCE (`CVE-2026-40938`) | Critical | Medium | Resolver controller host | Version + param audit | Upgrade past patch; allowlist revisions |
| System API token leak (`CVE-2026-40161`) | High | Medium | External Git org secrets | `serverURL` policy rule | Rotate token; restrict `serverURL` |
| `/tekton/` mount traversal (`CVE-2026-40923`) | High | Low | Step credential overwrite | Manifest path lint | Upgrade; enforce canonical paths |
| HTTP resolver memory DoS (`CVE-2026-40924`) | Medium | Low | Resolver outage | Memory alerts | Upgrade; restrict HTTP origins |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes platform teams and OpenShift Pipelines customers standardizing on declarative, attested CI/CD inside clusters. |
| **Positioning & Messaging** | Markets cloud-native Kubernetes CI/CD resources (`tekton.dev`, `v1.19.0`) with Sigstore Rekor release attestations under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `tektoncd/pipeline` (`9,133` stars), `infra.tekton.dev` manifests, OperatorHub, and Red Hat OpenShift Pipelines. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial distributions report `Undisclosed` standalone ARR. |
| **Sales Motion & Adoption Loop** | Enterprise platform standardization pull: teams running OpenShift or regulated K8s adopt Tekton for in-cluster build compliance. |
| **Ecosystem, Partnerships & Moats** | CD Foundation stewardship, `9,133`-star base, Sigstore Rekor integration, and multi-branch LTS patches. |
| **Retention, Expansion & Risks** | Deep `Task`/`Pipeline` reuse holds enterprise teams; SaaS CI (`GitHub Actions`) and programmable CI (`Dagger`) limit new SMB uptake. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Tekton strictly as external `Apache-2.0` CI/CD `Interop` with zero controller code in Sharbh.
* **Zero-lock-in land-and-expand path:** Run local builds via pure-Rust `cargo xtask` while validating Tekton CRDs and Rekor attestations inside `srx-sandbox`.
* **Boundary messaging:** Require digest-pinned images, reject untrusted `serverURL` and unsanitized `revision` resolver inputs, and verify Rekor UUIDs (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Tekton Pipelines Effective Today

* Standardizes Kubernetes-native CI/CD CRDs (`9,133` stars, `Apache-2.0`, `v1.19.0`) with published Sigstore Rekor attestations and active LTS maintenance branches.

### 2. How Sharbh Outperforms or Uses It

* **Offline CRD and provenance checks:** Audits `TaskRun`/`PipelineRun` resolver params and Rekor digests inside `srx-sandbox` (`srx-verify`, `srx-policy`).
* **Resolver guardrail enforcement:** Flags Git `revision`, untrusted `serverURL`, long resolver names, and `/tekton/` mount paths before apply.
* **Zero controller overhead locally:** Runs local automation in pure-Rust `cargo xtask` inside `srxd` (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Forwarding system API tokens to user-supplied remote URLs (`CVE-2026-40161`).
* Accepting unsanitized Git revisions or unbounded HTTP resolver responses.
* Requiring Kubernetes pods for routine local developer builds.

---

## Primary Sources

* [tektoncd/pipeline Repository (Apache-2.0)](https://github.com/tektoncd/pipeline)
* [Tekton Official Website](https://tekton.dev)
* [Tekton Pipelines `v1.19.0` Release Notes](https://github.com/tektoncd/pipeline/releases/tag/v1.19.0)
* [GHSA-94jr-7pqp-xhcq / CVE-2026-40938 (Git Resolver RCE)](https://github.com/tektoncd/pipeline/security/advisories/GHSA-94jr-7pqp-xhcq)
* [GHSA-wjxp-xrpv-xpff / CVE-2026-40161 (Git Resolver Token Leak)](https://github.com/tektoncd/pipeline/security/advisories/GHSA-wjxp-xrpv-xpff)
* [GHSA-rx35-6rhx-7858 / CVE-2026-40923 (`VolumeMount` Bypass)](https://github.com/tektoncd/pipeline/security/advisories/GHSA-rx35-6rhx-7858)
* [GHSA-m2cx-gpqf-qf74 / CVE-2026-40924 (HTTP Resolver DoS)](https://github.com/tektoncd/pipeline/security/advisories/GHSA-m2cx-gpqf-qf74)
* [GHSA-cv4x-93xx-wgfj / CVE-2026-33022 (Long Resolver Panic)](https://github.com/tektoncd/pipeline/security/advisories/GHSA-cv4x-93xx-wgfj)

---

## Cross-References

* [Argo Workflows / Tekton Combined Dossier](../argo-workflows-tekton/README.md)
* [Argo Workflows Dossier](../argo-workflows/README.md)
* [BuildKit Dossier](../buildkit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
