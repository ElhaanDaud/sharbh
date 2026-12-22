# libSQL

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [tursodatabase/libsql](https://github.com/tursodatabase/libsql) *(transferred from `libsql/libsql`; `turso.tech/libsql`)*
* **Access & License:** Open-source, **MIT** (`LICENSE.md`, `Copyright 2023 the sqld authors`)
* **Language / Stack:** **C** SQLite fork + **Rust** server/SDK workspace (`Cargo.toml`, `libsql-server/`, `libsql-sqlite3/`, `libsql-hrana/`, `libsql-replication/`, `bottomless/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **libSQL** (`tursodatabase/libsql`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tursodatabase/libsql` | SPDX `MIT` | stars `17,492` | pushed `2026-12-16` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `libsql-server` (`sqld`), `libsql-shell`, and `bottomless-cli` S3 backup tool. |
| **TUI** | Partial | Interactive `admin_shell.rs` and `libsql-shell`; no full-screen IDE TUI. |
| **Desktop GUI** | None | Embedded library and headless server daemon. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | HTTP/WebSocket `hrana` protocol (`libsql-hrana`, `h2c.rs`, `hyper-tungstenite`). |
| **Mobile** | Partial | Available via `bindings/` and `libsql-ffi` native C linkage. |
| **Tablet** | Partial | Available via `libsql-ffi` and embedded bindings. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transfer lineage:** Formerly hosted at `libsql/libsql` (live GitHub transfer redirects to `tursodatabase/libsql`).
* **`bottomless` WAL backup crate:** Workspace embeds `bottomless` (`libsql_linked_statically`) and `bottomless-cli` for continuous WAL replication to object storage.
* **`hrana` and `h2c` transport:** `libsql-server/src/` implements `hrana/`, `h2c.rs`, `http/`, `rpc/`, `broadcaster.rs`, `namespace/`, and `heartbeat.rs`.
* **Release cadence divergence:** Repo receives commits through `2026-12-16`, while the latest GitHub release tag remains `libsql-server-v0.24.32` (`2025-02-14`) as Turso shifts greenfield effort to pure-Rust `tursodatabase/turso`.

---

## Core Concepts and Technical Mechanisms

* **Open-contribution SQLite fork:** Maintains `libsql-sqlite3` and `libsql-sys` in C alongside a Rust server/client workspace (`libsql`, `libsql-ffi`, `libsql-server`, `libsql-replication`).
* **Embedded replicas and replication:** `libsql-replication` and `libsql-server/src/replication/` support primary-to-replica WAL frame streaming over HTTP/gRPC.
* **Multi-namespace server:** `libsql-server/src/namespace/` isolates multiple SQLite databases behind one daemon (`auth/`, `schema/`, `migration.rs`, `query_analysis.rs`).
* **Hrana wire protocol:** `libsql-hrana` defines a compact HTTP/WebSocket JSON/protobuf query protocol for edge and serverless runtimes without raw TCP sockets.
* **Static SQLite linking with `bottomless`:** `libsql-server/Cargo.toml` builds `axum` (`0.6.18`), `clap` (`4.0.23`), `hyper-rustls`, and `bottomless` with `libsql_linked_statically`.
* **Why Sharbh uses it as Interop:** libSQL ships a clean `MIT` license and mature C SQLite compatibility, while carrying legacy C code (`libsql-sqlite3`), pinned older crates (`axum 0.6.18`), and git-rev dependencies (`console-subscriber`, `hyper-rustls`); Sharbh keeps core storage clean and uses `libsql` strictly as an optional `Interop` target.

```mermaid
flowchart LR
    App["Target App (SQLite / Hrana)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Sqld["libsql-server v0.24.32 (MIT)"]
    Sqld --> Core["libsql-sqlite3 (C) + Replication"]
    Core --> Bot["bottomless WAL Backup (S3)"]
```

---

## Release Notes and Feature Evolution

* **`libsql-server-v0.24.32` (`2025-02-14`, repo pushed `2026-12-16`, `17,492` stars, `589` forks, `MIT`):** Publishes `libsql-server` installer and Homebrew artifacts.
* **`libsql-server-v0.24.31` (`2025-01-06`):** Prior `libsql-server` maintenance release.
* **`libsql-server-v0.24.30` (`2024-12-17`):** Prior `libsql-server` release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace layout:** `libsql`, `libsql-ffi`, `libsql-hrana`, `libsql-replication`, `libsql-server`, `libsql-shell`, `libsql-sqlite3`, `libsql-sys`, `bottomless`, `bottomless-cli`, `bindings/`, `vendored/`, and `xtask/`.
* **Server modules (`libsql-server/src/`):** `admin_shell.rs`, `auth/`, `broadcaster.rs`, `config.rs`, `connection/`, `database/`, `h2c.rs`, `heartbeat.rs`, `hrana/`, `http/`, `metrics.rs`, `migration.rs`, `namespace/`, `pager.rs`, `query.rs`, `query_analysis.rs`, `replication/`, `rpc/`, and `schema/`.
* **Packaging configs:** Includes `Dockerfile`, `Dockerfile.dev`, `Dockerfile.musl`, `dist-workspace.toml`, `fly.toml`, and `rust-toolchain.toml`.

---

## Developer Workflow Analysis

1. **Choose target mode:** Operator runs embedded `libsql` or launches `libsql-server` (`sqld`) with `libsql-shell` and `bottomless-cli`.
2. **Configure auth and namespaces:** Engineer sets JWT/auth rules (`auth/`) and per-database namespace limits (`namespace/`).
3. **Stream replicas:** Edge workers connect via `libsql-hrana` or embedded replica sync (`libsql-replication`).
4. **Plan future transition:** Track pure-Rust `tursodatabase/turso` for greenfield deployments as `libsql-server` release tags slow.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,492` stars, `589` forks, and `532` open issues on `tursodatabase/libsql` (`MIT`); latest server tag `libsql-server-v0.24.32` (`2025-02-14`).
* **Runtime benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Stale crate pins and git revs:** `libsql-server/Cargo.toml` pins older `axum 0.6.18`, `bincode 1.3.3`, and git-rev dependencies (`console-subscriber`, `hyper-rustls`), increasing audit burden.
* **C memory-safety boundary:** `libsql-sqlite3` inherits C SQLite's memory-safety attack surface when parsing untrusted queries or extensions.
* **Release-tag stagnation:** Over `22` months since the last tagged `libsql-server-v0.24.32` release (`2025-02-14`), despite sporadic repo commits (`2026-12-16`).
* **User pain points:** `532` open issues; attention splitting toward pure-Rust `tursodatabase/turso`; complex static build matrix (`libsql-sqlite3` + `bottomless`).

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`17,492` stars), proven SQLite compatibility, `hrana` edge protocol, multi-namespace `sqld`, and `bottomless` S3 WAL backup.
* **Weaknesses:** C-heavy `libsql-sqlite3` core, aging server dependency pins (`axum 0.6.18`, git-rev `hyper-rustls`), and stalled tagged releases since `2025-02`.
* **Opportunities:** Useful `Interop` target for existing SQLite/Turso Cloud deployments while evaluating pure-Rust `turso` long term.
* **Threats:** Upstream momentum has clearly shifted toward `tursodatabase/turso` (`v0.9.0-pre.9`, pure Rust).

---

## Competitive Positioning and TCO

| Dimension | libSQL (`v0.24.32`) | Sharbh Core Storage (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Core engine | C fork (`libsql-sqlite3`) + Rust `sqld` | Pure Rust (zero C fork maintenance) |
| Server tag age | `2025-02-14` (`v0.24.32`) | Active `VERSION` discipline |
| Edge protocol | `libsql-hrana` (HTTP/WS) | Native `srx-relay` / `MCP` |
| WAL backup | `bottomless` (S3) | First-party audit ledger snapshots |
| Role in Sharbh | Optional `Interop` target | Primary core persistence |

* **Operational TCO:** Treating `libsql` as an optional `Interop` target supports legacy libSQL users without dragging C SQLite forks or outdated `axum 0.6.18` crates into Sharbh's workspace.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge engineer:** Wants SQLite-compatible embedded replicas with `hrana` HTTP/WebSocket access and `bottomless` S3 backups.
* **Platform operator:** Wants multi-namespace `sqld` hosting with `admin_shell.rs` inspection and `metrics.rs` visibility.
* **Security team:** Wants dependency hygiene and prefers moving away from git-rev crate pins and aging `axum 0.6.18`.
* **Switching costs:** Low; SQLite format compatibility eases movement between SQLite, `libsql`, and pure-Rust `turso`.

---

## STRIDE Threat Model

| Category | Risk in libSQL (`v0.24.32`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Weak auth config on `sqld` or `admin_shell.rs` | Require scoped auth tokens on loopback/TLS |
| **Tampering** | Malicious SQL or replica frame corruption | Verify replication checksums and isolate paths |
| **Repudiation** | Unlogged direct `libsql-shell` edits | Record schema changes in `srx-audit.db` |
| **Information Disclosure** | Exposed `bottomless` S3 bucket or namespace leak | Encrypt backups and enforce namespace ACLs |
| **Denial of Service** | Unbounded query against C SQLite engine | Enforce query timeout inside `srx-sandbox` |
| **Elevation of Privilege** | Outdated git-rev `hyper-rustls` or C extension | Never embed `libsql-server` inside `srx` core |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unpatched CVE in stale `v0.24.32` deps | Remote exploit risk | High | `cargo audit` | Isolate externally; prefer `turso` for new apps |
| `bottomless` backup lags primary WAL | Data loss on crash | High | Replication lag metric | Alert on WAL upload backlog |
| C SQLite extension crash in `libsql-sys` | Process abort | Medium | Exit status | Disable dynamic extensions by default |
| Upstream shift to `turso` slows bugfixes | Maintenance debt | Medium | Release cadence check | Plan migration path to pure-Rust `turso` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge, serverless, and backend engineers seeking SQLite-compatible embedded replicas, HTTP/WebSocket queries (`hrana`), and S3 WAL backups (`bottomless`). |
| **Positioning & Messaging** | Markets an open-source, open-contribution SQLite fork (`turso.tech/libsql`) with multi-namespace `sqld` hosting and replication under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `tursodatabase/libsql` (`17,492` stars, `589` forks, `libsql-server-v0.24.32`), Homebrew, shell installers, `bindings/`, and Docker images. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source fork and `libsql-server` (`$0`). Managed Turso Cloud pricing and commercial ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up SQLite developer adoption via `hrana` edge connectors and embedded replicas, funneling hosted multi-region deployments toward Turso Cloud. |
| **Ecosystem, Partnerships & Moats** | Drop-in SQLite format compatibility, `bottomless` S3 WAL backup, and existing `libsql-ffi` / `bindings/` adoption across edge platforms. |
| **Retention, Expansion & Risks** | Aging tagged server releases (`v0.24.32` from `2025-02-14`), C-fork maintenance, and pinned older crates (`axum 0.6.18`, git-rev `hyper-rustls`) shift momentum to `tursodatabase/turso`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support existing `libsql` deployments strictly as optional external `Interop` without embedding `libsql-sqlite3` C forks or `libsql-server` crates in Sharbh core.
* **Zero-lock-in land-and-expand path:** Let SQLite teams run tests inside `srx-sandbox` with audit receipts in `srx-audit.db` while tracking pure-Rust `tursodatabase/turso` for future post-`1.0` evaluation.
* **Boundary messaging:** Refuse legacy `axum 0.6` and git-rev forks inside Sharbh's `Edition 2024` pure-Rust dependency tree (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes libSQL Effective Today

* Combines `MIT`-licensed SQLite compatibility (`17,492` stars), embedded replicas, the `hrana` HTTP/WebSocket protocol, multi-namespace `sqld`, and `bottomless` S3 WAL backups.

### How Sharbh Outperforms or Uses It

* **Zero C-fork debt:** Keeps Sharbh's core free of `libsql-sqlite3` C forks and aging `libsql-server` crate pins (`axum 0.6.18`, git-rev `hyper-rustls`).
* **Optional legacy `Interop`:** Connects to existing `libsql` deployments when requested by user repos, while tracking pure-Rust `tursodatabase/turso` for future evaluation.
* **Clean release hygiene:** Avoids long-stale tagged releases (`v0.24.32` from `2025-02-14`) on critical infrastructure.

### Structural Weaknesses Sharbh Refuses to Inherit

* Pinning production servers to outdated `axum 0.6` and git-rev forks (`hyper-rustls`, `console-subscriber`).
* Carrying a C SQLite fork inside a pure-Rust ADE workspace.
* Allowing a 22-month gap between tagged server releases on active repos.

---

## Primary Sources

* [tursodatabase/libsql Repository (MIT)](https://github.com/tursodatabase/libsql)
* [libSQL `LICENSE.md`](https://github.com/tursodatabase/libsql/blob/main/LICENSE.md)
* [libSQL `libsql-server/Cargo.toml`](https://github.com/tursodatabase/libsql/blob/main/libsql-server/Cargo.toml)
* [libSQL Official Docs](https://turso.tech/libsql)

---

## Cross-References

* [Turso Dossier](../turso/README.md)
* [PGlite Dossier](../pglite/README.md)
* [SurrealDB Dossier](../surrealdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
