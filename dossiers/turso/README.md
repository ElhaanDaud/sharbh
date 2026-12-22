# Turso

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [tursodatabase/turso](https://github.com/tursodatabase/turso) *(transferred from `tursodatabase/limbo`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** SQLite-compatible embedded SQL database with experimental Postgres wire frontend (`Cargo.toml`, `core/`, `cli/`, `sqlite/`, `postgres/`, `bindings/`, `testing/simulator/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Turso** (`tursodatabase/turso`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tursodatabase/turso` | SPDX `MIT` | release `v0.8.4` | stars `25,647` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `turso_cli` Rust binary (`cli/main.rs`, `cli/dot_command.rs`, `cli/mvcc_repl.rs`, `cli/sync_server.rs`, `cli/mcp_server.rs`). |
| **TUI** | Partial | Interactive SQL REPL and MVCC REPL (`cli/mvcc_repl.rs`); no full-screen IDE TUI. |
| **Desktop GUI** | None | Embedded library, CLI, and optional sync/Postgres servers. |
| **IDE** | Partial | Built-in `cli/mcp_server.rs` exposes MCP server tooling for coding agents. |
| **Web** | Partial | WebAssembly topic and JavaScript bindings (`@tursodatabase/database`, `bindings/javascript`). |
| **Mobile** | Partial | Ships `bindings/react-native` alongside `bindings/c` and `bindings/java`. |
| **Tablet** | Partial | Available via `bindings/react-native` and mobile FFI bindings. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in MCP server:** `cli/mcp_server.rs` adds native Model Context Protocol access directly in the `turso_cli` binary.
* **Transfer lineage:** Formerly developed as `tursodatabase/limbo` (live GitHub transfer redirects `tursodatabase/limbo` to `tursodatabase/turso`).
* **Multi-language SDK surface:** `bindings/` ships `c`, `dotnet`, `go`, `java`, `javascript` (plus `javascript/sync`), `python` (`pyturso`), `react-native`, `rust`, and `tcl`.
* **Differential simulator:** `testing/simulator/` and `testing/stress/` validate engine invariants alongside `COMPAT.md` (tracking SQLite `3.50.4`).

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust SQLite re-implementation:** `core/`, `ast/`, `sqlite/frontend`, and `sqlite/parser` target SQLite `3.50.4` compatibility (`sqlite_version()`, `sqlite3_libversion()` in `COMPAT.md`).
* **Experimental Postgres wire frontend:** Workspace includes `postgres/scanner`, `postgres/parser`, `postgres/catalog`, `postgres/frontend`, `postgres/server`, `postgres/client`, `postgres/regress`, and `postgres/dump-fuzzer`.
* **Incremental View Maintenance (IVM):** `IVM_COMPAT.md` documents experimental `CREATE MATERIALIZED VIEW` support that updates materialized views inside the same write transaction behind an experimental views flag.
* **Built-in extensions workspace:** Ships `extensions/completion`, `extensions/core`, `extensions/crypto`, `extensions/csv`, `extensions/ipaddr`, `extensions/regexp`, and `extensions/fuzzy`.
* **Built-in MVCC and sync CLI:** `cli/mvcc_repl.rs` and `cli/sync_server.rs` support local MVCC inspection and database sync workflows alongside `serverless/rust`.
* **Why Sharbh uses it as Interop:** While Turso carries a clean `MIT` license and pure-Rust engine, its `v0.9.0-pre.9` prerelease train and experimental Postgres/IVM surfaces remain pre-`1.0`; Sharbh tracks it as an `Interop` target and future storage evaluation candidate instead of replacing proven core storage today.

```mermaid
flowchart LR
    App["Target App / Agent"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop / MCP"| Cli["turso_cli (MIT Rust)"]
    Cli --> Sql["sqlite/frontend (3.50.4) + postgres/frontend"]
    Sql --> Core["core/ Engine + Experimental IVM"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.0-pre.9` (`2026-12-07`, pushed `2026-12-22`, `25,647` stars, `1,628` forks, `MIT`):** Publishes `turso_cli 0.9.0-pre.9` prerelease installer binaries.
* **`v0.9.0-pre.8` (`2026-12-02`):** Continues rapid `v0.9.0-pre` stabilization train across core, CLI, and bindings.
* **`v0.9.0-pre.6` (`2026-11-20`):** Ships alongside `v0.8.4` stability fixes (`rustls 0.23.45` TLS 1.3 hardening and `UPSERT DO UPDATE` before-image fix).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace layout (`Cargo.toml`):** Rust resolver `2`, `MIT` license (`LICENSE.md`), members spanning `ast`, `core`, `cli`, `sqlite/*`, `postgres/*`, `extensions/*`, `bindings/*`, `serverless/*`, `testing/simulator`, and `testing/stress`.
* **Compatibility docs:** `COMPAT.md` tracks deviations from SQLite `3.50.4`; `IVM_COMPAT.md` defines the narrower SQL subset supported by experimental materialized views.
* **CLI modules (`cli/`):** `app.rs`, `commands/`, `config/`, `dot_command.rs`, `mcp_server.rs`, `mvcc_repl.rs`, `opcodes_dictionary.rs`, and `sync_server.rs`.

---

## Developer Workflow Analysis

1. **Install library or CLI:** Engineer adds the `turso` crate, `@tursodatabase/database`, `pyturso`, or installs `turso_cli`.
2. **Test SQLite `3.50.4` queries:** Runs embedded SQL workloads validated against `COMPAT.md` limitations.
3. **Trial optional extensions:** Enables `extensions/fuzzy`, `extensions/regexp`, `extensions/crypto`, or experimental IVM materialized views when needed.
4. **Attach agents carefully:** Exposes `cli/mcp_server.rs` only over scoped, sandboxed database paths.

---

## Empirical Metrics and Benchmarks

* **Compatibility target:** SQLite `3.50.4` differential testing (`COMPAT.md`); repo ships `benches/` and `PERF.md`, `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `25,647` stars, `1,628` forks, and `2,288` open issues on `tursodatabase/turso` (`MIT`), prerelease `v0.9.0-pre.9`.

---

## Security Posture, CVEs, and User Pain Points

* **Pre-`1.0` maturity:** Active `v0.9.0-pre.x` releases and `2,288` open issues reflect rapid development; `IVM_COMPAT.md` and the Postgres frontend are explicitly marked experimental.
* **TLS and memory safety:** `v0.8.4` bumped `rustls` to `0.23.45` to reject misaligned TLS 1.3 handshake messages; pure-Rust core removes C SQLite memory-safety risks.
* **MCP server exposure:** Built-in `cli/mcp_server.rs` must stay restricted to read-only or approved schema mutations when driven by autonomous agents.
* **User pain points:** `2,288` open issues; compatibility gaps relative to mature C SQLite (`3.50.4`) on niche `PRAGMA` and SQL edge cases; experimental IVM rejects unsupported `SELECT` forms.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license, pure-Rust SQLite-compatible core (`25,647` stars), differential simulator (`testing/simulator`), `9` language bindings, built-in `mcp_server.rs`, and experimental Postgres frontend.
* **Weaknesses:** Pre-`1.0` (`v0.9.0-pre.9`), `2,288` open issues, and experimental status for both IVM and Postgres wire protocol.
* **Opportunities:** Strong future candidate to evaluate behind a Sharbh trait once `1.0` stability arrives, removing C SQLite build complexity.
* **Threats:** C SQLite and `libsql` retain broader production battle-testing and plugin ecosystems today.

---

## Competitive Positioning and TCO

| Dimension | Turso (`v0.9.0-pre.9`) | Sharbh Core Storage (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Implementation | Pure Rust (`resolver = "2"`) | Pure Rust (`Edition 2024`, `resolver = "3"`) |
| SQL target | SQLite `3.50.4` + exp. Postgres | First-party trait-wrapped persistence |
| Maturity | Pre-`1.0` (`v0.9.0-pre.9`) | Spec and progressive rollout |
| Agent protocol | Built-in `cli/mcp_server.rs` | Policy-gated Sharbh MCP broker |
| Role in Sharbh | Optional `Interop` / future eval | Primary audit and state ledger |

* **Operational TCO:** Avoids premature pre-`1.0` migration churn in Sharbh's core while allowing teams to target `turso` cleanly on external Rust, JS, or Python projects.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust engineer:** Wants a pure-Rust `MIT` embedded SQL database (`turso` crate) without linking C SQLite toolchains.
* **Platform team:** Wants multi-language bindings (`bindings/javascript`, `bindings/python`, `bindings/go`, `bindings/rust`) sharing one SQLite-compatible format.
* **Data operator:** Wants experimental IVM materialized views and `testing/simulator` deterministic validation.
* **Switching costs:** Low; SQLite `3.50.4` compatibility makes migrating between SQLite and Turso straightforward for standard schemas.

---

## STRIDE Threat Model

| Category | Risk in Turso (`v0.9.0-pre.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `sync_server.rs` or `postgres/server` | Bind local servers to loopback with token auth |
| **Tampering** | Agent uses `mcp_server.rs` to drop tables | Gate mutating SQL behind approval policy |
| **Repudiation** | Ad-hoc REPL writes leave no audit trail | Record SQL receipts in `srx-audit.db` |
| **Information Disclosure** | Exposed DB file leaks sensitive rows | Scope DB paths strictly inside CoW worktree |
| **Denial of Service** | Experimental IVM/query hits panic or loop | Run tests under `srx-sandbox` timeouts |
| **Elevation of Privilege** | Unsafe extension loaded dynamically | Disable unpinned native extensions by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| SQLite `3.50.4` edge-case mismatch | Silent query difference | High | Differential test suite | Verify against `COMPAT.md` before adoption |
| `CREATE MATERIALIZED VIEW` rejected | Migration fails | Medium | Parser error | Keep IVM behind explicit opt-in flag |
| Pre-`1.0` API breakage across `0.9-pre` | Build failure | Medium | Cargo lockfile | Pin exact version on external targets |
| Outdated TLS dependency in sync client | Handshake vulnerability | High | `cargo audit` | Require `rustls 0.23.45+` baseline |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust engineers, cross-platform SDK teams, and edge/embedded builders seeking a pure-Rust `MIT` SQLite `3.50.4`-compatible database without C toolchains. |
| **Positioning & Messaging** | Markets the pure-Rust SQLite rewrite (formerly `limbo`) with `9` language bindings, differential simulator testing, built-in `mcp_server.rs`, and experimental IVM/Postgres frontends. |
| **Distribution & Acquisition Channels** | Distributed via `tursodatabase/turso` (`25,647` stars, `1,628` forks, `v0.8.4` / `v0.9.0-pre.9`), Cargo, `@tursodatabase/database`, `pyturso`, and `turso_cli`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source database and CLI (`$0`); hosted Turso platform pricing, enterprise contracts, and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption across Rust, JS, Python, Go, Java, .NET, and React Native ecosystems via SQLite compatibility and zero-C builds. |
| **Ecosystem, Partnerships & Moats** | Broad `9`-binding SDK footprint, `testing/simulator` credibility, and built-in MCP server; low SQLite dialect lock-in keeps switching easy. |
| **Retention, Expansion & Risks** | Pre-`1.0` (`v0.9.0-pre.9`) API churn, `2,288` open issues, SQLite `3.50.4` edge-case gaps, and experimental IVM/Postgres flags slow production migration. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Track `turso` as an `MIT` `Interop` target for external repos and future trait-wrapped evaluation once `1.0` stability and full `COMPAT.md` parity land.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's core `srx-audit.db` storage behind first-party traits while gating optional `cli/mcp_server.rs` queries inside `srx-sandbox` under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Avoid betting core audit durability on pre-`1.0` (`v0.9.0-pre.x`) prereleases or enabling experimental IVM and mutating MCP SQL tools by default.

---

## How Sharbh Surpasses or Uses This

### What Makes Turso Effective Today

* Re-implements SQLite `3.50.4` in pure `MIT`-licensed Rust (`25,647` stars, `v0.9.0-pre.9`) with a deterministic simulator, `9` language bindings, built-in `mcp_server.rs`, experimental IVM, and an experimental Postgres frontend.

### How Sharbh Outperforms or Uses It

* **Pragmatic `Interop` posture:** Supports Turso for target repositories and tracks it for future trait-wrapped evaluation once `1.0` stability and full `COMPAT.md` parity land.
* **Policy-gated MCP access:** Enforces explicit read/write approvals in front of `cli/mcp_server.rs` rather than trusting unrestricted agent SQL execution.
* **Zero premature lock-in:** Keeps Sharbh's core storage behind first-party traits so engine upgrades stay isolated.

### Structural Weaknesses Sharbh Refuses to Inherit

* Betting core ADE audit durability on pre-`1.0` (`v0.9.0-pre.x`) experimental storage engines.
* Shipping experimental IVM or wire-protocol frontends enabled by default in production.
* Exposing unguarded mutating SQL tools via `mcp_server.rs`.

---

## Primary Sources

* [tursodatabase/turso Repository (MIT)](https://github.com/tursodatabase/turso)
* [Turso `COMPAT.md`](https://github.com/tursodatabase/turso/blob/main/COMPAT.md)
* [Turso `IVM_COMPAT.md`](https://github.com/tursodatabase/turso/blob/main/IVM_COMPAT.md)
* [Turso `v0.9.0-pre.9` Release](https://github.com/tursodatabase/turso/releases/tag/v0.9.0-pre.9)

---

## Cross-References

* [PGlite Dossier](../pglite/README.md)
* [Meilisearch Dossier](../meilisearch/README.md)
* [SurrealDB Dossier](../surrealdb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
