# CloudNativePG

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [cloudnative-pg/cloudnative-pg](https://github.com/cloudnative-pg/cloudnative-pg) *(`cloudnative-pg.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.7`, `toolchain go1.27.5`) CNCF Kubernetes operator for PostgreSQL (`api/`, `cmd/`, `config/`, `docs/`, `internal/`, `licenses/`, `pkg/`, `releases/`, `tests/`, `tla/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CloudNativePG** (`cloudnative-pg/cloudnative-pg`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloudnative-pg/cloudnative-pg` | SPDX `Apache-2.0` | release `v1.31.0` | stars `9,771` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectl-cnpg` companion plugin (`cmd/`) for status, fencing, promotion, backup, and log inspection. |
| **TUI** | None | CLI output tables and Kubernetes CRD conditions only. |
| **Desktop GUI** | None | Headless Kubernetes operator. |
| **IDE** | None | CRD YAML authoring externally. |
| **Web** | None | No built-in web UI; exports Prometheus metrics for external dashboards. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Formal TLA+ models (`tla/`):** Upstream maintains TLA+ specifications verifying distributed failover and consensus invariants directly inside the repo.
* **`v1.31.0` rolling update notice:** Upgrading to `v1.31.0` triggers a one-time rolling update of every cluster because liveness probe grace period and `ServiceAccount` token fields change on Pods.
* **Database `PUBLIC` `CONNECT` revocation (`v1.31.0`):** New clusters and `Database` resources revoke `CONNECT` from `PUBLIC` on `postgres`, `template1`, and app databases (existing databases remain unchanged).
* **No embedded Postgres operator:** Sharbh keeps local state in embedded SQLite WAL (`srxd`) and treats CloudNativePG strictly as external `Apache-2.0` `Interop` (`ADR-0008`).

---

## Core Concepts and Technical Mechanisms

* **Declarative PostgreSQL CRDs (`api/`, `config/`):** Manages HA primaries, streaming replicas, backups, `Pooler`, and `Database` objects natively via the Kubernetes API without Patroni.
* **Formal failover verification (`tla/`):** Models primary election, fencing, and split-brain avoidance in TLA+ alongside Go reconciliation code.
* **Default `PUBLIC` `CONNECT` revocation (`v1.31.0`):** Revokes `CONNECT` from `PUBLIC` on newly created `postgres`, `template1`, and app DBs while keeping `cnpg_metrics_exporter` and `streaming_replica` access.
* **Explicit role grants (`.spec.permissions`):** Requires managed roles to own a database or receive explicit `CONNECT` grants in `v1.31.0+`.
* **Instance manager status server (`pkg/`):** Coordinates pod health and control endpoints (`GHSA-7qwx-x8ff-3px9` noted historical reliance on network isolation rather than operator auth).
* **Metrics exporter RCE fix (`CVE-2026-44477`):** Critical `GHSA-423p-g724-fr39` (`2026-05-08`) advisory reports the metrics exporter allowed privilege escalation to PostgreSQL superuser and OS RCE.
* **Fixed `search_path` fix (`CVE-2026-55769`):** Critical `GHSA-x8c2-3p4r-v9r6` (`2026-06-29`) advisory documents overriding operators escalating privileges on SQL queries without a fixed `search_path`.
* **Password logging fixes (`CVE-2026-55765`, `GHSA-725c-v6f3-3fwv`):** High advisory `GHSA-w3gf-xc94-wvmj` (`2026-06-29`) caught cleartext role passwords in `pg_stat_statements`; Low `GHSA-725c-v6f3-3fwv` (`2026-12-10`) flagged monolith import logging source role password verifiers.
* **Rolling maintenance train:** Published `v1.31.0` and `v1.30.3` simultaneously on `2026-12-10`.
* **Why Sharbh uses it as Interop:** Sharbh stores local ADE state in pure-Rust SQLite WAL (`srxd`) and audits external `CloudNativePG` (`Apache-2.0`, `v1.31.0+`) CRDs offline inside `srx-sandbox` (`srx-verify`, `srx-policy`, `ADR-0008`) with human gates before failovers or deletes.

```mermaid
flowchart LR
    CRD["Cluster / Database / Pooler YAML"] --> Audit["Sharbh srx-verify + srx-policy (Offline Audit)"]
    Audit -.->|"Require v1.31.0+, Human Gate Failover"| CNPG["CloudNativePG v1.31.0 (Apache-2.0 + tla/)"]
    CNPG --> PG["PostgreSQL Primary + Streaming Replicas"]
```

---

## Release Notes and Feature Evolution

* **`v1.31.0` (`2026-12-10`, pushed `2026-12-23`, `9,771` stars, `857` forks, `Apache-2.0`):** Revoked `CONNECT` from `PUBLIC` on newly created databases (`postgres`, `template1`, app DBs); kept `cnpg_metrics_exporter` and `streaming_replica` grants; modified Pod liveness probe grace period and `ServiceAccount` token (one-time rolling cluster update).
* **`v1.30.3` (`2026-12-10`):** Simultaneous maintenance release for the `1.30.x` line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/cloudnative-pg/cloudnative-pg`, `go 1.26.7`, `toolchain go1.27.5`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `api/`, `cmd/`, `config/`, `contribute/`, `docs/`, `hack/`, `internal/`, `licenses/`, `pkg/`, `releases/`, `tests/`, `tla/`.
* **Configuration surface:** `Cluster`, `Database` (`.spec.permissions`), `Pooler`, `Backup`, `ScheduledBackup`, and `ImageCatalog` CRDs plus operator Helm flags.
* **Keybindings:** None (CRD + `kubectl-cnpg` workflow).

---

## Developer Workflow Analysis

1. **Audit CRDs offline first:** Inspect `Cluster`, `Database`, and `Pooler` manifests inside `srx-sandbox` for `.spec.permissions` and `v1.31.0` auth compatibility.
2. **Require `v1.31.0+`:** Block older deployments exposed to `CVE-2026-44477`, `CVE-2026-55769`, `CVE-2026-55765`, and `GHSA-7qwx-x8ff-3px9`.
3. **Human-gate live DB actions:** Never allow coding agents to run `kubectl cnpg promote`, `fence`, or `Cluster` deletion against production databases.
4. **Keep DB creds scrubbed:** Avoid monolith imports logging password verifiers (`GHSA-725c-v6f3-3fwv`) and redact SQL logs before sending to LLMs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,771` stars and `857` forks on `cloudnative-pg/cloudnative-pg` (`Apache-2.0`), release `v1.31.0`.
* **Failover RTO, TPS, and instance-manager RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-423p-g724-fr39` / `CVE-2026-44477` (Critical, `2026-05-08`):** Metrics exporter allowed privilege escalation to PostgreSQL superuser and OS RCE.
* **`GHSA-x8c2-3p4r-v9r6` / `CVE-2026-55769` (Critical, `2026-06-29`):** Overriding operators enabled privilege escalation in SQL queries lacking a fixed `search_path`.
* **`GHSA-w3gf-xc94-wvmj` / `CVE-2026-55765` (High, `2026-06-29`):** Cleartext role passwords recorded in `pg_stat_statements` exposed PostgreSQL superuser credentials.
* **`GHSA-7qwx-x8ff-3px9` (Medium, `2026-06-29`):** Instance-manager status-server control endpoints relied on network isolation rather than operator auth.
* **`GHSA-725c-v6f3-3fwv` (Low, `2026-12-10`):** Monolith import logged source role password verifiers.
* **User pain points:** Forced one-time rolling restarts on major/minor Pod-spec upgrades (`v1.31.0`); `Pooler` custom-auth adjustments for `PUBLIC` `CONNECT` revocation; high severity of `2026` metrics/SQL advisories.

---

## Architectural Trade-offs and Limitations

* **Kubernetes-native HA vs. local embedded state:** CloudNativePG removes Patroni/etcd sidecars for production Postgres on K8s (even verifying failover with `tla/`), yet requires full cluster storage, backups, and Pod-restart hygiene that Sharbh keeps strictly external.
* **Least-privilege DB defaults (`v1.31.0`) vs. upgrade friction:** Revoking `CONNECT` from `PUBLIC` improves baseline security but breaks apps/poolers relying on implicit connection grants.
* **External scope:** Sharbh stores zero local state in Postgres; `srxd` uses embedded SQLite WAL.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Leading `Apache-2.0` PostgreSQL Kubernetes operator (`9,771` stars, `857` forks) backed by formal TLA+ models (`tla/`). | Five `2026` advisories including two Critical (`CVE-2026-44477` metrics RCE, `CVE-2026-55769` `search_path` privesc). |
| Hardened `v1.31.0` default revoking `CONNECT` from `PUBLIC` and active dual-branch maintenance (`v1.31.0`, `v1.30.3`). | Pod-spec changes trigger rolling restarts across every managed cluster (`v1.31.0`). |

| Opportunities | Threats |
| :--- | :--- |
| Formal-spec culture (`tla/`) aligns well with Sharbh's verification standards (`srx-verify`). | Managed cloud Postgres (`RDS`, `Cloud SQL`, `Neon`) removes self-managed operator CVE burden. |
| Offline CRD audits catch missing `.spec.permissions` and pre-`v1.31.0` versions before rollout. | Stateful storage and backup recovery complexity remains demanding on Kubernetes. |

* **Strategic takeaway:** Keep CloudNativePG strictly external `Apache-2.0` `Interop` at `v1.31.0+`, enforcing fixed `search_path`, scrubbed password logging, and human-gated failovers.

---

## Competitive Positioning and TCO

| Dimension | CloudNativePG (`v1.31.0`) | Managed Postgres (`RDS`/`Neon`) | Sharbh Local State (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | Proprietary SaaS | Clean-room `Apache-2.0` core |
| Storage model | K8s PVs + streaming replicas | Cloud-managed storage | Embedded SQLite WAL |
| Pricing / cost | `$0` OSS (+ PV/compute/ops) | Usage/instance billing | `$0` core |
| Idle RAM / footprint | `Unmeasured` (cluster pods) | N/A (hosted) | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Full self-hosted cluster | Not available | Fail-closed local-first default |
| Formal verification | TLA+ models (`tla/`) | Closed internal | `srx-verify` checks |

* **Operational TCO:** Strong for Kubernetes-standardized enterprises avoiding cloud DB lock-in; unnecessary for single-workstation ADE storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **DBA / platform engineer:** Wants HA PostgreSQL on Kubernetes with TLA+-checked failover, clean backups, and `PUBLIC` `CONNECT` revoked (`v1.31.0`).
* **Security engineer:** Wants proof clusters run `v1.31.0+` (mitigating `CVE-2026-44477`, `CVE-2026-55769`, `CVE-2026-55765`) with zero cleartext password logs.
* **Application developer:** Wants validated `Database` `.spec.permissions` and read-only status checks via `kubectl-cnpg`.
* **Switching costs:** High for stateful production DB fleets with WAL archives and custom `Pooler` configs; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in CloudNativePG (`v1.31.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated status-server control endpoint (`GHSA-7qwx-x8ff-3px9`) | Require `v1.31.0+` + network isolation |
| **Tampering** | Missing `search_path` SQL operator override (`CVE-2026-55769`) | Require `v1.31.0+` + fixed `search_path` |
| **Repudiation** | Ad-hoc failover / `fence` command unlogged | Log approvals in `srxd` audit receipts |
| **Information Disclosure** | Passwords in `pg_stat_statements` / import logs (`CVE-2026-55765`, `GHSA-725c-v6f3-3fwv`) | Redact SQL logs; audit imports |
| **Denial of Service** | Unplanned rolling restart hits all clusters (`v1.31.0`) | Stage upgrades outside peak traffic |
| **Elevation of Privilege** | Metrics exporter PG superuser + OS RCE (`CVE-2026-44477`) | Require patched version + least-priv DB roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Metrics exporter RCE (`CVE-2026-44477`) | Critical | Low | DB superuser + pod OS | Version probe | Upgrade to `v1.31.0+`; rotate creds |
| `search_path` SQL privesc (`CVE-2026-55769`) | Critical | Low | DB privilege escalation | Version + SQL audit | Upgrade; pin `search_path` |
| Cleartext passwords in `pg_stat_statements` | High | Medium | Superuser cred leak | Log/audit review | Patch + rotate passwords |
| App breaks after `PUBLIC` `CONNECT` revoke | Medium | Medium | New DB connection errors | Staging drill (`v1.31.0`) | Add explicit `.spec.permissions` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes platform teams, DBAs, and sovereign/air-gap orgs running HA PostgreSQL without vendor-managed RDS/Cloud SQL. |
| **Positioning & Messaging** | Markets the most popular Kubernetes operator for PostgreSQL (`cloudnative-pg.io`, `v1.31.0`) under `Apache-2.0` with `tla/` verification. |
| **Distribution & Acquisition Channels** | Distributed via `cloudnative-pg/cloudnative-pg` (`9,771` stars), `kubectl-cnpg`, Helm/OLM, and CNCF Sandbox channels. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise support offerings (such as EDB) report `Undisclosed` standalone ARR. |
| **Sales Motion & Adoption Loop** | Kubernetes standardization pull replacing fragile StatefulSet scripts and Patroni sidecars. |
| **Ecosystem, Partnerships & Moats** | Category leader (`9,771` stars), formal `tla/` specs, native K8s API control, and CNCF community trust. |
| **Retention, Expansion & Risks** | Very high stateful DB inertia; competes against managed serverless Postgres (`RDS`, `Neon`, `Cloud SQL`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat CloudNativePG strictly as external `Apache-2.0` Postgres-on-K8s `Interop` — keep Sharbh local state in embedded SQLite WAL (`srxd`).
* **Zero-lock-in land-and-expand path:** Audit `Cluster`/`Database`/`.spec.permissions` CRDs offline inside `srx-sandbox` (`srx-verify`) before rollout.
* **Boundary messaging:** Require `v1.31.0+`, honor `PUBLIC` `CONNECT` revocation, scrub SQL/verifier logs, and human-gate failovers and deletes (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CloudNativePG Effective Today

* Leads Kubernetes PostgreSQL operators (`9,771` stars, `Apache-2.0`, `v1.31.0`) with formal `tla/` failover models and secure-by-default `PUBLIC` `CONNECT` revocation.

### 2. How Sharbh Outperforms or Uses It

* **Zero cluster overhead for local state:** Stores ADE state and audit receipts inside embedded pure-Rust SQLite WAL (`srxd`).
* **Offline CRD and version checks:** Validates `Cluster`, `Database` `.spec.permissions`, and `v1.31.0+` floors inside `srx-sandbox` (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Credential-log discipline:** Redacts SQL logs and flags password-verifier leakage patterns (`CVE-2026-55765`, `GHSA-725c-v6f3-3fwv`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated instance-manager control endpoints (`GHSA-7qwx-x8ff-3px9`).
* Running SQL queries with mutable `search_path` (`CVE-2026-55769`) or logging cleartext passwords (`CVE-2026-55765`).
* Allowing unattended agents to trigger production DB failovers or deletions.

---

## Primary Sources

* [cloudnative-pg/cloudnative-pg Repository (Apache-2.0)](https://github.com/cloudnative-pg/cloudnative-pg)
* [CloudNativePG Official Website](https://cloudnative-pg.io)
* [CloudNativePG `v1.31.0` Release Notes](https://github.com/cloudnative-pg/cloudnative-pg/releases/tag/v1.31.0)
* [GHSA-423p-g724-fr39 / CVE-2026-44477 (Metrics Exporter RCE)](https://github.com/cloudnative-pg/cloudnative-pg/security/advisories/GHSA-423p-g724-fr39)
* [GHSA-x8c2-3p4r-v9r6 / CVE-2026-55769 (`search_path` Privesc)](https://github.com/cloudnative-pg/cloudnative-pg/security/advisories/GHSA-x8c2-3p4r-v9r6)
* [GHSA-w3gf-xc94-wvmj / CVE-2026-55765 (Cleartext Passwords in `pg_stat_statements`)](https://github.com/cloudnative-pg/cloudnative-pg/security/advisories/GHSA-w3gf-xc94-wvmj)
* [GHSA-7qwx-x8ff-3px9 (Status-Server Auth)](https://github.com/cloudnative-pg/cloudnative-pg/security/advisories/GHSA-7qwx-x8ff-3px9)
* [GHSA-725c-v6f3-3fwv (Monolith Import Password Verifiers)](https://github.com/cloudnative-pg/cloudnative-pg/security/advisories/GHSA-725c-v6f3-3fwv)

---

## Cross-References

* [Velero Dossier](../velero/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Valkey Dossier](../valkey/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
