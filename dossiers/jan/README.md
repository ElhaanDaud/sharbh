# Jan

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [janhq/jan](https://github.com/janhq/jan)
* **Access & License:** **`Apache-2.0`** (`janhq/jan` relicensed from **`GNU AGPL-3.0`** to **`Apache-2.0`** in May 2025; GitHub SPDX reports `NOASSERTION` due to historical/multi-component licensing)
* **Language / Stack:** **Tauri + Rust** backend, **TypeScript/React** frontend, direct native **`llama.cpp`** integration (legacy `Cortex` / `cortex.cpp` / `nitro` removed starting `v0.6.6`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Jan** (`janhq/jan`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `janhq/jan` | SPDX `NOASSERTION` | release `v0.8.8` | stars `46,788` | pushed `2026-11-23` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Evolution

* **License pivot (May 2025):** Jan relicensed its core repository from `GNU AGPL-3.0` to `Apache-2.0`; GitHub SPDX still reports `NOASSERTION` due to historical and multi-component headers.
* **`Cortex` removal (`v0.6.6+`):** Releases dropped the legacy `Cortex` (`cortex.cpp` / `nitro`) intermediate daemon and moved to direct native `llama.cpp` execution.
* **Localhost hardening (`v0.8.8`, pushed `2026-11-23`):** Release `v0.8.8` adds **Trusted Hosts** allowlist validation for the local API server, tighter file/path checks, and external-link sandboxing to the system browser.
* **Engine auto-updates:** Recent builds download prebuilt `llama.cpp` binaries matched to CPU SIMD instructions and GPU backends (`Metal`, `CUDA`, `Vulkan`).
* **Release-history note:** Detailed per-patch changelog diffs between `v0.6.6` and `v0.8.8` are unverified in local cache beyond the linked release page.

---

## Settings, Configuration, and Feature Matrix

| Setting / Knob | Scope | Effect | Sharbh Mapping (`srx-llm` / `srxd`) |
| --- | --- | --- | --- |
| `Trusted Hosts` | Local API server (`v0.8.8`) | Origin allowlist blocking unauthorized browser requests | Fail-closed loopback + cap token (`ADR-0011`) |
| GPU offload layers | `llama.cpp` launch flag | Controls layers placed in VRAM | Lease Broker VRAM budget (`ADR-0011`) |
| Context window length | `llama.cpp` launch flag | Sets active token buffer size | `srx-llm` profile manifest |
| Flash attention | `llama.cpp` launch flag | Toggle attention kernel path | Hardware-fit capability probe |
| KV-cache quantization | `llama.cpp` launch flag | Cuts KV-cache VRAM usage | Memory-tier auto-selection |
| GGUF storage path | Desktop data dir | Stores downloaded quantized weights | Checksummed local CAS store |
| Backend auto-updater | Engine manager | Fetches SIMD/GPU `llama.cpp` build | Pinned SHA-256 + air-gap mirror |
| External link policy | Tauri shell (`v0.8.8`) | Routes links to system browser | Sandboxed URI opener |

* **Precedence order:** `v0.8.8` `Trusted Hosts` enforcement guards the loopback OpenAI-compatible server before requests reach the direct `llama.cpp` subprocess.
* **Legacy deprecation:** Retired `cortex.cpp` and `nitro` CLI flags no longer apply on `v0.6.6+`.

---

## Developer Workflow Analysis

1. **Install and hardware scan:** A developer launches the Tauri desktop shell, which detects CPU SIMD features and GPU backends (`Metal`, `CUDA`, `Vulkan`).
2. **Engine and model fetch:** Jan downloads a matching prebuilt `llama.cpp` binary and fetches quantized `GGUF` weights with basic RAM/VRAM fit estimates.
3. **Runtime tuning:** The user adjusts GPU layer offload, context length, flash attention, and KV-cache quantization through UI controls mapped to `llama.cpp` CLI flags.
4. **Local API exposure:** External tools call the loopback OpenAI-compatible HTTP endpoint, guarded in `v0.8.8` by the `Trusted Hosts` origin allowlist.
5. **Offline execution:** Inference runs locally without a Jan account or cloud relay, keeping prompts on the machine.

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

## SWOT Analysis

* **Strengths:** Direct `llama.cpp` execution without `Cortex`, cross-platform Tauri shell, `v0.8.8` `Trusted Hosts` guard, offline privacy, and `46,763` GitHub stars.
* **Weaknesses:** GitHub SPDX `NOASSERTION` watch-item, silent prebuilt binary auto-updates, and standalone consumer chat UI rather than an embeddable Rust crate.
* **Opportunities:** Confirms direct native engine control beats extra local proxy daemons for Sharbh's `srx-llm` design (`ADR-0011`).
* **Threats:** Prebuilt binary supply-chain compromise or DNS-rebinding regressions on loopback endpoints threaten local developer hosts.

---

## Competitive Positioning and TCO

| Dimension | Jan (`v0.8.8`) | Sharbh `srx-llm` Target |
| --- | --- | --- |
| Primary shell | Tauri + Rust + React webview | Headless Rust crate inside `srxd` |
| Inference path | Direct `llama.cpp` subprocess | `mistral.rs` / `llama.cpp` behind trait |
| License posture | `Apache-2.0` (SPDX `NOASSERTION`) | Clean-room `MIT` core |
| Engine updates | Auto-downloaded prebuilt binary | Pinned SHA-256 + air-gap mirror |
| VRAM coordination | Standalone chat model only | Resource Lease Broker (LLM/voice/embed) |
| Local API guard | `Trusted Hosts` allowlist (`v0.8.8`) | Partitioned UDS + cap token + `Trusted Hosts` |

* **Operational TCO:** Embedding `srx-llm` removes a duplicate desktop webview, React extension runtime, and separate model updater.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Offline engineer:** Wants private local `GGUF` chat without cloud accounts or complex CLI flag recall.
* **Local-API integrator:** Wants an OpenAI-compatible localhost server protected from cross-origin browser requests.
* **Platform security lead:** Wants reproducible, checksum-pinned inference engines with zero silent network downloads.
* **Switching costs:** Low for model weights because standard `GGUF` files stay reusable; migrating from Jan's desktop GUI to Sharbh requires using `srx` UI surfaces instead of Jan's React plugins.

---

## STRIDE Threat Model

| Category | Risk in Jan (`v0.8.8`) | Mitigation in Sharbh (`srx-llm`) |
| --- | --- | --- |
| **Spoofing** | Cross-origin browser request hits localhost API | Enforce `Trusted Hosts` plus per-launch capability token |
| **Tampering** | Unpinned auto-downloaded `llama.cpp` binary | Require pinned SHA-256 verification and offline mirrors |
| **Repudiation** | Unlogged model download or local API access | Log model fetches and inference leases in `srx-audit.db` (`ADR-0006`) |
| **Information Disclosure** | File/path traversal or webview link escape | Keep path checks plus kernel sandbox isolation |
| **Denial of Service** | Unbounded VRAM load stalls voice/build workers | Resource Lease Broker TTL eviction across workers (`ADR-0011`) |
| **Elevation of Privilege** | Compromised React plugin executes host commands | Drop external webview plugin runtime; isolate tools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Auto-updater downloads bad binary | Broken inference or supply-chain hit | High | Hash mismatch or launch crash | Disable silent updates; require pinned SHA-256 |
| Localhost DNS-rebinding attack | Remote site reads local API | High | Invalid `Host` / `Origin` header | `Trusted Hosts` allowlist plus cap token |
| VRAM oversubscription | GPU OOM crashes session | Medium | Driver allocation failure | Hardware-fit probe plus Lease Broker eviction |
| Ambiguous relicense file header | License contamination risk | High | SPDX `NOASSERTION` flag | Clean-room boundary; never copy upstream code |
| Legacy `Cortex` flag usage | Startup config failure | Low | Unknown CLI argument | Keep versioned `srx-llm` config schema |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused desktop developers and AI power users who want local `GGUF` chat and a loopback OpenAI-compatible server without cloud accounts. |
| **Positioning & Messaging** | Offline-first Tauri desktop AI client with direct `llama.cpp` execution (`Cortex` removed in `v0.6.6+`) and `v0.8.8` `Trusted Hosts` localhost hardening. |
| **Distribution & Acquisition Channels** | High-velocity GitHub open-source funnel (`janhq/jan`, `46,788` stars, `v0.8.8`), cross-platform macOS/Windows/Linux installers, and local model catalog discovery. |
| **Pricing, Packaging & Monetization** | Free open-source client (`Apache-2.0` after May 2025 relicense from `GNU AGPL-3.0`; GitHub SPDX `NOASSERTION`). Commercial monetization tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-account local install: Tauri shell scans CPU SIMD and GPU (`Metal`/`CUDA`/`Vulkan`), downloads matching `llama.cpp` and `GGUF` weights, and exposes local HTTP routes. |
| **Ecosystem, Partnerships & Moats** | Large `46,788`-star community, automatic hardware-matched `llama.cpp` updates, React extension runtime, and portable `GGUF` model directories. |
| **Retention, Expansion & Risks** | Local chat history and React plugins drive retention. Risks include SPDX `NOASSERTION` audit friction, unpinned binary auto-updates, and missing multi-worker VRAM arbitration. |

### Sharbh Counter-GTM Playbook

* Displace Jan when developers outgrow a standalone Tauri/React consumer chat shell and need local `GGUF` inference coordinated alongside code builds, embeddings, and voice workers (`ADR-0011`).
* Migrate users cleanly because existing `GGUF` weights stay reusable inside `srx-llm` (`mistral.rs` and `llama.cpp` traits). Enforce `Resource Lease Broker` VRAM eviction, `llguidance` tool grammars, pinned SHA-256 manifests, and `srx-audit.db` lease receipts ([ADR-0006](../../adr/0006-transport.md), [ADR-0011](../../adr/0011-inference.md)).
* Counter-message on verifiable `MIT` provenance and deterministic security: zero SPDX `NOASSERTION` ambiguity, zero silent binary auto-updaters, and fail-closed `Trusted Hosts` plus capability tokens on loopback endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves dropping intermediate wrappers (`Cortex`) for direct `llama.cpp` management simplifies local GGUF inference across Metal, CUDA, and Vulkan.
* `v0.8.8` `Trusted Hosts` validation shows practical localhost security hygiene for local inference servers.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-llm` (`Supersede`):** Implements `models.dev` catalog lookup, checksummed resumable GGUF downloads, hardware-fit checks, and `llama.cpp` / `mistral.rs` lifecycle natively inside Sharbh's `Apache-2.0` core—zero Tauri webview or React shell ([ADR-0011](../../adr/0011-inference.md)).
* **Unified Resource Lease Broker:** Coordinates GGUF VRAM allocation jointly with voice, embedding, and build workers using TTL eviction matrices plus `llguidance` tool grammars.
* **Pinned offline-safe updates:** Never auto-downloads unverified engine binaries silently; enforces pinned SHA-256 hashes and air-gapped local mirrors, with lease audit logs in `srx-audit.db` ([ADR-0006](../../adr/0006-transport.md)).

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
