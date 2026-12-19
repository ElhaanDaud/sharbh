# Kilo Code

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Client **MIT**; Gateway/Cloud **Proprietary**
* **Language / Stack:** TS SDK, `kilo serve` daemon, IDE extensions
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kilo Code** (`Kilo-Org/kilocode`)

---

## Core Concepts & Technical Mechanisms

Local daemon bridging IDE/CLI/remote handoff; mid-task model switching; CI auto mode.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS SDK, `kilo serve` daemon, IDE extensions.
* Licensing & supply-chain posture: Client **MIT**; Gateway/Cloud **Proprietary**.
* Verdict rationale: Build single Unix-socket `ade-daemon` session handoff and mid-task model switching natively without hosted gateways.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local daemon bridging IDE/CLI/remote handoff; mid-task model switching; CI auto mode.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build single Unix-socket `ade-daemon` session handoff and mid-task model switching natively without hosted gateways.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Client **MIT**; Gateway/Cloud **Proprietary**; TS SDK, `kilo serve` daemon, IDE extensions).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
