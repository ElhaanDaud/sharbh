# Codex CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`codex-rs`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Codex CLI** (`openai/codex`)

---

## Core Concepts & Technical Mechanisms

Separates OS sandbox modes from approval policies; macOS Seatbelt + Linux `bwrap`/`seccomp`; structured `apply_patch`; JSON-RPC `app-server`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`codex-rs`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Implement sandbox/approval separation and `apply_patch` natively inside `ade-sandbox` and `ade-agent-worker` (optional BYO-subscription `codex` CLI ACP interop).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Separates OS sandbox modes from approval policies; macOS Seatbelt + Linux `bwrap`/`seccomp`; structured `apply_patch`; JSON-RPC `app-server`.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement sandbox/approval separation and `apply_patch` natively inside `ade-sandbox` and `ade-agent-worker` (optional BYO-subscription `codex` CLI ACP interop).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; **Rust** (`codex-rs`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
