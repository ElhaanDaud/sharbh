# Bolt.diy

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** App **MIT**; `@webcontainer/api` **Proprietary** commercially
* **Language / Stack:** TS, Remix, WebContainers
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Bolt.diy** (`stackblitz-labs/bolt.diy`)

---

## Core Concepts & Technical Mechanisms

In-browser Node.js WASM sandbox + live preview.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS, Remix, WebContainers.
* Licensing & supply-chain posture: App **MIT**; `@webcontainer/api` **Proprietary** commercially.
* Verdict rationale: Commercial WebContainer restriction and inability to run native toolchains.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: In-browser Node.js WASM sandbox + live preview.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Commercial WebContainer restriction and inability to run native toolchains.
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (App **MIT**; `@webcontainer/api` **Proprietary** commercially; TS, Remix, WebContainers).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
