# Wispr Flow / Talon Voice / Superwhisper

* **Category:** Section 13. Accessibility, Voice & Multimodal Coding Surfaces
* **Source / Distribution:** [Wispr Flow](https://wisprflow.ai) | [Talon Voice](https://talonvoice.com) | [Superwhisper](https://superwhisper.com)
* **Access & License:** All three core runtimes **Proprietary** commercial binaries (community Talon grammar set `talonhub/community` is open source; Superwhisper wraps open-weight Whisper/Parakeet models)
* **Language / Stack:** Wispr Flow (cloud `Canto-2` STT + LLM formatting); Talon Voice (offline C/C++ core + embedded CPython 3 + `.talon` grammars + optional Tobii eye tracking); Superwhisper (local mode-based Whisper/Parakeet/Cohere Transcribe + optional cloud LLM)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wispr Flow / Talon Voice / Superwhisper**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `Wispr Flow / Talon Voice / Superwhisper` | core runtimes `Proprietary` (`talonhub/community` OSS) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Talon exposes REPL/scripting hooks; dictation tools focus on global hotkey overlays. |
| **TUI** | None | Operate as OS-level floating HUDs rather than terminal UIs. |
| **Desktop GUI** | Full | Primary macOS/Windows dictation apps; **Talon restricts Linux to X11 (Wayland unsupported)**. |
| **IDE** | Indirect | Injects formatted text or keystrokes into active editor windows via OS accessibility/input APIs. |
| **Web** | Indirect | Dictates into browser textboxes; Wispr Flow reads limited visible textbox context. |
| **Mobile** | Partial | Wispr Flow and Superwhisper offer mobile keyboard/voice apps; Talon is desktop-only. |
| **Tablet** | Partial | Same mobile keyboard availability for Wispr Flow and Superwhisper. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Wispr Flow `Context Awareness` + `Dictionary`:** Uploads limited visible text from the active textbox alongside manual team vocabulary entries to steer cloud capitalization and jargon formatting.
* **Talon `.talon` grammars + non-verbal noises:** Maps deterministic spoken commands plus acoustic pops/hisses to editor and OS actions scoped by active window context, optionally paired with Tobii 4C/5 eye tracking.
* **Superwhisper modes & rolling allowance:** Supports per-app prompt modes and custom vocabulary; Pro unlocks local Parakeet/Cohere Transcribe models; free Linux tier blends local models with a 10,000-word/30-day cloud allowance.
* **Superwhisper screenshot dictation:** Captures and annotates screenshots alongside spoken voice commands for visual bug/prompt input.

---

## Core Concepts and Technical Mechanisms

* **Cloud formatted dictation (`Wispr Flow`):** Streams microphone audio to server-side STT (`Canto-2`) and applies cloud LLM cleanup for fluent technical prose with zero local setup.
* **Deterministic voice grammars (`Talon Voice`):** Evaluates declarative offline context-scoped rules inside embedded CPython 3 so symbols, flags, and brackets never suffer LLM hallucination.
* **Local mode pipelines (`Superwhisper`):** Chains on-device speech weights (`Whisper`, `Parakeet`) with configurable post-processing modes and optional cloud refinement.
* **Two complementary UX patterns:** Dictation handles natural-language prompts and docs; deterministic grammars handle precision editing and hands-free navigation.

```mermaid
flowchart LR
    Mic["Microphone Audio"] --> Path{"Tool Architecture"}
    Path --> Wispr["Wispr Flow: Cloud STT + LLM Cleanup"]
    Path --> Talon["Talon: Offline Core + CPython .talon Grammars"]
    Path --> Super["Superwhisper: Local Parakeet/Whisper + Modes"]
    Wispr --> Inject["Active Window Text / Keystroke Injection"]
    Talon --> Inject
    Super --> Inject
```

---

## Release Notes and Feature Evolution

* **2026 voice coding baseline:** Contrasts Wispr Flow (`Canto-2` cloud STT + LLM prose cleanup), Talon Voice (offline C/C++ core + embedded CPython 3 `.talon` grammars + Tobii 4C/5; Linux X11-only), and Superwhisper (local `Whisper`/`Parakeet`/`Cohere Transcribe` modes + screenshot dictation + `10,000`-word/30-day free Linux cloud tier).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Product Feature / File | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Context & dictionary** | Wispr Flow `Context Awareness` + `Dictionary` | Sends visible textbox snippets to cloud (ZDR enterprise-only) | Offline `SCIP` + `tree-sitter` hotwords |
| **Deterministic grammars** | Talon `.talon` (`talonhub/community`) | Offline context-scoped commands + pops/hisses; X11-only | Pure-Rust `srx-voice` grammars |
| **Local model modes** | Superwhisper per-app modes | Selects `Whisper`, `Parakeet`, or `Cohere Transcribe` | `sherpa-onnx` + `Parakeet TDT 0.6B` |
| **Screenshot dictation** | Superwhisper visual capture | Pairs annotated screenshots with spoken prompts | `srx-voice` + `srx-ui` canvas |

---

## Developer Workflow Analysis

1. **Hotkey prose dictation:** Developer holds global dictation hotkey (Wispr Flow or Superwhisper) to convert natural speech into formatted prompt prose.
2. **Deterministic symbol control:** Hands-free developer speaks `.talon` grammar rules so flags, brackets, and symbols execute with zero LLM hallucination.
3. **Preview before injection:** Reviewing recognized text in a buffer prevents destructive misheard shell commands.
4. **Offline AST boost:** Sharbh replaces cloud textbox scraping with local `SCIP` and `tree-sitter` hotwords across macOS and Linux Wayland.

---

## Empirical Metrics and Benchmarks

* **End-to-end latency:** Exact speech-to-cursor p95 latency across Wispr Flow, Talon Conformer, and Superwhisper local models remains `Unmeasured` inside Sharbh harnesses.
* **Memory / VRAM footprint:** Exact RAM/VRAM consumption of Superwhisper local models and Talon embedded CPython remains `Unmeasured`.
* **Technical-symbol WER:** Standardized word error rate on Rust/CLI symbol names comparing textbox-scraped cloud hints versus local `SCIP` + Tree-sitter hotword boosting remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Cloud audio and source egress (`Wispr Flow`):** Requires online connectivity and sends raw audio plus active textbox snippets to third-party cloud subprocessors (zero-data-retention restricted to enterprise/BAA tiers).
* **Linux Wayland exclusion (`Talon Voice`):** Officially unsupported on Wayland due to missing global input/accessibility hooks, blocking modern Linux desktops.
* **Closed proprietary wrappers:** All three core binaries block source audit, embedded reuse, or redistribution inside `MIT` software.
* **Embedded CPython attack surface (`Talon`):** Running arbitrary community `.talon` / Python scripts grants full host user privileges without `Cedar` or OS sandbox gates.
* **Recurring subscription lock-in:** Charges ongoing SaaS fees to wrap open-weight speech models (`Whisper`, `Parakeet`) that pure Rust runs natively offline.

---

## Architectural Trade-offs and Limitations

* **Textbox scraping instead of AST awareness:** Cannot query live local `SCIP` symbols, file paths, types, or compiler diagnostics accurately.
* **No transcript confirmation gate:** Injecting misrecognized shell commands or destructive editor actions directly risks silent mistakes.
* **Fragmented cross-OS support:** Wayland gaps and proprietary desktop dependencies prevent uniform macOS/Linux parity.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Low-friction hotkey dictation with mode formatting turns messy speech into clean technical prose.
* Offline deterministic grammars (`Talon`) eliminate hallucinated symbols, flags, and bracket sequences.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-voice`:** Combines context-aware dictation and declarative context-scoped grammars under `MIT` atop `sherpa-onnx` (Aho-Corasick hotwords), `Parakeet TDT 0.6B INT8`, and `silero-vad` (`ADR-0001`, `ADR-0005`, `FF-VOX-001`).
* **On-device AST hotword awareness:** Feeds symbol names, types, file paths, and diagnostics directly from local `SCIP` and `tree-sitter` indexes without sending window text to clouds (`ADR-0002`, `ADR-0006`).
* **Native macOS and Linux Wayland parity:** Renders inside Sharbh's own GPU/TUI panes and `AccessKit` (`NSAccessibility` / `AT-SPI`) surfaces with zero X11 global-input hacks (`ADR-0003`).
* **Deterministic Rust grammars + `Cedar` gates:** Compiles grammars natively in Rust (zero embedded CPython), routes prose through preview buffers, and gates destructive voice commands behind `Cedar` authorization (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload raw microphone audio or visible editor source code to third-party dictation clouds by default.
* Never ship X11-only Linux binaries that break on Wayland desktops.
* Never copy proprietary voice cores, prompts, or EULA-restricted grammar engines.

---

## Primary Sources

* [Wispr Flow Official Site](https://wisprflow.ai)
* [Talon Voice Official Site](https://talonvoice.com)
* [Superwhisper Official Site](https://superwhisper.com)
* [talonhub/community Repository](https://github.com/talonhub/community)

---

## Cross-References

* [Sherpa-ONNX Dossier](../sherpa-onnx/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [Kokoro 82M TTS Dossier](../kokoro-82m-tts/README.md)
* [AccessKit Dossier](../accesskit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
