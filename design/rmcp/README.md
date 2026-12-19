# rmcp

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** (`3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio, `rmcp-macros`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rmcp`** (`modelcontextprotocol/rust-sdk`)

---

## Core Concepts & Technical Mechanisms

Official Rust MCP client/server SDK (stdio + streamable HTTP).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio, `rmcp-macros`).
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Wire-protocol codec behind `ade-mcp-port` trait inside `ade-agent-worker` (not a duplicate proxy).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Official Rust MCP client/server SDK (stdio + streamable HTTP).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Wire-protocol codec behind `ade-mcp-port` trait inside `ade-agent-worker` (not a duplicate proxy).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio, `rmcp-macros`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
