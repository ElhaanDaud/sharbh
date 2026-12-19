# Zed Delta & DeltaDB

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** desktop/CLI; `delta-claude` **AGPL-3.0**; DeltaDB closed
* **Language / Stack:** Rust/GPUI (+ WASM), SQLite CRDT log
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Zed Delta & DeltaDB** (`delta.dev`)

---

## Core Concepts & Technical Mechanisms

Thread-first multiplayer agent workspace; **DeltaDB** operation-level log linking micro-edits between Git commits to generating prompts/threads.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust/GPUI (+ WASM), SQLite CRDT log.
* Licensing & supply-chain posture: **Proprietary** desktop/CLI; `delta-claude` **AGPL-3.0**; DeltaDB closed.
* Verdict rationale: Independently build a `ChangeId`-keyed edit-to-prompt provenance store over SQLite/CRDT without Delta binaries or AGPL plugins.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Thread-first multiplayer agent workspace; **DeltaDB** operation-level log linking micro-edits between Git commits to generating prompts/threads.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Independently build a `ChangeId`-keyed edit-to-prompt provenance store over SQLite/CRDT without Delta binaries or AGPL plugins.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** desktop/CLI; `delta-claude` **AGPL-3.0**; DeltaDB closed; Rust/GPUI (+ WASM), SQLite CRDT log).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
