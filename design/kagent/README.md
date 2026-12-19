# kagent

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox, **Apache-2.0**
* **Language / Stack:** Go / Kubernetes CRDs
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kagent`**

---

## Core Concepts & Technical Mechanisms

`kagent` is a CNCF Sandbox (`Apache-2.0`) Kubernetes-native AgentOps framework written in Go that defines Custom Resource Definitions (CRDs) for deploying and managing agents, model configs, prompts, and MCP tool connections through GitOps controllers.

* **Declarative AgentOps CRDs:** Represents agent topologies, attached tool servers, and prompts as versioned YAML manifests reconciled inside Kubernetes clusters.
* **Enterprise GitOps fit:** Integrates cleanly with existing Argo CD / Flux cluster reconciliation workflows for teams running shared production agents.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **Go** controller + Kubernetes CRDs — external cluster plane reached exclusively via **`ade-cluster-bridge`** (`kube-rs`).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox).
* **Bidirectional drift hazard:** Allowing both `.ade/` + Git (local developer source of truth) and live cluster `kagent` CRDs to act as writable authorities creates split-brain state, unreviewed prompt drift, and divergent policy rules.
* **Wrong primary kernel for an ADE:** Kubernetes CRD reconcile loops are too slow and heavyweight for interactive laptop coding, sub-16 ms UI loops, and local CoW worktrees.
* **Verdict rationale:** One-way export target compiled from `.ade/` + Git (never bidirectional authority).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Standardizes Kubernetes CRD representations for teams operating long-running shared agents inside existing GitOps cluster pipelines.
* Connects natively into CNCF ecosystem observability, RBAC, and `kgateway` / `agentgateway` routing.

### How Sharbh Outperforms or Uses It
* **Strict one-way compilation (`.ade/` + Git -> `kagent` CRDs):** Inside `ade-cluster-bridge`, Sharbh compiles declarative agent definitions, pinned tool manifests, and policy metadata **one-way** from local `.ade/` + Git into read-only `kagent` CRDs. Live cluster edits never overwrite local repository truth.
* **Zero K8s tax on solo laptops:** Default `ade-daemon` carries zero `kagent` CRDs or Go controllers; developers iterate locally on SQLite/Git and export to `kagent` only when promoting agents to cluster GitOps.
* **Signed provenance & policy parity:** Preserves `Cedar` deny-wins metadata, pinned tool hashes, and `sigstore` attestations inside exported manifests so cluster execution mirrors verified local constraints.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No bidirectional CRD/local split-brain:** Git + `.ade/` remains the single canonical authoring source.
* **No Go/K8s control loop required for desktop agent loops:** Keeps interactive solo execution fast, local, and offline.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
