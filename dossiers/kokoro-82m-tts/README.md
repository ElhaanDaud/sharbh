# Kokoro-82M TTS (`hexgrad/kokoro`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [hexgrad/kokoro](https://github.com/hexgrad/kokoro) | [huggingface.co/hexgrad/Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M)
* **Access & License:** Open-weight, **Apache-2.0** *(weights and inference code; note optional `espeak-ng` fallback is **GPL-3.0** — exclude from default bundles)*
* **Language / Stack:** **82M-parameter** modified **StyleTTS 2** + **ISTFTNet** vocoder (decoder-only) + `misaki` G2P; deployable via **`sherpa-onnx`** / ONNX Runtime
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hexgrad/kokoro` | SPDX `Apache-2.0` | stars `10,920` | pushed `2025-08-06` | verified `2026-12-20` (`github-api`)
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
