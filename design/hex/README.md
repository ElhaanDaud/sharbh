# Hex

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [anomalyco/hex](https://github.com/anomalyco/hex)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (macOS, Windows, Linux); custom `transcribe.cpp` fork (Metal on macOS, Vulkan on Windows/Linux); CLI, MCP server, local HTTP API, and TypeScript SDK
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Hex** (`anomalyco/hex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/hex` | SPDX `MIT` | release `v3.9.1` | stars `11,228` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Hex (`anomalyco/hex`) is an open-source, MIT-licensed, local-first cross-platform voice dictation application written primarily in Rust (used by OpenCode Desktop via `hex-client`). It targets the exact user workflow commercial dictation apps like Wispr Flow charge subscriptions for, running speech recognition locally with zero account or cloud audio upload:

* **Push-to-talk dictation loop:** The user holds a global shortcut key (e.g., `Option` on macOS), speaks, and on release Hex transcribes locally and injects/pastes text into the active window.
* **Accelerated local model catalog:** Uses a custom fork of `transcribe.cpp` accelerated via **Metal** (macOS) and **Vulkan** (Windows/Linux), supporting multiple open-weight ASR models (Whisper, Parakeet, Qwen3-ASR, SenseVoice).
* **Developer & agent integration:** Ships a CLI, a local API, a TypeScript SDK, and a built-in **MCP server** exposing voice input and meeting transcript resources (`hex-meeting://`) directly to coding agents.

---

## Architectural Trade-offs & Limitations

* **Separate daemon & uncoordinated GPU memory:** Running Hex alongside an ADE and local LLMs creates two independent processes competing for VRAM, Metal unified memory, microphone locks, and global hotkey bindings with no shared Resource Lease Broker.
* **Clipboard-paste injection fragility:** Pasting transcribed text into the currently focused window lacks native editor AST awareness, symbol-aware hotword biasing from workspace indexes, or pre-insertion diff/transcript preview gates when speaking into a shell prompt.
* **Second native inference stack:** Bundling a custom `transcribe.cpp` fork alongside `sherpa-onnx`/`ort` and `llama.cpp` adds another C/C++ GPU backend to compile, patch, and audit for CVEs and offline reproducibility.
* **Missing destructive-action guardrails:** System-wide dictation into arbitrary focused terminals treats spoken prose identically to shell commands unless the receiving ADE classifies and previews input before execution.
* **Licensing & supply-chain posture:** **MIT**, compatible for clean-room design reference and optional HTTP/MCP interop.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves a **MIT**-licensed pure-Rust desktop dictation app can replace cloud-only Wispr Flow across macOS, Windows, and Linux with no subscriptions or word caps.
* Supports multiple modern local ASR families (Whisper, Parakeet, Qwen3-ASR, SenseVoice) with Metal and Vulkan acceleration.
* Exposes clean developer hooks (CLI, local API, MCP resources) rather than locking transcripts inside a closed GUI.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Sharbh embeds local dictation directly inside `srx-voice`, eliminating a second always-running desktop app, duplicate hotkey listener, and competing Metal/Vulkan context.
* **Unified Resource Lease Broker:** Unlike standalone Hex, `srx-voice` negotiates GPU/VRAM/RAM leases with `srx-kernel` so Parakeet TDT (`~1.5–2 GB` INT8) and local coding LLMs never thrash unified memory or trigger macOS/Linux OOM kills.
* **Workspace-aware ASR & safe shell insertion:** Sharbh feeds live `SCIP` / Tree-sitter repository symbols into `sherpa-onnx` Aho-Corasick hotwords (`modified_beam_search`), routes transcripts to a preview/edit buffer before terminal execution, and applies `Cedar`-gated voice control classes for destructive shell actions.
* **Optional interop:** Existing Hex users may optionally point Sharbh at a local Hex HTTP/MCP endpoint via `Interop`, while Sharbh's native `srx-voice` remains the default self-contained path.

### Structural Weaknesses Sharbh Refuses to Inherit
* Running an isolated dictation binary disconnected from the ADE's GPU/VRAM lease manager, workspace symbol graph, and `Cedar` policy engine.
* Maintaining a bespoke `transcribe.cpp` fork when Sharbh already isolates `ort`/`sherpa-onnx` and optional `whisper-rs` behind one `SttBackend` trait.
* Blindly pasting raw transcribed text into active shell PTYs without preview or command-class authorization.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
