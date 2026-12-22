# Kokoro-82M TTS (`hexgrad/kokoro`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [hexgrad/kokoro](https://github.com/hexgrad/kokoro) | [huggingface.co/hexgrad/Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M)
* **Access & License:** Open-weight, **Apache-2.0** *(weights and inference code; note optional `espeak-ng` fallback is **GPL-3.0** — exclude from default bundles)*
* **Language / Stack:** **82M-parameter** modified **StyleTTS 2** + **ISTFTNet** vocoder (decoder-only) + `misaki` G2P; deployable via **`sherpa-onnx`** / ONNX Runtime
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hexgrad/kokoro` | SPDX `Apache-2.0` | stars `10,945` | pushed `2025-08-06` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Runs locally via Python `kokoro` or `sherpa-onnx` C/Rust offline TTS CLIs. |
| **TUI** | Library | Optional spoken status/notification output inside `srx-voice`. |
| **Desktop GUI** | Library | Runs on CPU, Apple Silicon (MPS/CoreML), or GPU with `<2 GB` VRAM. |
| **IDE** | Library | Reads short agent summaries and alerts aloud offline. |
| **Web** | Partial | ONNX quantized weights run inside WebGPU/WASM demos. |
| **Mobile** | Full | `~164 MB` FP16/quantized model fits mobile memory budgets via `sherpa-onnx`. |
| **Tablet** | Full | Shares mobile ONNX path. |
| **TV** | Partial | Suitable for spoken wallboard alerts on local edge boxes. |

### Hidden Flags, Environment Variables, and Wrappers

* **54+ preset voices:** Ships fixed voice packs across US/UK English, Spanish, French, Hindi, Italian, Japanese, Portuguese, and Mandarin Chinese — zero-shot voice cloning is intentionally omitted.
* **G2P split (`misaki` vs. `espeak-ng`):** Uses `misaki` for primary grapheme-to-phoneme conversion and falls back to `espeak-ng` (**GPL-3.0**) for out-of-domain English words and certain languages.
* **Rust execution path:** Served cleanly via `sherpa-onnx` (`v2.0.4`) or `ort` ONNX weights without Python/PyTorch.

---

## Core Concepts and Technical Mechanisms

* **Ultra-compact StyleTTS 2 + ISTFTNet:** Achieves natural prosody inside only **82 million parameters** by omitting heavy diffusion sampling loops and encoder stacks — producing fast decoder-only synthesis.
* **Permissive open-weight training provenance:** Trained primarily on public-domain and openly licensed audio datasets under **`Apache-2.0`**, clearing commercial redistribution.
* **Multi-language preset packs:** Loads tiny voice-style vectors per preset speaker without swapping the base `82M` acoustic weights.
* **FP16/INT8 ONNX portability:** Quantizes cleanly from `~300 MB` FP32 down to `~164 MB` FP16 / smaller int8 ONNX graphs executing rapidly on commodity CPUs.
* **Zero-shot cloning omission:** Ships `54+` fixed preset voices across `8` languages and intentionally omits voice cloning to avoid deepfake misuse.
* **Permissive vs. GPL G2P split:** Pairs `misaki` phonemization with an optional `espeak-ng` (`GPL-3.0`) fallback that permissive bundles must strictly exclude.
* **Python-free `sherpa-onnx` execution:** Runs identically inside `sherpa-onnx` (`v2.0.4`) or `ort` C/Rust workers without Python or PyTorch installed.
* **Real-time desktop efficiency:** Synthesizes at `36x–96x` real time on GPUs inside `<2 GB` VRAM and fast real time on Apple Silicon and desktop CPUs.
* **External cache separation:** Keeps `~164–300 MB` model weights outside base Sharbh installers inside a SHA-256-verified user cache.

```mermaid
flowchart LR
    Text["Agent Summary Text"] --> G2p["Permissive G2P (No Bundled espeak-ng)"]
    G2p --> Model["Kokoro-82M (StyleTTS 2 + ISTFTNet, ONNX)"]
    Voice["Preset Voice Vector (54+ Styles)"] --> Model
    Model --> Audio["Local Waveform Playback (srx-voice)"]
