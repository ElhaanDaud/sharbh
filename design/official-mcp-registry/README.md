# Official MCP Registry

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **Apache-2.0** *(legacy MIT; docs CC-BY-4.0)*
* **Language / Stack:** OpenAPI spec v0.1; Go + Postgres ref server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Official MCP Registry** (`modelcontextprotocol/registry`)

---

## Core Concepts & Technical Mechanisms

Canonical federated catalog (`registry.modelcontextprotocol.io`) separating discovery from execution/auth.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: OpenAPI spec v0.1; Go + Postgres ref server.
* Licensing & supply-chain posture: **Apache-2.0** *(legacy MIT; docs CC-BY-4.0)*.
* Verdict rationale: Build Rust client and offline private sub-registry cache against OpenAPI v0.1 with Sigstore verification and zero Go/Postgres.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Canonical federated catalog (`registry.modelcontextprotocol.io`) separating discovery from execution/auth.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build Rust client and offline private sub-registry cache against OpenAPI v0.1 with Sigstore verification and zero Go/Postgres.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Apache-2.0** *(legacy MIT; docs CC-BY-4.0)*; OpenAPI spec v0.1; Go + Postgres ref server).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
