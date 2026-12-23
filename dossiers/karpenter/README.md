# Karpenter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/karpenter](https://github.com/kubernetes-sigs/karpenter)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.12`) Kubernetes node autoscaler core (`designs/`, `dra-kwok-driver/`, `hack/`, `kwok/`, `pkg/`, `test/`, `.openvex/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Karpenter** (`kubernetes-sigs/karpenter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/karpenter` | SPDX `Apache-2.0` | release `v1.15.3` | stars `2,328` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Controlled via Kubernetes CRDs (`NodePool`, `NodeClaim`), `kubectl`, and Helm charts. |
| **TUI** | None | Status inspected externally through `kubectl` or `k9s`. |
| **Desktop GUI** | None | Headless Kubernetes controller. |
| **IDE** | None | CRD YAML authoring externally. |
| **Web** | None | No built-in web UI in core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `aws/karpenter-core` redirects to `kubernetes-sigs/karpenter` on GitHub under Kubernetes SIG Autoscaling.
* **KWOK simulation harness (`kwok/`, `dra-kwok-driver/`):** Ships a fake-node cloud provider and `DRA` KWOK driver for dry-run scaling tests without provisioning real cloud VMs.
* **Machine-readable VEX (`openvex`):** Publishes vulnerability exploitability statements under `.openvex/` inside the repository root.
* **No live cloud mutation in Sharbh:** Sharbh keeps Karpenter strictly offline CRD review / simulation `Interop` (`srx-sandbox`, `srx-verify`, `srx-policy`, `ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Provider-agnostic node autoscaling core (`pkg/`):** Implements `NodePool` and `NodeClaim` scheduling, bin-packing, consolidation, drift detection, and disruption controllers decoupled from specific cloud APIs.
* **Just-in-time node provisioning:** Watches unschedulable pods directly and launches right-sized instance profiles instead of pre-sizing rigid auto-scaling groups.
* **Consolidation and disruption budgets:** Terminates or replaces underutilized nodes according to disruption cost and `NodePool` budget constraints.
* **Disruption-cost sort revert (`v1.15.3`, `#3761`):** Reverted consolidation candidate sorting back to disruption cost (backport of `#3459` to `v1.15.x`).
* **Drift replacement lifecycle:** Detects mismatch between active `NodeClaim` specs and updated `NodePool` or node-class templates for controlled rollout.
* **KWOK cloud simulation (`kwok/`):** Lets engineers test bin-packing, taint, and consolidation policies deterministically against synthetic nodes.
* **DRA KWOK driver (`dra-kwok-driver/`):** Extends simulation support to Kubernetes Dynamic Resource Allocation (`DRA`) accelerator workloads.
* **Operator toolkit dependency (`go.mod`):** Builds on `go 1.26.12`, `github.com/awslabs/operatorpkg`, `go-logr/logr v1.4.4`, and `go-logr/zapr v1.3.0`.
* **Security transparency (`.openvex/`):** Tracks vulnerability triage statements alongside design RFCs (`designs/`) in the repo.
* **Why Sharbh uses it as Interop:** Sharbh lints `NodePool` limits, disruption budgets, and consolidation policies offline inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), keeping live cloud node mutations human-gated.

```mermaid
flowchart LR
    NP["NodePool / NodeClaim YAML"] --> Audit["Sharbh srx-verify + srx-policy (Offline Audit)"]
    Audit -.->|"KWOK Dry-Run + Human Gate"| Karp["Karpenter v1.15.3 Core (Apache-2.0)"]
    Karp --> Cloud["Cloud Provider Plugin (AWS / Azure / KWOK)"]
```

---

## Release Notes and Feature Evolution

