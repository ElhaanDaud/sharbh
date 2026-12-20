# Jan

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [janhq/jan](https://github.com/janhq/jan)
* **Access & License:** **Apache-2.0** (`janhq/jan`; **relicensed from GNU AGPLv3 to Apache-2.0 in May 2025** — exact commit/PR identifier not retrieved / unverified)
* **Language / Stack:** Tauri + Rust backend, TypeScript/React frontend, direct native `llama.cpp` integration *(legacy `Cortex` / `cortex.cpp` layer deprecated and removed starting around `v0.6.6` in mid-2025)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Jan** (`janhq/jan`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `janhq/jan` | SPDX `NOASSERTION` | release `v0.8.8` | stars `46,763` | pushed `2026-11-23` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Jan is a local-first desktop AI chat client built with Tauri (Rust host backend + React/TypeScript webview). After removing its legacy `Cortex` (`cortex.cpp`) intermediate layer around `v0.6.6` (mid-2025) and relicensing from `AGPLv3` to **`Apache-2.0`** in May 2025, Jan simplified directly onto native `llama.cpp` subprocess management:

* **GGUF lifecycle & downloads:** Discovers, downloads, stores, and cleans up quantized GGUF model files locally with hardware-fit checks.
* **Engine auto-updates:** Manages platform-specific prebuilt `llama.cpp` binaries matching detected CPU instruction sets and GPU accelerators (Metal, CUDA, Vulkan).
* **Tuned `llama.cpp` flag exposure:** Translates UI settings (GPU layer offload, context window length, flash attention, KV-cache quantization) into `llama.cpp` runtime parameters driven from the Rust host process.

---

## Architectural Trade-offs & Limitations

* **Standalone chat-app shell:** Packaged as a complete consumer chat desktop application with its own Tauri webview, React UI, extension architecture, and local HTTP server—not a modular headless Rust crate reusable inside `srxd`.
* **No ADE/agent security or lease integration:** Lacks `Cedar` authorization, `srx-kernel` Resource Lease Broker integration across voice/embedding workers, `llguidance` MCP tool-schema compilation, and workspace-aware context budgets.
* **Auto-update supply-chain concern:** Automatic background downloads of native `llama.cpp` engine binaries must be gated behind explicit pinning, SHA-256 verification, and offline air-gap controls inside an enterprise/security-conscious ADE.
* **Relicense verification watch-item:** Although publicly relicensed to **Apache-2.0** in May 2025, confirm per-commit/file headers and exact relicensing PR before referencing any post-May-2025 component patterns.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** Rust/Tauri reference pattern showing direct `llama.cpp` lifecycle management without needing an extra `cortex.cpp` middleware daemon.
* Clean UX for local GGUF hardware-fit estimation, GPU-layer offload knobs, KV-cache quantization, and flash-attention toggles.
* Proves local desktop LLM setup can work offline without cloud accounts.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Sharbh implements GGUF model catalog lookup (`models.dev`), resumable checksummed downloads, SHA-256 integrity checks, hardware-capability detection, and `llama.cpp` / `mistral.rs` subprocess lifecycle **natively inside `srx-llm`**—without Jan's Tauri webview, React shell, or plugin system.
* **Unified local inference surface:** Pairs GGUF engine management directly with `srx-kernel`'s Resource Lease Broker (TTL eviction/swap matrices), `llguidance` dynamic grammar-constrained tool calling, and Sharbh's 5 SQLite cost/context circuit breakers.
* **Offline-first reproducible updates:** Never silently auto-downloads unverified engine binaries behind the user's back; engine and weight updates verify pinned hashes and support air-gapped local mirrors.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a second Tauri/React desktop chat UI and extension runtime inside Sharbh.
* Repeating Jan's deprecated `Cortex` extra-layer detour or shipping opaque silent binary auto-updaters incompatible with offline reproducible builds.
* Managing GGUF VRAM allocation separately from voice, embedding, and build-worker budgets.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
