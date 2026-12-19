# Warp

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary**
* **Language / Stack:** Rust, `warpui`, `wgpu`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Warp** (`warpdotdev/warp`)

---

## Core Concepts & Technical Mechanisms

Block-structured command output indexed by `SumTree` height structure; integrated agent UI; cross-platform binary.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust, `warpui`, `wgpu`.
* Licensing & supply-chain posture: Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary**.
* Verdict rationale: Clean-room reverse-engineer block-height indexing (prefix-sum/B-tree), agent terminal UX, and workflow backends natively in `ade-ui` + `ade-pty-shim` (zero AGPL-3.0 or proprietary source copied).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Block-structured command output indexed by `SumTree` height structure; integrated agent UI; cross-platform binary.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer block-height indexing (prefix-sum/B-tree), agent terminal UX, and workflow backends natively in `ade-ui` + `ade-pty-shim` (zero AGPL-3.0 or proprietary source copied).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary**; Rust, `warpui`, `wgpu`).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
