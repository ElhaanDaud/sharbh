# Velero

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [velero-io/velero](https://github.com/velero-io/velero) *(`velero.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) Kubernetes cluster backup, restore, migration, and disaster-recovery tool (`cmd/`, `pkg/`, `internal/`, `config/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Velero** (`velero-io/velero`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `velero-io/velero` | SPDX `Apache-2.0` | release `v1.19.0` | stars `10,416` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `velero` Go CLI (`backup`, `restore`, `schedule`, `install`, `snapshot-location`, `describe`). |
| **TUI** | None | CLI output and CRD status conditions only. |
| **Desktop GUI** | None | Headless Kubernetes controller and CLI. |
| **IDE** | None | CRD YAML editing (`Backup`, `Restore`, `Schedule`) only. |
| **Web** | None | No built-in web UI in core repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository aliases:** Both `vmware-tanzu/velero` and `heptio/velero` redirect cleanly to `velero-io/velero` on GitHub.
* **Block data mover (`v1.19.0`):** Introduces **`velero-block`** integrating Kubernetes **CSI Changed Block Tracking (`CBT`) API** for incremental block-level backups and restores without full filesystem scans.
* **Strong governance metadata:** Ships `SECURITY-INSIGHTS.yml`, `.clomonitor.yml`, `ARCHITECTURE.md`, `ADOPTERS.md`, `MAINTAINERS.md`, and `ROADMAP.md`.
* **Restore/backup hooks:** Supports `pre`/`post` pod exec hooks (`restore-hooks_product-requirements.md`) executing arbitrary container commands during backup/restore.

---

## Core Concepts and Technical Mechanisms

* **Declarative cluster DR (`CRDs`):** Backs up `Kubernetes` API objects and persistent volumes (`PV`) to `S3`, `GCS`, or `Azure Blob` object storage with scheduled retention (`Schedule`).
* **Incremental `velero-block` (`v1.19.0`):** Uses Kubernetes `CSI` Changed Block Tracking (`CBT`) to transfer only changed blocks during incremental volume backups/restores.
* **Cluster-wide migration & restore:** Restores namespaces, `CRDs`, and volumes onto fresh disaster-recovery or upgraded clusters with resource mapping rules.
* **Broad cloud SDK footprint (`go.mod`):** Pulls `AWS SDK v2`, `GCP Storage` (`v1.62.3`), `Azure Compute/Storage`, and `RoaringBitmap` (`v1.9.4`) under `go 1.27.0`.
* **Secret & cluster-admin blast radius:** Backup archives contain plaintext `Kubernetes` `Secret` objects and require broad cluster-admin `RBAC` + cloud bucket write creds.
* **Why Sharbh uses it as Interop:** Sharbh stores local workspace state and receipts inside pure-Rust `srx-audit.db` (`srxd`, `srx-sandbox`), invoking external `velero` (`Apache-2.0`) strictly as optional read-only/human-gated `Interop` for Kubernetes DR operations.

```mermaid
flowchart LR
    K8s["Kubernetes Cluster + CSI CBT"] --> Vel["Velero v1.19.0 (velero-block, Apache-2.0)"]
    Vel --> Store["Encrypted Object Store (S3 / GCS / Azure)"]
    Obs["Sharbh srx-sandbox (Read-Only Status)"] -.->|"Human Gate Before Restore"| Vel
```

---

## Release Notes and Feature Evolution

* **`v1.19.0` (`2026-11-23`, pushed `2026-12-23`, `10,416` stars, `Apache-2.0`):** Introduced `velero-block` block data mover for `CSI` snapshot data movement using Kubernetes `CSI` Changed Block Tracking (`CBT`) API for incremental block-level backups and restores.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/velero-io/velero`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `cmd/`, `pkg/`, `internal/`, `config/`, `design/`, `examples/`, `ARCHITECTURE.md`, `SECURITY-INSIGHTS.yml`.
* **Core CRDs:** `Backup`, `Restore`, `Schedule`, `BackupStorageLocation`, `VolumeSnapshotLocation`.

---

## Developer Workflow Analysis

1. **Read-only status default:** Run `velero backup get`, `describe`, and `logs` without granting restore/delete permissions to coding agents.
2. **Human gate before restores:** Require explicit operator confirmation before `velero restore create`, `backup delete`, or destructive volume overwrites.
3. **Encrypt object-store backups:** Enforce server-side/client-side encryption and tight IAM policies because cluster backups include `Secret` manifests.
4. **Verify `CSI` `CBT` support:** Test `velero-block` (`v1.19.0`) incremental backups in staging (`kind`/`k3s`) before relying on production DR.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,416` stars and `1,670` forks on `velero-io/velero` (`Apache-2.0`), release `v1.19.0`.
* **Block transfer throughput:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High-value backup archive target:** Full cluster backups capture `Secret` objects, `ServiceAccount` tokens, and volume data — requiring immutable encrypted buckets and least-priv IAM.
* **Privileged node-agent & hooks:** Backup/restore node agents mount host/volume paths and execute `pre`/`post` container exec hooks defined in pod annotations.
* **Ransomware/deletion risk:** Giving CI or coding agents `backup delete` or bucket write keys risks wiping disaster-recovery history.
* **User pain points:** Slow legacy filesystem scans (addressed partly by `velero-block` `CBT` in `v1.19.0`); debugging stuck `DataUpload`/`PodVolumeBackup` objects; cross-version CRD restore failures.

---

## SWOT Analysis

* **Strengths:** De facto open-source Kubernetes DR standard (`10,416` stars, `Apache-2.0`), `velero-block` `CSI` `CBT` (`v1.19.0`), `SECURITY-INSIGHTS.yml`, and broad cloud plugin ecosystem.
* **Weaknesses:** Broad cluster-admin + bucket IAM blast radius; `Secret`-bearing backup archives; pod annotation exec hooks.
* **Opportunities:** Clean `Apache-2.0` `Interop` companion for SRE teams verifying backup schedules and gating DR restores inside Sharbh.
* **Threats:** Competes with commercial Kubernetes DR suites (Kasten, Trilio) and cloud-provider snapshot managers.

---

## Competitive Positioning and TCO

| Dimension | Velero (`v1.19.0`) | Sharbh Audit & State (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Go (`1.27.0`) controller/CLI | Pure Rust (`Edition 2024`) |
| Scope | Cluster DR & `PV` snapshots | Local ADE state & receipts |
| Incremental tech | `velero-block` `CSI` `CBT` | Append-only SQLite WAL |
| Mutation safety | RBAC + IAM policies | Human gate before restore/delete |
| Role in Sharbh | Optional K8s DR `Interop` | First-party local state store |

* **Operational TCO:** Lets SREs automate cluster DR cleanly without exposing backup deletion or Secret archives to autonomous agent loops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / platform operator:** Wants scheduled, fast incremental `CSI` `CBT` backups (`v1.19.0`) and reliable cluster migration restores.
* **Security / compliance team:** Wants encrypted backup buckets, immutable retention locks, and strict human approval before `restore` or `delete`.
* **Developer:** Wants read-only backup status checks inside Sharbh without handling broad cloud bucket keys.
* **Switching costs:** High for orgs storing historical multi-year backup archives and `Schedule` CRDs; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Velero (`v1.19.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Altered backup object in bucket | Enable bucket versioning + checksums |
| **Tampering** | Malicious `pre`/`post` restore hook | Review hook annotations before restore |
| **Repudiation** | Ad-hoc `restore` or `delete` unlogged | Log approvals in `srx-audit.db` |
| **Information Disclosure** | Plaintext `Secret` inside backup tar | Encrypt buckets + mask Secret logs |
| **Denial of Service** | Slow FS scan or deleted backups | Use `velero-block` `CBT` + object lock |
| **Elevation of Privilege** | Agent holds `backup delete` / admin | Read-only default + human gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent runs `velero backup delete` | Loss of DR history | Critical | Action gate | Block delete/restore without approval |
| Unencrypted bucket leaks `Secrets` | Cluster credential theft | Critical | IAM/bucket lint | Enforce encryption + bucket lock |
| Untrusted pod annotation hook runs | Arbitrary container exec | High | Manifest review | Audit backup/restore hook annotations |
| Restore tested only during outage | Failed DR recovery | High | Staging drill | Verify `v1.19.0` `CBT` in staging |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise SREs, regulated industries, and Kubernetes platform teams requiring disaster recovery, compliance backups, and cluster migrations. |
| **Positioning & Messaging** | Markets Kubernetes backup, restore, and migration (`velero.io`, `v1.19.0`) with incremental `CSI` `CBT` block movement under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `velero-io/velero` (`10,416` stars), Helm charts, `velero` CLI, and cloud plugin distributions (`AWS`/`GCP`/`Azure`). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial enterprise DR support offerings have `Undisclosed` revenue and ARR. |
| **Sales Motion & Adoption Loop** | Compliance-driven OSS pull: organizations install Velero during production-readiness reviews for backup/DR checklists. |
| **Ecosystem, Partnerships & Moats** | Category-defining `10,416`-star brand, new `velero-io` community org, `CSI` `CBT` leadership, and multi-cloud plugin breadth. |
| **Retention, Expansion & Risks** | Very high archive-retention lock-in; commercial DR appliances compete for GUI-driven enterprise compliance teams. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `velero` strictly as optional read-only/human-gated `Apache-2.0` `Interop` without bundling Go cloud SDKs inside Sharbh core.
* **Zero-lock-in land-and-expand path:** Let SREs inspect backup schedules and logs safely inside `srx-sandbox` while blocking unapproved restores or deletes.
* **Boundary messaging:** Require encrypted immutable buckets for `Secret`-bearing archives, audit hook annotations, and stage `velero-block` `CBT` drills (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Velero Effective Today

* Leads open-source Kubernetes DR (`10,416` stars, `Apache-2.0`, `v1.19.0`) with `velero-block` `CSI` `CBT` incremental backups, `SECURITY-INSIGHTS.yml`, and multi-cloud reach.

### How Sharbh Outperforms or Uses It

* **Read-only status default:** Runs `velero backup get` / `describe` inside `srx-sandbox` without exposing restore or delete permissions.
* **Human-gated DR mutations:** Blocks `restore create` and `backup delete` until explicit operator approval is recorded in `srx-audit.db`.
* **Zero cloud-SDK bloat:** Keeps `AWS`/`GCP`/`Azure` backup clients strictly external to Sharbh's pure-Rust workspace.

### Structural Weaknesses Sharbh Refuses to Inherit

* Exposing `Secret`-bearing cluster backup archives or bucket-delete keys to coding agents.
* Executing unreviewed pod-annotation exec hooks during automated operations.
* Bundling multi-cloud Go DR controllers inside Sharbh's core workspace.

---

## Primary Sources

* [velero-io/velero Repository (Apache-2.0)](https://github.com/velero-io/velero)
* [Velero Official Website](https://velero.io)
* [Velero `v1.19.0` Release Notes](https://github.com/velero-io/velero/releases/tag/v1.19.0)
* [Velero `SECURITY-INSIGHTS.yml`](https://github.com/velero-io/velero/blob/main/SECURITY-INSIGHTS.yml)

---

## Cross-References

* [K3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
