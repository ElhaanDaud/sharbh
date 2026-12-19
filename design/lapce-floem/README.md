# Lapce & Floem

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** `lapce` **Apache-2.0** (maint. mode); `floem` **MIT**
* **Language / Stack:** Rust, Floem (`wgpu` + `Taffy`), `lapce-proxy`, WASI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Lapce & Floem** (`lapce/lapce`, `floem`)

---

## Core Concepts & Technical Mechanisms

Sandboxed WASI plugin model; decoupled local/remote proxy process for FS/LSP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust, Floem (`wgpu` + `Taffy`), `lapce-proxy`, WASI.
* Licensing & supply-chain posture: `lapce` **Apache-2.0** (maint. mode); `floem` **MIT**.
* Verdict rationale: Evaluate MIT `floem` in the UI ADR alongside `gpui`/`rune`/`iced`; build WASI sandbox boundary natively.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Sandboxed WASI plugin model; decoupled local/remote proxy process for FS/LSP.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Evaluate MIT `floem` in the UI ADR alongside `gpui`/`rune`/`iced`; build WASI sandbox boundary natively.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (`lapce` **Apache-2.0** (maint. mode); `floem` **MIT**; Rust, Floem (`wgpu` + `Taffy`), `lapce-proxy`, WASI).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
