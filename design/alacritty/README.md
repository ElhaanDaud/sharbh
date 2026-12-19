# Alacritty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **Apache-2.0 OR MIT**
* **Language / Stack:** Rust (`alacritty_terminal`, `vte`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Alacritty (`alacritty_terminal`)** (`alacritty/alacritty`)

---

## Core Concepts & Technical Mechanisms

VT parser and grid state machine decoupled from windowing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust (`alacritty_terminal`, `vte`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0 OR MIT**.
* Verdict rationale: Default pure-Rust VT parser/grid core inside `ade-pty-shim`; never hold `FairMutex<Term>` across Tokio `.await`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: VT parser and grid state machine decoupled from windowing.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default pure-Rust VT parser/grid core inside `ade-pty-shim`; never hold `FairMutex<Term>` across Tokio `.await`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Rust (`alacritty_terminal`, `vte`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
