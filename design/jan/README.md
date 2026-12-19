# Jan

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **Apache-2.0** *(relicensed from AGPLv3 May 2025)*
* **Language / Stack:** Rust/Tauri + TS + `llama.cpp`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Jan** (`janhq/jan`)

---

## Core Concepts & Technical Mechanisms

Local GGUF download manager, hardware/engine auto-updates, `llama.cpp` tuning.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust/Tauri + TS + `llama.cpp`.
* Licensing & supply-chain posture: **Apache-2.0** *(relicensed from AGPLv3 May 2025)*.
* Verdict rationale: Build local GGUF download, integrity verification, and process lifecycle natively inside `ade-llm-worker` without Jan's desktop UI.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local GGUF download manager, hardware/engine auto-updates, `llama.cpp` tuning.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build local GGUF download, integrity verification, and process lifecycle natively inside `ade-llm-worker` without Jan's desktop UI.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Apache-2.0** *(relicensed from AGPLv3 May 2025)*; Rust/Tauri + TS + `llama.cpp`).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