* **`v1.15.3` (`2026-12-15`, pushed `2026-12-23`, `2,328` stars, `657` forks, `Apache-2.0`):** Reverted consolidation candidate sort to disruption cost (backport `#3459` via `#3761`).
* **`v1.14.5` (`2026-12-15`) and `v1.15.2` (`2026-12-04`):** Parallel maintenance patches across `1.14.x` and `1.15.x` lines.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module sigs.k8s.io/karpenter`, `go 1.26.12`, `awslabs/operatorpkg`, `google/uuid v1.6.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.openvex/`, `designs/`, `dra-kwok-driver/`, `hack/`, `kwok/`, `pkg/`, `test/`.
* **Configuration surface:** `NodePool` CRDs (requirements, limits, disruption budgets, `consolidateAfter`), `NodeClaim` state, and provider-specific node classes.
* **Keybindings:** None (CRD/controller workflow).

---

## Developer Workflow Analysis

1. **Audit `NodePool` limits offline:** Verify CPU/memory/GPU caps and disruption budgets inside `srx-sandbox` before opening a GitOps PR.
2. **Simulate changes with `kwok/`:** Test consolidation and `DRA` scheduling (`dra-kwok-driver/`) on synthetic clusters instead of live production node fleets.
3. **Human-gate live applies:** Require explicit operator approval before modifying `NodePool` consolidation policies or cloud instance-family allowlists.
4. **Track `.openvex/` and `v1.15.3+`:** Check OpenVEX statements during dependency reviews to verify fixed sorting/disruption behavior (`#3761`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,328` stars and `657` forks on `kubernetes-sigs/karpenter` (`Apache-2.0`), release `v1.15.3` (note cloud provider repos such as AWS Karpenter track separate stars).
* **Provisioning time and consolidation savings:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **High cloud-IAM and cost blast radius:** A misconfigured `NodePool` without limits or with aggressive consolidation can either spike cloud spend rapidly or evict critical pods.
* **GitHub Security Advisories endpoint:** Zero GitHub-hosted repository advisories returned on `2026-12-24`; consult `.openvex/` and provider repos for full advisory history.
* **Disruption sort regression (`v1.15.3`):** Reverted consolidation candidate sort (`#3761`) to preserve predictable disruption-cost ordering.
* **User pain points:** Separate core vs. cloud-provider repos complicate version tracking; debugging unexpected node drift or consolidation churn; modeling `DRA` GPU constraints before rollout.

---

## Architectural Trade-offs and Limitations

* **Just-in-time flexibility vs. runaway-cost risk:** Removing rigid node groups maximizes bin-packing and startup speed, yet demands strict `NodePool` limits and budget caps.
* **Core/provider repo split:** `kubernetes-sigs/karpenter` stays cloud-agnostic (`kwok/`), requiring operators to align core versions carefully with AWS/Azure/GCP providers.
* **External cluster scope:** Sharbh keeps node autoscaling strictly external `Apache-2.0` `Interop` with zero controller embedding in `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official Kubernetes SIG Autoscaling core (`2,328` stars, `Apache-2.0`) with `kwok/`, `dra-kwok-driver/`, and `.openvex/`. | Split core-vs-provider repo ecosystem complicates version/release tracking. |
| Fast bin-packing, drift management, and `v1.15.3` disruption-cost stability (`#3761`). | Misconfigured `NodePool` specs risk rapid cloud bill spikes or pod disruption storms. |

| Opportunities | Threats |
| :--- | :--- |
| `dra-kwok-driver/` enables offline GPU/AI accelerator scheduling verification inside CI. | Managed cloud autopilot offerings (`GKE Autopilot`, `EKS Auto Mode`) reduce self-managed controller demand. |
| Sharbh pre-apply `srx-verify` audits catch missing `NodePool` caps before merge. | Traditional Cluster Autoscaler stays entrenched in conservative multi-cloud fleets. |

* **Strategic takeaway:** Treat Karpenter strictly as external `Apache-2.0` CRD/simulation `Interop` with offline `NodePool` cap checks and human-gated applies.

---

## Competitive Positioning and TCO

| Dimension | Karpenter Core (`v1.15.3`) | KEDA (`Apache-2.0` Pod Scaler) | Sharbh Policy Gate (`srx-policy`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Scaling layer | Cluster nodes (`NodePool`) | Workload pods (`ScaledObject`) | Local policy & verification |
| Pricing / cost | `$0` OSS (+ cloud VM spend) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pod) | `Unmeasured` (cluster pods) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | `kwok/` simulation supported | Self-hosted in cluster | Fail-closed local-first default |
| Extensibility | Cloud providers + `DRA` | Event scalers | `Cedar` manifest checks + `srx-verify` |

* **Operational TCO:** Cuts compute waste on dynamic Kubernetes clusters when paired with `NodePool` limits, KWOK testing, and controlled disruption budgets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / FinOps engineer:** Wants right-sized Kubernetes nodes, safe consolidation (`#3761`), and hard `NodePool` cost caps.
* **ML / AI infra engineer:** Wants fast GPU/accelerator provisioning validated with `dra-kwok-driver/` before production rollout.
* **Security engineer:** Wants `.openvex/` visibility and blocked unreviewed mutations to live cloud node pools.
* **Switching costs:** Low-to-moderate when migrating from Cluster Autoscaler on single-cloud EKS; higher across multi-cloud fleets with bespoke provider rules.

