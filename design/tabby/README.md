# Tabby

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript, Electron, Angular
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Tabby**

---

## Core Concepts & Technical Mechanisms

SSH/serial connection manager and terminal tabs.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript, Electron, Angular.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Electron memory overhead conflicts with idle RSS budgets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: SSH/serial connection manager and terminal tabs.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Electron memory overhead conflicts with idle RSS budgets.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (Open-source, **MIT**; TypeScript, Electron, Angular).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
