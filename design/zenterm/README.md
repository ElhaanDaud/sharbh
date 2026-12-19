# ZenTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Swift/AppKit (macOS-only) + Zig `libghostty-vt` C ABI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ZenTerm** (`praxis-labs-io/zen-term`)

---

## Core Concepts & Technical Mechanisms

Directory-bound workspace layouts with directional tiling; slide-out shell drawers; floating command overlays; Ghostty theme import.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Swift/AppKit (macOS-only) + Zig `libghostty-vt` C ABI.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Implement cross-platform macOS/Linux directory-bound tiling, drawers, and floating command overlays in native Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Directory-bound workspace layouts with directional tiling; slide-out shell drawers; floating command overlays; Ghostty theme import.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement cross-platform macOS/Linux directory-bound tiling, drawers, and floating command overlays in native Rust.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Swift/AppKit (macOS-only) + Zig `libghostty-vt` C ABI).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
