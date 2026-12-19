# Shellphish Artiphishell

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python/C/Kubernetes (AIxCC)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Shellphish Artiphishell**

---

## Core Concepts & Technical Mechanisms

Modular CRS chaining fuzzers, static analysis, and PoV-to-patch pipelines.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python/C/Kubernetes (AIxCC).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Build local PoV-to-patch verification lanes over `cargo-fuzz`/`bolero`/`ade-oracle` without K8s overhead.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Modular CRS chaining fuzzers, static analysis, and PoV-to-patch pipelines.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build local PoV-to-patch verification lanes over `cargo-fuzz`/`bolero`/`ade-oracle` without K8s overhead.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Python/C/Kubernetes (AIxCC)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
