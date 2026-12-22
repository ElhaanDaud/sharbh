# Argo Workflows / Tekton

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [argoproj/argo-workflows](https://github.com/argoproj/argo-workflows)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Graduated projects: `Argo Workflows` and `Tekton`)
* **Language / Stack:** Go Kubernetes controllers + CRDs (`Workflow`, `WorkflowTemplate`, `ClusterWorkflowTemplate`, `Task`, `Pipeline`, `TaskRun`, `PipelineRun`), S3/OCI artifact stores, `Argo Events`, `Tekton Chains`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Argo Workflows` / `Tekton`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj/argo-workflows` | SPDX `Apache-2.0` | release `v4.1.8` | stars `17,170` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `argo` (`Argo Workflows`), `tkn` (`Tekton`), and `kubectl` CRD commands. |
| **TUI** | None | Structured CLI logs and status tables; visual DAGs live in web UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Authored as `YAML` manifests; no native IDE runtime plugin. |
| **Web** | Full | Rich built-in `Argo Workflows` Web UI; `Tekton` offers optional Dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cluster install:** Deployed via `Helm` or K8s manifests with controllers, `RBAC`, artifact ConfigMaps, and optional UI pods.
* **Namespace isolation:** Blind holdouts require a separate `srx-oracle` namespace, `ServiceAccount`, and encrypted bucket with zero author write access.
* **Artifact security:** `S3`/`GCS`/`OCI` creds stay scoped narrowly per controller and bucket prefix.
* **Pairing note:** `Argo Workflows` excels at dynamic DAGs + UI; `Tekton` excels at standardized CI/CD with `Tekton Chains` `SLSA` signing.

---

## Core Concepts and Technical Mechanisms

`Argo Workflows` (`v4.1.8`, `17,168` stars) and `Tekton` are CNCF Graduated (`Apache-2.0`) `Go` Kubernetes CRD pipeline engines built for heavy overnight `Tier 2` container bursts beyond laptop RAM and thermal limits.

* **General DAG engine (`Argo`):** Models multi-step pipelines, `withItems`/`withParam` loops, conditionals, retries, and exit handlers inside `Workflow` CRDs.
* **Reusable templates:** Shares cluster pipelines through `WorkflowTemplate` and `ClusterWorkflowTemplate` specs.
* **Visual `Argo` Web UI:** Plots live DAG graphs, pod logs, durations, and interactive step retries.
* **Modular `Tekton` blocks:** Splits CI/CD into versioned `Task`, `Pipeline`, `TaskRun`, and `PipelineRun` CRDs on abstract `workspaces`.
* **`Tekton Hub` catalog:** Reuses shared tasks (`git-clone`, `Buildah`/`Kaniko`, `Trivy`) across enterprise teams.
* **Supply-chain signing (`Tekton Chains`):** Emits signed `SLSA` provenance and `SBOM` attestations via `cosign`/`SPIFFE`.
* **Event triggers:** Fires pipelines from webhooks, `S3` events, `Kafka`, or cron via `Argo Events` / `Tekton Triggers`.
* **Native artifact passing:** Stages files across steps automatically on `S3`, `GCS`, or `OCI` stores.
* **Overnight `Tier 2` burst:** Runs long `cargo-fuzz`, `bolero`, Digital Twin sims, and formal proofs exceeding `16 GB` laptops.
* **Blind holdout isolation:** Places `srx-oracle` pods in a separate K8s namespace, `ServiceAccount`, and encrypted bucket.

```mermaid
flowchart LR
  Local["Sharbh Local Task DAG (srx-kernel.db)"] --> Cluster["srx-cluster (kube-rs, Lazy WorkflowRunner)"]
  Cluster --> Author["Argo / Tekton Author Pods (Tier 2 Fuzz / Proof)"]
  Cluster --> Oracle["Dedicated srx-oracle Namespace & Bucket"]
  Author --> Cache["S3 / OCI Artifact Store"]
  Oracle --> Env["VerificationEnvelope (Req-ID Summaries Only)"]
  Env --> Local
```

---

## Release Notes and Feature Evolution

* **CNCF Graduated pipeline maturity:** Standardized `Workflow`/`Pipeline` CRDs, `Tekton Chains` `SLSA` signing, and `S3`/`OCI` artifact passing under `Apache-2.0`.
* **`v4.1.8` (`17,168` stars, pushed `2026-12-20`):** Active `argoproj/argo-workflows` release with rich DAG UI and `Argo Events`.
* **Sharbh intake status (verified `2026-12-20`):** Optional lazy `srx-cluster` **`WorkflowRunner` `Interop`** for `Tier 2` overnight bursts only.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / CRD | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Workflow` / `PipelineRun` | K8s CRD | Container DAG execution unit | Emitted by `srx-cluster` |
| `srx-oracle` namespace | Isolation | Separate `ServiceAccount` + bucket | Blocks holdout exfil |
| `idempotency_key` | Dedup | Prevents duplicate burst spend | Enforced pre-submit |
| `Tekton Chains` | Supply chain | Signs `SLSA` + `SBOM` attestations | Optional CI parity |
| Cache key tuple | Local/cluster | `(ast, spec, solver, flags)` | Skips repeat `Tier 2` runs |

---

## Developer Workflow Analysis

1. **Run fast lanes locally:** `Tier 0 (<200 ms)` and `Tier 1 (sec)` stay inside local `srx-verify` with zero K8s.
2. **Dispatch heavy `Tier 2`:** `srx-cluster` submits long fuzz/proof DAGs to `Argo`/`Tekton` only when requested.
3. **Isolate `srx-oracle`:** Blind holdouts execute inside a separate namespace, `ServiceAccount`, and encrypted bucket.
4. **Cap fan-out spend:** `idempotency_key` dedup and circuit breakers guard `withItems` bursts.
5. **Return compact summaries:** Cluster sends back only `VerificationEnvelope` requirement-ID verdicts and fault classes.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `17,168` GitHub stars, release `v4.1.8`, pushed `2026-12-20`, license `Apache-2.0` (`argoproj/argo-workflows`).
* **Interactive latency penalty:** Pod scheduling, image pulls, and object staging take seconds to minutes—too slow for `Tier 0`/`Tier 1` local loops.
* **Benchmark note:** Sharbh holds no measured burst-throughput comparison between `Argo Workflows v4.1.8` and `Tekton` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **High interactive latency:** Pod startup and uploads stall inner-loop coding versus local `srx-verify`.
* **Co-location hazard:** Sharing `RBAC` or buckets between author pods and `srx-oracle` leaks blind holdout tests.
* **`YAML` and ops overhead:** Managing K8s, CRDs, `Helm`, and `S3` creds burdens small teams.
* **Unbounded cloud spend:** Parallel `withItems` fan-outs spike bills without `idempotency_key` dedup and breakers.
* **`Go`/K8s weight:** Unfit for solo laptop desktop installs.
* **CVEs and advisories:** Composite entry; no single composite NVD CVE applies as of `2026-12-20`. Track `Argo` and `Tekton` advisories individually.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Graduated `Apache-2.0` (`17,168` stars, `v4.1.8`); `Tekton Chains` `SLSA`; `Argo` visual DAG UI; `S3`/`OCI` artifacts. |
| **Weaknesses** | Slow pod startup for inner loops; `YAML`/K8s ops burden; co-location oracle risk; fan-out spend risk. |
| **Opportunities** | Offload heavy overnight `cargo-fuzz`, `bolero`, and formal proofs lazily through `srx-cluster` (`FF-CLU-003`). |
| **Threats** | Compromised author pods reading blind `srx-oracle` holdouts and unbudgeted `withItems` fan-out bills. |

### Strategic Takeaways

* **SO:** Compile heavy `Tier 2` bursts out to `Argo`/`Tekton` through lazily spawned `srx-cluster` (`FF-CLU-003`).
* **WO:** Keep `Tier 0 (<200 ms)` and `Tier 1 (sec)` local in `srx-verify` with content-addressed caching (`ADR-0001`, `ADR-0002`).
* **ST:** Isolate `srx-oracle` in a dedicated namespace, `ServiceAccount`, and encrypted bucket (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never require Kubernetes on laptops or launch unbudgeted cluster fan-outs (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Argo` / `Tekton` (`Apache-2.0` `Interop`) | SaaS CI Runners | `Sharbh srx-verify` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (own K8s infra) | Per-minute cloud billing | `MIT` core (`$0` local) | Zero forced SaaS |
| **Idle Footprint** | K8s controllers + CRDs | Zero local RAM | In-process local checks | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Self-host LAN cluster ok | Blocked (cloud SaaS) | Full `AirgapLocal` default | Local-first |
| **Oracle Isolation** | Separate K8s namespace/bucket | Shared runner risk | Dedicated `srx-oracle` | Zero holdout leak |
| **Sharbh Status** | Lazy `Tier 2` `Interop` | Optional external CI | Built-in `Tier 0`/`1` | Budget-capped |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Verification SRE** | Run overnight fuzz/proof DAGs. | Laptops hit RAM/heat caps. | Low; standard K8s CRDs. | Lazy `srx-cluster`. |
| **Security Architect** | Shield blind holdout suites. | Shared CI leaks oracle tests. | Low; separate namespace. | `VerificationEnvelope`. |
| **Solo Developer** | Keep `<200 ms` local loops. | K8s startup kills velocity. | Zero; local `srx-verify`. | Content-hash cache. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged pod writes oracle verdict. | Dedicated `ServiceAccount`. | Verify signed `VerificationEnvelope`. |
| **Tampering** | Author pod edits artifact bucket. | Separate encrypted bucket. | Enforce write-only author prefix. |
| **Repudiation** | Disputed overnight burst result. | `Tekton Chains` / `SLSA`. | Log digest + `idempotency_key`. |
| **Information Disclosure** | Author reads blind oracle tests. | Namespace + bucket wall. | Return Req-ID summaries only. |
| **Denial of Service** | `withItems` fan-out drains budget. | Circuit-breaker + dedup. | Hard max-parallel cap per DAG. |
| **Elevation of Privilege** | Broad controller `RBAC` misused. | Scoped namespace roles. | Deny cluster-admin on runners. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Holdout test leaked to author** | Critical | Low | Invalid oracle integrity | `RBAC`/bucket audit | Move oracle to isolated namespace. |
| **Runaway `withItems` fan-out bill** | High | Medium | Surprise cloud spend | Breaker / dedup alert | Trip budget cap and cancel DAG. |
| **Inner-loop routed to K8s** | Medium | Medium | Slow coding turns | Latency check | Keep `Tier 0`/`1` local only. |
| **Stale `Helm`/CRD version skew** | Medium | Medium | Controller reconcile fail | CI `kind` smoke test | Pin controller chart versions. |
| **Missing `S3` creds in cluster** | Low | Medium | Failed artifact stage | Controller error log | Scope secret per workflow role. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform SREs, Kubernetes infrastructure teams, and security architects who orchestrate large-scale container DAGs, `SLSA` builds, and overnight cluster workloads. |
| **Positioning & Messaging** | Markets CNCF Graduated, Kubernetes-native workflow (`Argo`) and CI/CD (`Tekton`) CRDs with visual DAG debugging and `Tekton Chains` `SLSA` provenance. |
| **Distribution & Acquisition Channels** | Spreads via CNCF ecosystem credibility, `Helm` charts, `Tekton Hub` task catalogs, `argo`/`tkn` CLIs, and GitHub (`argoproj/argo-workflows`, `17,170` stars, `v4.1.8`). |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source infrastructure projects; adopters fund Kubernetes cluster compute, `S3`/`GCS`/`OCI` storage, and ops engineering. |
| **Sales Motion & Adoption Loop** | Platform-team rollout: deploy `Helm` controllers on K8s, author `WorkflowTemplate` or `PipelineRun` CRDs, wire `Argo Events`, and standardize CI across squads. |
| **Ecosystem, Partnerships & Moats** | Deep CNCF integration (`cosign`, `SPIFFE`, `Tekton Chains`, `Buildah`, `Kaniko`, `Trivy`, `Kafka`, `S3`) backed by broad enterprise cloud vendor support. |
| **Retention, Expansion & Risks** | Multi-second pod scheduling ruins inner-loop coding speed, K8s/YAML ops tax blocks solo devs, shared namespaces risk holdout leaks, and `withItems` bursts spike bills. |

### Sharbh Counter-GTM Playbook

* Integrate `Argo Workflows` and `Tekton` strictly as an optional, lazy `Tier 2` overnight `WorkflowRunner` `Interop` target through `srx-cluster` (`kube-rs`, `FF-CLU-003`).
* Keep `Tier 0 (<200 ms)` and `Tier 1 (sec)` checks local in `srx-verify`, and route heavy proofs to isolated `srx-oracle` namespaces (`ADR-0001`–`ADR-0008`).
* Developers never need local Kubernetes to code in Sharbh, and optional cluster fan-outs stay guarded by `idempotency_key` circuit breakers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Battle-tested CNCF Graduated `Apache-2.0` DAG and CI/CD engines scaling to thousands of isolated overnight steps.
* Native `cosign`, `Tekton Chains`, `SLSA`, `SPIFFE`, and cloud object-store support.
* `Argo Workflows` Web UI simplifies debugging failed multi-step verification graphs.

### How Sharbh Outperforms or Uses It

* **Unified `WorkflowRunner` trait with zero local K8s tax:** Runs `Tier 0 (<200 ms)` and `Tier 1 (sec)` locally in `srx-verify` cached by `(ast_hash, spec_hash, solver_version, flags)`; bursts only heavy `Tier 2` via lazy `srx-cluster` (`ADR-0001`, `ADR-0002`, `FF-CLU-003`).
* **Strict `srx-oracle` isolation:** Runs blind holdouts in a separate namespace, `ServiceAccount`, and encrypted bucket returning only `VerificationEnvelope` Req-ID summaries and fault classes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Cost and breaker parity:** Enforces `idempotency_key` dedup and circuit-breaker budgets across cluster fan-outs (`ADR-0003`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Kubernetes DAG engine required on solo developer laptops.
* No shared-namespace runs mixing untrusted author code with blind holdout oracle tests.
* No unbudgeted cluster fan-outs bypassing Sharbh's local circuit breakers.

---

## Primary Sources

* [argoproj/argo-workflows GitHub repository](https://github.com/argoproj/argo-workflows)
* [Argo Workflows official documentation](https://argo-workflows.readthedocs.io/)
* [Tekton official site](https://tekton.dev/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 18.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
