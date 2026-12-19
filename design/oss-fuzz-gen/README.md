# OSS-Fuzz-Gen

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python + Docker / OSS-Fuzz
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OSS-Fuzz-Gen** (`google/oss-fuzz-gen`)

---

## Core Concepts & Technical Mechanisms

Coverage-feedback LLM fuzz-harness synthesis.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python + Docker / OSS-Fuzz.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: External batch CI/worker tool generating fuzz targets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Coverage-feedback LLM fuzz-harness synthesis.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** External batch CI/worker tool generating fuzz targets.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; Python + Docker / OSS-Fuzz) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
