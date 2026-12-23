# etcd

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [etcd-io/etcd](https://github.com/etcd-io/etcd) *(`etcd.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27`, toolchain `go1.27.5`) CNCF-graduated distributed Raft key-value store (`api/`, `cache/`, `client/v3/`, `etcdctl/`, `etcdutl/`, `server/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **etcd** (`etcd-io/etcd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `etcd-io/etcd` | SPDX `Apache-2.0` | release `v3.7.5` | stars `52,834` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `etcd` server, `etcdctl` client CLI, and `etcdutl` offline snapshot/maintenance utility. |
| **TUI** | None | CLI output and gRPC/HTTP API only. |
| **Desktop GUI** | None | Headless distributed datastore. |
| **IDE** | Partial | Root repo ships `AGENTS.md` and `.devcontainer` for developer workflows. |
| **Web** | None | No built-in admin web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `coreos/etcd` redirects cleanly to `etcd-io/etcd` on GitHub.
* **Synchronized 3-branch maintenance (`2026-12-16`):** Ships `v3.7.5`, `v3.6.18`, and `v3.5.37` simultaneously with per-branch changelogs and upgrade guides.
* **Security & SBOM artifacts:** Maintains first-party `THREAT_MODEL.md`, `security/`, `bill-of-materials.json`, `bill-of-materials.override.json`, and `DCO`.
* **Split client/maintenance binaries:** Separates `etcdctl` (live gRPC client) from `etcdutl` (offline snapshot restore, defrag, and verification).

---

## Core Concepts and Technical Mechanisms

* **Raft consensus state machine:** Replicates strongly consistent key-value mutations, MVCC revisions, leases, and watches across odd-numbered cluster quorums.
* **Kubernetes control-plane backing store:** Serves as the canonical cluster state store for Kubernetes API servers, storing specs, secrets, and RBAC objects.
* **Modular Go workspace (`go.mod` / `go.work`):** Isolates `api/v3`, `cache/v3`, `client/pkg/v3`, `client/v3`, `etcdctl/v3`, `etcdutl/v3`, `pkg/v3`, `server/v3`, and `tests/v3`.
* **Versioned gRPC API & watches:** Supports linearizable reads, transactional compare-and-swap (`Txn`), and streaming prefix watches with compaction cursors.
* **Operational tooling (`etcd.conf.yml.sample`):** Documents TLS/mTLS peer/client auth, quotas, auto-compaction, and snapshot backup schedules.
* **Why Sharbh uses it as Interop:** Sharbh uses embedded pure-Rust storage (`srx-audit.db`) for local ADE state and treats etcd (`Apache-2.0`) strictly as an optional out-of-process `Interop` target for Kubernetes and distributed-systems repos.

```mermaid
flowchart LR
    Ops["Target K8s / Distributed Repo"] --> Sbx["srx-sandbox (etcdctl / etcdutl)"]
    Sbx -.->|"Optional mTLS Interop"| Etcd["etcd v3.7.5 (Apache-2.0)"]
    Etcd --> Raft["Raft Quorum + MVCC Watches"]
    Raft --> Snap["Snapshot / Compaction Maintenance"]
```

---

## Release Notes and Feature Evolution

* **`v3.7.5` (`2026-12-16`, pushed `2026-12-22`, `52,834` stars, `Apache-2.0`):** Latest patch release in the `v3.7` line with full changelog in `CHANGELOG/CHANGELOG-3.7.md` and upgrade notes on `etcd.io/docs/v3.7`.
* **`v3.6.18` (`2026-12-16`):** Synchronized maintenance patch on the `v3.6` release branch.
* **`v3.5.37` (`2026-12-16`):** Synchronized maintenance patch on the `v3.5` release branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module go.etcd.io/etcd/v3`, `go 1.27`, `toolchain go1.27.5`, `LICENSE` (`Apache-2.0`).
* **Local replace modules:** `api`, `cache`, `client/pkg`, `client/v3`, `etcdctl`, `etcdutl`, `pkg`, `server`, `tests`.
* **Config & docs:** `etcd.conf.yml.sample`, `THREAT_MODEL.md`, `GOVERNANCE.md`, `bill-of-materials.json`, `AGENTS.md`.

---

## Developer Workflow Analysis

1. **Read-only inspection default:** Run `etcdctl` status/endpoint/watch checks read-only inside `srx-sandbox` with scoped RBAC credentials.
2. **Gate mutating cluster ops:** Require explicit human confirmation before `put`, `del`, `compact`, or `etcdutl snapshot restore` on shared clusters.
3. **Require mTLS:** Refuse unauthenticated plaintext connections to non-loopback etcd endpoints.
4. **Keep Sharbh core local:** Never require running a Raft quorum for local single-developer ADE state.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `52,834` stars on `etcd-io/etcd` (`Apache-2.0`), release `v3.7.5`.
* **Write/watch throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High-value Kubernetes crown jewel:** Unencrypted etcd stores Kubernetes `Secret` objects in plaintext unless encryption-at-rest is enabled; exposed client ports grant cluster-admin equivalence.
* **Quota exhaustion outage mode:** Exceeding the default DB size quota flips etcd into read-only maintenance alarm mode (`NOSPACE`), halting cluster writes until compacted and defragged.
* **Major-version upgrade risk:** Upstream explicitly warns on every release page to follow versioned upgrade guides (`v3.5 -> v3.6 -> v3.7`) to prevent quorum corruption.
* **User pain points:** Sensitive to disk fsync latency; complex mTLS certificate rotation; `etcdctl` vs `etcdutl` CLI split.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated standard (`52,834` stars, `Apache-2.0`), battle-tested Raft consensus, `THREAT_MODEL.md` + SBOM artifacts, triple-branch releases (`v3.7.5`/`v3.6.18`/`v3.5.37`), and `AGENTS.md`.
* **Weaknesses:** Heavy quorum/fsync operational footprint; unencrypted secrets at rest without extra KMS config; strict sequential upgrade rules.
* **Opportunities:** Clean `Apache-2.0` `Interop` target for Sharbh users inspecting, testing, and operating Kubernetes or distributed-config stacks.
* **Threats:** Competes with embedded SQLite/Kine adapters for lightweight single-node Kubernetes deployments.

---

## Competitive Positioning and TCO

| Dimension | etcd (`v3.7.5`) | Sharbh Local State (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27`) Raft cluster | Embedded pure-Rust SQLite |
| Consistency | Multi-node Raft consensus | Single-node WAL ACID |
| CLI tools | `etcd`, `etcdctl`, `etcdutl` | Unified `srx` CLI |
| Target scale | K8s / distributed control planes | Local developer ADE state |
| Role in Sharbh | Optional cluster `Interop` | Native local persistence |

