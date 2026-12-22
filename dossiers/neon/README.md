# Neon

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [neondatabase/neon](https://github.com/neondatabase/neon)
* **Access & License:** Open-source core **Apache-2.0** (`neondatabase/neon`), `mcp-server-neon` **MIT**; managed serverless Postgres and Lakebase are proprietary cloud SaaS (acquired by Databricks in May 2025)
* **Language / Stack:** Rust storage engine (`pageserver`, `safekeepers`, `storage_broker`), C PostgreSQL compute nodes, cloud object storage (`S3`/`Azure Blob`), TypeScript `mcp-server-neon`, Docker `neon_local`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Neon** (`neon`, `mcp-server-neon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neondatabase/neon` | SPDX `Apache-2.0` | release `release-proxy-8853` | stars `23,538` | pushed `2026-08-31` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `neonctl` controls cloud projects/branches; `neon_local` and Rust storage bins serve dev stacks. |
| **TUI** | None | No full-screen TUI; pairs with `psql` or SQL clients. |
| **Desktop GUI** | None | No native desktop GUI. |
| **IDE** | Partial | Connects to coding agents through `mcp-server-neon` (`MIT`). |
| **Web** | Full | `Neon Cloud` Console (proprietary SaaS) manages branches, monitoring, SQL, and roles. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Required cloud credentials:** `NEON_API_KEY`, `NEON_PROJECT_ID`, and `PARENT_BRANCH_ID` authenticate `neonctl`, `mcp-server-neon`, and `neon_local`.
* **Wire protocol:** Standard `postgres://` URLs with direct and pooled (`-pooler` suffix) endpoints.
* **Self-host reality:** `pageserver` and `safekeepers` are `Apache-2.0` Rust crates, yet full self-hosting is heavy for solo laptops.
* **Ownership note:** Acquired by `Databricks` in May `2025`; managed serverless Postgres and `Lakebase` run as proprietary SaaS.

---

## Core Concepts and Technical Mechanisms

`Neon` (`release-proxy-8853`, `Apache-2.0` storage core, `MIT` `mcp-server-neon`) splits stateless `PostgreSQL` compute from a `Rust` copy-on-write storage engine for instant branching, scale-to-zero, and full `C` extension compatibility.

* **Stateless `PostgreSQL` compute:** Runs standard `PG` compute processes streaming `WAL` outward instead of storing durable pages locally.
* **Quorum `Safekeepers`:** Broadcasts `WAL` records across AZs; commits complete once a quorum (`2` of `3`) persists them durably.
* **`Rust` `Pageserver` engine:** Consumes `WAL` asynchronously and serves `8 KiB` CoW pages on demand via `GetPage@LSN`.
* **`256 MiB` stripe sharding:** Shards large databases across `Pageservers` in `256 MiB` stripes beyond single-disk limits.
* **Object-storage durability:** Offloads immutable layer files to `S3` or `Azure Blob` off the commit latency path.
* **Copy-on-write branching:** Creates isolated schema+data branches by referencing a parent `LSN` with full `pgvector`/`PostGIS`/`pgcrypto` `.so` support.
* **Point-in-time recovery:** Serves `GetPage@LSN` queries at past `LSN`s straight from immutable layer history.
* **Scale-to-zero compute:** Suspends idle compute pods while keeping `WAL` and layers warm in storage.
* **`mcp-server-neon` bridge:** Maps `MCP` calls to Management `API` requests to create, inspect, migrate, and delete branches (`MIT`).
* **Docker `neon_local` proxy:** Exposes `localhost:5432` backed by an ephemeral cloud branch destroyed on shutdown.

```mermaid
flowchart LR
  Agent["Coding Agent / Sharbh DbBranchProvider"] --> MCP["mcp-server-neon / neon_local"]
  MCP --> Compute["Stateless Postgres Compute (GetPage@LSN)"]
  Compute --> Safe["Safekeepers Quorum (WAL Durability)"]
  Safe --> Page["Pageserver (Rust, Immutable Layers + SSD Cache)"]
  Page --> S3["Cloud Object Storage (S3 / Azure Blob)"]
```

---

## Release Notes and Feature Evolution

* **`Databricks` acquisition (May `2025`):** Kept `neondatabase/neon` `Apache-2.0` while evolving managed serverless Postgres and `Lakebase` SaaS.
* **`release-proxy-8853` (`23,534` stars, pushed `2026-08-31`):** Active `Apache-2.0` core alongside `MIT` `mcp-server-neon` and `neon_local`.
* **Sharbh intake status (verified `2026-12-20`):** Optional `DbBranchProvider` **`Interop`** backend marked `Degraded` offline.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `NEON_API_KEY` | Secret | Authenticates Management `API` | Sealed in host egress proxy |
| `NEON_PROJECT_ID` | Config | Scopes target project | Pinned in `DbBranchProvider` |
| `PARENT_BRANCH_ID` | Env var | Base `LSN` for ephemeral branch | Protected against writes |
| `-pooler` hostname | DSN | Selects pooled `PG` endpoint | Standard `postgres://` |
| Offline mode flag | Sharbh | Marks Neon `Degraded` offline | Falls back to `SQLite`/`Dolt` |

---

## Developer Workflow Analysis

1. **Select `DbBranchProvider`:** Teams with Neon accounts opt in behind Sharbh's frozen `DbBranchProvider` trait.
2. **Seal `NEON_API_KEY`:** Host egress proxy injects credentials so worker shells never read raw `API` keys.
3. **Branch per worktree:** Spawn an ephemeral child branch from `PARENT_BRANCH_ID` with `Cedar` blocking writes to prod parents.
4. **Test migrations + `.so` exts:** Run `pgvector`/`PostGIS` integration tests against real `PostgreSQL` wire protocol.
5. **Degrade gracefully offline:** Solo offline mode switches cleanly to `SQLite` snapshots or `Dolt`/`DoltgreSQL`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `23,534` GitHub stars, release `release-proxy-8853`, pushed `2026-08-31`, license `Apache-2.0`.
* **Branching latency:** Existing Sharbh notes cite `<500 ms` CoW branching on `Neon Cloud`; exact timing hinges on control-plane RTT and compute wake.
* **Benchmark note:** Sharbh records no local self-hosted `pageserver` + `safekeeper` RSS or throughput benchmark (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory cloud control plane:** Turnkey branching (`mcp-server-neon`, `neon_local`) needs `NEON_API_KEY` and internet, breaking offline laptops.
* **`Databricks`/SaaS boundary:** Managed serverless Postgres and `Lakebase` are proprietary SaaS with long-term policy watch items.
* **Heavy self-hosted cluster:** Operating `pageserver`, `safekeepers`, `storage_broker`, and object storage exceeds laptop simplicity.
* **`Docker` + `Node` wrappers:** `neon_local` and `mcp-server-neon` add `Docker` and `Node.js` outside pure Rust.
* **Credential blast radius:** Exposing `NEON_API_KEY` to workers risks deleting or mutating parent/production branches.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `release-proxy-8853` as of `2026-12-20`; `NEON_API_KEY` blast radius stays top risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Full `PostgreSQL` + `C` `.so` compatibility; fast CoW branching (`23,534` stars, `Apache-2.0` core); `MIT` `mcp-server-neon`. |
| **Weaknesses** | Cloud control-plane dependency (`NEON_API_KEY`); heavy self-host cluster; `Docker`/`Node` wrappers; proprietary SaaS layer. |
| **Opportunities** | Plug behind `DbBranchProvider` for DB-per-worktree `PG` testing with offline `Dolt`/`SQLite` fallback (`FF-DB-004`). |
| **Threats** | `NEON_API_KEY` leaking to workers and deleting prod branches, or offline work hanging on cloud calls. |

### Strategic Takeaways

* **SO:** Expose `Neon` behind Sharbh's frozen `DbBranchProvider` trait, marked `Degraded` when offline (`FF-DB-004`).
* **WO:** Default offline/air-gapped branching to local `SQLite` snapshots or `Dolt`/`DoltgreSQL` (`Apache-2.0`) (`ADR-0001`, `ADR-0002`).
* **ST:** Seal `NEON_API_KEY` inside the host egress proxy and block parent/prod writes with `Cedar` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never embed `pageserver`/`safekeepers` inside `srxd` or require cloud `API` keys for solo work (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Neon` (`Apache-2.0` + SaaS `Interop`) | `Dolt` / `DoltgreSQL` (`Apache-2.0`) | `SQLite` Snapshot (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` core + SaaS billing | `Apache-2.0` (`$0` self-host) | Public domain / `MIT` (`$0`) | Local-first |
| **Idle Footprint** | Cloud scale-to-zero / heavy cluster | Local Go DB server | Zero daemon (file copy) | `<50 MB` idle `srxd` |
| **Offline / Air-Gap** | `Degraded` offline (`NEON_API_KEY`) | Full offline local | Full `AirgapLocal` | Never hangs |
| **PG `.so` Parity** | Full `pgvector`/`PostGIS`/`pgcrypto` | Partial PG wire parity | N/A (`SQLite` dialect) | Pluggable trait |
| **Sharbh Status** | Optional `DbBranchProvider` | Companion offline target | Built-in local default | Sealed proxy key |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Postgres App Dev** | Branch real `PG` + `pgvector` per PR. | Local Docker clones eat disk. | Zero; reuse `Neon Cloud`. | `DbBranchProvider` plug-in. |
| **Security Engineer** | Stop rogue prod branch deletes. | Raw `NEON_API_KEY` in workers. | Low; seal key in proxy. | `Cedar` parent-write block. |
| **Offline Developer** | Test migrations with no internet. | Cloud control plane hangs. | Zero; `Degraded` fallback. | Local `SQLite`/`Dolt`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Worker overrides `PARENT_BRANCH_ID`. | Pinned project/parent config. | Lock parent ID in host trust root. |
| **Tampering** | Agent migrates prod parent branch. | Ephemeral child branches. | Deny parent writes via `Cedar`. |
| **Repudiation** | Disputed branch delete/merge. | Cloud audit logs. | Record branch ID + `LSN` in receipt. |
| **Information Disclosure** | `NEON_API_KEY` leaks in child env. | Host egress proxy. | Zero raw keys inside sandboxes. |
| **Denial of Service** | Orphan branches drain cloud quota. | `neon_local` shutdown cleanup. | Add TTL reap inside `DbBranchProvider`. |
| **Elevation of Privilege** | Over-scoped org `API` key used. | Project-scoped tokens. | Issue least-privilege branch tokens. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prod/parent branch mutated** | Critical | Low | Data loss / outage | `Cedar` parent guard | Restore via `GetPage@LSN` PITR. |
| **`NEON_API_KEY` leaked in env** | Critical | Medium | Full project takeover | Secret scan / proxy rule | Rotate key; seal off-guest. |
| **Offline laptop hangs on cloud** | Medium | High | Stalled local loop | `Degraded` probe flag | Auto-switch to `SQLite`/`Dolt`. |
| **Orphaned cloud branch billing** | Medium | High | Extra SaaS charges | Branch TTL monitor | Delete branches on worktree close. |
| **Cold compute wake delay** | Low | Medium | Slow first test query | Query timer log | Warm branch during build phase. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | PostgreSQL app teams, preview-environment builders, and AI agent platforms that need CoW database branches with full `pgvector` and `PostGIS` parity. |
| **Positioning & Messaging** | Markets serverless `PostgreSQL` (`release-proxy-8853`, `23,538` stars) separating stateless compute from a `Rust` `Pageserver` and `Safekeepers` storage engine for `<500 ms` branching. |
| **Distribution & Acquisition Channels** | Acquires developers through `neondatabase/neon` (`Apache-2.0`), `MIT` `mcp-server-neon`, `neonctl`, Docker `neon_local`, and `Neon Cloud` (`Databricks` `Lakebase` SaaS). |
| **Pricing, Packaging & Monetization** | Pairs an `Apache-2.0` storage core with proprietary `Neon Cloud` and `Lakebase` SaaS billing (`Databricks`, May `2025`); exact plan rates stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses developer PLG: connect via `postgres://`, wire `mcp-server-neon` or `neon_local`, spawn ephemeral branches from `PARENT_BRANCH_ID`, and scale usage. |
| **Ecosystem, Partnerships & Moats** | Builds moat via `GetPage@LSN` CoW storage, `256 MiB` stripe sharding, native `.so` extensions, `MIT` `MCP` tooling, and `Databricks` distribution. |
| **Retention, Expansion & Risks** | Retains teams through instant `PG` branch previews; mandatory `NEON_API_KEY` cloud connectivity, heavy self-hosting, and key blast radius hurt offline solo workflows. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose `Neon` (`Interop`) exclusively behind Sharbh's frozen `DbBranchProvider` trait (`FF-DB-004`), marked `Degraded` offline so solo local sessions never hang.
* **Zero-lock-in land-and-expand path:** Default offline worktree branches to `SQLite` snapshots and `Dolt`/`DoltgreSQL` (`ADR-0001`–`ADR-0003`). Seal `NEON_API_KEY` inside the `srx-sandbox` host egress proxy with `Cedar` parent-branch locks (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Boundary messaging:** Sharbh never embeds `pageserver`/`safekeepers` inside `srxd` (`ADR-0006`, `ADR-0008`) or forces `NEON_API_KEY` cloud reliance, keeping `Neon` purely optional for real `PG` `.so` tests.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* True upstream `PostgreSQL` compute compatibility (`pgvector`, `PostGIS`, `C` `.so` extensions) paired with fast CoW branching.
* Fits DB-per-worktree migration tests cleanly for teams already on `Neon Cloud`.
* Clean `Rust` `Pageserver` architecture showing decoupled `WAL` durability and immutable layer storage.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` `DbBranchProvider` backend:** Teams on Neon select it behind Sharbh's frozen `DbBranchProvider` trait, marked `Degraded` offline so solo local mode never hangs (`ADR-0001`, `ADR-0006`, `FF-DB-004`).
* **Offline-first local alternatives:** Uses local `SQLite` snapshots or optional `Dolt`/`DoltgreSQL` (`Apache-2.0`) when `AirgapLocal` or offline branching needs zero `NEON_API_KEY` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Proxy secret isolation:** Keeps `NEON_API_KEY` inside the `srx-sandbox` host egress proxy and gates `mcp-server-neon` via `Cedar` blocking writes to prod parent branches (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No cloud control-plane requirement (`NEON_API_KEY`) for local worktree isolation or offline coding.
* No embedded `pageserver`/`safekeeper` cluster inside `srxd`.
* No raw `NEON_API_KEY` injected into child worker envs.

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
