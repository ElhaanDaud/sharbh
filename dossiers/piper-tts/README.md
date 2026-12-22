# Piper TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [rhasspy/piper](https://github.com/rhasspy/piper)
* **Access & License:** Archived `rhasspy/piper` (**MIT**, read-only Oct 6, 2025); active successor `OHF-Voice/piper1-gpl` (**GPL-3.0-or-later**); embedded `espeak-ng` (**GPL-3.0**); voice weights carry separate dataset-dependent licenses
* **Language / Stack:** C++ and Python `VITS` neural TTS executed via `ONNX Runtime` with embedded `espeak-ng` text-to-phoneme (`G2P`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Piper TTS (`piper1-gpl`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rhasspy/piper` | SPDX `MIT` | release `2023.11.14-2` | stars `11,349` | pushed `2025-08-26` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `piper` binary / `python -m piper` reads text and emits `.wav` or raw PCM streams. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No first-party desktop app; embedded by third-party voice assistants. |
| **IDE** | None | No bundled IDE plugin. |
| **Web** | None | No first-party web UI; third-party Docker wrappers expose HTTP APIs. |
| **Mobile** | Partial | Community Android/iOS apps embed `ONNX` voices externally; no official app in this repo. |
| **Tablet** | None | No official tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Voice config flags:** `--model <voice.onnx>`, `--config <voice.onnx.json>`, `--output_file`, `--output_raw`, `--speaker`, `--length_scale`, and `--sentence_silence` tune synthesis speed and prosody.
* **Python package migration:** Modern `pip install piper-tts` pulls from `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`), not the archived `rhasspy/piper` repo.
* **Ecosystem wrappers:** Widely paired with `Wyoming` (`wyoming-piper`), `Home Assistant`, and local dictation stacks outside Sharbh.
* **License audit trap:** Checking only GitHub's SPDX field on archived `rhasspy/piper` (`MIT`) misses both the `espeak-ng` (`GPL-3.0`) link and the active `GPL-3.0-or-later` successor repo.

---

## Core Concepts & Technical Mechanisms

Piper is a fast, offline `CPU`-only `VITS` neural text-to-speech (`TTS`) engine designed for edge and single-board hardware via `ONNX Runtime`. Its repository lineage split and relicensed in October 2025 when active maintenance moved under the Open Home Foundation (`OHF-Voice`).

* **Archived `rhasspy/piper` lineage:** Created under the `Rhasspy` project; officially archived read-only on October 6, 2025 (`release 2023.11.14-2`).
* **Active `OHF-Voice/piper1-gpl` successor:** Moved to `Open Home Foundation` (`Home Assistant` ecosystem) and relicensed under **`GPL-3.0-or-later`** (`pip install piper-tts`).
* **`espeak-ng` `G2P` dependency:** Converts raw text to phoneme IDs via embedded `espeak-ng` (`GPL-3.0`), contaminating even historical `MIT` `rhasspy/piper` builds when linked.
* **`VITS` `ONNX` synthesis:** Runs lightweight quantized `VITS` acoustic models through `ONNX Runtime` on `CPU`-only hardware with zero cloud dependency.
* **Multi-language voice catalog:** Ships dozens of community-trained voices across languages, each packaged as `.onnx` plus `.onnx.json` metadata.
* **Dataset-dependent weight licenses:** Individual voice checkpoints carry separate model-card terms inherited from their source speech corpora.
* **`Wyoming` protocol integration:** Powers local smart-home voice replies inside `Home Assistant` over the `Wyoming` streaming voice protocol.
* **Streaming sentence playback:** Synthesizes sentence-by-sentence chunks so perceived time-to-first-audio stays low on modest `CPUs`.
* **Simple CLI piping:** Reads text lines from `stdin` and outputs raw `PCM` or `.wav` files directly to audio players (`aplay`, `sox`).
* **Community maintainer note:** `Open Home Foundation` notes reliance on community contributors and sought additional core maintainers for `piper1-gpl`.

```mermaid
flowchart LR
  Text["Input Text / Stdin"] --> G2P["espeak-ng G2P (GPL-3.0)"]
  G2P --> IDs["Phoneme ID Sequence"]
  IDs --> ORT["ONNX Runtime (VITS Voice Model)"]
  Cfg["Voice Config (.onnx.json)"] --> ORT
  ORT --> Audio["PCM / WAV Audio Output"]
```

---

## Release Notes and Feature Evolution

* **`2023.11.14-2` (`11,349` stars, pushed `2025-08-26`):** Final release on archived `rhasspy/piper` (`MIT` repo wrapper linking `GPL-3.0` `espeak-ng`).
* **October 6, 2025 split & archival:** `rhasspy/piper` archived read-only; active development moved to `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`).
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from Cargo graph, bundles, and defaults due to `GPL-3.0` copyleft.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--model` / `--config` | CLI | `.onnx` weights + `.onnx.json` metadata | `Kokoro-82M` (`Apache-2.0`) in `srx-voice` |
| `--output_file` / `--output_raw` | Audio | `.wav` or raw `PCM` stream output | Streaming audio bus in `srx-voice` |
| `--speaker` / `--length_scale` | Prosody | Voice speaker ID and speech rate | Permissive `srx-voice` prosody params |
| `--sentence_silence` | Timing | Pause duration between sentences | Sentence-chunk playback buffer |
| `pip install piper-tts` | Package | Pulls `OHF-Voice/piper1-gpl` (`GPL-3.0`) | Excluded; zero copyleft in Sharbh |

---

## Developer Workflow Analysis

1. **Install voice:** User runs `pip install piper-tts` (which pulls `GPL-3.0-or-later` `piper1-gpl`) and downloads `.onnx` + `.onnx.json` files.
2. **Pipe text:** Caller feeds sentences over `stdin` with `--model` and `--output_raw` / `--output_file` for `aplay` or `sox`.
3. **Compliance check:** Auditors catch both `GPL-3.0` `espeak-ng` linking and dataset-dependent voice-weight terms.
4. **Sharbh approach:** Runs `Apache-2.0` `Kokoro-82M` ONNX weights inside `srx-voice` via `srx-onnx`, paired strictly with permissive dictionary/rule G2P (zero `espeak-ng`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `11,349` GitHub stars, final archived release `2023.11.14-2`, pushed `2025-08-26`, status `ARCHIVED`, SPDX `MIT` (`rhasspy/piper` legacy archive only).
* **CPU edge performance:** Optimized for CPU-only single-board computers (such as Raspberry Pi), delivering fast offline synthesis without GPU VRAM requirements.
* **Benchmark note:** Sharbh has not run local latency or RAM benchmarks on `piper1-gpl` because copyleft licensing excludes it from Sharbh's build graph (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license incompatibility:** Active `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`) and embedded `espeak-ng` (`GPL-3.0`) directly violate Sharbh's strict `MIT` core linking and redistribution policy.
* **Archived `MIT` dead end (pain point):** Pinning old `rhasspy/piper` leaves Sharbh with unmaintained `C++` code since October 2025 while still carrying `espeak-ng` `GPL-3.0`.
* **Fragmented voice weight licensing (pain point):** Redistributing checkpoints without auditing individual training-corpus licenses risks commercial or permissive distribution violations.
* **`C++`/`Python` runtime footprint:** Requires `ONNX Runtime` plus `espeak-ng` data bundles managed outside Sharbh's pure-Rust Cargo graph.
* **Prosody ceiling:** Lightweight `VITS` models trail newer compact neural TTS models such as `Kokoro-82M` on natural intonation.
* **CVEs and advisories:** Archived `rhasspy/piper` receives zero upstream security patches after October 2025.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast `CPU`-only offline `VITS` synthesis (`11,349` historical stars); wide multi-language voice catalog; simple `.onnx` + `.onnx.json` format. |
| **Weaknesses** | `GPL-3.0-or-later` successor (`piper1-gpl`) and `GPL-3.0` `espeak-ng` fail `MIT` allowlist; archived `rhasspy/piper`; fragmented corpus weight licenses; older prosody. |
| **Opportunities** | Shipping `Apache-2.0` `Kokoro-82M` via `srx-onnx` in `srx-voice` with permissive rule/dictionary `G2P` and zero copyleft. |
| **Threats** | Silent `GPL-3.0` contamination via `espeak-ng` or `pip install piper-tts` and redistribution disputes over unverified voice corpora. |

### Strategic Takeaways

* **SO:** Ship `Apache-2.0` `Kokoro-82M` `ONNX` synthesis inside `srx-voice` via `srx-onnx` with zero `espeak-ng` linkage (`FF-VOI-001`).
* **WO:** Permit users to configure their own external user-installed `piper1-gpl` stdio command with zero Sharbh bundling or linking.
* **ST:** Exclude `OHF-Voice/piper1-gpl`, `espeak-ng`, and archived `rhasspy/piper` strictly via `cargo-deny` (`ADR-0001`, `ADR-0006`).
* **WT:** Audit every bundled or downloaded voice checkpoint against permissive dataset/weight terms before distribution.

---

## Competitive Positioning and TCO

| Dimension | `Piper` (`GPL-3.0` / Archived) | `Kokoro-82M` (`Apache-2.0`) | `Sharbh` (`srx-voice`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `GPL-3.0-or-later` + `espeak-ng` | `Apache-2.0` weights | `MIT` core (`$0`) | Zero copyleft |
| **Idle Footprint** | `C++`/`Python` + `espeak-ng` | Compact `82M` `ONNX` | On-demand `srx-onnx` | Pure Rust host |
| **Offline / Air-Gap** | Fully local CPU | Fully local CPU/GPU | Full `AirgapLocal` default | Local-first |
| **Voice Naturalness** | Older `VITS` prosody | Stronger modern prosody | `Kokoro-82M` baseline | High clarity |
| **Sharbh Status** | **Disqualified** | Weight target | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Voice-First Dev** | Read agent responses offline on CPU. | `piper1-gpl` violates `MIT` bundling. | Low; swap `.onnx` model pack. | `Kokoro-82M` via `srx-onnx`. |
| **Compliance Officer** | Block hidden `GPL-3.0` `G2P` links. | `MIT` SPDX hides `espeak-ng` `GPL-3.0`. | Zero; excluded from build graph. | Permissive dictionary/rule `G2P`. |
| **Home Assistant User** | Reuse existing `piper1-gpl` binary. | Wants zero forced migration. | Zero via optional external cmd. | User-owned stdio hook outside core. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered `.onnx` voice pack mimics official file. | Manual download check. | Signed manifest + digest check in `srx-voice`. |
| **Tampering** | Malicious `.onnx.json` exploits parser. | Local static files. | Validate schema & bounds before `srx-onnx`. |
| **Repudiation** | Unaudited voice weight license in release. | Manual review. | SBOM + model-card provenance records. |
| **Information Disclosure** | Spoken secrets heard or logged to disk. | Offline synthesis. | `srx-redact` before `TTS` queue. |
| **Denial of Service** | Giant text stream stalls `CPU` synthesis. | Chunked playback. | Bounded chunk size + cancel token. |
| **Elevation of Privilege** | Unpatched `C++` bug in archived `rhasspy/piper`. | Read-only archive warning. | Exclude archived `C++` engine completely. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`GPL-3.0` `espeak-ng` linked into `MIT` core** | Critical | Low | License compliance breach | `cargo-deny` / SBOM | Block link; use permissive `G2P`. |
| **Unverified voice-weight corpus license** | High | Medium | Redistribution restriction | Model-card audit | Ship only audited `Apache-2.0`/`CC-BY` weights. |
| **Unpatched `C++` bug in archived `piper`** | High | Medium | Crash or memory corruption | Advisory scan | Drop `rhasspy/piper`; use `srx-onnx`. |
| **Robot-like prosody on code readouts** | Low | Medium | Poor voice accessibility | User feedback | Standardize on `Kokoro-82M`. |
| **Long readout blocks audio cancellation** | Low | Medium | Laggy voice stop | Playback delay | Stream chunks with instant abort. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Smart-home hobbyists, `Home Assistant` users, and offline Linux edge builders who need lightweight CPU speech synthesis. Commercial `MIT` software vendors reject it over `GPL-3.0` copyleft and un-audited corpus weights. |
| **Positioning & Messaging** | Positions as a fast, zero-cloud, CPU-only `VITS` neural TTS engine shipped in portable `.onnx` plus `.onnx.json` voice packs. Messages single-board edge speed and native `Wyoming` support for local assistants. |
| **Distribution & Acquisition Channels** | Spreads via archived `rhasspy/piper` (`11,349` historical stars), active `OHF-Voice/piper1-gpl`, `PyPI` (`pip install piper-tts`), and `Home Assistant` `Wyoming` add-ons. Multi-language community `.onnx` voice catalogs drive global organic adoption. |
| **Pricing, Packaging & Monetization** | Free open-source (`$0`) C++ and Python packages under `GPL-3.0-or-later` (`piper1-gpl`), while archived `rhasspy/piper` stays `MIT` with `GPL-3.0` `espeak-ng`. Direct project revenue is `Undisclosed` under Open Home Foundation stewardship. |
| **Sales Motion & Adoption Loop** | Pure community self-serve: run `pip install piper-tts`, download `.onnx` plus `.onnx.json` weights, and pipe `stdin` to `aplay`, `sox`, or `wyoming-piper`. Maintenance under Open Home Foundation relies on volunteer contributors. |
| **Ecosystem, Partnerships & Moats** | Deep `Home Assistant` and `Wyoming` integration drives its main distribution moat. Dependency on `espeak-ng` for `G2P` locks its build tree into `GPL-3.0` copyleft. |
| **Retention, Expansion & Risks** | Switch friction is low because `.onnx` voice swaps need only CLI flag edits. Top risks include silent `GPL-3.0` contamination, unpatched C++ bugs in archived `rhasspy/piper`, and unclear training-corpus weight licenses. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Protect strict `MIT` binaries via `cargo-deny` (`ADR-0001`, `ADR-0006`). Block `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`), `espeak-ng` (`GPL-3.0`), and unpatched archived `rhasspy/piper` C++ code.
* **Migration path to `MIT` pure-Rust crates:** Replace `VITS` plus `espeak-ng` with `Apache-2.0` `Kokoro-82M` weights inside `srx-voice` (`FF-VOI-001`) via `srx-onnx`. Pair permissive rule `G2P`, `srx-redact`, and optional user-owned external stdio hooks (`ADR-0002`–`ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Auditability & governance counter-messaging:** Ship audited `Apache-2.0` or `CC-BY` voice checkpoints with SBOM provenance records, and avoid hidden `espeak-ng` `GPL-3.0` traps masked by legacy `MIT` SPDX tags.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven fast CPU-only offline `VITS` synthesis with minimal memory footprint on edge hardware.
* Wide multi-language voice catalog powered by `espeak-ng` rules and simple `.onnx` + `.onnx.json` packaging.
* Useful reference benchmark for offline local TTS startup and streaming UX.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, prebuilt archives, and default installer due to `GPL-3.0-or-later` (`piper1-gpl`), `GPL-3.0` (`espeak-ng`), and archival of `rhasspy/piper` (`ADR-0001`, `ADR-0006`).
* **Permissive pure-Rust replacement:** Runs `Apache-2.0` `Kokoro-82M` ONNX weights inside `srx-voice` via `srx-onnx`, paired strictly with permissive dictionary/rule G2P (zero `espeak-ng` linkage) (`ADR-0002`, `ADR-0004`, `FF-VOI-001`).
* **Optional user-owned external command:** Users who install `piper1-gpl` independently outside Sharbh may configure a personal external stdio command, with zero Sharbh bundling or linking (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `GPL-3.0-or-later` synthesis engine or `GPL-3.0` `espeak-ng` library inside Sharbh's `MIT` binary.
* No dependency on archived, unpatched `rhasspy/piper` C++ code.
* No unverified redistribution of voice weights carrying incompatible corpus licenses.

---

## Primary Sources

* [rhasspy/piper archived GitHub repository](https://github.com/rhasspy/piper)
* [OHF-Voice/piper1-gpl active successor repository](https://github.com/OHF-Voice/piper1-gpl)
* [piper-tts package on PyPI](https://pypi.org/project/piper-tts/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
