# DuckDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [duckdb/duckdb](https://github.com/duckdb/duckdb)
* **Access & License:** **MIT** (`duckdb/duckdb`, `duckdb/duckdb-rs`, `motherduckdb/mcp-server-motherduck`; *MotherDuck cloud SaaS is proprietary and separate*)
* **Language / Stack:** C++ analytical core + crates.io package **`duckdb`** (`libduckdb-sys`); optional Python `mcp-server-motherduck` (`uvx`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **DuckDB (`duckdb`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `duckdb/duckdb` | SPDX `MIT` | release `v2.0.1` | stars `44,205` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Columnar Parquet/CSV/JSONL scans:** Reads local telemetry archives and attached SQLite snapshots directly without ETL pipelines or background servers.
* **System vs. bundled build split:** Links prebuilt verified `libduckdb` by default to skip `1–5 min` cold C++ compiles (`5–10 min` with `parquet`, `httpfs`, and `icu`).
* **MotherDuck cloud separation:** Keeps permissive `MIT` local DuckDB strictly separate from proprietary MotherDuck SaaS tiers to preserve `AirgapLocal` guarantees.
* **Single-process worker isolation:** Confines `duckdb-rs` inside disposable `srx-index` workers rather than the `<50 MB` idle `srxd` daemon.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast zero-daemon `MIT` columnar OLAP engine (`44,161` stars, `v2.0.1`) querying Parquet, CSV, JSONL, and SQLite. | Unsuitable for high-concurrency OLTP row mutations (`SQLite` WAL handles transactional daemon state). |
| Pure DuckDB Foundation governance with zero proprietary enterprise `ee/` split. | `features = ["bundled"]` triggers `1–5 min` cold C++ builds (`5–10 min` with `parquet`, `httpfs`, `icu`). |
| Embeds directly inside Rust (`duckdb` / `libduckdb-sys`) without Python/`uvx` `mcp-server-motherduck` overhead. | Enabling `httpfs` pulls runtime `OpenSSL`/`libcurl`, colliding with Sharbh's `rustls` stack. |
| Read-only local analytics keep private `srx-telemetry` traces and datasets fully offline. | Bundled C++ sources require Section 17.2 non-Cargo SBOM tracking beyond `Cargo.lock`. |

| Opportunities | Threats |
| :--- | :--- |
| Embed `duckdb-rs` inside disposable `srx-index` workers for read-only token, latency, and cost queries. | Accidentally enabling `httpfs` leaks `OpenSSL` linkage and bypasses Sharbh's `rustls` host egress proxy. |
| Fetch remote objects via Rust `rustls` proxy first, then query materialized local files offline. | Unconditionally linking `libduckdb` inside `srxd` destroys `<50 MB` idle RSS and clean build speed. |
| Prefer verified prebuilt/system `libduckdb` binaries to keep developer clean builds fast. | MotherDuck cloud SaaS features tempt teams away from strict `AirgapLocal` offline defaults. |
| Pair columnar summaries with `srx-tui` / `srx-ui` dashboards for instant offline trace inspection. | Malformed external Parquet/CSV files require bounded memory and query timeouts inside workers. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Use `duckdb-rs` (`MIT`) strictly inside disposable `srx-index` workers for read-only OLAP queries over `srx-telemetry` archives.
* **WO (Weaknesses + Opportunities):** Disable `httpfs` permanently, feature-gate `bundled`, prefer verified prebuilt `libduckdb`, and keep `SQLite` WAL for OLTP state.
* **ST (Strengths + Threats):** Keep all remote fetches inside Rust `rustls` + host egress proxy so DuckDB touches local disk files only.
* **WT (Weaknesses + Threats):** Never compile bundled DuckDB C++ sources into `srxd` or depend on proprietary MotherDuck cloud SaaS.

## Competitive Positioning and TCO

| Dimension | DuckDB (`v2.0.1`) | Direct Rivals (`SQLite` / Python Pandas) | Sharbh (`srx-index` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source core; \$0 license with zero `ee/` split. | `SQLite`: Public Domain. MotherDuck: proprietary SaaS. | `MIT` core using `SQLite` for OLTP and `DuckDB` for OLAP. |
| **Idle Footprint** | Speedup vs. raw SQLite on `srx-telemetry` remains `Unmeasured` inside Sharbh CI. | `SQLite`: tiny C footprint. Pandas: heavy Python heap. | Zero bytes in `<50 MB` `srxd`; runs inside disposable `srx-index`. |
| **Offline / Air-Gap** | 100% offline local Parquet, CSV, JSONL, and SQLite reads. | Both run offline locally. | 100% air-gapped local analytics with `httpfs` disabled. |
| **Extensibility** | SQL, Parquet, CSV, JSONL, attached SQLite, `duckdb-rs`, optional MCP. | `SQLite`: embedded row store. | Read-only analytical layer feeding `srx-tui` and `srx-ui`. |
| **Governance / License** | `MIT` (`duckdb/duckdb`, `44,161` stars). | `SQLite`: Public Domain. MotherDuck: proprietary. | `MIT` core with Section 17.2 non-Cargo SBOM verification. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Telemetry / Cost Engineer** | Run fast SQL aggregations over local JSONL/Parquet traces and SQLite snapshots offline. | Python/Pandas or `uvx` MCP servers add extra runtimes and startup lag. | Low: open Parquet, CSV, and JSONL files stay portable across engines. | Embedded `duckdb-rs` inside `srx-index` with zero Python dependency. |
| **Rust Build Maintainer** | Keep clean `cargo build` times fast and workspace TLS strictly on `rustls`. | `bundled` C++ builds take `1–10 min`; `httpfs` links `OpenSSL`/`libcurl`. | Low: prebuilt/system `libduckdb` swaps behind Cargo feature flags. | Feature-gated `bundled` + `httpfs` disabled + `rustls` fetch boundary. |
| **Air-Gap Compliance Officer** | Inspect analytical datasets locally with zero cloud SaaS or hidden network calls. | MotherDuck cloud tiers and `httpfs` violate strict offline boundaries. | Low: pure local file reads require zero cloud migration. | Strictly local-file read-only queries under `AirgapLocal` defaults. |

## STRIDE Threat Model

| Threat Category | Attack Vector in DuckDB | Current Mitigation (`v2.0.1`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious prebuilt `libduckdb` artifact substitutes untrusted C++ code. | Official release binaries and Cargo `libduckdb-sys` build scripts. | Pin SHA-256 hashes on prebuilt artifacts under Section 17.2 SBOM gate. |
| **Tampering** | Mutating query corrupts source `SQLite` state or telemetry archives. | `mcp-server-motherduck` defaults to read-only (`--read-write` opt-in). | Open analytical sources strictly read-only inside `srx-index`. |
| **Repudiation** | Ad-hoc SQL transforms alter local datasets without audit lineage. | Local SQL execution logs only. | Record analytical query provenance and export digests inside `srx-audit`. |
| **Information Disclosure** | `httpfs` extension sends outbound HTTP/S3 requests bypassing `rustls` proxy. | `httpfs` is opt-in via Cargo feature flag. | Keep `httpfs` disabled permanently; fetch remote files via `rustls` proxy. |
| **Denial of Service** | Unbounded analytical join or huge Parquet scan exhausts host RAM. | Columnar spill/memory management inside engine. | Enforce explicit `memory_limit`, query timeouts, and disposable worker caps. |
| **Elevation of Privilege** | C++ parser bug triggered by untrusted Parquet/CSV executes inside `srxd`. | Native C++ engine (memory-unsafe language class). | Run `duckdb-rs` strictly inside `Tier2OsSandbox` `srx-index` worker. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`httpfs` enabled pulls `OpenSSL` into build** | High | Medium | Duplicate TLS stack and proxy bypass risk. | CI dependency/SBOM audit flagging `openssl`/`libcurl`. | Disable `httpfs`; fetch remote files via Rust `rustls` first. |
| **`bundled` C++ build stalls clean CI/dev loop** | Low | High | `1–10 min` extra compile time per fresh checkout. | Build-time spike in Cargo logs. | Feature-gate `bundled` and default to verified prebuilt `libduckdb`. |
| **Runaway OLAP query OOMs worker process** | Medium | Medium | Aborted dashboard query on huge trace archive. | Worker `memory_limit` error or OS OOM exit. | Keep `srxd` unaffected; cap memory and retry with filtered date window. |
| **DuckDB used for concurrent OLTP mutations** | High | Low | Lock contention or degraded daemon write latency. | Write-lock errors under parallel worker updates. | Keep transactional daemon state strictly on `SQLite` WAL. |
| **Malformed external Parquet crashes C++ worker** | High | Low | `srx-index` aborts on untrusted repo dataset. | Non-zero exit signal from isolated worker. | Quarantine bad file and contain crash inside sandboxed `srx-index`. |
| **Unverified prebuilt binary violates SBOM gate** | Medium | Low | Release CI fails supply-chain compliance check. | Section 17.2 non-Cargo SBOM verification error. | Pin official SHA-256 digest or build from audited source tarball. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets telemetry engineers, data practitioners, and Rust or Python developers who run fast local OLAP SQL over Parquet, CSV, JSONL, and SQLite files. |
| **Positioning & Messaging** | Positions DuckDB (`v2.0.1`) as an `MIT` zero-daemon, in-process analytical SQL engine with zero proprietary enterprise `ee/` split. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`duckdb/duckdb`, `44,205` stars; `duckdb/duckdb-rs`), `crates.io` (`duckdb` / `libduckdb-sys`), CLI binaries, `duckdb-wasm`, and `mcp-server-motherduck`. |
| **Pricing, Packaging & Monetization** | Core engine and `duckdb-rs` stay free `MIT` under the DuckDB Foundation (`Undisclosed` foundation budget); separate MotherDuck cloud SaaS monetizes hosted analytics. |
| **Sales Motion & Adoption Loop** | Spreads bottom-up via instant local Parquet and CSV queries, then expands into embedded app analytics (`duckdb-rs`) or optional MotherDuck cloud workspaces. |
| **Ecosystem, Partnerships & Moats** | Builds deep utility around zero-ETL Parquet/JSONL/SQLite attachment, `duckdb-rs` bindings, and read-only-by-default `mcp-server-motherduck`. |
| **Retention, Expansion & Risks** | Risks build slowdowns from `1–10 min` `bundled` C++ compiles, `OpenSSL` TLS collisions when `httpfs` turns on, and misuse on concurrent OLTP mutations. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Embed `duckdb-rs` (`MIT`) as a trusted `Foundation` OLAP engine inside disposable `Tier2OsSandbox` `srx-index` workers. Query `srx-telemetry` Parquet, JSONL, and SQLite snapshots offline.
* **Permissive fallback hedge and governance:** Pin SHA-256 hashes on prebuilt `libduckdb` artifacts under Section 17.2 SBOM gates, feature-gate `bundled`, disable `httpfs` permanently, and route remote fetches through `rustls`.
* **Boundary messaging:** Wrap `duckdb-rs` read-only in `srx-index` while `srxd` keeps `<50 MB` OLTP state on `SQLite` WAL and avoids premature forks or MotherDuck cloud coupling.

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
