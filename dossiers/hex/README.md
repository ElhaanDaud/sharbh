# Hex

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [anomalyco/hex](https://github.com/anomalyco/hex)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** (macOS, Windows, Linux); custom **`transcribe.cpp`** fork (`Metal` on macOS, `Vulkan` on Windows/Linux); CLI, local HTTP API, TypeScript SDK, **MCP server**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Hex** (`anomalyco/hex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/hex` | SPDX `MIT` | release `v3.9.1` | stars `11,228` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Hex (`anomalyco/hex`, `v3.9.1`) is an `MIT`-licensed, local-first cross-platform voice dictation app written primarily in **Rust** (used by OpenCode Desktop via `hex-client`) that replaces cloud dictation subscriptions such as Wispr Flow with offline ASR inference.

* **Push-to-talk global dictation:** User holds a global shortcut (e.g., `Option` on macOS), speaks, and on release Hex transcribes locally and pastes text into the active window.
* **Custom `transcribe.cpp` backend:** Runs accelerated native ASR inference via **`Metal`** on macOS and **`Vulkan`** on Windows/Linux (zero Python runtime).
* **Four open-weight ASR families:** Supports **`Whisper`** (up to `99` languages), **`Parakeet`** (fast NVIDIA TDT streaming), **`Qwen3-ASR`** (LLM-decoder contextual accuracy), and **`SenseVoice`** (fast multilingual + acoustic events).
* **Built-in MCP server:** Exposes voice capture tools and meeting-transcript resources (`hex-meeting://`) directly to `Claude Code`, `Codex`, and `OpenCode`.
* **Developer-friendly API surfaces:** Ships a scriptable CLI, local HTTP API, and TypeScript SDK (`hex-client`) alongside the desktop app.
* **Zero cloud audio upload:** Runs speech-to-text completely offline without accounts, word caps, or subscription fees.
* **Related Rust crate ecosystem:** Ecosystem also explores thin Rust wrappers such as `transcribe-rs` alongside Hex's custom `transcribe.cpp` fork.
* **Multi-platform binary coverage:** Packages native installers spanning macOS, Windows, and Linux desktops.
* **Meeting & long-form capture:** Extends short push-to-talk snippets into indexed meeting transcripts accessible over `hex-meeting://`.
* **Open `MIT` design reference:** Clean local-first audio UX proving pure-Rust/native ASR matches cloud dictation usability.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Supported | Command-line transcription, daemon control, and local API triggers. |
| TUI | Not shipped | Desktop tray/overlay dictation UX. |
| Desktop GUI | Primary | Native cross-platform Rust push-to-talk dictation app (`v3.9.1`). |
| IDE | MCP / paste | Injects text via clipboard paste; integrates with agents via `hex-meeting://` MCP. |
| Web | API-only | Local HTTP API; no hosted browser workspace. |
| Mobile | Not shipped | Desktop-only dictation focus inside `anomalyco/hex`. |
| Tablet | Not shipped | No tablet app. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **MCP resource scheme:** Exposes recorded meeting transcripts over `hex-meeting://` URIs to MCP-capable agents.
* **GPU backends:** Selects `Metal` on macOS and `Vulkan` on Windows/Linux inside its custom `transcribe.cpp` fork.
* **Client SDK:** OpenCode Desktop embeds `hex-client` (TypeScript SDK) talking to Hex's local HTTP API.

---

## Architecture

```mermaid
flowchart LR
    Key["Global Hotkey (e.g., Option)"] --> Mic["OS Audio Capture"]
    Mic --> Engine["transcribe.cpp Fork (Metal / Vulkan)"]
    Engine --> Models["Whisper / Parakeet / Qwen3-ASR / SenseVoice"]
    Models --> Paste["Clipboard Paste to Focused Window"]
    Models --> MCP["Local HTTP API + MCP (hex-meeting://)"]
    MCP --> Agents["OpenCode / Claude Code / Codex"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v3.9.1` holds `11,228` GitHub stars with daily commits pushed `2026-12-20`.
* **Model & language coverage:** Supports `4` major open-weight ASR families (`Whisper` up to `99` languages, `Parakeet` TDT, `Qwen3-ASR`, `SenseVoice`).
* **Measured ADE contention:** Upstream publishes no combined VRAM/unified-memory residency table running Hex concurrently alongside local `32B` LLMs and Cargo builds (`unmeasured` combined RSS vs. Sharbh's Brokered `~1.5`–`2 GB` INT8 `Parakeet TDT`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Uncoordinated VRAM / unified memory:** Running Hex beside local LLMs spawns two independent GPU contexts competing for Metal/Vulkan memory, microphone locks, and global hotkeys.
* **Fragile clipboard-paste injection:** Blindly pasting raw text lacks AST context, live `SCIP` symbol hotword biasing, or preview gates before entering a shell prompt.
* **Extra native C/C++ fork to maintain:** Maintaining a bespoke `transcribe.cpp` fork beside `sherpa-onnx`/`ort` and `llama.cpp` adds duplicate CVE patching and offline build surface.
* **No destructive-command gate:** Treats spoken prose and destructive shell commands identically when focused on an active terminal.
* **Separate resident daemon:** Adds a second always-on background process outside `srxd` supervision.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves an `MIT`-licensed local-first Rust dictation app replaces cloud Wispr Flow across macOS, Windows, and Linux with zero account or subscription lock-in.
* Clean `4`-model ASR catalog plus `hex-meeting://` MCP resources.

### How Sharbh Outperforms or Uses It

* **Embedded `srx-voice` (`Supersede`):** Integrates local dictation directly into `srx-voice` under `MIT`—one daemon, one hotkey listener, one Metal/Vulkan context.
* **Unified Resource Lease Broker:** Negotiates `Parakeet TDT` (`~1.5`–`2 GB` INT8) memory leases jointly with local coding LLMs so unified memory never thrashes.
* **Workspace-aware ASR & safe shell preview:** Feeds live `SCIP`/`tree-sitter` symbols into `sherpa-onnx` Aho-Corasick hotwords (`modified_beam_search`), shows preview/edit buffers before terminal execution, and enforces `Cedar` voice control classes.
* **Optional Hex `Interop`:** Existing Hex users may optionally point Sharbh at a local Hex HTTP/MCP endpoint while native `srx-voice` remains default.

### Structural Weaknesses Sharbh Refuses to Inherit

* Standalone dictation daemons competing blindly for GPU memory outside the Resource Lease Broker.
* Bespoke `transcribe.cpp` forks duplicating Sharbh's `SttBackend` trait over `ort`/`sherpa-onnx`.
* Blindly pasting raw transcripts into active shell PTYs without preview or command-class checks.

---

## Primary Sources

* [anomalyco/hex GitHub repository](https://github.com/anomalyco/hex)
* [Hex v3.9.1 releases](https://github.com/anomalyco/hex/releases)
* [transcribe-rs crate overview on lib.rs](https://lib.rs/crates/transcribe-rs)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Pipecat Dossier](../pipecat/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
