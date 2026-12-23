# Moshi (Kyutai)

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [kyutai-labs/moshi](https://github.com/kyutai-labs/moshi) (`moshi.chat`)
* **Access & License:** Open-source, **Apache-2.0** *(dual `LICENSE-APACHE` and `LICENSE-MIT` for code; external model weights downloaded from Hugging Face)*
* **Language / Stack:** **Rust** production stack (`rust/`, `rustymimi`) + **Python / PyTorch** (`moshi/`) + **MLX** (`moshi_mlx/`) + web `client/` (`docker-compose.yml`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Moshi (Kyutai)** (`kyutai-labs/moshi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kyutai-labs/moshi` | SPDX `Apache-2.0` | release `rustymimi-0.2.2` | stars `11,732` | pushed `2026-09-09` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Production Rust binaries and Python/MLX inference runners (`rust/`, `moshi/`, `moshi_mlx/`). |
| **TUI** | None | No terminal UI documented in the root README. |
| **Desktop GUI** | None | Runs via web client or local inference server. |
| **IDE** | None | No IDE plugin documented. |
| **Web** | Full | Ships `client/` web interface powering the live `moshi.chat` demo. |
| **Mobile** | Partial | `moshi_mlx/` targets on-device Apple Silicon inference on Mac and iPhone. |
| **Tablet** | None | No dedicated tablet UI beyond web client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Three-stack repository layout:** Separates research (`moshi/` PyTorch), Apple Silicon on-device (`moshi_mlx/`), and production (`rust/`, including `rustymimi` Python bindings).
* **Related Kyutai ecosystem:** Shares multi-stream architecture with Hibiki (simultaneous speech translation) and Delayed Streams Modeling (Kyutai TTS/STT).
* **Container deployment:** Includes `docker-compose.yml`, `deploy.sh`, `swarm-config.yml`, and `configs/`.

---

## Core Concepts and Technical Mechanisms

* **Full-duplex dual-stream dialogue:** Models simultaneous user and assistant audio streams with zero half-duplex turn-taking delay.
* **Inner monologue alignment:** Predicts text tokens aligned with assistant speech alongside audio codebooks to improve factual accuracy.
* **Temporal and Depth Transformers:** Pairs a `7B` Temporal Transformer over time steps with a smaller Depth Transformer across inter-codebook dependencies per frame.
* **Mimi streaming audio codec:** Compresses `24 kHz` audio to `12.5 Hz` frames at `1.1 kbps` with `80 ms` frame latency and beats `50 Hz` / `4 kbps` codecs.
* **Production Rust codec (`rustymimi`):** Implements the `Mimi` audio codec in `rust/` (`rustymimi-0.2.2`) without `PyTorch` runtime overhead.
* **Low-latency budget:** Targets `160 ms` theoretical latency (`80 ms` Mimi frame plus `80 ms` acoustic delay) and `200 ms` practical latency on an `L4` GPU.
* **Three-stack repository layout:** Separates `rust/` production servers, `moshi/` `PyTorch` research code, and `moshi_mlx/` Apple Silicon `MLX` runners.
* **Web and container delivery:** Ships the `client/` web interface for `moshi.chat` alongside `configs/`, `docker-compose.yml`, `deploy.sh`, and `swarm-config.yml`.
* **Separated weight distribution:** Keeps dual `LICENSE-APACHE` and `LICENSE-MIT` source code separate from external Hugging Face weights (`kyutai/moshi-v01-release`).
* **Delayed Streams ecosystem:** Shares multi-stream architecture with `Hibiki` simultaneous speech translation and Kyutai `TTS`/`STT` Delayed Streams Modeling.
* **Trait-wrapped voice codec:** Isolates `rustymimi` behind Sharbh `VoiceCodec` inside `srx-voice` so low-RSS hosts fall back to `Silero VAD` and `whisper-rs`.
* **Audited spoken actions:** Logs inner-monologue transcripts to `srx-audit.db` and gates destructive commands behind `Cedar` approval (`ADR-0007`).

```mermaid
flowchart LR
    Mic["User 24 kHz Audio"] --> Mimi["Mimi Streaming Codec (80 ms / 1.1 kbps / rustymimi)"]
    Mimi --> Tf["7B Temporal + Depth Transformer"]
    Tf --> Text["Inner Monologue Text Tokens"]
    Tf --> Spk["Assistant Audio Stream (160-200 ms)"]
```

---

## Release Notes and Feature Evolution

* **`rustymimi-0.2.2` (`2024-09-22`, pushed `2026-09-09`, `11,732` stars, `1,089` forks, `Apache-2.0` / `MIT` dual code):** Ships production Rust stack (`rust/` + `rustymimi`), Apple Silicon `moshi_mlx/`, PyTorch research code, web `client/`, and active downstream maintenance into late 2026.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration directory:** Stores runtime presets in `configs/` and container deployment in `docker-compose.yml` / `swarm-config.yml`.
* **License files:** Ships dual `LICENSE-APACHE` and `LICENSE-MIT` at repo root.
* **External weights:** Distributes pretrained weights separately via Hugging Face (`kyutai/moshi-v01-release`).

---

## Developer Workflow Analysis

1. **Choose target stack:** Engineer selects `rust/` (`rustymimi`) for production, `moshi_mlx/` for macOS/iPhone Apple Silicon, or `moshi/` PyTorch for research.
2. **Fetch external weights:** Operator downloads pretrained weights from Hugging Face under separate weight terms.
3. **Run streaming inference:** Service encodes `24 kHz` user speech at `80 ms` frames via Mimi and streams full-duplex output with inner-monologue text.
4. **Wrap inside Sharbh:** Sharbh wraps `rustymimi` / Rust codec traits behind `srx-voice` (`Foundation`) with zero Python/PyTorch runtime dependency.

---

## Empirical Metrics and Benchmarks

* **Codec specs (upstream README):** `24 kHz` input compressed to `12.5 Hz` at `1.1 kbps`, `80 ms` streaming frame latency.
* **Dialogue latency (upstream README):** `160 ms` theoretical (`80 ms` frame + `80 ms` acoustic delay); `200 ms` practical on an L4 GPU.
* **Sharbh local RSS/latency:** `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `11,732` stars, `1,089` forks, and `104` open issues on `kyutai-labs/moshi` (`Apache-2.0` / `MIT` code).

---

## Security Posture, CVEs, and User Pain Points

* **Weight-license verification:** Code is dual `Apache-2.0`/`MIT`, while external Hugging Face model weights require separate license verification before bundling or commercial redistribution.
* **Hardware requirement for full 7B model:** Full 7B Temporal Transformer needs significant GPU VRAM or Apple Silicon unified memory (L4 GPU referenced for `200 ms`).
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `104` open issues; Python/PyTorch path is heavy compared to `rust/`; older `rustymimi-0.2.2` tag lags recent `2026-09-09` main pushes.

---

## Architectural Trade-offs and Limitations

* **Heavy 7B model vs lightweight dictation:** Full-duplex 7B spoken dialogue far exceeds the footprint of lightweight local VAD/ASR (`Silero VAD` + `Parakeet` / `whisper-rs`).
* **Rust codec gem (`rustymimi`):** The streaming `80 ms` Rust Mimi codec stands out independently as a clean `Foundation` building block for `srx-voice`.
* **External weights kept out of Git:** Sharbh never commits model weights into the repository; users download verified weights explicitly at runtime.

---

## SWOT Analysis

* **Strengths:** Permissive dual `Apache-2.0` / `MIT` code (`11,732` stars), production `rust/` + `rustymimi` codec, `160-200 ms` full-duplex latency, inner-monologue text stream, and Apple Silicon `MLX` path.
* **Weaknesses:** Full 7B dialogue model needs strong GPU/unified memory, older `rustymimi-0.2.2` release tag, and separate external Hugging Face weight downloads.
* **Opportunities:** Gives Sharbh's `srx-voice` a permissively licensed pure-Rust streaming neural audio codec (`rustymimi`) for future full-duplex coding sessions.
* **Threats:** Rapid model-weight iteration can outpace older tagged Rust crates unless Sharbh wraps the codec behind a clean trait.

---

## Competitive Positioning and TCO

| Dimension | Moshi / Mimi (`rustymimi-0.2.2`) | Sharbh `srx-voice` Role |
| --- | --- | --- |
| Code license | Dual `Apache-2.0` / `MIT` | Clean-room `MIT` wrapper trait |
| Production stack | Rust (`rust/`, `rustymimi`) + MLX | Wrapped behind `srx-voice` trait |
| Streaming codec | `24 kHz` to `12.5 Hz` (`1.1 kbps`, `80 ms`) | Optional `Foundation` voice codec |
| Turn-taking | Full-duplex dual stream | Paired with local barge-in + VAD |
| Latency target | `160 ms` theory / `200 ms` L4 GPU | Opt-in local or remote voice lane |
| Weight storage | External Hugging Face download | Never bundled in Sharbh repo |

* **Operational TCO:** Wrapping Kyutai's permissive Rust codec behind a first-party trait gives `srx-voice` true `80 ms` full-duplex streaming without paying Python/PyTorch overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Voice-first engineer:** Wants interruptible full-duplex spoken coding sessions with `200 ms`-class response latency and text alignment.
* **Systems operator:** Wants a pure-Rust streaming audio codec (`rustymimi`) at `1.1 kbps` rather than heavyweight Python audio stacks.
* **Security team:** Needs fully local, on-device audio processing with zero mandatory cloud voice relay or raw audio retention.
* **Switching costs:** Low; wrapping `rustymimi` behind a Sharbh `VoiceCodec` trait lets teams swap codecs cleanly without changing ADE surfaces.

---

## STRIDE Threat Model

| Category | Risk in Moshi (`rustymimi-0.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Voice commands impersonate operator approval | Never bypass explicit `Cedar` approval for destructive actions |
| **Tampering** | Unverified downloaded model weights | Verify SHA-256 hashes before loading Hugging Face weights |
| **Repudiation** | Spoken instructions lack text audit record | Log inner-monologue/ASR transcript in `srx-audit.db` |
| **Information Disclosure** | Ambient microphone capture records private speech | Strict push-to-talk or explicit mute indicator |
| **Denial of Service** | 7B audio inference starves CPU/GPU during builds | Opt-in lazy loading + resource budgets in `srxd` |
| **Elevation of Privilege** | Spoken shell command executes un-sandboxed | Route voice actions through standard `Landlock`/`Seatbelt` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Insufficient GPU VRAM for 7B model | High latency or OOM crash | Medium | Hardware probe | Fall back to lightweight `Silero` + `whisper-rs` |
| Misrecognized speech triggers destructive command | Unintended file/shell edit | High | Confirmation gate | Require explicit visual confirm for high-risk ops |
| Weight license mismatch on redistribution | Legal exposure | High | Download manifest check | Keep weights external; verify terms at fetch time |
| Stale `rustymimi-0.2.2` crate lag | Missing codec fixes | Low | Dependency audit | Wrap behind replaceable `srx-voice` trait |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Voice-AI builders, researchers, and Apple Silicon/GPU operators who need low-latency full-duplex speech models with open code and weights. |
| **Positioning & Messaging** | Markets an open full-duplex spoken dialogue system (`160-200 ms` latency) with inner-monologue text alignment and a `1.1 kbps` streaming `Mimi` codec. |
| **Distribution & Acquisition Channels** | Acquires developers via `kyutai-labs/moshi` (`11,732` stars, `1,089` forks), live `moshi.chat` web demo, `rustymimi-0.2.2`, and Hugging Face model collections. |
| **Pricing, Packaging & Monetization** | Ships dual `Apache-2.0`/`MIT` code and external Hugging Face weights (`kyutai/moshi-v01-release`) at zero code license fee; commercial terms stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses research-to-production self-serve adoption: test `moshi.chat`, pull weights from Hugging Face, and select `rust/`, `moshi_mlx/`, or `moshi/`. |
| **Ecosystem, Partnerships & Moats** | Builds technical moat via `rustymimi` (`80 ms` frame latency), Apple Silicon `MLX` support, and sibling Kyutai models (`Hibiki`, Delayed Streams Modeling). |
| **Retention, Expansion & Risks** | Retains users through real-time full-duplex quality; 7B GPU VRAM demands, `104` open issues, and weight-license verification limit lightweight desktop use. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Credit Kyutai (`Apache-2.0`/`MIT` code) and wrap `rustymimi` cleanly behind a first-party `srx-voice` `Foundation` trait without Python or PyTorch.
* **Fallback hedge & supply-chain governance:** Keep `Silero VAD` plus `Parakeet`/`whisper-rs` as the default low-RSS path. Verify SHA-256 hashes on Hugging Face weights, and gate spoken commands via `Cedar` and `srx-audit.db` (`ADR-0007`).
* **Boundary messaging:** Sharbh wraps `rustymimi` behind a replaceable trait instead of forking early, so `srx-voice` upgrades codecs or swaps backends without UI rework.

---

## How Sharbh Surpasses or Uses This

### What Makes Moshi (Kyutai) Effective Today

* Delivers rare permissive dual-licensed (`Apache-2.0`/`MIT`) full-duplex voice technology (`11,732` stars) with a production Rust stack (`rustymimi`), `80 ms` `1.1 kbps` Mimi streaming codec, and `160-200 ms` dialogue latency.

### How Sharbh Outperforms or Uses It

* **`Foundation` codec wrapped by trait:** Reuses Kyutai's permissive Rust Mimi architecture behind a first-party `srx-voice` trait without importing Python or PyTorch.
* **Tiered hardware fallback:** Keeps lightweight `Silero VAD` plus `Parakeet`/`whisper-rs` as default low-RSS dictation while offering full-duplex Moshi opt-in.
* **Safety-gated voice commands:** Logs transcripts to `srx-audit.db` and enforces `Cedar` confirmation cards before any spoken command runs destructive tools (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python/PyTorch research dependencies inside production binaries.
* Heavy 7B VRAM baselines imposed on low-memory laptops.
* Un-gated execution of spoken commands without visual blast-radius confirmation.

---

## Primary Sources

* [kyutai-labs/moshi Repository (Apache-2.0 / MIT code)](https://github.com/kyutai-labs/moshi)
* [kyutai-labs/moshi Releases (`rustymimi-0.2.2`)](https://github.com/kyutai-labs/moshi/releases)
* [kyutai-labs/moshi Root README](https://github.com/kyutai-labs/moshi/blob/main/README.md)
* [Moshi Live Web Demo (`moshi.chat`)](https://moshi.chat)
* [Moshi Hugging Face Collection](https://huggingface.co/collections/kyutai/moshi-v01-release-66eaeaf3302bef6bd9ad7acd)

---

## Cross-References

* [LiveKit Agents Dossier](../livekit-agents/README.md)
* [Pipecat Dossier](../pipecat/README.md)
* [whisper-rs Dossier](../whisper-rs/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
