# ACP (Zed/JetBrains)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** JSON-RPC 2.0 stdio/WS (v1 stable, v2 draft)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **ACP** (Zed/JetBrains)

---

## Core Concepts & Technical Mechanisms

Connects agents outward to ADE UIs, diffs, and approvals.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: JSON-RPC 2.0 stdio/WS (v1 stable, v2 draft).
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Standard ADE-to-agent contract (also powers optional BYO-subscription CLI escape hatches).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Connects agents outward to ADE UIs, diffs, and approvals.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Standard ADE-to-agent contract (also powers optional BYO-subscription CLI escape hatches).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (JSON-RPC 2.0 stdio/WS (v1 stable, v2 draft)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
