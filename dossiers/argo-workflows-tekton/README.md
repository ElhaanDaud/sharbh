# Argo Workflows / Tekton

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [argoproj/argo-workflows](https://github.com/argoproj/argo-workflows)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Graduated projects: `Argo Workflows` and `Tekton`)
* **Language / Stack:** Go Kubernetes controllers + CRDs (`Workflow`, `WorkflowTemplate`, `ClusterWorkflowTemplate`, `Task`, `Pipeline`, `TaskRun`, `PipelineRun`), S3/OCI artifact stores, `Argo Events`, `Tekton Chains`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Argo Workflows` / `Tekton`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj/argo-workflows` | SPDX `Apache-2.0` | release `v4.1.8` | stars `17,168` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`Argo Workflows` (`v4.1.8`) and `Tekton` are CNCF Graduated (`Apache-2.0`) Kubernetes-native pipeline engines written in Go using Custom Resource Definitions (`CRDs`). They orchestrate cluster-scale container DAGs suited to heavy overnight verification bursts outside laptop thermal and RAM limits.

* **General DAG engine (`Argo Workflows`):** Models multi-step pipelines, loops (`withItems`, `withParam`), conditionals, retries, recursion, and exit handlers inside unified `Workflow` specs.
* **Reusable `Argo` templates:** Shares definitions across clusters using `WorkflowTemplate` and `ClusterWorkflowTemplate` resources.
* **Rich visual `Argo` UI:** Ships an out-of-the-box web UI plotting live DAG graphs, pod logs, durations, and interactive step retries/resubmits.
* **Modular CI/CD blocks (`Tekton`):** Decomposes pipelines into decoupled, versioned `Task`, `Pipeline`, `TaskRun`, and `PipelineRun` CRDs consuming abstract `workspaces`.
* **`Tekton Hub` and Catalog:** Reuses community-maintained tasks (`git-clone`, `Buildah`/`Kaniko`, `Trivy`) across enterprise development teams.
* **Supply-chain signing (`Tekton Chains`):** Generates and signs `SLSA` provenance and `SBOM` attestations automatically via `cosign` / `SPIFFE` identities.
* **Event triggers (`Argo Events` / `Tekton Triggers`):** Launches workflows from webhooks, S3 events, Kafka streams, or cron schedules.
* **Native artifact passing:** Moves files and datasets across steps automatically via S3, GCS, or HTTP object storage without custom mount scripts.
* **Overnight `Tier 2` burst target:** Absorbs long-running `cargo-fuzz`, `bolero`, Digital Twin simulations, and formal proofs exceeding 16 GB laptop budgets.
* **Blind holdout isolation:** Places `srx-oracle` pods inside a dedicated Kubernetes namespace, `ServiceAccount`, and encrypted object-storage bucket isolated from author pods.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `argo` CLI (`Argo Workflows`) and `tkn` CLI (`Tekton`) plus standard `kubectl` CRD commands. |
| TUI | None | Structured CLI logs and status tables; visual graph views run in web UI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | Authored via YAML manifests; no native IDE runtime plugin. |
| Web | Full | Rich built-in `Argo Workflows` Web UI; `Tekton` offers optional Dashboard add-on. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Cluster deployment:** Installed via Helm charts or Kubernetes manifests deploying controllers, RBAC roles, artifact repository ConfigMaps, and optional UI/server pods.
* **Namespace separation:** Bursting Sharbh blind holdouts requires a dedicated `srx-oracle` namespace, `ServiceAccount`, and encrypted bucket with zero shared write permissions from author pods.
* **Artifact security:** S3/GCS/OCI credential secrets stay scoped tightly per workflow controller and bucket prefix.
* **Pairing note:** `Argo Workflows` favors dynamic data/ML/verification DAGs with rich UI, whereas `Tekton` favors standardized multi-team CI/CD with `Tekton Chains` `SLSA` signing.

---

## Architecture

```mermaid
flowchart LR
  Local["Sharbh Local Task DAG (srx-kernel.db)"] --> Cluster["srx-cluster (kube-rs, Lazy WorkflowRunner)"]
  Cluster --> Author["Argo / Tekton Author Pods (Tier 2 Fuzz / Proof)"]
  Cluster --> Oracle["Dedicated srx-oracle Namespace & Bucket"]
  Author --> Cache["S3 / OCI Artifact Store"]
  Oracle --> Env["VerificationEnvelope (Req-ID Summaries Only)"]
  Env --> Local
```

* Separating `srx-oracle` namespaces, `ServiceAccount`s, and artifact buckets keeps blind holdout suites unreachable even if an untrusted author build script is compromised.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `17,168` GitHub stars, release `v4.1.8`, pushed `2026-12-20`, license `Apache-2.0` (`argoproj/argo-workflows`).
* **Interactive latency penalty:** Pod scheduling, image pulls, and object-store staging take seconds to minutes—far too slow for `Tier 0 (<200 ms)` or `Tier 1 (sec)` local coding-turn checks.
* **Benchmark note:** Sharbh contains no measured cluster-burst throughput comparison between `Argo Workflows` `v4.1.8` and `Tekton`.

---

## Architectural Trade-offs, Security & User Pain Points

* **High interactive latency:** Kubernetes pod startup and artifact uploads stall tight inner-loop edit-test feedback compared to local `srx-verify`.
* **Namespace co-location hazard:** Running author agents and blind holdout tests under shared RBAC or buckets lets compromised build scripts exfiltrate oracle tests.
* **YAML verbosity and ops cost:** Operating Kubernetes clusters, CRDs, Helm upgrades, and S3 credentials adds substantial maintenance overhead for small teams.
* **Unbounded cloud spend risk:** Parallel DAG fan-outs (`withItems`) can rack up large compute bills without `idempotency_key` dedup and circuit-breaker limits.
* **Go/K8s external runtime:** Completely inappropriate inside solo laptop desktop installs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested CNCF Graduated `Apache-2.0` DAG and CI/CD engines scaling to thousands of isolated overnight verification and build steps.
* Native compatibility with `cosign`, `Tekton Chains`, `SLSA`, `SPIFFE`, and cloud object stores.
* `Argo Workflows` Web UI excels for debugging failed multi-step verification graphs.

### How Sharbh Outperforms or Uses It
* **Unified `WorkflowRunner` trait with zero local K8s tax:** Runs `Tier 0 (<200 ms)` and `Tier 1 (sec)` checks locally inside `srx-verify` with content-addressed caching keyed by `(ast_hash, spec_hash, solver_version, flags)`. Only heavy `Tier 2` bursts compile out via lazily spawned `srx-cluster`.
* **Strict `srx-oracle` isolation:** Runs blind holdouts inside a dedicated namespace, `ServiceAccount`, and encrypted bucket returning only `VerificationEnvelope` requirement-ID summaries and fault classes.
* **Cost and breaker parity:** Enforces `idempotency_key` deduplication and circuit-breaker budgets across cluster fan-outs to cap runaway cloud spend.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Kubernetes DAG engine required on solo developer laptops.
* No shared-namespace execution combining untrusted author code with blind holdout oracle tests.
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
