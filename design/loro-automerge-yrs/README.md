# loro / automerge / yrs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** `loro` **MIT OR Apache-2.0**; `automerge`/`yrs` **MIT**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`loro` / `automerge` / `yrs`**

---

## Core Concepts & Technical Mechanisms

CRDT engines for multiplayer buffers, chat, threads, and undo/time-travel (`iroh-automerge` is an example repo, not a crates.io crate).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: `loro` **MIT OR Apache-2.0**; `automerge`/`yrs` **MIT**.
* Verdict rationale: Select **one** engine via ADR before freezing `DeltaDB` provenance and collaboration sync schemas.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: CRDT engines for multiplayer buffers, chat, threads, and undo/time-travel (`iroh-automerge` is an example repo, not a crates.io crate).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Select **one** engine via ADR before freezing `DeltaDB` provenance and collaboration sync schemas.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust**).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
