# Neon

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [neondatabase/neon](https://github.com/neondatabase/neon)
* **Access & License:** Open-source core **Apache-2.0** (`neondatabase/neon`), `mcp-server-neon` **MIT**; managed serverless Postgres and Lakebase are proprietary cloud SaaS (acquired by Databricks in May 2025)
* **Language / Stack:** Rust storage engine (`pageserver`, `safekeepers`, `storage_broker`), C PostgreSQL compute nodes, cloud object storage (`S3`/`Azure Blob`), TypeScript `mcp-server-neon`, Docker `neon_local`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Neon** (`neon`, `mcp-server-neon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neondatabase/neon` | SPDX `Apache-2.0` | release `release-proxy-8853` | stars `23,534` | pushed `2026-08-31` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Neon disaggregates PostgreSQL compute from a custom copy-on-write storage engine written in Rust. This separation delivers serverless autoscaling, scale-to-zero, instant point-in-time recovery, and copy-on-write database branching with full upstream PostgreSQL C extension compatibility.

* **Stateless PostgreSQL compute nodes:** Runs standard PostgreSQL compute processes handling SQL parsing, query planning, and buffer caching while streaming mutations outward as WAL rather than storing durable pages on local disk.
* **Quorum `Safekeepers` (WAL durability):** A WAL proposer inside compute broadcasts records to multiple `Safekeepers` across availability zones; commits succeed once a quorum (such as 2 of 3) persists the WAL durably.
* **Rust `Pageserver` engine:** Consumes WAL asynchronously from `Safekeepers` and materializes immutable copy-on-write 8 KiB database pages on demand via `GetPage@LSN`.
* **256 MiB stripe sharding:** Shards large databases across multiple `Pageservers` in 256 MiB page stripes to scale beyond single-node disk limits.
* **Object-storage durability tier:** Offloads immutable historical layer files asynchronously to S3 or Azure Blob Storage, keeping cloud object latency off the transaction commit path.
* **Copy-on-write branching:** Creates isolated schema-and-data branches by pointing at a parent LSN without copying physical disk bytes, supporting full C `.so` extensions (`pgvector`, `PostGIS`, `pgcrypto`).
* **Point-in-time recovery:** Serves `GetPage@LSN` queries at historical LSNs directly from immutable layer history.
* **Scale-to-zero idle compute:** Suspends idle compute containers while keeping durable WAL and page layers warm on `Pageservers` and object storage.
* **`mcp-server-neon` agent bridge:** Translates `MCP` calls into Neon Management API requests to spawn, inspect, migrate, and delete temporary branches.
* **Docker proxy (`neon_local`):** Exposes `localhost:5432` locally, provisioning one ephemeral cloud branch per container from `PARENT_BRANCH_ID` and deleting it on shutdown.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `neonctl` manages cloud projects/branches; `neon_local` and Rust storage binaries support local/dev stacks. |
| TUI | None | No full-screen TUI client; pairs with `psql` or SQL clients. |
| Desktop GUI | None | No native desktop GUI. |
| IDE | Partial | Integrates with coding agents via `mcp-server-neon` (`MIT`). |
| Web | Full | Neon Cloud Console (proprietary SaaS) manages branches, monitoring, SQL editor, and roles. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Required cloud credentials:** `NEON_API_KEY`, `NEON_PROJECT_ID`, and `PARENT_BRANCH_ID` authenticate `neonctl`, `mcp-server-neon`, and `neon_local` against Neon's cloud control plane.
* **Wire protocol:** Standard PostgreSQL wire protocol (`postgres://`) with pooled and direct connection strings (`-pooler` hostname suffix).
* **Self-host reality:** While `pageserver` and `safekeepers` are `Apache-2.0` Rust crates, operating the full multi-service control plane without Neon Cloud is heavy and non-turnkey for solo laptops.
* **Corporate ownership note:** Acquired by Databricks in May 2025; managed serverless Postgres and Lakebase operate as proprietary cloud offerings.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent / Sharbh DbBranchProvider"] --> MCP["mcp-server-neon / neon_local"]
  MCP --> Compute["Stateless Postgres Compute (GetPage@LSN)"]
  Compute --> Safe["Safekeepers Quorum (WAL Durability)"]
  Safe --> Page["Pageserver (Rust, Immutable Layers + SSD Cache)"]
  Page --> S3["Cloud Object Storage (S3 / Azure Blob)"]
```

* Keeping object storage off the commit path and sharding immutable page layers in Rust makes sub-second database branching practical while requiring cloud control-plane orchestration for turnkey use.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `23,534` GitHub stars, release `release-proxy-8853`, pushed `2026-08-31`, license `Apache-2.0`.
* **Branching latency:** Existing Sharbh notes cite sub-500 ms copy-on-write branching on Neon Cloud; exact latency depends on control-plane RTT and cold-start compute wakeup.
* **Benchmark note:** No local self-hosted `pageserver` + `safekeeper` RSS or throughput benchmark is recorded inside Sharbh.

---

## Architectural Trade-offs, Security & User Pain Points

* **Mandatory cloud control plane:** Turnkey branching (`mcp-server-neon`, `neon_local`) depends on `NEON_API_KEY` and cloud reachability, breaking offline air-gapped laptops.
* **Databricks/SaaS boundary:** Managed serverless Postgres and Lakebase are proprietary cloud SaaS services, creating long-term vendor-policy watch items.
* **Heavy self-hosted cluster:** Operating `pageserver`, `safekeepers`, `storage_broker`, and object storage locally exceeds solo developer machine simplicity.
* **Docker + Node wrappers:** `neon_local` and `mcp-server-neon` add Docker and Node.js runtime dependencies outside Rust.
* **Credential blast radius:** Exposing `NEON_API_KEY` directly to child agent workers risks accidental deletion or mutation of parent/production branches.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* True upstream PostgreSQL compute compatibility (including native C `.so` extensions like `pgvector` and `PostGIS`) paired with fast copy-on-write branching.
* Fits DB-per-worktree migration testing cleanly for teams already running Neon Cloud.
* Clean Rust `Pageserver` architecture demonstrates decoupled WAL durability and immutable layer storage.

### How Sharbh Outperforms or Uses It
* **Optional `Interop` `DbBranchProvider` backend:** Teams with Neon accounts select Neon behind Sharbh's frozen `DbBranchProvider` trait, marked **`Degraded` when offline** so solo local mode never hangs waiting on cloud APIs.
* **Offline-first local alternatives:** Uses local SQLite snapshots or optional `Dolt`/`DoltgreSQL` (`Apache-2.0`) when `Airgap-Local` or offline branching is required without `NEON_API_KEY`.
* **Proxy secret isolation:** Keeps `NEON_API_KEY` strictly inside the host credential-injecting egress proxy and gates `mcp-server-neon` calls through `Cedar` policies blocking writes to production parent branches.

### Structural Weaknesses Sharbh Refuses to Inherit
* No cloud control-plane requirement (`NEON_API_KEY`) for local worktree isolation or offline coding.
* No embedded `pageserver`/`safekeeper` cluster inside `srxd`.
* No raw `NEON_API_KEY` injected into child worker environments.

---

## Primary Sources

* [neondatabase/neon GitHub repository](https://github.com/neondatabase/neon)
* [Neon storage engine architecture documentation](https://neon.tech/docs/introduction/architecture-overview)
* [neondatabase/mcp-server-neon GitHub repository](https://github.com/neondatabase/mcp-server-neon)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
