# Command Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary / commercial**
* **Language / Stack:** Node.js CLI (`command-code`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Command Code** (`commandcode.ai`)

---

## Core Concepts & Technical Mechanisms

Open-model-tuned harness, MCP, worktrees, safety hooks, **`taste-1`** (stores preferences in `.commandcode/taste/taste.md`; audits showed prompt/context extraction over history/transcripts, not a fine-tuned model).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Node.js CLI (`command-code`).
* Licensing & supply-chain posture: **Proprietary / commercial**.
* Verdict rationale: Build transparent local `.ade/taste.md` extraction from accepted/rejected diff hunks natively in Rust (`ade-vcs`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Open-model-tuned harness, MCP, worktrees, safety hooks, **`taste-1`** (stores preferences in `.commandcode/taste/taste.md`; audits showed prompt/context extraction over history/transcripts, not a fine-tuned model).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build transparent local `.ade/taste.md` extraction from accepted/rejected diff hunks natively in Rust (`ade-vcs`).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary / commercial**; Node.js CLI (`command-code`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
