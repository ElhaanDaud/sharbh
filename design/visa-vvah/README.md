# Visa VVAH

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python 3.11+ CLI (`vvaharness`), 17+ lang symbols
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Visa VVAH** (`visa/visa-vulnerability-agentic-harness`)

---

## Core Concepts & Technical Mechanisms

12-stage / 4-phase pipeline (`S0–S11`) emitting **SARIF 2.1.0**; independent adversarial verifier + patch validation panel. *(Mutates files unless `--stop-after s9` / `--mode report-only`.)*

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python 3.11+ CLI (`vvaharness`), 17+ lang symbols.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Run out-of-process in read-only mode inside Tier 1/2 sandboxes with pre/post worktree hash checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: 12-stage / 4-phase pipeline (`S0–S11`) emitting **SARIF 2.1.0**; independent adversarial verifier + patch validation panel. *(Mutates files unless `--stop-after s9` / `--mode report-only`.)*

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Run out-of-process in read-only mode inside Tier 1/2 sandboxes with pre/post worktree hash checks.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (Open-source, **Apache-2.0**; Python 3.11+ CLI (`vvaharness`), 17+ lang symbols) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
