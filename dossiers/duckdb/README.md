# DuckDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [duckdb/duckdb](https://github.com/duckdb/duckdb)
* **Access & License:** **MIT** (`duckdb/duckdb`, `duckdb/duckdb-rs`, `motherduckdb/mcp-server-motherduck`; *MotherDuck cloud SaaS is proprietary and separate*)
* **Language / Stack:** C++ analytical core + crates.io package **`duckdb`** (`libduckdb-sys`); optional Python `mcp-server-motherduck` (`uvx`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **DuckDB (`duckdb`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `duckdb/duckdb` | SPDX `MIT` | release `v2.0.1` | stars `44,161` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone `duckdb` SQL shell for local Parquet, CSV, JSONL, and SQLite files. |
| **TUI** | None | Interactive SQL prompt only. |
| **Desktop GUI** | Library | Embedded inside disposable `srx-index` workers rather than `srxd`. |
| **IDE** | Indirect | Exposed through SQL tools or optional `mcp-server-motherduck`. |
| **Web** | Partial | Browser `duckdb-wasm` runtime exists outside Sharbh's native path. |
| **Mobile** | Library | Embeddable C++ core via bindings. |
| **Tablet** | Library | Same embeddable core path. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cargo feature flags:** `bundled`, `bundled-cmake`, `parquet`, `httpfs`, and `icu` control `libduckdb-sys` C++ compilation and TLS linkage.
* **Read-only MCP flag:** `mcp-server-motherduck` defaults to read-only local access and requires explicit `--read-write` opt-in for mutations.
* **Prebuilt vs. source:** Linking verified system or prebuilt `libduckdb` binaries avoids `1–5 min` clean `cc` rebuilds.

---

## Core Concepts & Technical Mechanisms

DuckDB is an in-process, zero-daemon columnar OLAP SQL engine capable of querying local DuckDB files, Parquet, CSV, JSONL, and attached SQLite databases directly.

* **Rust binding (`duckdb` / `libduckdb-sys`):** Exposes DuckDB directly inside Rust processes without running a separate database server or Python sidecar.
* **Build flags and C++ compilation profile:**
  * Default `features = ["bundled"]` compiles the amalgamated C++ core from source via `cc` (~1–5 min cold build on developer machines, extending to ~5–10 min when adding heavy extensions such as `parquet`, `httpfs`, or `icu`).
  * Enabling **`httpfs`** (for HTTP/HTTPS and S3 queries) activates **`bundled-cmake`**, requiring CMake, a C++ compiler, `pkg-config`, and system **`OpenSSL` / `libcurl`** development headers (`libssl-dev` on Debian/Ubuntu, `openssl@3` on macOS).
  * **TLS stack split / OpenSSL collision risk:** While `libduckdb-sys` build scripts may use `ureq` + `rustls` for downloading prebuilt assets at compile time, the C++ `httpfs` extension links **`OpenSSL`** at runtime — creating a duplicate-TLS / OpenSSL collision risk inside workspaces standardized on `rustls`.
* **Read-only MCP pattern:** Upstream `mcp-server-motherduck` defaults to read-only access for local files, requiring explicit `--read-write` opt-in for mutations.
* **Local-file zero-egress analytics:** Reads Parquet, CSV, JSONL, and attached SQLite files directly from disk without background daemons or network sockets.
* **Non-Cargo SBOM boundary:** Tracks bundled C++ source and prebuilt `libduckdb` artifacts explicitly under Section 17.2 verification gates.

```mermaid
flowchart LR
    Logs["srx-telemetry JSONL / Parquet / SQLite"] --> Idx["Disposable srx-index Process"]
    Idx --> Db["duckdb-rs (No httpfs / No OpenSSL)"]
    Db --> Out["Read-Only OLAP SQL Summaries"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.1` (`pushed 2026-12-18`, `44,161` stars, `MIT`):** Active DuckDB 2.x columnar OLAP engine paired with `duckdb-rs` / `libduckdb-sys` and read-only-by-default `mcp-server-motherduck`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Crate / Flag / Option | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Rust binding** | `duckdb` (`libduckdb-sys`) | In-process columnar SQL without daemon | Disposable `srx-index` only |
| **Source build flag** | `features = ["bundled"]` | `1–5 min` cold C++ build (`5–10 min` full) | Feature-gated; prefer prebuilt |
| **Remote extension** | `httpfs` (`bundled-cmake`) | Links runtime `OpenSSL`/`libcurl` | Disabled; fetch via `rustls` proxy |
| **MCP write gate** | `mcp-server-motherduck --read-write` | Read-only default on local files | Unneeded internally in Rust |
| **Cloud boundary** | MotherDuck SaaS | Separate proprietary cloud service | Excluded from offline core |

---

## Developer Workflow Analysis

1. **Link inside `srx-index`:** Build links system or verified prebuilt `libduckdb` strictly inside disposable `srx-index` (never `srxd`).
2. **Keep `httpfs` off:** Remote files fetch in Rust through `rustls` and the host egress proxy before DuckDB reads local paths.
3. **Query telemetry locally:** Operator runs columnar SQL over `srx-telemetry` JSONL, Parquet, and attached SQLite snapshots.
4. **Render concise views:** `srx-tui` and `srx-ui` display compact token, latency, and cost aggregations offline.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `44,161` GitHub stars (`duckdb/duckdb`, release `v2.0.1`, pushed `2026-12-18`).
* **Compile overhead:** `features = ["bundled"]` takes `1–5 min` cold (`5–10 min` with `parquet`, `httpfs`, and `icu`).
* **Query delta:** Exact speedup versus raw SQLite scans on `srx-telemetry` archives remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **OpenSSL TLS collision:** Enabling `httpfs` introduces runtime `OpenSSL`/`libcurl` inside a `rustls`-standardized workspace.
* **Non-Cargo SBOM duty:** Bundled C++ sources require Section 17.2 SBOM verification beyond `Cargo.lock`.
* **OLAP vs. OLTP mismatch:** Unsuitable for high-concurrency row mutations (`SQLite` WAL handles transactional daemon state).
* **MotherDuck cloud egress:** Hosted cloud tiers break strict `AirgapLocal` offline requirements.

---

## Architectural Trade-offs & Limitations

* **OLAP, not transactional OLTP:** Optimized for analytical scans and aggregations over telemetry/traces/datasets rather than high-concurrency row-level transactional workloads (PostgreSQL/SQLite remain better suited for state mutations).
* **Heavy cold compile cost:** Unconditionally enabling `bundled` slows every clean `cargo build` and CI run by minutes and requires native C++ toolchains plus non-Cargo SBOM tracking.
* **OpenSSL coupling via `httpfs`:** Linking `httpfs` pulls native C OpenSSL/libcurl dependencies into a workspace that enforces `rustls` elsewhere.
* **MotherDuck SaaS boundary:** Hosted MotherDuck breaks strict offline local-first requirements and is excluded from core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Fastest zero-daemon way to run SQL aggregations across local Parquet, CSV, JSONL trace logs, and SQLite snapshots directly inside Rust.
* Permissive `MIT` licensing under the DuckDB Foundation with no proprietary enterprise tier or `ee/` split.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation` (process-isolated):** Linked strictly inside disposable `srx-index` — never inside the `<50 MB` idle `srxd` — for read-only analytical queries over `srx-telemetry` JSONL/Parquet archives, repo-index stats, and local datasets.
* **Strict Cargo feature gating:** Sharbh prefers system or prebuilt verified `libduckdb` binaries by default, feature-gates `bundled` for explicit self-contained builds, and **disables `httpfs` by default** so C++ OpenSSL/libcurl never collide with Sharbh's `rustls` network stack. Remote object fetches happen in Rust via `rustls` (through the host egress proxy) before DuckDB queries local files.
* **Non-Cargo SBOM discipline:** Bundled C++ sources and prebuilt dynamic libraries stay gated under Section 17.2 non-Cargo SBOM verification checks.
* **No Python MCP overhead:** Native `duckdb` Rust bindings eliminate needing Python/`uvx` `mcp-server-motherduck` for internal ADE queries; `mcp-server-motherduck` remains unnecessary unless a user exposes DuckDB to external MCP clients.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never compiles bundled DuckDB C++ sources unconditionally in core daemon crates or bloats `srxd` idle RSS.
* Never links DuckDB's OpenSSL-backed `httpfs` extension into `srxd` or bypasses Sharbh's `rustls` host egress proxy.
* Never depends on MotherDuck cloud SaaS for local analytical queries or trace inspection.

---

## Primary Sources

* [duckdb/duckdb GitHub Repository](https://github.com/duckdb/duckdb)
* [duckdb/duckdb-rs Rust Bindings](https://github.com/duckdb/duckdb-rs)
* [DuckDB Official Documentation](https://duckdb.org/docs/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
