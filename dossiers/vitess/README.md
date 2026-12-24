# Vitess

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [vitessio/vitess](https://github.com/vitessio/vitess) *(`vitess.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`, `vtprotobuf`) horizontal MySQL sharding and clustering system (`.agents/`, `.claude/`, `changelog/`, `config/`, `data/`, `doc/`, `docker/`, `examples/`, `go/`, `java/`, `misc/`, `proto/`, `scripts/`, `support/`, `test/`, `tools/`, `web/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Vitess** (`vitessio/vitess`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vitessio/vitess` | SPDX `Apache-2.0` | release `v24.0.6` | stars `21,462` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vtctldclient`, `vtgate`, `vttablet`, `vtbackup`, and topology utilities (`go/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Web admin console only (`web/`). |
| **IDE** | Partial | Repository includes `.agents/` and `.claude/` workflow metadata for contributors. |
| **Web** | Full | `vtadmin` React console (`web/`) for keyspace, shard, workflow, and tablet inspection. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Browser-based `vtadmin` access; desktop-oriented layout. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `youtube/vitess` redirects to `vitessio/vitess` on GitHub.
* **Maintenance release line:** Upstream ships `v23.0.9` alongside current `v24.0.6`.
* **Agent metadata in repo:** Source tree tracks `.agents/` and `.claude/` directories.
* **Topology ACL caveat:** `zk2topo` versions before `v24.0.6` applied `world:anyone` ACLs (`GHSA-9c2c-hxwj-c5jr`).

---

## Core Concepts and Technical Mechanisms

* **Horizontal MySQL sharding (`go/`):** Scales MySQL horizontally behind a stateless `VTGate` proxy and per-instance `VTTablet` sidecars.
* **VSchema routing and query planner:** Parses SQL into distributed execution plans across sharded and unsharded keyspaces.
* **Protocol buffers (`proto/`, `vtprotobuf`):** Uses custom fast Go protobuf code generation across gRPC control and tablet RPCs.
* **Online schema and resharding workflows:** Executes `CopySchemaShard`, `Reshard`, and `MoveTables` migrations with minimal write downtime.
* **Topology metadata abstraction (`zk2topo`):** Persists cluster routing metadata in etcd, ZooKeeper, or Consul-compatible backends.
* **Critical `zk2topo` ACL fix (`GHSA-9c2c-hxwj-c5jr`):** Patches `world:anyone` ACL creation in `v24.0.6` that exposed topology data.
* **Strict table ACL fix (`GHSA-q4ch-mhpm-9368`):** High-severity fix in `v24.0.6` closing bypasses in strict table ACL enforcement.
* **Template SQL injection fix (`GHSA-7g75-v57j-2ghw`):** High-severity fix in `v24.0.6` stopping Go template SQLi inside `CopySchemaShard` and `Reshard`.
* **gRPC mTLS client-cert fix (`GHSA-xhx6-rmm2-5h2p`):** High-severity fix in `v24.0.6` hardening verification of extra client certificates.
* **`VTGate` memory-safety fix (`GHSA-g6c2-qp3p-x2w2`):** High-severity fix in `v24.0.6` eliminating a use-after-return buffer bug in `VTGate`.
* **Why Sharbh uses it as Interop:** Sharbh connects to external Vitess `VTGate` endpoints strictly as an optional SQL target (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), never embedding Go sharding daemons inside the ADE.

```mermaid
flowchart LR
    App["App or Sharbh SQL Client"] --> VTG["VTGate v24.0.6 (Apache-2.0)"]
    VTG --> VTT["VTTablet Shards and MySQL"]
    VTG --> Topo["Hardened Topology Store (No world:anyone)"]
```

---

## Release Notes and Feature Evolution

* **`v24.0.6` (`2026-12-02`, `21,462` stars, `2,488` forks, `Apache-2.0`):** Fixed `GHSA-9c2c-hxwj-c5jr` (Critical), `GHSA-q4ch-mhpm-9368` (High), `GHSA-7g75-v57j-2ghw` (High), `GHSA-xhx6-rmm2-5h2p` (High), and `GHSA-g6c2-qp3p-x2w2` (High) on `go 1.27.5`.
* **Maintenance track:** `v23.0.9` serves deployments pinned to the earlier major release line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go/go.mod`):** `vitess.io/vitess`, `go 1.27.5`, `vtprotobuf`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.agents/`, `.claude/`, `changelog/`, `config/`, `data/`, `doc/`, `docker/`, `examples/`, `go/`, `java/`, `misc/`, `proto/`, `scripts/`, `support/`, `test/`, `tools/`, `web/`.
* **Configuration surface:** VSchema JSON, table ACL configs, `vtctld` topology flags, and gRPC mTLS certificate options.
* **Keybindings:** `vtadmin` browser navigation only; CLI has none.

---

## Developer Workflow Analysis

1. **Pin `v24.0.6+` (or `v23.0.9+`):** Eliminate `zk2topo` `world:anyone` ACLs, table ACL bypasses, and `VTGate` memory bugs.
2. **Enforce strict table ACLs and mTLS:** Verify certificate chains (`GHSA-xhx6-rmm2-5h2p`) and protect topology stores from unauthenticated reads.
3. **Restrict resharding tool inputs:** Treat `CopySchemaShard` and `Reshard` parameters as untrusted until validated (`GHSA-7g75-v57j-2ghw`).
4. **Query via standard SQL in Sharbh:** Connect read-only diagnostic clients inside `srx-sandbox` without bundling `vtgate` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,462` stars and `2,488` forks on `vitessio/vitess` (`Apache-2.0`), release `v24.0.6`.
* **QPS, tail latency, and `VTGate` RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-9c2c-hxwj-c5jr` (Critical, patched in `v24.0.6`):** `zk2topo` created `world:anyone` ACLs exposing cluster topology metadata.
* **`GHSA-q4ch-mhpm-9368` (High, patched in `v24.0.6`):** Bypass in strict table ACL enforcement.
* **`GHSA-7g75-v57j-2ghw` (High, patched in `v24.0.6`):** Go template SQL injection in `CopySchemaShard` and `Reshard`.
* **`GHSA-xhx6-rmm2-5h2p` (High, patched in `v24.0.6`):** gRPC mTLS verification flaw with extra client certificates.
* **`GHSA-g6c2-qp3p-x2w2` (High, patched in `v24.0.6`):** Use-after-return buffer bug inside `VTGate`.
* **User pain points:** High operational complexity (topology + `vtctld` + `vtgate` + `vttablet`), MySQL compatibility edge cases, and demanding upgrade hygiene.

---

## Architectural Trade-offs and Limitations

* **Hyperscale MySQL sharding vs. single-node simplicity:** Vitess enables massive horizontal MySQL scale, yet introduces multi-tier proxy, tablet, and topology complexity unwarranted for small apps.
* **External database target:** Sharbh never embeds MySQL or Go sharding proxies inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Battle-tested CNCF-graduated `Apache-2.0` sharding engine (`21,462` stars, `2,488` forks) with online resharding and `vtadmin`. | December `2026` wave of 1 Critical + 4 High advisories across ACLs, SQLi, mTLS, and `VTGate` memory safety. |
| Strong Go protobuf performance (`vtprotobuf`) and active `v24.0.6` / `v23.0.9` patch maintenance. | Heavy multi-daemon architecture (`vtgate`, `vttablet`, `vtctld`, topology) and MySQL dialect quirks. |

| Opportunities | Threats |
| :--- | :--- |
| High-scale SQL target interoperable with Sharbh schema and query review workflows. | [CloudNativePG](../cloudnative-pg/README.md) (`Apache-2.0`) covers PostgreSQL-first teams without MySQL sharding complexity. |
| Early `.agents/`/`.claude/` adoption reflects strong contributor tooling focus. | Serverless/managed MySQL platforms absorb sharding operations for cloud buyers. |

* **Strategic takeaway:** Model Vitess strictly as external `Apache-2.0` `Interop` SQL infrastructure requiring `v24.0.6+` patch posture checks.

---

## Competitive Positioning and TCO

| Dimension | Vitess (`v24.0.6`) | CloudNativePG (`v1.31.0`) | Sharbh Local DB (`duckdb` / `sqlx`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MIT` / `Apache-2.0` |
| Focus | Sharded MySQL cluster | HA PostgreSQL operator | Local embedded analytics/state |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | VSchema + gRPC + MySQL | Postgres extensions + CRDs | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; justified primarily when horizontal MySQL scale outweighs multi-daemon SRE staffing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Staff database engineer:** Wants horizontal MySQL sharding and zero-downtime `Reshard` workflows without app rewrites.
* **SRE / DBA:** Wants connection pooling, strict table ACLs, and centralized `vtadmin` visibility.
* **Application developer:** Wants MySQL wire compatibility behind a single `VTGate` endpoint.
* **Switching costs:** Very high once schemas, VSchemas, and resharded keyspaces carry petabyte-scale workloads.

---

## STRIDE Threat Model

| Category | Risk in Vitess (`v24.0.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | gRPC mTLS extra cert flaw (`GHSA-xhx6-rmm2-5h2p`) | Pin `v24.0.6+` and validate client cert chains |
| **Tampering** | Reshard template SQLi (`GHSA-7g75-v57j-2ghw`) | Treat migration args as untrusted; audit PRs |
| **Repudiation** | Unaudited `vtctldclient` mutations | Gate DDL/reshard operations via `srx-verify` |
| **Information Disclosure** | `zk2topo` `world:anyone` ACL (`GHSA-9c2c-hxwj-c5jr`) | Upgrade to `v24.0.6+`; audit topology ACLs |
| **Denial of Service** | `VTGate` use-after-return bug (`GHSA-g6c2-qp3p-x2w2`) | Require `v24.0.6+`; cap client query timeouts |
| **Elevation of Privilege** | Strict table ACL bypass (`GHSA-q4ch-mhpm-9368`) | Enforce least-privilege DB creds in `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `zk2topo` `world:anyone` ACL (`GHSA-9c2c-hxwj-c5jr`) | Critical | Medium | Topology exposure/tampering | Version + ACL audit | Upgrade to `v24.0.6+`; tighten ACLs |
| Strict table ACL bypass (`GHSA-q4ch-mhpm-9368`) | High | Medium | Unauthorized table access | Version check | Patch to `v24.0.6+`; rotate creds |
| Reshard template SQLi (`GHSA-7g75-v57j-2ghw`) | High | Low | Arbitrary DDL/SQL execution | CLI arg review | Patch and lock workflow inputs |
| `VTGate` use-after-return (`GHSA-g6c2-qp3p-x2w2`) | High | Low | Crash or data corruption | Canary + crash logs | Upgrade to `v24.0.6+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Hyper-growth web companies, SaaS platforms, and fintechs outgrowing single-primary MySQL write limits. |
| **Positioning & Messaging** | Markets CNCF-graduated "Database Clustering System for Horizontal Scaling of MySQL" (`vitess.io`, `v24.0.6`). |
| **Distribution & Acquisition Channels** | Distributed via `vitessio/vitess` (`21,462` stars), CNCF community, Kubernetes operator, and cloud MySQL platforms. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial Vitess cloud vendors report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Pain-driven scaling pull: teams adopt Vitess after hitting MySQL primary saturation and connection limits. |
| **Ecosystem, Partnerships & Moats** | CNCF graduation, `21,462`-star community, and proven hyperscale production pedigree. |
| **Retention, Expansion & Risks** | Extreme data/schema gravity locks in adopters; security patch bursts demand disciplined ops. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Vitess strictly as external `Apache-2.0` `Interop` SQL infrastructure for `srx-verify` and client workflows.
* **Zero-lock-in land-and-expand path:** Run Sharbh locally with lightweight embedded storage while connecting teams to existing `VTGate` endpoints.
* **Boundary messaging:** Require `v24.0.6+` (`GHSA-9c2c-hxwj-c5jr`, `GHSA-q4ch-mhpm-9368`, `GHSA-g6c2-qp3p-x2w2`) and keep Go daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Vitess Effective Today

* Leads `Apache-2.0` horizontal MySQL sharding (`21,462` stars, `v24.0.6`) with online resharding, VSchema routing, and `vtadmin`.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated SQL interop:** Connects read-only to external `VTGate` endpoints inside `srx-sandbox` and flags unpatched clusters (`srx-policy`, `srxd`, `ADR-0008`).
* **Memory-safe core:** Contrasts Sharbh's Rust runtime against Go buffer lifetime bugs (`GHSA-g6c2-qp3p-x2w2`).
* **Zero proxy bloat:** Keeps `vtgate`, `vttablet`, and topology daemons strictly external.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Defaulting topology ACLs to `world:anyone` (`GHSA-9c2c-hxwj-c5jr`).
* Interpolating untrusted workflow inputs into SQL templates (`GHSA-7g75-v57j-2ghw`).
* Returning references to reclaimed buffers on hot query paths (`GHSA-g6c2-qp3p-x2w2`).

---

## Primary Sources

* [vitessio/vitess Repository (Apache-2.0)](https://github.com/vitessio/vitess)
* [Vitess Official Website](https://vitess.io)
* [Vitess `v24.0.6` Release Notes](https://github.com/vitessio/vitess/releases/tag/v24.0.6)
* [GHSA-9c2c-hxwj-c5jr (`zk2topo` `world:anyone` ACL)](https://github.com/vitessio/vitess/security/advisories/GHSA-9c2c-hxwj-c5jr)
* [GHSA-q4ch-mhpm-9368 (Strict Table ACL Bypass)](https://github.com/vitessio/vitess/security/advisories/GHSA-q4ch-mhpm-9368)
* [GHSA-7g75-v57j-2ghw (`CopySchemaShard`/`Reshard` SQLi)](https://github.com/vitessio/vitess/security/advisories/GHSA-7g75-v57j-2ghw)
* [GHSA-xhx6-rmm2-5h2p (gRPC mTLS Extra Client Cert)](https://github.com/vitessio/vitess/security/advisories/GHSA-xhx6-rmm2-5h2p)
* [GHSA-g6c2-qp3p-x2w2 (`VTGate` Use-After-Return)](https://github.com/vitessio/vitess/security/advisories/GHSA-g6c2-qp3p-x2w2)

---

## Cross-References

* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [Strimzi Dossier](../strimzi/README.md)
* [Dolt / DoltgreSQL Dossier](../dolt-doltgresql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
