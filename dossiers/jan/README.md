# Jan

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [janhq/jan](https://github.com/janhq/jan)
* **Access & License:** **`Apache-2.0`** (`janhq/jan` relicensed from **`GNU AGPL-3.0`** to **`Apache-2.0`** in May 2025; GitHub SPDX reports `NOASSERTION` due to historical/multi-component licensing)
* **Language / Stack:** **Tauri + Rust** backend, **TypeScript/React** frontend, direct native **`llama.cpp`** integration (legacy `Cortex` / `cortex.cpp` / `nitro` removed starting `v0.6.6`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Jan** (`janhq/jan`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `janhq/jan` | SPDX `NOASSERTION` | release `v0.8.8` | stars `46,763` | pushed `2026-11-23` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Jan (`janhq/jan`) is a local-first desktop AI chat client built with **Tauri** (Rust backend + React/TypeScript webview). After removing its legacy `Cortex` (`cortex.cpp` / `nitro`) layer around `v0.6.6` and relicensing from `AGPL-3.0` to `Apache-2.0` in May 2025, Jan drives native `llama.cpp` directly.

* **Direct `llama.cpp` backend:** Replaced the deprecated `Cortex` intermediate server (`v0.6.6+`) to track upstream `llama.cpp` kernels, quantizations, and GPU fixes faster.
* **`v0.8.8` local security hardening:** Added **Trusted Hosts** validation on the local API server to block unauthorized browser origins, tightened file/path access checks, and sandboxed external links to the system browser.
* **GGUF lifecycle & hardware-fit checks:** Discovers, downloads, stores, and cleans up quantized `GGUF` weights locally with basic RAM/VRAM fit estimates.
* **Automatic engine binary updates:** Fetches platform-specific prebuilt `llama.cpp` builds matched to detected CPU SIMD instructions and GPU backends (`Metal`, `CUDA`, `Vulkan`).
* **Tuned runtime flag exposure:** Maps UI toggles (GPU layer offload, context window length, flash attention, KV-cache quantization) into `llama.cpp` CLI parameters.
* **Tauri desktop shell:** Runs cross-platform macOS, Windows, and Linux installers with lower baseline footprint than Electron competitors.
* **Loopback OpenAI-compatible server:** Serves local chat/completion endpoints for external desktop clients behind `Trusted Hosts` origin enforcement.
* **May 2025 license pivot:** Relicensed core repo from `GNU AGPL-3.0` to `Apache-2.0` (exact relicensing PR/file-header audit remains required before inspecting any specific post-May-2025 file).
* **Extension runtime:** Supports optional desktop UI plugins and provider connectors inside the Tauri React shell.
* **Offline-first privacy model:** Runs local weights fully offline without requiring a Jan account or cloud relay.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Indirect / legacy | Focuses on desktop GUI; local HTTP server exposes headless OpenAI-compatible routes. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Primary | Tauri + Rust + React/TypeScript desktop chat client (`v0.8.8`). |
| IDE | Not shipped | No native code editor or LSP extension. |
| Web | API-only | Localhost OpenAI-compatible HTTP endpoint protected by `Trusted Hosts` checks. |
| Mobile | Not shipped | No mobile IDE/chat client in this repo. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Security settings (`v0.8.8`):** `Trusted Hosts` allowlist guards the local API against cross-origin browser DNS-rebinding or unauthorized localhost requests.
* **Engine flags:** Exposes `llama.cpp` GPU offload layers, context length, flash-attention, and KV-cache quantization knobs from the Rust host backend.
* **Legacy deprecation:** Older `cortex.cpp` / `nitro` CLI binaries and flags are retired after `v0.6.6`.

---

## Architecture

```mermaid
flowchart LR
    UI["Tauri React/TypeScript Chat UI"] --> Host["Tauri Rust Host Backend (v0.8.8)"]
    API["Local API (Trusted Hosts Guard)"] --> Host
    Host --> Mgr["GGUF & Engine Auto-Updater (Metal/CUDA/Vulkan)"]
    Mgr --> Llama["Direct llama.cpp Subprocess (No Cortex)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** `v0.8.8` holds `46,763` GitHub stars with active commits pushed `2026-11-23`.
* **Measured runtime benchmarks:** Upstream publishes no reproducible head-to-head idle-RSS or token-per-second ADE benchmarks comparing Jan `v0.8.8` against pure-Rust `mistral.rs` (`unmeasured` ADE overhead).
* **Architecture simplification:** Removing the deprecated `Cortex` layer eliminated `1` extra local daemon hop from every inference request.

---

## Architectural Trade-offs, Security & User Pain Points

* **SPDX `NOASSERTION` relicense watch-item:** Although publicly relicensed from `AGPL-3.0` to `Apache-2.0` in May 2025, GitHub reports `NOASSERTION`—requiring strict file-header verification before referencing any upstream code.
* **Silent binary auto-updater risk:** Automatically downloading prebuilt `llama.cpp` binaries breaks reproducible offline builds unless gated behind pinned SHA-256 checksums and air-gap overrides.
* **Standalone consumer chat shell:** Ships a full Tauri webview, React UI, and plugin runtime rather than a modular headless Rust crate embeddable inside `srxd`.
* **Local API origin risks (fixed in `v0.8.8`):** Pre-`v0.8.8` builds highlighted cross-origin localhost exposure before `Trusted Hosts` validation and external-link sandboxing landed.
* **No ADE lease broker or tool grammar:** Lacks `Cedar` authorization, Resource Lease Broker coordination across voice/embedding workers, and `llguidance` MCP schema compilation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves dropping intermediate wrappers (`Cortex`) for direct `llama.cpp` management simplifies local GGUF inference across Metal, CUDA, and Vulkan.
* `v0.8.8` `Trusted Hosts` validation demonstrates practical localhost security hygiene for local inference servers.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-llm` (`Supersede`):** Implements `models.dev` catalog lookup, checksummed resumable GGUF downloads, hardware-fit checks, and `llama.cpp` / `mistral.rs` lifecycle natively inside Sharbh's `MIT` core—zero Tauri webview or React shell.
* **Unified Resource Lease Broker:** Coordinates GGUF VRAM allocation jointly with voice, embedding, and build workers using TTL eviction matrices plus `llguidance` tool grammars.
* **Pinned offline-safe updates:** Never auto-downloads unverified engine binaries silently; enforces pinned SHA-256 hashes and air-gapped local mirrors.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding a second Tauri/React desktop chat UI and extension runtime inside Sharbh.
* Unverified silent binary auto-updaters incompatible with reproducible offline builds.
* Managing LLM VRAM independently from embedding, voice, and build workers.

---

## Primary Sources

* [janhq/jan GitHub repository](https://github.com/janhq/jan)
* [Jan v0.8.8 release notes](https://github.com/janhq/jan/releases/tag/v0.8.8)
* [Jan official documentation and changelog](https://jan.ai/changelog)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [GPT4All Dossier](../gpt4all/README.md)
* [Design Directory Index](../README.md)
