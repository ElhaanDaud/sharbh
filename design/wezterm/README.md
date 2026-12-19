# WezTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust (`portable-pty`, `wezterm-term`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **WezTerm (`portable-pty`)** (`wezterm/wezterm`)

---

## Core Concepts & Technical Mechanisms

Reusable cross-platform PTY spawning and resize abstractions.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust (`portable-pty`, `wezterm-term`).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Link MIT `portable-pty` inside `ade-pty-shim`; exclude Lua GUI and `wezterm-mux-server`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Reusable cross-platform PTY spawning and resize abstractions.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Link MIT `portable-pty` inside `ade-pty-shim`; exclude Lua GUI and `wezterm-mux-server`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Rust (`portable-pty`, `wezterm-term`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