```

---

## Release Notes and Feature Evolution

* **Stable `82M` release (last push `2025-08-06`, `10,920` stars):** Delivers decoder-only StyleTTS 2 + ISTFTNet weights under `Apache-2.0` for code and model weights.
* **Quantized ONNX distribution:** Scales from `~300 MB` FP32 down to `~164 MB` FP16 and compact INT8 ONNX graphs runnable through `sherpa-onnx`.
* **Preset voice library:** Ships `54+` fixed multi-language voice vectors and intentionally omits zero-shot voice cloning.
* **G2P licensing split:** Pairs permissive `misaki` phonemization with an optional `espeak-ng` (`GPL-3.0`) fallback that permissive bundles must exclude.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Model precision (`FP32` `~300 MB` / `FP16` `~164 MB` / `INT8`) | Artifact | Balances audio quality against RAM and download size | User-opted cache download with SHA-256 check |
| Preset voice selector (`54+` voices) | Runtime config | Picks fixed speaker vector without voice cloning | `.srx/voice.yaml` `tts_voice` key |
| G2P backend (`misaki` vs. `espeak-ng`) | Build / Runtime | Selects permissive G2P or optional GPL fallback | Bundles zero `espeak-ng`; allows user-supplied path |
| Execution runtime (`sherpa-onnx` / `ort`) | Worker | Runs ONNX graph natively without Python or PyTorch | Shares lazy `srx-voice` worker process |
| VRAM / CPU target (`<2 GB` VRAM) | Hardware | Runs `36x–96x` real time on GPUs or real time on CPUs | Scheduled under `ResourceLeaseBroker` |

---

## Developer Workflow Analysis

1. **Opt-in weight fetch:** Users enable local readout once; Sharbh downloads `Kokoro-82M` ONNX weights into user cache and checks SHA-256 digests.
2. **Permissive text cleanup:** `srx-voice` converts short agent status text via a permissive G2P frontend with no bundled `espeak-ng`.
3. **Instant local synthesis:** `sherpa-onnx` runs the `82M` StyleTTS 2 + ISTFTNet graph offline and streams PCM output with zero cloud latency.
4. **Clean license boundary:** Release archives stay `MIT`-clean because weights stay external and GPL phonemizers stay excluded.

---

## Empirical Metrics and Benchmarks

* **Model footprint:** `~300 MB` uncompressed (`~164 MB` FP16/quantized); `<2 GB` VRAM (runs comfortably on CPU).
* **Synthesis speed:** **`36x–96x` real time** on standard GPUs; fast real-time playback on Apple Silicon and desktop CPUs.
* **Quality:** Frequently matches larger proprietary cloud TTS baselines in community blind listening arenas (Artificial Analysis TTS Arena) for English narration.
* **Adoption:** `10,920` GitHub stars (`hexgrad/kokoro`, pushed `2025-08-06`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure acoustic synthesis model executing locally on text inputs via ONNX Runtime; zero outbound network calls or cloud voice telemetry. Verify downloaded weight SHA-256 digests into user cache.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `hexgrad/kokoro` weights/code as of `2026-12-20`.
* **`GPL-3.0` `espeak-ng` hazard (pain point):** Default Python installs and some prebuilt ONNX TTS packs pull `espeak-ng` (**GPL-3.0**) as a system fallback — violating strict permissive redistribution if bundled directly.
* **No voice cloning / slowed upstream pushes (pain point):** Last push `2025-08-06` and static preset voices only (which also avoids deepfake misuse).

---

## Architectural Trade-offs and Limitations

* **`espeak-ng` G2P license boundary:** Must substitute a permissive lexicon/G2P frontend (or let users supply optional external `espeak-ng` at runtime) to preserve `MIT` distribution.
* **Static voices only:** Does not support custom voice cloning.
* **Paused upstream repo cadence:** No new pushes since `2025-08-06`; model weights remain stable and widely supported through `sherpa-onnx`.
* **External weights:** Weights download separately into user cache — never committed or bundled inside Sharbh release archives.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Compact `82M`-parameter `Apache-2.0` code and weights (`10,920` stars) rivaling cloud TTS on English narration. | Optional `espeak-ng` (`GPL-3.0`) G2P fallback contaminates permissive bundles if included. |
| Quantizes to `~164 MB` FP16 (`~300 MB` FP32), running `36x–96x` real time on GPUs inside `<2 GB` VRAM. | No new upstream repo pushes since `2025-08-06` (weights remain stable inside `sherpa-onnx`). |
| Ships `54+` preset voices across `8` languages; omits zero-shot cloning (lowering deepfake risk). | Static preset voices only — cannot synthesize custom user-cloned voices. |
| Runs Python-free through `sherpa-onnx` / `ort` across Desktop, Mobile, Tablet, and WebGPU/WASM. | External weights (`~164–300 MB`) are too large to bundle inside base Sharbh installers. |

| Opportunities | Threats |
| :--- | :--- |
| Deliver opt-in offline agent voice readouts inside lazy `srx-voice` via `sherpa-onnx`. | Bundling `GPL-3.0` `espeak-ng` silently breaks Sharbh's `MIT` license compliance. |
| Replace `espeak-ng` with permissive lexicon/G2P frontends (or optional user-supplied path at runtime). | Paused upstream development means new language/prosody fixes depend on community forks. |
| Keep base installers slim by fetching verified SHA-256 ONNX weights only on user opt-in. | Cloud neural TTS vendors push newer expressive voices with zero local download step. |
| Run concise wallboard/IDE status alerts offline with zero per-character cloud billing. | Unverified third-party weight mirrors could serve tampered or mislicensed model files. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Offer user-opted `Kokoro-82M` (`Apache-2.0`) inside lazy `srx-voice` via `sherpa-onnx` for fast private offline narration.
* **WO (Weaknesses + Opportunities):** Keep base installers weight-free, verify SHA-256 digests on opt-in downloads, and strictly exclude bundled `GPL-3.0` `espeak-ng`.
* **ST (Strengths + Threats):** Keep zero-egress offline privacy and \$0 per-character cost so private code summaries never hit cloud TTS SaaS vendors.
* **WT (Weaknesses + Threats):** Track `sherpa-onnx` ONNX packaging closely to absorb community G2P improvements despite paused upstream `hexgrad/kokoro` commits.

## Competitive Positioning and TCO

| Dimension | Kokoro-82M (`Apache-2.0`) | Direct Rivals (`piper-tts` / cloud TTS SaaS) | Sharbh (`srx-voice` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` code + weights; \$0 license and \$0 per-character fees. | Cloud TTS: recurring per-character billing. `piper-tts`: permissive/mixed voices. | `MIT` core with opt-in cached `Kokoro-82M` (`0` bundled weights). |
| **Idle Footprint** | `~164 MB` FP16 / `~300 MB` FP32; `<2 GB` VRAM; `36x–96x` RT GPU. | Cloud: zero local RAM, network RTT. | Zero bytes in `<50 MB` `srxd`; lazy `srx-voice` exits idle. |
| **Offline / Air-Gap** | 100% offline synthesis via `sherpa-onnx` / `ort`. | Cloud APIs require internet and upload text. | 100% air-gapped local readout with zero telemetry. |
| **Extensibility** | `54+` preset voices, `8` languages, FP32/FP16/INT8 ONNX. | Cloud APIs offer cloning and dynamic emotion flags. | `.srx/voice.yaml` `tts_voice` selector + `sherpa-onnx`. |
| **Governance / License** | `Apache-2.0` (`hexgrad/kokoro`, `10,920` stars; strip `espeak-ng`). | Mixed GPL/proprietary licenses across rivals. | `MIT` core repo strictly excluding bundled `espeak-ng`. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Hands-Free Developer** | Hear concise build/agent status summaries aloud offline with natural English prosody. | Base installers bloat if `300 MB` weights ship bundled; cloud leaks text. | Low: standard ONNX weights swap cleanly inside `sherpa-onnx`. | Opt-in cached `Kokoro-82M` (`~164 MB` FP16) inside lazy `srx-voice`. |
| **Compliance / Legal Lead** | Ship local TTS without `GPL-3.0` `espeak-ng` or uncleared voice-cloning datasets. | Default Python/ONNX bundles often sneak `espeak-ng` into artifacts. | Low: open `Apache-2.0` weight provenance clears commercial checks. | Non-GPL G2P boundary verified by CI non-Cargo SBOM gates. |
| **Mobile / Edge Operator** | Generate spoken wallboard alerts on devices with `<2 GB` VRAM or CPU-only cores. | Upstream repo slowed after `2025-08-06`, needing stable runtime wrapping. | Low: `sherpa-onnx` abstracts ONNX graph execution across OSes. | Unified `srx-voice` runtime spanning Desktop, Mobile, Tablet, and TV. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Kokoro-82M | Current Mitigation (`Apache-2.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious mirror supplies fake `Kokoro-82M` ONNX file in user cache. | Hugging Face model card and official releases. | Verify pinned SHA-256 digest before loading any weight into `srx-voice`. |
| **Tampering** | Adversarial text or Unicode string crashes G2P or ONNX vocoder. | Static decoder-only graph with preset voice vectors. | Sanitize/length-cap readout text and isolate execution in `srx-voice`. |
| **Repudiation** | Spoken readout omits critical error context compared to printed diff. | Local waveform playback of caller-supplied text. | Keep spoken audio strictly as a companion to canonical text logs/diffs. |
| **Information Disclosure** | Sending terminal/code summaries to cloud TTS leaks secrets externally. | 100% local offline synthesis; zero cloud telemetry. | Enforce zero-egress `srx-voice` so private summaries never leave host. |
| **Denial of Service** | Giant pasted output queues minutes of TTS synthesis saturating CPU/RAM. | Fast `36x–96x` real-time GPU synthesis. | Cap readout length, allow instant VAD barge-in cancel, and limit worker RAM. |
| **Elevation of Privilege** | Bundled `espeak-ng` or Python package introduces native exploit surface. | Runs pure ONNX graph via `sherpa-onnx` without Python. | Exclude Python and bundled `espeak-ng`; sandbox `srx-voice` worker. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`GPL-3.0` `espeak-ng` sneaks into release** | Critical | Medium | Breaks `MIT` permissive redistribution compliance. | CI non-Cargo SBOM license audit failure. | Strip `espeak-ng` immediately; use permissive G2P or user-supplied path. |
| **Out-of-domain word mispronounced without `espeak-ng`** | Low | High | Slightly awkward pronunciation on rare jargon/names. | User listening feedback during readout. | Maintain small permissive pronunciation overrides in `.srx/voice.yaml`. |
| **Weights bloat base Sharbh installer** | Medium | Medium | Slow downloads for text-only developers. | CI release artifact size budget failure. | Keep weights strictly opt-in in user cache outside release archive. |
| **Tampered ONNX weight fails integrity check** | High | Low | Synthesis crash or corrupted audio output. | SHA-256 mismatch before `sherpa-onnx` load. | Quarantine bad file and re-fetch verified digest explicitly. |
| **Long agent message floods audio queue** | Low | High | Annoying multi-minute monologue blocking alerts. | Character-length guard inside `srx-voice`. | Summarize briefly for TTS and stop immediately on barge-in/cancel. |
| **Paused upstream repo misses new bug fix** | Low | Medium | Minor phonetic issues remain unpatched in `82M`. | Community issue backlog since `2025-08-06`. | Swap newer `Apache-2.0` TTS weights (`Matcha`/`VITS`) via `sherpa-onnx`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge, mobile, and desktop developers who need natural offline English and multi-language TTS inside `<2 GB` VRAM without cloud per-character fees. |
| **Positioning & Messaging** | Markets `82M`-parameter decoder-only `StyleTTS 2` + `ISTFTNet` speech synthesis (`36x–96x` real-time GPU) with `Apache-2.0` code and weights. |
| **Distribution & Acquisition Channels** | Hugging Face (`hexgrad/Kokoro-82M`), GitHub (`hexgrad/kokoro`, `10,945` stars), `sherpa-onnx` (`v2.0.4`) packs, and Artificial Analysis TTS Arena rankings. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open weights (`~300 MB` FP32, `~164 MB` FP16/INT8) trained on open datasets; no hosted API or commercial licensing tier exists (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Self-serve model download: pull ONNX graph, pick from `54+` preset voices across `8` languages, and run offline via `sherpa-onnx` or `ort`. |
| **Ecosystem, Partnerships & Moats** | Deep compatibility with `sherpa-onnx`, `ort`, and WebGPU/WASM runtimes; intentional omission of zero-shot voice cloning lowers deepfake compliance friction. |
| **Retention, Expansion & Risks** | Paused upstream pushes since `2025-08-06`, static voice presets, and accidental bundling of `GPL-3.0` `espeak-ng` G2P fallbacks threaten permissive distribution. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Credit `hexgrad/kokoro` (`Apache-2.0`) openly and load opt-in `Kokoro-82M` ONNX weights (`FF-028`, `ADR-0002`) inside lazy `srx-voice` through `sherpa-onnx` under `ResourceLeaseBroker`.
* **Permissive fallback hedge and supply-chain governance:** Keep `~164–300 MB` weights outside base `MIT` installers and verify pinned SHA-256 cache digests. Block bundled `GPL-3.0` `espeak-ng` via CI SBOM checks, and retain `Matcha`/`VITS` swaps inside `sherpa-onnx`.
* **Boundary against premature forks:** Wrap stable `Kokoro-82M` ONNX artifacts behind `srx-voice` traits instead of custom training forks. `sherpa-onnx` absorbs community G2P updates while weights stay an optional voice asset.

---

## How Sharbh Surpasses or Uses This

### What Makes Kokoro-82M Effective Today

* Delivers near-commercial offline English narration at `82M` parameters (`~164 MB` FP16), `36x–96x` real-time GPU speed, and clean `Apache-2.0` weight licensing.
* Runs smoothly through `sherpa-onnx` with zero Python interpreter.

### How Sharbh Outperforms or Uses It

* **Optional `Foundation` TTS weights (`srx-voice`):** Fetches user-opted `Kokoro-82M` ONNX weights into cache with SHA-256 checks (`ADR-0002`, `FF-028`) executed inside lazy `srx-voice` via `sherpa-onnx`, strictly excluding bundled `GPL-3.0` `espeak-ng`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling `GPL-3.0` `espeak-ng` inside permissive desktop/mobile release packages.
* Shipping `300 MB` model weights directly inside base Sharbh installers.
* Sending private terminal/code summaries to cloud TTS SaaS vendors by default.

---

## Primary Sources

* [Kokoro GitHub Repository](https://github.com/hexgrad/kokoro)
* [Kokoro-82M Model Card (Hugging Face)](https://huggingface.co/hexgrad/Kokoro-82M)
* [sherpa-onnx TTS Documentation](https://k2-fsa.github.io/sherpa/onnx/tts/)
* [Kokoro Benchmark Overview (TextToLab)](https://texttolab.com)

---

## Cross-References

* [sherpa-onnx Dossier](../sherpa-onnx/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [Piper TTS Dossier](../piper-tts/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
