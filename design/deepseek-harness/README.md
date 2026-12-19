# DeepSeek Harness

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript (Node.js) on **Cordis** plugin kernel
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DeepSeek Harness (`dsh`)** (`deepseek-ai/deepseek-harness`)

---

## Core Concepts & Technical Mechanisms

Swappable plugin kernel; **Programmatic Tool Calling (PTC)** executing typed scripts instead of turn-by-turn JSON calls; Creator Mode hot-mounting plugins.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript (Node.js) on **Cordis** plugin kernel.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Deliver sandboxed PTC (`psychoscript` / `WASI 0.3`) and open extension planes while keeping security/sandbox/holdouts immutable.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Swappable plugin kernel; **Programmatic Tool Calling (PTC)** executing typed scripts instead of turn-by-turn JSON calls; Creator Mode hot-mounting plugins.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver sandboxed PTC (`psychoscript` / `WASI 0.3`) and open extension planes while keeping security/sandbox/holdouts immutable.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; TypeScript (Node.js) on **Cordis** plugin kernel).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
