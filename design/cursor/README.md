# Cursor

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** (Anysphere; acq. Continue & Graphite)
* **Language / Stack:** Electron VS Code fork + cloud
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Cursor**

---

## Core Concepts & Technical Mechanisms

Tiered latency (Tab `<300 ms`, inline `2–5 s`, async Agent); priority context packing (`Priompt`); Merkle-tree SHA-256 incremental indexing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Electron VS Code fork + cloud.
* Licensing & supply-chain posture: **Proprietary** (Anysphere; acq. Continue & Graphite).
* Verdict rationale: Clean-room reverse-engineer tiered-latency Tab/inline/Agent UX, priority context packing, and Merkle SHA-256 indexing natively in pure Rust (zero proprietary code or Electron).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Tiered latency (Tab `<300 ms`, inline `2–5 s`, async Agent); priority context packing (`Priompt`); Merkle-tree SHA-256 incremental indexing.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer tiered-latency Tab/inline/Agent UX, priority context packing, and Merkle SHA-256 indexing natively in pure Rust (zero proprietary code or Electron).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** (Anysphere; acq. Continue & Graphite); Electron VS Code fork + cloud).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
