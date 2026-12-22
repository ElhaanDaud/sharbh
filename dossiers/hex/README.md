# Hex

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [anomalyco/hex](https://github.com/anomalyco/hex)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Rust** (macOS, Windows, Linux); custom **`transcribe.cpp`** fork (`Metal` on macOS, `Vulkan` on Windows/Linux); CLI, local HTTP API, TypeScript SDK, **MCP server**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Hex** (`anomalyco/hex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/hex` | SPDX `MIT` | release `v3.9.1` | stars `11,332` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v3.9.1` (`pushed 2026-12-20`, `11,228` stars, `MIT`):** Delivers cross-platform Rust push-to-talk dictation over a custom `transcribe.cpp` fork (`Metal` on macOS, `Vulkan` on Windows/Linux) supporting `Whisper` (`99` languages), `Parakeet`, `Qwen3-ASR`, and `SenseVoice`, plus `hex-meeting://` MCP resources, CLI, local HTTP API, and `hex-client` TypeScript SDK.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Interface / Scheme | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Global hotkey** | Push-to-talk (for example `Option` on macOS) | Records while held; pastes on release | `srx-voice` preview buffer gate |
| **ASR backends** | `Metal` (macOS), `Vulkan` (Win/Linux) | Runs custom `transcribe.cpp` fork offline | Brokered `SttBackend` (`sherpa-onnx`) |
| **Model families** | `Whisper`, `Parakeet`, `Qwen3-ASR`, `SenseVoice` | Local weights; zero cloud audio upload | Leased `Parakeet TDT` INT8 |
| **MCP resources** | `hex-meeting://` | Exposes meeting transcripts to MCP agents | `srx-index` searchable transcripts |
| **Local API / SDK** | Local HTTP API + `hex-client` TS SDK | Connects OpenCode Desktop to Hex daemon | In-process `srx-voice` inside `srxd` |

---

## Developer Workflow Analysis

1. **Hold push-to-talk:** Developer presses global shortcut (such as `Option` on macOS) to capture speech locally without cloud uploads.
2. **Offline GPU decode:** Custom `transcribe.cpp` fork transcribes via `Metal` or `Vulkan` across `4` supported ASR model families.
3. **Clipboard paste:** Hex pastes raw recognized text into whichever editor or terminal window holds focus.
4. **Meeting recall:** Agents query recorded meeting notes via `hex-meeting://` MCP resources or `hex-client`.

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

## SWOT Analysis

* **Strengths**
  * Local-first `MIT` Rust dictation (`v3.9.1`, `11,228` stars) replaces cloud Wispr Flow subscriptions.
  * Supports `4` open-weight ASR families (`Whisper`, `Parakeet`, `Qwen3-ASR`, `SenseVoice`) on `Metal`/`Vulkan`.
  * Exposes `hex-meeting://` MCP resources, scriptable CLI, local HTTP API, and `hex-client` SDK.
* **Weaknesses**
  * Uncoordinated GPU context competes with local `32B` LLMs for VRAM/unified memory.
  * Clipboard-paste injection skips AST context, `SCIP` hotwords, and shell preview gates.
  * Custom `transcribe.cpp` C/C++ fork adds duplicate CVE patching alongside `ort`/`sherpa-onnx`.
* **Opportunities**
  * Sharbh embeds `srx-voice` directly inside `srxd` under one `ResourceLeaseBroker` GPU context.
  * Feeds live `SCIP` and `tree-sitter` symbols into `sherpa-onnx` Aho-Corasick hotwords offline.
* **Threats**
  * Raw spoken text pasted into active shell PTYs executes destructive commands without review.
  * Standalone always-on dictation daemon fragments hotkey handling outside `srxd`.

---

## STRIDE Threat Model

| Category | Threat in `Hex` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Background audio or spoofed local call injects text | Unintended prompt or shell command | Preview buffer + `Cedar` voice classes (`ADR-0007`) |
| **Tampering** | Misheard symbol pastes wrong CLI flag or path | Broken command or silent file edit | `SCIP` hotword boost + editable preview (`ADR-0003`) |
| **Repudiation** | Direct clipboard paste leaves no transcript audit | Hard to trace origin of bad command | Logged transcripts inside `srx-audit.db` |
| **Information Disclosure** | Unauthenticated local HTTP API or `hex-meeting://` | Local process reads private meeting notes | `SO_PEERCRED` UDS + `Cedar` gates |
| **Denial of Service** | Two GPU contexts thrash Metal/Vulkan VRAM | Local LLM or Cargo build stalls | Unified `ResourceLeaseBroker` (`ADR-0011`) |
| **Elevation of Privilege** | Pasted voice command runs inside admin PTY | Unintended destructive host action | Mandatory preview gate before terminal submit |

---

## Competitive Positioning and TCO

| Dimension | `Hex` (`v3.9.1`) | Sharbh (`srx-voice` + `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` (Rust + custom `transcribe.cpp` fork) | `MIT` pure-Rust `srx-voice` wrapper | Single `MIT` core |
| **Pricing / TCO** | Free OSS; extra C/C++ fork patch cost | Free embedded; zero extra daemon ops | Zero subscription |
| **Idle RSS / Footprint** | Separate daemon + GPU context (`Unmeasured`) | Brokered `Parakeet TDT` INT8 (`~1.5–2 GB`) | Single VRAM broker |
| **Offline / Air-Gap** | 100% offline local ASR | 100% offline local ASR + `SCIP` boost | `AirgapLocal` default |
| **Symbol Accuracy Hint** | Raw transcription; no AST hotwords | `SCIP`/`tree-sitter` Aho-Corasick hotwords | Lower symbol WER |
| **Shell Safety Gate** | Direct clipboard paste into active window | Preview buffer + `Cedar` command classes | Zero accidental exec |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Privacy-focused engineer:** Replaces cloud dictation with offline ASR; switching to `srx-voice` removes duplicate daemon and hotkey friction.
* **Local-LLM operator:** Runs dictation beside coding LLMs; moving to `ResourceLeaseBroker` eliminates unified-memory thrash friction.
* **Systems engineer:** Dictates Rust symbols accurately; adding `SCIP` hotwords cuts manual paste-edit friction.
* **Existing Hex team:** Keeps `hex-meeting://` optionally as `Interop`; gradual transition avoids forced migration friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **GPU VRAM thrashing** | Separate Hex + LLM Metal/Vulkan contexts | System stalls or OOMs on laptop | High | Joint `ResourceLeaseBroker` leases (`ADR-0011`) |
| **Destructive voice paste** | Raw transcript pastes into active shell PTY | Accidental deletion or push | Critical | Preview/edit buffer + `Cedar` voice classes |
| **Symbol hallucination** | ASR lacks project-specific hotwords | Wrong crate or identifier typed | Medium | Live `SCIP`/`tree-sitter` hotwords (`ADR-0003`) |
| **C/C++ fork CVE drift** | Bespoke `transcribe.cpp` lags upstream fixes | Unpatched native decoder defect | Medium | Single `SttBackend` trait over `sherpa-onnx` |
| **Duplicate daemon conflict** | Two background listeners fight for hotkey | Missed or double dictation capture | Low | Single `srxd` supervisor + hotkey owner |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-conscious developers and coding-agent users on macOS, Windows, and Linux who replace cloud Wispr Flow subscriptions with local push-to-talk dictation. |
| **Positioning & Messaging** | Frames `Hex` (`v3.9.1`) as an `MIT` offline Rust dictation engine that runs `Whisper`, `Parakeet`, `Qwen3-ASR`, and `SenseVoice` on `Metal`/`Vulkan` with zero accounts or fees. |
| **Distribution & Acquisition Channels** | GitHub (`anomalyco/hex`, `11,332` stars), native desktop installers, `hex-client` TypeScript SDK embedded inside OpenCode Desktop, and `hex-meeting://` `MCP` server resources. |
| **Pricing, Packaging & Monetization** | Pure open-source `MIT` (`$0`) replacement for paid cloud dictation subscriptions. Commercial licenses or enterprise support revenue are `Undisclosed` (`None`). |
| **Sales Motion & Adoption Loop** | Zero-account hotkey install hooks solo users off Wispr Flow, while `hex-client` and `hex-meeting://` `MCP` pull coding agents (`OpenCode`, `Claude Code`, `Codex`) into daily transcripts. |
| **Ecosystem, Partnerships & Moats** | OpenCode Desktop tie-in via `hex-client`, `4`-family open-weight ASR catalog (`99` `Whisper` languages), and `Metal`/`Vulkan` support via custom `transcribe.cpp` build strong traction. |
| **Retention, Expansion & Risks** | Global hotkey habit creates high stickiness. VRAM contention beside local `32B` LLMs, `transcribe.cpp` C/C++ CVE drift, and unsafe raw clipboard shell pastes risk breakage. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Capture local-LLM engineers who hit unified-memory/VRAM thrash between `Hex` and `32B` models, symbol transcription errors, or unsafe raw voice pastes into terminal PTYs.
* **Migration & proof-of-value motion:** Keep optional `hex-meeting://` `Interop` while teams run native `MIT` `srx-voice` inside `srxd`. Pair `SttBackend` (`sherpa-onnx`/`ort`), `Parakeet TDT` INT8 (`~1.5–2 GB`) under `ResourceLeaseBroker`, `SCIP`/`tree-sitter` hotwords, and `srx-audit.db` (`ADR-0001`, `ADR-0003`, `ADR-0007`, `ADR-0011`).
* **Counter-messaging:** Replace duplicate GPU daemons, bespoke `transcribe.cpp` forks, and blind clipboard pastes with one memory-brokered Rust ADE that offers live symbol boosts and `Cedar` preview buffers.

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

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0003: Search and Indexing Architecture](../../adr/0003-search.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADR-0011: Local Inference Engine Strategy](../../adr/0011-inference.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Pipecat Dossier](../pipecat/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
