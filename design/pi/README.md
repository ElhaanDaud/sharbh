# Pi

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript/Node.js (`pi-ai`, `pi-agent-core`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pi** (`earendil-works/pi`)

---

## Core Concepts & Technical Mechanisms

`<1k`-token system prompt + 4 tools; branchable JSONL session trees; `--mode rpc` + `pi-acp`; cache-safe compaction (`cacheRetention: "none"`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript/Node.js (`pi-ai`, `pi-agent-core`).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Deliver `<1k`-token minimal mode, branchable session trees, and cache-safe compaction natively in Rust (optional `pi-acp` escape hatch).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: `<1k`-token system prompt + 4 tools; branchable JSONL session trees; `--mode rpc` + `pi-acp`; cache-safe compaction (`cacheRetention: "none"`).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver `<1k`-token minimal mode, branchable session trees, and cache-safe compaction natively in Rust (optional `pi-acp` escape hatch).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; TypeScript/Node.js (`pi-ai`, `pi-agent-core`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
