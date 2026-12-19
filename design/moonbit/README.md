# MoonBit

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** **Apache-2.0** core libs; **Source-Available** compiler
* **Language / Stack:** Typed WASM/JS/native toolchain
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MoonBit** (`moonbitlang/*`)

---

## Core Concepts & Technical Mechanisms

Strict types and WASM output tuned for sandboxed LLM execution.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Typed WASM/JS/native toolchain.
* Licensing & supply-chain posture: **Apache-2.0** core libs; **Source-Available** compiler.
* Verdict rationale: External WASI guest compiler; never link source-available compiler code into core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Strict types and WASM output tuned for sandboxed LLM execution.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External WASI guest compiler; never link source-available compiler code into core.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Apache-2.0** core libs; **Source-Available** compiler; Typed WASM/JS/native toolchain) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
