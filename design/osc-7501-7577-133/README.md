# OSC 7501 / 7577 / 133

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** Open terminal escape specs (7501 Oct 2026)
* **Language / Stack:** Terminal escape sequences
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OSC 7501 / 7577 / 133**

---

## Core Concepts & Technical Mechanisms

PTY-native agent status (`idle`/`working`/`blocked`/`done`/`error`), resume hooks, shell prompt marks. Cap parser at 4,096 bytes + fuzz test.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Terminal escape sequences.
* Licensing & supply-chain posture: Open terminal escape specs (7501 Oct 2026).
* Verdict rationale: Default PTY metadata protocol inside `ade-pty-shim`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: PTY-native agent status (`idle`/`working`/`blocked`/`done`/`error`), resume hooks, shell prompt marks. Cap parser at 4,096 bytes + fuzz test.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default PTY metadata protocol inside `ade-pty-shim`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Terminal escape sequences).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
