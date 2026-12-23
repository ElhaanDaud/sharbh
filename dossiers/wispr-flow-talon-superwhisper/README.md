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

* **Cloud formatted dictation (`Wispr Flow`):** Streams microphone audio to server-side `Canto-2` speech recognition and applies cloud LLM cleanup for fluent prose with zero local model setup.
* **Textbox capture (`Context Awareness` and `Dictionary`):** Uploads visible active-window text and team `Dictionary` entries to guide cloud formatting unless enterprise `ZDR` tiers disable retention.
* **Deterministic voice grammars (`Talon Voice`):** Evaluates declarative `.talon` rules inside an offline C/C++ engine with embedded `CPython 3` so symbols and flags avoid LLM hallucination.
* **Acoustic noises and gaze control (`Tobii 4C/5`):** Maps non-verbal pops and hisses alongside optional `Tobii 4C/5` gaze coordinates to cursor and editor actions.
* **Community grammar packs (`talonhub/community`):** Distributes open-source `.talon` command sets, though embedded `CPython 3` executes user scripts with full host user privileges.
* **Linux display lock-in (`X11` vs `Wayland`):** Restricts `Talon Voice` on Linux to `X11` sessions because `Wayland` lacks equivalent global input and accessibility hooks.
* **Local mode pipelines (`Superwhisper`):** Chains per-app prompt modes over local `Whisper`, `Parakeet`, or `Cohere Transcribe` weights, plus screenshot dictation and optional cloud passes.
* **Free Linux word cap (`Superwhisper`):** Blends local inference with a `10,000`-word/30-day cloud allowance on Linux while locking full Pro modes behind paid tiers.
* **Direct injection hazard:** Injects recognized text or keystrokes straight into focused windows without a mandatory preview buffer, which risks destructive shell execution.
* **Sharbh `srx-voice` pipeline (`FF-VOX-001`):** Runs pure-Rust offline inference atop `sherpa-onnx`, `Parakeet TDT 0.6B INT8`, `silero-vad`, and `Aho-Corasick` hotwords inside `srx-llm`.
* **Local AST hotwords (`SCIP` and `tree-sitter`):** Supplies symbol names, file paths, and types from local `SCIP` and `tree-sitter` indexes instead of cloud textbox capture.
* **Sandboxed `Wayland` parity (`AccessKit` and `Cedar`):** Bridges `NSAccessibility` and `AT-SPI` via `AccessKit`, bounds VRAM via `ResourceLeaseBroker`, gates commands via `Cedar`, and logs to `srx-audit.db`.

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

## SWOT Analysis

* **Strengths**
  * Fast hotkey prose dictation (`Wispr Flow`, `Superwhisper`) and zero-hallucination `.talon` grammars.
  * `Superwhisper` adds local `Whisper`/`Parakeet`/`Cohere Transcribe` modes and screenshot dictation.
  * `talonhub/community` provides battle-tested open-source deterministic voice command grammars.
* **Weaknesses**
  * All three core runtimes are proprietary binaries blocking audit, embedding, or `MIT` redistribution.
  * `Wispr Flow` uploads raw audio and visible textbox snippets to cloud subprocessors (ZDR enterprise-only).
  * `Talon Voice` excludes Linux Wayland and embeds CPython 3 with full host user privileges.
* **Opportunities**
  * Sharbh builds pure-Rust `srx-voice` atop `sherpa-onnx`, `Parakeet TDT 0.6B INT8`, and `silero-vad`.
  * Feeds offline `SCIP` and `tree-sitter` hotwords with zero cloud audio or textbox egress.
* **Threats**
  * Recurring SaaS fees wrap open-weight speech models that run locally at zero license cost.
  * Misheard shell commands injected without preview buffers cause destructive local mistakes.

---

## STRIDE Threat Model

| Category | Threat in `Wispr Flow / Talon / Superwhisper` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Background audio or spoofed clip triggers voice command | Unintended editor or shell execution | Preview buffer + `Cedar` confirmation gate (`ADR-0007`) |
| **Tampering** | Compromised community `.talon` Python script | Alters commands or host binaries | Pure-Rust declarative grammars; zero CPython (`ADR-0007`) |
| **Repudiation** | Direct keystroke injection leaves no transcript audit | Cannot trace misheard command origin | Logged transcript preview tied to `srx-audit.db` |
| **Information Disclosure** | `Wispr Flow` sends audio and textbox code to cloud | Proprietary code and voice leak off-device | Offline `sherpa-onnx` + local `SCIP` hotwords (`ADR-0011`) |
| **Denial of Service** | Heavy local STT model starves IDE CPU or VRAM | High latency stalls dictation and builds | `ResourceLeaseBroker` quotas inside `srx-llm` (`ADR-0011`) |
| **Elevation of Privilege** | Embedded CPython `.talon` script runs unsandboxed | Full host compromise via voice pack | Sandboxed Rust grammar runtime (`ADR-0007`) |

---

## Competitive Positioning and TCO

