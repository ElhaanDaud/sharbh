# Rio

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust, `sugarloaf` (`wgpu`), `rio-vt`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rio** (`raphamorim/rio`)

---

## Core Concepts & Technical Mechanisms

Cross-platform `wgpu`/WebGPU text renderer targeting Metal, Vulkan, and WASM browsers; native splits.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust, `sugarloaf` (`wgpu`), `rio-vt`.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Evaluate MIT `sugarloaf` glyph patterns while unifying terminal, editor, and mux inside one Sharbh GPU surface.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Cross-platform `wgpu`/WebGPU text renderer targeting Metal, Vulkan, and WASM browsers; native splits.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Evaluate MIT `sugarloaf` glyph patterns while unifying terminal, editor, and mux inside one Sharbh GPU surface.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Rust, `sugarloaf` (`wgpu`), `rio-vt`).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
