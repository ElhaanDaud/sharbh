# MCP (AAIF)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** JSON-RPC stdio / Streamable HTTP
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **MCP** (AAIF)

---

## Core Concepts & Technical Mechanisms

Tool/resource/prompt bus connecting agents inward.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: JSON-RPC stdio / Streamable HTTP.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Default tool protocol with progressive schema disclosure (~50–100 token stubs).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Tool/resource/prompt bus connecting agents inward.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default tool protocol with progressive schema disclosure (~50–100 token stubs).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (JSON-RPC stdio / Streamable HTTP).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
