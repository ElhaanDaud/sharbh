# Local Hybrid BM25 + Vector + RRF

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **MIT / Apache-2.0**
* **Language / Stack:** SQLite FTS5 (or `tantivy 0.27.x`) + `sqlite-vec` / `fastembed-rs`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Local Hybrid BM25 + Vector + RRF (`k=60`)**

---

## Core Concepts & Technical Mechanisms

Exact identifier BM25 + dense semantic KNN fused by reciprocal rank.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: SQLite FTS5 (or `tantivy 0.27.x`) + `sqlite-vec` / `fastembed-rs`.
* Licensing & supply-chain posture: **MIT / Apache-2.0**.
* Verdict rationale: Default FTS5 inside `ade-index-worker` (ADR vs `tantivy` `mmap` `SIGBUS` isolation); re-evaluate `sqlite-vec` past `0.1.10-alpha`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Exact identifier BM25 + dense semantic KNN fused by reciprocal rank.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default FTS5 inside `ade-index-worker` (ADR vs `tantivy` `mmap` `SIGBUS` isolation); re-evaluate `sqlite-vec` past `0.1.10-alpha`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (SQLite FTS5 (or `tantivy 0.27.x`) + `sqlite-vec` / `fastembed-rs`).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
