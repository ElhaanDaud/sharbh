# TabbyML (`TabbyML/tabby`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-core — core **Apache-2.0**; `ee/` directory **Proprietary Enterprise License**
* **Language / Stack:** **Rust** (Tokio, SQLite, Tree-sitter, Tantivy) + TypeScript web UI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **TabbyML** (`TabbyML/tabby`)

---

## Core Concepts & Technical Mechanisms

TabbyML is a self-hosted Rust coding assistant pairing local Fill-in-the-Middle (FIM) completion with Tree-sitter + Tantivy repository indexing and context retrieval.

---

## Architectural Trade-offs & Limitations

* **Open-core `ee/` boundary:** Team/enterprise governance features sit under proprietary licenses inside `ee/` (flagged explicitly in Section 17.2 hygiene).
* **Separate client-server daemon:** Built as a standalone team Copilot server rather than an embedded ADE worker sharing `ade-index.db` and the Resource Lease Broker.
* **`tantivy` `mmap` risk:** `tantivy` uses `unsafe mmap` (vulnerable to `SIGBUS` if index files are deleted externally); Sharbh defaults to SQLite FTS5 unless an ADR proves Tantivy necessary.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 Rust reference for pairing Tree-sitter chunking with fast local repository indexing and FIM completion serving.

### How Sharbh Outperforms or Uses It
* **Native Rust FIM + `ade-index-worker` (`Supersede`):** Integrates Tree-sitter indexing, SQLite FTS5 / `sqlite-vec` retrieval, and FIM routing (`ade-llm-worker`) directly inside Sharbh's disposable worker topology—no standalone Tabby server, zero `ee/` proprietary code, and coordinated under the host Resource Lease Broker.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero inclusion of `ee/` proprietary modules or separate Tabby daemon deployment overhead.
* Avoids unguarded `unsafe mmap` crashes inside `ade-daemon`.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
