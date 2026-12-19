# `getzep/zep` Community Edition (CE)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **Apache-2.0** *(**deprecated and unmaintained** upstream; Zep Cloud / BYOC is proprietary)*
* **Language / Stack:** **Go** legacy memory server
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`getzep/zep` CE** (`getzep/zep`)

---

## Core Concepts & Technical Mechanisms

Legacy community-edition memory server for storing conversational history and entity summaries behind REST APIs.

---

## Architectural Trade-offs & Limitations

* **Deprecated upstream:** Unmaintained CE server superseded by Zep's active Apache-2.0 temporal graph library **`getzep/graphiti`** (and commercial proprietary Zep Cloud/BYOC).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historical reference only; active open-source engineering moved to `getzep/graphiti`.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Never target or bundle deprecated `getzep/zep` CE. Users needing external temporal knowledge graphs connect **`graphiti`** via MCP (`Interop`), while Sharbh's local default runs over SQLite with `TrustRank` bounds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero reliance on deprecated, unmaintained community-edition servers.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
