# LiveKit Agents

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [livekit/agents](https://github.com/livekit/agents)
* **Access & License:** Open-source SDKs **Apache-2.0**; specialized turn-detection model weights restricted under the proprietary **LiveKit Model License Agreement**
* **Language / Stack:** Python (`livekit-agents`) and Node.js/TypeScript (`@livekit/agents`) orchestration SDKs connecting to Go LiveKit SFU rooms (`WebRTC`, `SIP`, `MCP`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit Agents**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/agents` | SPDX `Apache-2.0` | release `livekit-agents@1.9.6` | stars `15,834` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LiveKit Agents (`livekit-agents@1.9.6`) is an open-source framework for building real-time, full-duplex multimodal voice AI agents that join WebRTC rooms as active participants alongside human users or telephony callers.

* **`AgentSession` and `Agent` abstractions:** Encapsulates voice dialogue state, system prompts, attached tools, turn lifecycle, and reply generation (`session.generate_reply()`) inside high-level session objects.
* **Three-stage modular pipeline:** Mixes pluggable `STT` (`Deepgram`, `AssemblyAI`, `Whisper`), `LLM` (`OpenAI`, `Anthropic`, `Gemini`, open models), and `TTS` (`Cartesia`, `ElevenLabs`, `Inworld`, `Rime`) providers.
* **Realtime speech-to-speech mode:** Supports end-to-end multimodal APIs such as OpenAI Realtime API and Gemini Live alongside modular `STT` -> `LLM` -> `TTS` chains.
* **Full-duplex barge-in:** Keeps `VAD` and turn detection active during `TTS` playback so user speech onset immediately truncates audio output and updates conversation history.
* **Semantic turn detection:** Runs transformer-based turn-detection models distinguishing natural pauses from genuine end-of-turn cues to cut premature interruptions.
* **Python and Node.js parity:** Ships async Python (`uv`/`ruff`) and matching TypeScript (`@livekit/agents`) frameworks, with no official Rust `Agents` orchestration framework.
* **`MCP` tool integration:** Connects voice agents directly to external `MCP` servers with minimal boilerplate.
* **Telephony and `SIP` trunks:** Shares one agent codebase across web browsers, mobile apps, and PSTN phone calls routed via `SIP` trunks.
* **Distributed job scheduling:** Dispatches incoming room sessions across scalable worker pools automatically.
* **Client data APIs and `RPC`:** Exchanges structured events and frontend UI updates bidirectionally alongside live audio tracks.
* **Testing and observability:** Includes LLM-judge evaluation helpers plus transcript, trace, and latency metric hooks.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Worker runner (`start`, `dev`, `console`, `download-files`) in Python and Node.js. |
| TUI | Partial | Local `console` mode tests audio turns interactively in the terminal. |
| Desktop GUI | None | No first-party desktop app; pairs with web/mobile/desktop client SDKs. |
| IDE | None | No bundled IDE plugin. |
| Web | Partial | Connects to browser clients via LiveKit JS/React SDKs and LiveKit Cloud dashboards. |
| Mobile | Partial | Reaches iOS/Android users via Swift/Kotlin/Flutter WebRTC client SDKs and `SIP`. |
| Tablet | Partial | Accessible via tablet web/mobile client SDKs. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Restricted model weights:** Running `download-files` fetches LiveKit's turn-detection weights governed by the proprietary **LiveKit Model License Agreement**, barring extraction or reuse outside LiveKit Agents.
* **Core connection env vars:** `LIVEKIT_URL`, `LIVEKIT_API_KEY`, and `LIVEKIT_API_SECRET` authenticate worker processes against self-hosted SFU servers or LiveKit Cloud.
* **Plugin architecture:** Provider adapters install separately (for example `livekit-plugins-deepgram`, `livekit-plugins-openai`, `livekit-plugins-silero`).
* **Managed LiveKit Inference:** Optional cloud gateway removes separate provider API keys at the cost of routing audio/text through LiveKit Cloud.

---

## Architecture

```mermaid
flowchart LR
  User["User Mic / Browser / SIP Call"] --> SFU["LiveKit SFU Server (Go / WebRTC)"]
  SFU --> Session["AgentSession (Python / Node.js)"]
  Session --> VAD["VAD + Semantic Turn Detector"]
  Session --> Pipe["STT + LLM + TTS (or Realtime API)"]
  Session --> MCP["MCP Tool Servers"]
  Pipe --> SFU
```

* LiveKit Agents turns a server-side worker into a full WebRTC participant, fitting multi-device or telephony rooms rather than solo local microphone dictation.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `15,834` GitHub stars, release `livekit-agents@1.9.6`, pushed `2026-12-20`, license `Apache-2.0` (SDKs only; turn-detection weights restricted).
* **Sub-second latency target:** Upstream optimizes for sub-second conversational turn latency using streaming `STT`/`TTS` and semantic turn detection; Sharbh has not run a local end-to-end voice benchmark comparing LiveKit Agents against `srx-voice`.
* **Local footprint:** Pairing Python or Node.js agent workers with a Go WebRTC SFU server far exceeds local single-user microphone/speaker needs.

---

## Architectural Trade-offs, Security & User Pain Points

* **Proprietary turn-detection weights:** The **LiveKit Model License Agreement** forbids extracting, bundling, or running those weights inside standalone third-party runtimes like Sharbh.
* **Cloud service boundary:** LiveKit Inference, managed hosting, and bundled noise cancellation are proprietary cloud services incompatible with strict offline local-first guarantees.
* **Heavy multi-runtime stack:** Running a Go SFU plus Python/Node.js orchestration workers wastes RAM and operational complexity for solo desktop dictation.
* **No official Rust orchestration SDK:** While LiveKit ships Rust WebRTC client bindings (`livekit-webrtc`), it provides no first-party Rust `Agents` framework.
* **Audio privacy exposure:** Cloud `STT`/`LLM`/`TTS` plugins transmit raw developer speech externally unless configured with self-hosted local models.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature `Apache-2.0` framework for full-duplex WebRTC voice agents with barge-in, `SIP` telephony, and multi-device room routing.
* Demonstrates effective barge-in UX by keeping turn detection live during `TTS` playback instead of half-duplex muting.
* Clean `MCP` integration lets voice rooms call external tools directly.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Activated strictly when a user pairs Sharbh with an external self-hosted LiveKit SFU/Agents deployment for remote multi-device voice sessions. Never runs as Sharbh's default local voice engine.
* **Zero restricted weight extraction:** Sharbh never downloads, embeds, or executes LiveKit's restricted turn-detection weights. Local turn-taking in `srx-voice` uses `MIT` Silero VAD with pause debounce, push-to-talk, and open heuristics.
* **Policy-gated control plane:** Remote voice commands cross explicit `MCP`, `ACP`, HTTP, or `srx-collab` boundaries governed by `Cedar`, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Go WebRTC SFU or Python/Node orchestration daemon required for solo local dictation.
* Zero compliance risk from proprietary LiveKit turn-detection model weights.
* No offline desktop dependency on LiveKit Cloud Inference or managed noise cancellation.

---

## Primary Sources

* [livekit/agents GitHub repository](https://github.com/livekit/agents)
* [LiveKit Agents official documentation](https://docs.livekit.io/agents/)
* [livekit/agents releases (1.9.6)](https://github.com/livekit/agents/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
