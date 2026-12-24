# Longhorn

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [longhorn/longhorn](https://github.com/longhorn/longhorn) *(`longhorn.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Helm / Shell** umbrella repository coordinating `longhorn-engine`, `longhorn-instance-manager`, and `longhorn-share-manager` (`CHANGELOG/`, `chart/`, `deploy/`, `dev/`, `enhancements/`, `examples/`, `scalability/`, `scripts/`, `uninstall/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Longhorn** (`longhorn/longhorn`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `longhorn/longhorn` | SPDX `Apache-2.0` | release `v1.13.1` | stars `8,120` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Helm charts, `longhornctl` helpers, and shell scripts (`scripts/`, `uninstall/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based management UI only. |
| **IDE** | None | No official IDE plugin. |
| **Web** | Full | Built-in web dashboard for volumes, nodes, replicas, snapshots, and backups. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive browser console; not mobile-first. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Kubernetes version gate:** Helm chart declares `kubeVersion: ">=1.34.0-0"` on `v1.13.1`.
* **Maintenance branch:** Upstream also maintains the `v1.10.5` maintenance line alongside `v1.13.1`.
* **V2 live-upgrade prerequisite:** V2 data-engine live upgrade requires `v1.12.2+` as the starting baseline.
* **No `rancher/longhorn` alias:** `rancher/longhorn` redirects to `rancher/suse-storage`, not `longhorn/longhorn`; keep repository mapping distinct.

---

## Core Concepts and Technical Mechanisms

* **Umbrella distribution repository (`chart/`, `deploy/`):** Coordinates `longhorn-engine`, `longhorn-instance-manager`, and `longhorn-share-manager` releases in one Helm chart.
* **Distributed replicated block storage:** Mirrors volume replicas synchronously across Kubernetes worker nodes with CSI integration.
* **ReadWriteMany (`RWX`) sharing:** Uses `longhorn-share-manager` NFS pods to expose shared filesystems when workloads need multi-node mounts.
* **V2 data engine lifecycle:** Supports live engine upgrades starting from `v1.12.2+` for reduced downtime.
* **Critical `v1.13.1` snapshot fix:** Resolves a `v1.13.0` regression where V2 live upgrades deleted user snapshots.
* **Snapshot and S3 backup pipelines:** Schedules incremental snapshots and off-cluster backups to S3-compatible targets.
* **Kubernetes `1.34+` chart requirement:** Enforces `kubeVersion: ">=1.34.0-0"` in `chart/` metadata for `v1.13.1`.
* **Design and scale docs (`enhancements/`, `scalability/`):** Publishes architectural specs and scalability notes directly in the umbrella repo.
* **Clean uninstallation tooling (`uninstall/`):** Provides dedicated teardown manifests to remove CRDs and node mounts cleanly.
* **Why Sharbh uses it as Interop:** Sharbh validates Longhorn Helm values and upgrade gates read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), avoiding host-kernel storage embedding inside the ADE.

```mermaid
flowchart LR
    Helm["Longhorn v1.13.1 Helm Chart (Apache-2.0)"] --> Eng["engine / instance-manager / share-manager"]
    Eng --> PVC["Replicated K8s Block and RWX Volumes"]
    Helm --> Srx["Sharbh srx-verify Chart and Upgrade Check"]
```

---

## Release Notes and Feature Evolution

* **`v1.13.1` (`2026-12-15`, `8,120` stars, `758` forks, `Apache-2.0`):** Fixed a `v1.13.0` bug where V2 live upgrades deleted user snapshots; V2 live upgrade requires `v1.12.2+` and chart sets `kubeVersion: ">=1.34.0-0"`.
* **Maintenance line:** `v1.10.5` serves clusters pinned to older release tracks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Chart constraints (`chart/`):** `kubeVersion: ">=1.34.0-0"`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `CHANGELOG/`, `chart/`, `deploy/`, `dev/`, `enhancements/`, `examples/`, `scalability/`, `scripts/`, `uninstall/`.
* **Configuration surface:** Helm `values.yaml` covering default replica counts, V1/V2 data engines, backup target URLs, and node disk selectors.
* **Keybindings:** None (web UI, Helm, and CRD workflow).

