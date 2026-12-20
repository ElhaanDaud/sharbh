# Wispr Flow / Talon Voice / Superwhisper

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [Wispr Flow](https://wisprflow.ai)
* **Access & License:** **Proprietary** SaaS / closed-source EULAs (Wispr Flow: $15/mo Pro or $144/yr, $23/mo Growth; Talon: proprietary freeware EULA + optional Patreon beta; Superwhisper: Free local Whisper/2 modes, Pro $8.49/mo, $84.99/yr, or $249.99 lifetime)
* **Language / Stack:** Closed native desktop apps (Wispr Flow: macOS + Linux x86_64 Rust hotkey/text-injection layer over X11/Wayland + cloud `Canto-2` STT/LLM; Talon: proprietary binary embedding CPython 3 + local Conformer + eye tracking + X11-only on Linux; Superwhisper: macOS/Windows/Wayland/mobile wrapping local Whisper/Parakeet/Cohere Transcribe + optional cloud post-processing)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wispr Flow / Talon Voice / Superwhisper**

---

## Core Concepts & Technical Mechanisms

These three commercial products represent the leading observable UX patterns for voice-first coding and system-wide dictation—none of which meet Sharbh's `MIT`, local-first, cross-platform macOS/Linux Wayland requirements:

* **Wispr Flow (cloud dictation + light context):** System-wide hotkey dictation backed by server-side `Canto-2` STT and cloud LLM formatting. Reads limited visible text from the active textbox (`Context Awareness`) to guide capitalization and spacing, combined with manual user/team `Dictionary` entries for proper nouns and technical terms. Not workspace-AST-aware.
* **Talon Voice (deterministic hands-free coding grammars):** Offline proprietary core with an embedded CPython 3 interpreter and declarative `.talon` grammar/context files (community command sets like `talonhub/community` are open source). Maps spoken commands and acoustic non-verbal noises (pops/hisses) to deterministic editor/OS actions scoped by active app context, plus optional Tobii 4C/5 eye-tracking integration. Avoids LLM hallucination for symbol entry and navigation.
* **Superwhisper (local mode-based pipelines):** Local-first system dictation with configurable prompt/post-processing modes, custom vocabulary, and text replacements. Pro unlocks non-Whisper local models (Parakeet, Cohere Transcribe) alongside optional cloud LLM refinement.

---

## Architectural Trade-offs & Limitations

* **Wispr Flow:** Mandatory cloud connectivity (cannot work offline). Sends raw audio and—when Context Awareness is enabled—active editor text to cloud servers/subprocessors (zero-data-retention tied to enterprise/BAA tiers). Unacceptable for private local codebases and offline air-gapped workflows. Exact latency numbers unverified.
* **Talon Voice:** Closed-source core binary cannot be audited, embedded, or redistributed. **Linux support is restricted to X11—Wayland is officially unsupported** due to missing global input/accessibility APIs. Memory/latency benchmarks for the current Conformer engine are unverified.
* **Superwhisper:** Closed-source proprietary wrapper over open-weight models (`Whisper`, `Parakeet`) that Sharbh can embed directly under permissive licenses. Free Linux tier blends local models with a rolling monthly cloud allowance (10,000 words/30 days). Internal context-capture implementation and RAM/VRAM numbers are unverified.
* **Licensing & supply-chain posture:** All three cores are **Proprietary**; zero source code, prompts, or grammar implementations may be copied.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Wispr Flow / Superwhisper:** Low-friction hotkey dictation with mode-based formatting and active-window vocabulary hinting that turns messy spoken prose into clean technical text.
* **Talon Voice:** Deterministic, offline, context-scoped command grammars and non-LLM symbol/navigation actions that never hallucinate shell flags or bracket sequences.
* Cross-app usability across modern developer workflows (though Talon excludes Linux Wayland).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineers both observable workflows—context-aware dictation and declarative context-scoped voice grammars—inside `srx-voice` under `MIT OR Apache-2.0`, using `sherpa-onnx` (Aho-Corasick hotwords), `Parakeet TDT 0.6B INT8`, `Silero VAD`, and optional `whisper-rs`.
* **True workspace AST awareness (beyond textbox scraping):** Instead of uploading visible window text to a cloud LLM or limiting hints to a manual dictionary, Sharbh pulls symbol names, types, file paths, and active diagnostics directly from local `SCIP` and Tree-sitter indexes on-device.
* **macOS + Linux Wayland native:** Operates inside Sharbh's own GPU/TUI panes and `AccessKit` (`NSAccessibility` / `AT-SPI`) surfaces without requiring Talon's unsupported X11 global input hacks.
* **Deterministic grammar + preview gates:** Declarative context-scoped voice grammars compile locally in Rust (zero embedded CPython 3), route prose dictation through transcript preview buffers, and gate destructive commands behind `Cedar` authorization and confirmation dialogs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Transmitting raw microphone audio or visible source code from active editor panes to third-party cloud subprocessors.
* Locking basic coding dictation behind recurring SaaS subscriptions, proprietary EULAs, or X11-only Linux binaries.
* Relying solely on opaque LLM post-processing where deterministic context-scoped grammar rules prevent hallucinated symbols and commands.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
