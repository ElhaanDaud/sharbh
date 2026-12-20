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

## Core Concepts & Technical Mechanisms

DuckDB is an in-process, zero-daemon columnar OLAP SQL engine capable of querying local DuckDB files, Parquet, CSV, JSONL, and attached SQLite databases directly.

* **Rust binding (`duckdb` / `libduckdb-sys`):** Exposes DuckDB directly inside Rust processes without running a separate database server or Python sidecar.
* **Build flags and C++ compilation profile:**
  * Default `features = ["bundled"]` compiles the amalgamated C++ core from source via `cc` (~1–5 min cold build on developer machines, extending to ~5–10 min when adding heavy extensions such as `parquet`, `httpfs`, or `icu`).
  * Enabling **`httpfs`** (for HTTP/HTTPS and S3 queries) activates **`bundled-cmake`**, requiring CMake, a C++ compiler, `pkg-config`, and system **`OpenSSL` / `libcurl`** development headers (`libssl-dev` on Debian/Ubuntu, `openssl@3` on macOS).
  * **TLS stack split / OpenSSL collision risk:** While `libduckdb-sys` build scripts may use `ureq` + `rustls` for downloading prebuilt assets at compile time, the C++ `httpfs` extension links **`OpenSSL`** at runtime — creating a duplicate-TLS / OpenSSL collision risk inside workspaces standardized on `rustls`.
* **Read-only MCP pattern:** Upstream `mcp-server-motherduck` defaults to read-only access for local files, requiring explicit `--read-write` opt-in for mutations.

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
