# Rook

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [rook/rook](https://github.com/rook/rook) *(`rook.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.4`) cloud-native storage orchestrator for Ceph on Kubernetes (`.docs/`, `Documentation/`, `build/`, `cmd/`, `deploy/`, `design/`, `images/`, `pkg/`, `tests/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rook** (`rook/rook`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rook/rook` | SPDX `Apache-2.0` | release `v1.21.5` | stars `13,746` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator binary (`cmd/rook`) plus external `kubectl rook-ceph` plugin and Ceph toolbox commands. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes operator. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Deploys optional Ceph Dashboard web UI; Rook itself is CRD-driven. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CSI operator pairing (`v1.21.5`):** Bundles `ceph-csi-operator v1.1.1` and `cephcsi v3.18.2` for block, filesystem, and object storage provisioning.
* **Ceph `v21.2.1` standby manager handling:** `v1.21.5` updates standby `mgr` status handling for Ceph `v21.2.1`.
* **Networking dependency bump:** Updates `golang.org/x/net` to `v0.64.0` in `v1.21.5`.
* **Log redaction caveat:** Releases before `v1.21.5` leaked OSD `cephx` keys inside `ceph-volume` logs (`GHSA-9955-2rcm-hw79`).

---

## Core Concepts and Technical Mechanisms

* **Kubernetes Ceph operator (`cmd/`, `pkg/`):** Automates deployment, bootstrapping, scaling, and upgrades of Ceph clusters via CRDs.
* **Storage class orchestration:** Provisions RBD block volumes, CephFS shared filesystems, and RGW S3-compatible object buckets.
* **CSI integration (`v1.21.5`):** Coordinates `ceph-csi-operator v1.1.1` and `cephcsi v3.18.2` for dynamic persistent volume lifecycle.
* **Ceph `v21.2.1` manager reconciliation:** Tracks active and standby `mgr` daemon states cleanly during failover.
* **Dependency currency (`go.mod`):** Targets `go 1.26.4` and bumps `x/net v0.64.0` to keep HTTP/2 transport dependencies patched.
* **Credential log leak fix (`GHSA-9955-2rcm-hw79`):** Stops `ceph-volume` output from printing raw OSD `cephx` keys into pod logs.
* **Bucket notification ownership fix (`GHSA-j2pg-5qw9-w5c6`):** Prevents attaching bucket notifications to unowned `ObjectBucket` resources.
* **December `2026` High advisories:** Upstream tracks `GHSA-qjqw-24x5-426q`, `GHSA-693r-hvj7-j627`, and `GHSA-7q6w-64v8-h6wf` alongside `v1.21.5` hardening.
* **CRD and manifest layout (`deploy/`):** Ships Helm charts, Kustomize bases, and RBAC examples for bare-metal and cloud clusters.
* **Why Sharbh uses it as Interop:** Sharbh inspects Rook CRDs and validates manifest posture read-only inside `srx-verify` and `srx-sandbox` (`srx-policy`, `srxd`, `ADR-0008`), never embedding Go storage operators inside the ADE.

```mermaid
flowchart LR
    CRD["CephCluster and ObjectBucket CRDs"] --> Rook["Rook v1.21.5 Operator (Apache-2.0)"]
    Rook --> CSI["ceph-csi v3.18.2 and Ceph Daemons"]
    CRD --> Srx["Sharbh srx-verify Read-Only Manifest Check"]
```

---

## Release Notes and Feature Evolution

* **`v1.21.5` (`2026-12-18`, `13,746` stars, `2,909` forks, `Apache-2.0`):** Updated `ceph-csi-operator v1.1.1`, `cephcsi v3.18.2`, `x/net v0.64.0`, and Ceph `v21.2.1` standby `mgr` status; patched `GHSA-9955-2rcm-hw79` and `GHSA-j2pg-5qw9-w5c6`.
* **Go toolchain baseline:** Targets `go 1.26.4` for operator controllers and tests.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/rook/rook`, `go 1.26.4`, `x/net v0.64.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.docs/`, `Documentation/`, `build/`, `cmd/`, `deploy/`, `design/`, `images/`, `pkg/`, `tests/`.
* **Configuration surface:** Kubernetes CRDs (`CephCluster`, `CephBlockPool`, `CephFilesystem`, `CephObjectStore`, `ObjectBucketClaim`) and operator Helm values.
* **Keybindings:** None (operator and CRD workflow).

---

## Developer Workflow Analysis

1. **Pin `v1.21.5+` operator and CSI images:** Avoid `cephx` key log leaks (`GHSA-9955-2rcm-hw79`) and unowned bucket notification flaws (`GHSA-j2pg-5qw9-w5c6`).
2. **Validate storage manifests locally:** Inspect Rook CRDs with `srx-verify` and policy gates before cluster apply (`ADR-0008`).
3. **Restrict pod-log access:** Protect operator and OSD init-container logs with strict namespace RBAC.
4. **Plan upgrade windows:** Coordinate `ceph-csi-operator`, `cephcsi`, and Ceph daemon minor versions carefully.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,746` stars and `2,909` forks on `rook/rook` (`Apache-2.0`), release `v1.21.5`.
* **IOPS, throughput, and operator RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9955-2rcm-hw79` (Patched in `v1.21.5`):** `ceph-volume` logs leaked OSD `cephx` authentication keys.
* **`GHSA-j2pg-5qw9-w5c6` (Patched in `v1.21.5`):** Bucket notification handling accepted unowned `ObjectBucket` resources.
* **`GHSA-qjqw-24x5-426q`, `GHSA-693r-hvj7-j627`, `GHSA-7q6w-64v8-h6wf` (High, `2026-12`):** Additional high-severity December `2026` advisories tracked on `rook/rook`.
* **User pain points:** Steep Ceph operations learning curve, privileged node disk requirements, complex disaster recovery, and multi-component upgrade sequencing.

---

## Architectural Trade-offs and Limitations

* **Enterprise-grade Ceph storage vs. operational weight:** Rook delivers replicated block, file, and S3 object storage in Kubernetes, yet demands dedicated raw disks, strong networking, and Ceph expertise.
* **External infrastructure target:** Sharbh never manages raw block devices or Ceph quorums inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated `Apache-2.0` storage orchestrator (`13,746` stars, `2,909` forks) covering block, file, and S3 object storage. | High operational complexity around Ceph recovery, disk layouts, and CSI version alignment. |
| Active `v1.21.5` security maintenance (`ceph-csi-operator v1.1.1`, `x/net v0.64.0`, `cephx` leak fix). | Multiple December `2026` High advisories highlight broad RBAC and multi-tenant blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Reliable self-hosted storage substrate for stateful Kubernetes targets like [CloudNativePG](../cloudnative-pg/README.md). | [Longhorn](../longhorn/README.md) (`Apache-2.0`) offers simpler block storage for smaller edge and lab clusters. |
| Pairs with [Velero](../velero/README.md) (`Apache-2.0`) for automated cluster backup and S3 targets. | Managed cloud block/object services reduce self-hosted storage demand on hyperscalers. |

* **Strategic takeaway:** Model Rook strictly as external `Apache-2.0` `Interop` storage infrastructure validated via read-only CRD checks inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Rook (`v1.21.5`) | Longhorn (`v1.13.1`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Ceph block + file + S3 | Replicated K8s block + RWX | Read-only CRD/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with mirrored images | Supported | Fail-closed local-first default |
| Extensibility | Kubernetes CRDs + CSI | Helm + UI + CSI | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` license cost; hardware disk count, NIC bandwidth, and Ceph SRE staffing dominate total cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bare-metal platform engineer:** Wants unified block, shared filesystem, and S3 object storage inside Kubernetes without vendor SAN hardware.
* **Storage SRE:** Wants declarative CRD lifecycle management and safer `ceph-volume` logging (`v1.21.5`).
* **AI infrastructure team:** Wants on-cluster S3-compatible object buckets for model artifacts and snapshots.
* **Switching costs:** Very high once petabytes of RBD volumes, CephFS mounts, and S3 buckets hold production data.

---

## STRIDE Threat Model

| Category | Risk in Rook (`v1.21.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Leaked `cephx` keys forge OSD access (`GHSA-9955-2rcm-hw79`) | Require `v1.21.5+` and restrict operator log RBAC |
| **Tampering** | Cross-tenant bucket notifications (`GHSA-j2pg-5qw9-w5c6`) | Enforce strict namespace ownership in `srx-policy` |
| **Repudiation** | Unreviewed storage CRD mutations | Gate CRD changes via Git PR and `srx-verify` |
| **Information Disclosure** | Dec `2026` High advisories expose secrets | Track upstream patch levels continuously |
| **Denial of Service** | Bad Ceph pool config exhausts cluster disks | Flag missing resource limits during manifest audit |
| **Elevation of Privilege** | Privileged CSI and OSD host-disk pods | Keep host-level execution strictly outside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `cephx` key leak in logs (`GHSA-9955-2rcm-hw79`) | High | Medium | Storage cluster compromise | Version + log audit | Upgrade to `v1.21.5+`; rotate keys |
| Unowned `ObjectBucket` notification (`GHSA-j2pg-5qw9-w5c6`) | High | Low | Cross-tenant event hijack | Ownership check | Patch operator; audit bucket CRs |
| Dec `2026` High advisories unpatched | High | Medium | Operator RBAC escalation | Advisory scanner | Upgrade operator and CSI charts |
| Misaligned Ceph/CSI versions | Medium | Medium | Volume mount failures | Upgrade preflight | Roll back or align pinned matrix |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Bare-metal, sovereign cloud, and hybrid-cloud Kubernetes operators needing unified block, file, and object storage. |
| **Positioning & Messaging** | Markets CNCF-graduated "Storage Orchestration for Kubernetes" (`rook.io`, `v1.21.5`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `rook/rook` (`13,746` stars), Helm charts, CNCF events, and downstream Kubernetes distributions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise Ceph support vendors report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Infrastructure-driven pull: teams adopt Rook to replace proprietary SAN appliances and cloud storage bills. |
| **Ecosystem, Partnerships & Moats** | Deep Ceph maturity, CNCF graduation, and `13,746`-star community mindshare. |
| **Retention, Expansion & Risks** | Data gravity creates extreme retention; complexity pushes smaller teams toward Longhorn or managed cloud storage. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Rook as external `Apache-2.0` `Interop` storage inspected read-only by `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let Sharbh validate `CephCluster` and `ObjectBucketClaim` manifests without imposing runtime dependencies.
* **Boundary messaging:** Require `v1.21.5+` (`GHSA-9955-2rcm-hw79`, `GHSA-j2pg-5qw9-w5c6`) and keep privileged storage daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Rook Effective Today

* Leads CNCF-graduated `Apache-2.0` storage orchestration (`13,746` stars, `v1.21.5`) unifying Ceph block, CephFS, and S3 object storage.

### 2. How Sharbh Outperforms or Uses It

* **Read-only manifest verification:** Validates Rook CRDs inside `srx-verify` with `srx-policy` catching unsafe RBAC or unpinned images (`srxd`, `ADR-0008`).
* **Advisory-aware upgrade checks:** Flags releases exposed to `cephx` log leaks (`GHSA-9955-2rcm-hw79`) and bucket notification bugs (`GHSA-j2pg-5qw9-w5c6`).
* **Zero host-storage bloat:** Keeps Go storage operators and privileged disk daemons outside Sharbh core.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Writing raw authentication keys (`cephx`) into diagnostic logs (`GHSA-9955-2rcm-hw79`).
* Allowing cross-tenant attachment onto unowned `ObjectBucket` resources (`GHSA-j2pg-5qw9-w5c6`).
* Coupling local developer ADE workflows to heavyweight storage quorums.

---

## Primary Sources

* [rook/rook Repository (Apache-2.0)](https://github.com/rook/rook)
* [Rook Official Website](https://rook.io)
* [Rook `v1.21.5` Release Notes](https://github.com/rook/rook/releases/tag/v1.21.5)
* [GHSA-9955-2rcm-hw79 (`ceph-volume` Key Leak)](https://github.com/rook/rook/security/advisories/GHSA-9955-2rcm-hw79)
* [GHSA-j2pg-5qw9-w5c6 (Bucket Notification Ownership)](https://github.com/rook/rook/security/advisories/GHSA-j2pg-5qw9-w5c6)
* [GHSA-qjqw-24x5-426q (High, Dec 2026)](https://github.com/rook/rook/security/advisories/GHSA-qjqw-24x5-426q)
* [GHSA-693r-hvj7-j627 (High, Dec 2026)](https://github.com/rook/rook/security/advisories/GHSA-693r-hvj7-j627)
* [GHSA-7q6w-64v8-h6wf (High, Dec 2026)](https://github.com/rook/rook/security/advisories/GHSA-7q6w-64v8-h6wf)

---

## Cross-References

* [Longhorn Dossier](../longhorn/README.md)
* [Velero Dossier](../velero/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