---

## Developer Workflow Analysis

1. **Skip `v1.13.0` entirely:** Pin `v1.13.1+` to prevent V2 live-upgrade snapshot deletion.
2. **Verify upgrade baselines:** Confirm clusters run `v1.12.2+` before triggering V2 live upgrades and Kubernetes `>=1.34.0-0`.
3. **Audit backup targets:** Configure encrypted off-cluster S3 backups and test restores regularly.
4. **Validate charts inside Sharbh:** Run read-only manifest checks via `srx-verify` before cluster rollouts (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,120` stars and `758` forks on `longhorn/longhorn` (`Apache-2.0`), release `v1.13.1`.
* **Volume IOPS, failover latency, and engine RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`v1.13.0` data-loss regression (fixed in `v1.13.1`):** V2 live upgrades deleted user snapshots.
* **`GHSA-27q8-g55w-83p9` / `CVE-2021-36780`:** Historical advisory affecting Longhorn security controls; fixed upstream.
* **`GHSA-g358-m2wp-mhhx` / `CVE-2021-36779`:** Historical advisory fixed in newer Longhorn releases.
* **User pain points:** Split source across component repos, strict Kubernetes version coupling, snapshot rebuild I/O spikes, and careful V2 upgrade planning.

---

## Architectural Trade-offs and Limitations

* **Simplicity vs. raw Ceph scale:** Longhorn is far easier to deploy on edge and small clusters than [Rook](../rook/README.md), yet lacks native S3 object storage and very large-scale Ceph parity.
* **External storage target:** Sharbh never embeds storage engines or iSCSI/SPDK drivers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Easy-to-operate CNCF `Apache-2.0` block storage (`8,120` stars, `758` forks) with built-in web UI and S3 backups. | `v1.13.0` V2 live-upgrade bug deleted user snapshots (patched in `v1.13.1`). |
| Lighter operational burden than Ceph/Rook for edge, lab, and mid-size Kubernetes clusters. | No built-in S3 object gateway; multi-repo umbrella complicates source auditing. |

| Opportunities | Threats |
| :--- | :--- |
| Clean stateful target for dev/edge clusters running [CloudNativePG](../cloudnative-pg/README.md) or [Velero](../velero/README.md). | [Rook](../rook/README.md) (`Apache-2.0`) wins large multi-petabyte clusters needing block, file, and S3 together. |
| V2 data engine broadens performance headroom when upgrade paths stabilize. | Cloud provider CSI volumes eliminate self-hosted storage maintenance on managed Kubernetes. |

* **Strategic takeaway:** Treat Longhorn as external `Apache-2.0` `Interop` block storage and block `v1.13.0` in Sharbh deployment policy checks.

---

## Competitive Positioning and TCO

| Dimension | Longhorn (`v1.13.1`) | Rook (`v1.21.5`) | Sharbh Policy (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | K8s block + RWX + UI | Ceph block + file + S3 | Read-only chart/policy gate |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with image mirror | Supported | Fail-closed local-first default |
| Extensibility | Helm + CRDs + UI | CRDs + CSI + Ceph | `Cedar` policies + `WASI` |

* **Operational TCO:** Lower SRE staffing cost than Rook (`$0` license cost) for small-to-medium Kubernetes fleets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge / homelab platform engineer:** Wants replicated persistent volumes in Kubernetes without deploying a full Ceph cluster.
* **DevOps SRE:** Wants a visual web UI for volume health, snapshots, and recurring S3 backups.
* **Database operator:** Wants predictable PVC failover with pinned upgrade hygiene (`v1.13.1+`).
* **Switching costs:** High once production PVCs, recurring backup schedules, and storage classes depend on Longhorn.

---

## STRIDE Threat Model

| Category | Risk in Longhorn (`v1.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Exposed dashboard without ingress auth | Require authenticated ingress / port-forward only |
| **Tampering** | `v1.13.0` V2 upgrade deletes snapshots | Block `v1.13.0` in `srx-policy` chart checks |
| **Repudiation** | Unaudited manual volume deletion | Track Helm and CRD edits in Git PRs |
| **Information Disclosure** | Unencrypted volume snapshots in S3 | Enforce encryption-at-rest flags in manifest review |
| **Denial of Service** | Replica rebuild saturates node disk/NIC | Validate replica counts and resource bounds |
| **Elevation of Privilege** | Privileged node engine pods | Keep node storage daemons outside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `v1.13.0` V2 live-upgrade snapshot loss | Critical | Medium | Permanent snapshot deletion | Version pin gate | Block `v1.13.0`; require `v1.13.1+` |
| Upgrade started below `v1.12.2` | High | Low | Broken V2 live upgrade | Preflight check | Upgrade sequentially via `v1.12.2+` |
| Unauthenticated UI exposed externally | High | Medium | Volume deletion or backup leak | Ingress policy audit | Place behind SSO/VPN |
| Full node disk stalls replica rebuild | Medium | Medium | Degraded volume redundancy | Disk alert threshold | Expand storage or rebalance nodes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge, SMB, homelab, and enterprise Kubernetes teams seeking simple `Apache-2.0` replicated block storage. |
| **Positioning & Messaging** | Markets "Cloud-Native Distributed Storage Built on and for Kubernetes" (`longhorn.io`, `v1.13.1`) with an easy UI. |
| **Distribution & Acquisition Channels** | Distributed via `longhorn/longhorn` (`8,120` stars), CNCF ecosystem, Helm charts, and Kubernetes platform bundles. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial support offerings report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Low-friction bottom-up pull: engineers deploy one Helm chart and manage replicas visually within minutes. |
| **Ecosystem, Partnerships & Moats** | Clean web UX, CNCF backing, and tight fit for lightweight/edge Kubernetes deployments. |
| **Retention, Expansion & Risks** | Data gravity anchors clusters; regressions like `v1.13.0` snapshot loss test production trust. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Validate Longhorn charts strictly as external `Apache-2.0` `Interop` inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let users test manifests locally without installing storage engines inside Sharbh.
* **Boundary messaging:** Block `v1.13.0`, verify `v1.12.2+` V2 upgrade baselines, and keep privileged engines outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Longhorn Effective Today

* Offers accessible `Apache-2.0` replicated block and `RWX` Kubernetes storage (`8,120` stars, `v1.13.1`) with a built-in web UI.

### 2. How Sharbh Outperforms or Uses It

* **Upgrade-safe policy checks:** `srx-verify` and `srx-policy` flag `v1.13.0` snapshot-loss risk and `kubeVersion: ">=1.34.0-0"` constraints (`srxd`, `ADR-0008`).
* **Zero privileged runtime:** Keeps `longhorn-engine` and `instance-manager` completely outside Sharbh's Rust core.
* **Backup hygiene enforcement:** Audits chart values for encrypted off-cluster backup targets before apply.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping live-upgrade paths that silently delete user snapshots (`v1.13.0`).
* Splitting umbrella chart metadata away from core runtime code without unified verification.
* Coupling local developer ADE workflows to privileged node storage pods.

---

## Primary Sources

* [longhorn/longhorn Repository (Apache-2.0)](https://github.com/longhorn/longhorn)
* [Longhorn Official Website](https://longhorn.io)
* [Longhorn `v1.13.1` Release Notes](https://github.com/longhorn/longhorn/releases/tag/v1.13.1)
* [GHSA-27q8-g55w-83p9 (`CVE-2021-36780`)](https://github.com/longhorn/longhorn/security/advisories/GHSA-27q8-g55w-83p9)
* [GHSA-g358-m2wp-mhhx (`CVE-2021-36779`)](https://github.com/longhorn/longhorn/security/advisories/GHSA-g358-m2wp-mhhx)

---

## Cross-References

* [Rook Dossier](../rook/README.md)
* [Velero Dossier](../velero/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
