# Argo Workflows / Tekton

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [argoproj/argo-workflows](https://github.com/argoproj/argo-workflows)
* **Access & License:** CNCF Graduated, **Apache-2.0**
* **Language / Stack:** Go / Kubernetes CRDs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Argo Workflows` / `Tekton`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj/argo-workflows` | SPDX `Apache-2.0` | release `v4.1.8` | stars `17,168` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

**Argo Workflows** and **Tekton** are CNCF Graduated (`Apache-2.0`) Kubernetes-native DAG and CI/CD pipeline engines written in Go using Custom Resource Definitions (CRDs):

* **Cluster-scale DAG execution:** Orchestrates parallel, fan-out container steps with retries, artifact passing (S3/OCI/object storage), resource limits, and audit logs across worker nodes.
* **Overnight verification bursts:** Ideal for running compute-heavy **`Tier 2` (min+)** Software Factory suites, Digital Twin simulations, long fuzzing runs (`cargo-fuzz`/`bolero`), and formal proofs that exceed a 16 GB laptop's overnight thermal/RAM budget.
* **Blind holdout isolation:** When bursting blind oracle verification suites, Argo/Tekton pods run inside a **dedicated `srx-oracle` Kubernetes namespace, ServiceAccount, and object-storage bucket**, physically separated from `srx-verify` author pods.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **Go controllers + Kubernetes CRDs**, accessed exclusively via the lazily spawned **`srx-cluster`** binary implementing the **`WorkflowRunner`** trait.
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Graduated).
* **Interactive latency penalty:** Pod scheduling, image pulls, and object-store staging take seconds to minutes — unsuitable for local `Tier 0 (<200 ms)` or `Tier 1 (sec)` feedback loops inside an active coding turn.
* **Holdout leakage risk if sharing namespaces:** Co-locating author agents and oracle tests in the same K8s namespace, RBAC role, or artifact bucket lets compromised build scripts exfiltrate blind holdout suites.
* **Verdict rationale:** Optional `WorkflowRunner` burst targets via `srx-cluster` (dedicated `srx-oracle` namespace/bucket).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, horizontally scalable open-source DAG engines capable of executing thousands of isolated overnight verification, fuzzing, and build steps across cluster hardware.
* Native integration with CNCF artifact stores, `cosign` / Tekton Chains attestations, and `SPIFFE` pod identities.

### How Sharbh Outperforms or Uses It
* **Unified `WorkflowRunner` trait with zero local K8s tax:** Sharbh runs `Tier 0 (<200 ms)` and `Tier 1 (sec)` checks locally inside `srx-verify` with content-addressed caching keyed by `(ast_hash, spec_hash, solver_version, flags)`. Only heavy `Tier 2` bursts compile out to Argo Workflows or Tekton through `srx-cluster`.
* **Enforced `srx-oracle` namespace & bucket separation:** Bursting blind holdout suites places `srx-oracle` jobs in a dedicated namespace, ServiceAccount, and encrypted bucket returning only `VerificationEnvelope` requirement-ID summaries and fault classes — preserving `AuthorView` / `AuditorView` isolation at cluster scale.
* **Cost & breaker parity:** Applies `idempotency_key` deduplication and the same circuit-breaker budgets so overnight cluster fan-outs cannot spin up unbounded cloud spend.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No Kubernetes DAG engine required for solo laptops:** Local Task DAG IR in `srx-kernel.db` handles everyday development offline.
* **No shared-namespace holdout execution:** Refuses to run untrusted author code and blind oracle tests under the same RBAC ServiceAccount or artifact bucket.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 18.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