| Dimension | `Wispr Flow / Talon / Superwhisper` | Sharbh (`srx-voice`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | Proprietary cores (`talonhub/community` OSS) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Recurring Pro/SaaS fees (`10k`-word Linux cap) | Free offline local inference | Zero voice seat fee |
| **Idle RSS / Footprint** | Desktop HUD + CPython/local STT (`Unmeasured`) | Leased `Parakeet TDT 0.6B INT8` | Bounded VRAM lease |
| **Offline / Air-Gap** | `Wispr` cloud-only; `Talon` offline X11 | Full offline macOS + Linux Wayland | `AirgapLocal` default |
| **Linux Wayland** | `Talon` unsupported on Wayland | Native `srx-ui` + `AccessKit` (`AT-SPI`) | Full Wayland parity |
| **Symbol Accuracy Hint** | Cloud textbox scraping | Local `SCIP` + `tree-sitter` hotwords | Zero code egress |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Voice-first engineer:** Dictates natural prompts without cloud audio egress; switching to `srx-voice` removes SaaS subscription and privacy friction.
* **Hands-free accessibility operator:** Executes deterministic brackets and CLI flags on Linux Wayland; migration off X11-only `Talon` eliminates OS lock-in.
* **Security team:** Keeps visible editor source off third-party dictation clouds; moving to local `SCIP` hotwords ends compliance lock-in.
* **Rust systems engineer:** Avoids embedded CPython voice scripts; switching to native Rust grammars reduces runtime maintenance friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Destructive misheard command** | Direct injection skips confirmation preview | Unwanted shell deletion or push | Critical | Mandatory preview buffer + `Cedar` gate (`ADR-0007`) |
| **Source code cloud egress** | `Wispr Flow` scrapes visible textbox text | Private code leaves corporate boundary | Critical | Offline `SCIP` + `tree-sitter` hotwords (`ADR-0003`) |
| **Linux Wayland breakage** | X11-only global input hooks fail on Wayland | Hands-free workflow stops working | High | In-app `AccessKit` (`AT-SPI`) inside `srx-ui` (`ADR-0001`) |
| **Unsandboxed script exploit** | Community `.talon` Python runs as user | Arbitrary host command execution | High | Zero embedded CPython; typed Rust grammars |
| **VRAM/CPU contention** | Local STT competes with local LLM inference | High speech-to-cursor latency | Medium | Explicit `ResourceLeaseBroker` quotas (`ADR-0011`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Voice-first developers, accessibility/RSI operators, and busy engineers dictating prompts across macOS, Windows, and mobile keyboards. |
| **Positioning & Messaging** | Positions `Wispr Flow` as fluent cloud dictation (`Canto-2`), `Talon` as deterministic `.talon` voice/eye control, and `Superwhisper` as local mode-based speech pipelines. |
| **Distribution & Acquisition Channels** | Distributes as commercial desktop/mobile apps (`wisprflow.ai`, `talonvoice.com`, `superwhisper.com`), backed by `talonhub/community` open-source grammar packs. |
| **Pricing, Packaging & Monetization** | Uses proprietary Pro subscriptions and enterprise/BAA zero-data-retention tiers (`Undisclosed` exact ARR; `Superwhisper` caps free Linux cloud usage at `10,000` words/30 days). |
| **Sales Motion & Adoption Loop** | Lands with global hotkey dictation (`Wispr`, `Superwhisper`) or free community `.talon` packs, then expands via custom vocabularies, Tobii 4C/5 hardware, and team seats. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via `talonhub/community` grammars, per-app modes, screenshot dictation, and `Wispr Flow` `Context Awareness` textbox scraping. |
| **Retention, Expansion & Risks** | Risks include raw audio and textbox source egress (`Wispr Flow`), Linux Wayland exclusion (`Talon` X11-only), unsandboxed CPython `.talon` scripts, and SaaS fees over open weights. |

### Sharbh Counter-GTM Playbook

* Target engineers blocked by `Wispr Flow` cloud source/audio egress, `Talon` Linux Wayland X11-only lock-in and CPython host risks, or recurring `Superwhisper` fees over open speech models.
* Deliver pure `MIT` `srx-voice` (`FF-VOX-001`) atop `sherpa-onnx`, `Parakeet TDT 0.6B INT8`, and `silero-vad` (`ADR-0011`). Feed local `SCIP` + `tree-sitter` hotwords (`ADR-0002`, `ADR-0003`, `ADR-0006`) across macOS and Linux Wayland via `AccessKit` (`ADR-0001`).
* Replace cloud textbox scraping and direct keystroke injection with declarative Rust grammars (zero CPython), transcript preview buffers, `Cedar` confirmation gates (`ADR-0007`), and `ResourceLeaseBroker` quotas.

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

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0003: Search and Indexing Architecture](../../adr/0003-search.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADR-0011: Local Inference Engine Strategy](../../adr/0011-inference.md)
* [Sherpa-ONNX Dossier](../sherpa-onnx/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [Kokoro 82M TTS Dossier](../kokoro-82m-tts/README.md)
* [AccessKit Dossier](../accesskit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
