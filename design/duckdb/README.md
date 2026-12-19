# DuckDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **MIT**
* **Language / Stack:** C++ core + crates.io package **`duckdb`** (`libduckdb-sys`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **DuckDB (`duckdb`)**

---

## Core Concepts & Technical Mechanisms

In-process zero-daemon OLAP SQL engine querying Parquet/CSV/JSONL/SQLite. `features = ["bundled"]` compiles C++ (1–5 min cold build; 5–10 min with `parquet`/`httpfs`/`icu`); `httpfs` risks OpenSSL collision with `rustls`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++ core + crates.io package **`duckdb`** (`libduckdb-sys`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Linked inside `ade-index-worker` for read-only analytical/trace queries; prefer system/prebuilt libs by default and feature-gate `bundled`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: In-process zero-daemon OLAP SQL engine querying Parquet/CSV/JSONL/SQLite. `features = ["bundled"]` compiles C++ (1–5 min cold build; 5–10 min with `parquet`/`httpfs`/`icu`); `httpfs` risks OpenSSL collision with `rustls`.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked inside `ade-index-worker` for read-only analytical/trace queries; prefer system/prebuilt libs by default and feature-gate `bundled`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (C++ core + crates.io package **`duckdb`** (`libduckdb-sys`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
