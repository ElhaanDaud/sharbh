# Jac

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** OSP language (Python/JS/native targets)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jac** (`jaseci-labs/jac`)

---

## Core Concepts & Technical Mechanisms

Native constructs for LLM calls, object-spatial graphs, persistence, and APIs.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: OSP language (Python/JS/native targets).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Optional external LSP/CLI/MCP target.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Native constructs for LLM calls, object-spatial graphs, persistence, and APIs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external LSP/CLI/MCP target.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **MIT**; OSP language (Python/JS/native targets)) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
