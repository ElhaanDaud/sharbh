# llama-swap

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **MIT**
* **Language / Stack:** Go standalone binary
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`llama-swap`** (`mostlygeek/llama-swap`)

---

## Core Concepts & Technical Mechanisms

OpenAI/Anthropic reverse proxy starting/evicting local `llama-server`/vLLM/`whisper.cpp` via TTL, queues, and swap matrices.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go standalone binary.
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Build host-wide GPU/VRAM/RSS/codec eviction and swap-matrix policies natively inside `ade-kernel`'s Resource Lease Broker.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: OpenAI/Anthropic reverse proxy starting/evicting local `llama-server`/vLLM/`whisper.cpp` via TTL, queues, and swap matrices.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build host-wide GPU/VRAM/RSS/codec eviction and swap-matrix policies natively inside `ade-kernel`'s Resource Lease Broker.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**MIT**; Go standalone binary).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
