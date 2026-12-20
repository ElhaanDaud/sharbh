# Neon

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [neondatabase/neon](https://github.com/neondatabase/neon)
* **Access & License:** `neondatabase/neon` **Apache-2.0**; `neondatabase/mcp-server-neon` **MIT** *(acquired by Databricks in May 2025; managed serverless Postgres and Lakebase are proprietary cloud SaaS)*
* **Language / Stack:** Rust (custom storage engine: pageserver, safekeepers) + C (PostgreSQL compute); TypeScript/Node.js (`mcp-server-neon`); Docker proxy (`neon_local`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Neon** (`neon`, `mcp-server-neon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neondatabase/neon` | SPDX `Apache-2.0` | release `release-proxy-8853` | stars `23,534` | pushed `2026-08-31` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Neon decouples PostgreSQL compute from a custom copy-on-write storage engine written in Rust to enable fast ephemeral database branching.

* **Sub-500 ms copy-on-write branching:** Creates isolated schema-and-data PostgreSQL branches without duplicating full disk snapshots, supporting full upstream PostgreSQL C extensions (unlike Go rewrites such as DoltgreSQL).
* **Agent-facing tooling:** `mcp-server-neon` translates agent requests into Neon Management API calls to create temporary branches, test migrations, and merge or delete them.
* **Ephemeral Docker proxy (`neon_local`):** Exposes `localhost:5432` locally and creates a fresh branch per container from `PARENT_BRANCH_ID`, deleting the branch when the container stops.

---

## Architectural Trade-offs & Limitations

* **Mandatory cloud control plane:** `mcp-server-neon`, managed branching, and `neon_local` require `NEON_API_KEY` and `NEON_PROJECT_ID` against Neon's cloud control plane. Running the Rust storage engine (pageserver + safekeepers) entirely locally without the cloud control plane is operationally heavy and not turnkey.
* **Corporate/SaaS boundary:** Following the May 2025 Databricks acquisition, managed serverless Postgres and Lakebase operate as proprietary SaaS outside strict offline local-first requirements.
* **Docker + Node wrappers:** Local proxy and MCP tooling add Docker and Node.js runtimes outside Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Genuine upstream PostgreSQL compute compatibility (including native C `.so` extensions such as `pgvector`, `PostGIS`, and `pgcrypto`) combined with sub-500 ms copy-on-write branching.
* Fits DB-per-worktree agent migration testing well when a team already runs on Neon Cloud and accepts network egress.

### How Sharbh Outperforms or Uses It
* **Optional `Interop` `DbBranchProvider` backend:** Teams with existing Neon accounts can select Neon behind Sharbh's frozen `DbBranchProvider` trait, explicitly marked **`Degraded` when offline** so solo local mode never hangs waiting on cloud APIs.
* **Offline-capable alternatives:** For strict air-gapped or local-first DB branching without `NEON_API_KEY`, Sharbh pairs `DbBranchProvider` with local SQLite snapshots or optional `Dolt`/`DoltgreSQL` (`Apache-2.0`).
* **Policy and secret isolation:** `NEON_API_KEY` stays behind the host credential-injecting egress proxy; `mcp-server-neon` calls pass through `AgentPolicyGate` and `Cedar` policies so agents can branch and tear down ephemeral branches without touching production parents.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never makes a cloud database control plane (`NEON_API_KEY`) a requirement for local worktree isolation or offline coding sessions.
* Never bundles Neon's pageserver/safekeeper cluster stack inside `srxd`.
* Never places `NEON_API_KEY` inside child worker environments.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