* **Operational TCO:** Avoids running Raft quorums on developer laptops while supporting production Kubernetes inspection cleanly.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reliable strongly consistent KV storage and prefix watches for Kubernetes and distributed coordination.
* **SRE operator:** Wants clear `etcdctl` health/alarm checks, `etcdutl` snapshot verification, and synchronized patch releases (`v3.7.5`/`v3.6.18`/`v3.5.37`).
* **Security team:** Wants mTLS-only access, RBAC-scoped read-only credentials, encryption-at-rest verification, and SBOM transparency.
* **Switching costs:** Very high inside production Kubernetes control planes; zero for Sharbh core because etcd stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in etcd (`v3.7.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Plaintext peer/client connection | Require mTLS on non-loopback endpoints |
| **Tampering** | Agent runs `put`/`del` on prod quorum | Read-only default + human gate for writes |
| **Repudiation** | Ad-hoc `etcdctl` mutation lacks record | Log commands + targets in `srx-audit.db` |
| **Information Disclosure** | K8s `Secret` values read via prefix get | Redact secret payloads + scope RBAC |
| **Denial of Service** | `NOSPACE` alarm halts cluster writes | Surface quota/alarm checks early |
| **Elevation of Privilege** | Admin client cert exposed to agent | Restrict to read-only RBAC token/cert |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| DB hits quota limit (`NOSPACE`) | Read-only cluster outage | Critical | Alarm probe | Schedule auto-compaction + alert early |
| Direct write sent to prod cluster | K8s state corruption | Critical | Write gate | Require explicit human confirmation |
| Plaintext client port exposed | Full cluster secret leak | Critical | TLS lint | Block non-mTLS remote endpoints |
| Skipped minor version in upgrade | Quorum incompatibility | High | Upgrade check | Enforce sequential `3.5 -> 3.6 -> 3.7` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, CNCF operators, and distributed-systems teams needing strongly consistent coordination storage. |
| **Positioning & Messaging** | Markets the CNCF-graduated, reliable distributed key-value store (`etcd.io`, `v3.7.5`) backing Kubernetes under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `etcd-io/etcd` (`52,834` stars), GitHub releases, CNCF/Kubernetes bundles, container images, and cloud control planes. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` software (`$0`); cloud providers monetize managed Kubernetes control planes. Cloud ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Infrastructure standard pull: adopted automatically everywhere Kubernetes clusters deploy, plus direct use in distributed systems. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated status, unmatched K8s ecosystem lock-in, `THREAT_MODEL.md`, SBOM hygiene, and multi-branch LTS maintenance. |
| **Retention, Expansion & Risks** | Extremely high retention inside K8s; edge/lightweight deployments sometimes substitute Kine/SQLite to reduce ops overhead. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external `etcdctl`/`etcdutl` (`Apache-2.0`) as optional `Interop` for Kubernetes repos while keeping Sharbh local state embedded in pure Rust.
* **Zero-lock-in land-and-expand path:** Let platform teams inspect cluster health, watches, and snapshots safely inside `srx-sandbox` with zero local Raft overhead.
* **Boundary messaging:** Enforce mTLS on remote endpoints, default to read-only inspection, and require human gates before mutating writes or snapshot restores (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes etcd Effective Today

* Sets the distributed consensus standard (`52,834` stars, `Apache-2.0`, `v3.7.5`) with Raft correctness, `THREAT_MODEL.md`, SBOM artifacts, and synchronized 3-branch maintenance (`v3.7.5`/`v3.6.18`/`v3.5.37`).

### How Sharbh Outperforms or Uses It

* **Optional cluster `Interop`:** Runs read-only `etcdctl`/`etcdutl` diagnostics inside `srx-sandbox` for Kubernetes and distributed-systems repos.
* **Zero-quorum local state:** Keeps Sharbh's own ADE persistence simple, fast, and embedded in pure Rust (`srx-audit.db`).
* **Safety guardrails:** Requires mTLS for remote endpoints and human sign-off before mutating writes or restores.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring multi-node Raft consensus daemons for single-developer ADE state.
* Exposing plaintext Kubernetes secret stores to ambient agent shells.
* Executing unreviewed destructive writes against live cluster quorums.

---

## Primary Sources

* [etcd-io/etcd Repository (Apache-2.0)](https://github.com/etcd-io/etcd)
* [etcd Official Website](https://etcd.io)
* [etcd `go.mod`](https://github.com/etcd-io/etcd/blob/main/go.mod)
* [etcd `v3.7.5` Release Notes](https://github.com/etcd-io/etcd/releases/tag/v3.7.5)

---

## Cross-References

* [OpenBao Dossier](../openbao/README.md)
* [Valkey Dossier](../valkey/README.md)
* [Traefik Dossier](../traefik/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