---

## STRIDE Threat Model

| Category | Risk in Karpenter (`v1.15.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Altered provider image or binary | Pin digests and check provider signatures |
| **Tampering** | Unsafe `NodePool` edits drop limits | Gate CRD writes with `srx-policy` + human review |
| **Repudiation** | Ad-hoc `kubectl apply` changes node classes | Log review receipts in `srxd` |
| **Information Disclosure** | Broad cloud metadata exposed on nodes | Enforce node hardening outside agent context |
| **Denial of Service** | Aggressive consolidation evicts critical pods | Lint disruption budgets; test via `kwok/` |
| **Elevation of Privilege** | Agent holds node-pool write RBAC | Read-only default in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded `NodePool` spikes cloud bill | High | Medium | Cloud budget exhaustion | Manifest cap lint (`srx-verify`) | Apply CPU/GPU limits; drain excess nodes |
| Aggressive consolidation churns pods | High | Medium | Production latency/outage | `kwok/` simulation + budget check | Upgrade to `v1.15.3+`; tune budgets |
| Core vs. provider version skew | Medium | Medium | Reconciler failures | Release version audit | Pin matching core/provider versions |
| Agent applies unreviewed `NodeClaim` delete | High | Low | Forced node termination | Action gate in `srx-policy` | Block mutating kubectl verbs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | FinOps-focused Kubernetes platform teams and AI/ML infra orgs running elastic workloads needing fast, right-sized cloud nodes. |
| **Positioning & Messaging** | Markets flexible, simple Kubernetes node autoscaling (`sigs.k8s.io/karpenter`, `v1.15.3`) under Kubernetes SIG Autoscaling (`Apache-2.0`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/karpenter` (`2,328` stars), cloud provider repos (for example AWS Karpenter), Helm, and EKS/AKS integrations. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); cloud-managed autoscaling modes report `Undisclosed` standalone revenue. |
| **Sales Motion & Adoption Loop** | Cloud-cost and pod-startup pull: teams replace slow rigid node groups with Karpenter bin-packing and consolidation. |
| **Ecosystem, Partnerships & Moats** | Kubernetes SIG Autoscaling governance, `kwok/` + `dra-kwok-driver/` testing, and deep cloud-provider adoption. |
| **Retention, Expansion & Risks** | Strong operational attachment via `NodePool` GitOps repos; competes with managed autopilot modes and Cluster Autoscaler. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Karpenter strictly as external `Apache-2.0` CRD/simulation `Interop` with zero Go controller code in Sharbh.
* **Zero-lock-in land-and-expand path:** Lint `NodePool` caps, disruption budgets, and `DRA` configs offline in `srx-sandbox`, validating changes with `kwok/`.
* **Boundary messaging:** Require human approval before mutating live `NodePool` specs, track `.openvex/`, and keep agent kubeconfigs read-only (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Karpenter Effective Today

* Standardizes cloud-agnostic Kubernetes node autoscaling (`2,328` stars, `Apache-2.0`, `v1.15.3`) with `kwok/` simulation, `dra-kwok-driver/`, and `.openvex/` transparency.

### 2. How Sharbh Outperforms or Uses It

* **Offline `NodePool` guardrails:** Checks resource limits, disruption budgets, and consolidation flags inside `srx-sandbox` (`srx-verify`, `srx-policy`) before apply.
* **Dry-run simulation discipline:** Encourages `kwok/` and `dra-kwok-driver/` validation rather than mutating live cloud fleets from agent sessions.
* **Pure-Rust local boundary:** Leaves node-autoscaler controllers outside `srxd` (`ADR-0008`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting autonomous agents write access to live cloud `NodePool` or `NodeClaim` resources.
* Rolling out consolidation changes without synthetic `kwok/` validation or disruption caps.
* Coupling local workspace tooling to cloud-provider node provisioning SDKs.

---

## Primary Sources

* [kubernetes-sigs/karpenter Repository (Apache-2.0)](https://github.com/kubernetes-sigs/karpenter)
* [Karpenter `v1.15.3` Release Notes](https://github.com/kubernetes-sigs/karpenter/releases/tag/v1.15.3)
* [Karpenter `go.mod`](https://github.com/kubernetes-sigs/karpenter/blob/main/go.mod)

---

## Cross-References

* [KEDA Dossier](../keda/README.md)
* [Headlamp Dossier](../headlamp/README.md)
* [kind Dossier](../kind/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
