# LiveKit Agents

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [livekit/agents](https://github.com/livekit/agents)
* **Access & License:** Core LiveKit SFU server and Agents SDKs **Apache-2.0**; **turn-detection model weights restricted** (**LiveKit Model License Agreement** — strictly limited to use inside the LiveKit Agents framework, no standalone or third-party reuse)
* **Language / Stack:** Python and Node.js (TypeScript) Agents orchestration SDKs; Go SFU server + Rust/Go/C++/Swift/Kotlin WebRTC client SDKs (no official Rust `Agents` orchestration framework verified)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit Agents**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/agents` | SPDX `Apache-2.0` | release `livekit-agents@1.9.6` | stars `15,834` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LiveKit Agents is a full-duplex WebRTC voice-agent session framework built on top of the LiveKit Selective Forwarding Unit (SFU). Its core session controller (`AgentSession`) orchestrates audio capture, VAD, STT, LLM, semantic/multimodal turn detection, and TTS over real-time WebRTC rooms:

* **Full-duplex barge-in:** Keeps VAD and turn detectors active during TTS playback so user speech onset immediately cancels TTS output and hands control back to STT/LLM.
* **Semantic / multimodal turn detection:** Uses specialized turn-detection models trained to distinguish natural mid-thought pauses from genuine end-of-turn completion, reducing premature cutoffs compared with pure acoustic energy VAD.
* **Multi-device room topology:** Excels when voice sessions span mobile companions, remote browsers, or distributed participants routed through a WebRTC SFU.

---

## Architectural Trade-offs & Limitations

* **Turn-detection model license restriction:** LiveKit's specialized turn-detection weights are governed by the proprietary **LiveKit Model License Agreement**, which **forbids extracting, bundling, or running those weights outside the LiveKit Agents framework**. Hosted features (LiveKit Inference, managed hosting, bundled noise cancellation) are also cloud-only proprietary services.
* **Disproportionate local runtime overhead:** Deploying a Python/Node.js Agents orchestration process plus a Go WebRTC SFU server is excessive for single-user local desktop microphone/speaker I/O.
* **No official Rust Agents framework:** While LiveKit ships Rust WebRTC client bindings (`livekit-webrtc`, tracked in Section 16A), it offers no first-party Rust `Agents` orchestration layer.
* **Unverified benchmarks:** Exact self-hosted SFU + Python/Node Agents RAM/CPU footprint and end-to-end voice turn latency remain unverified.
* **Licensing & supply-chain posture:** Core SFU/SDK is **Apache-2.0**, but the proprietary turn-detection model license disqualifies those weights from Sharbh's core `MIT` distribution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** WebRTC SFU and full-duplex `AgentSession` abstraction handle multi-device/browser audio routing, NAT traversal, and simulcast media cleanly.
* Demonstrates the UX value of keeping turn detection live during TTS playback rather than half-duplex mute-during-speak pipelines.
* Strong optional bridge for teams already running self-hosted LiveKit servers for remote voice/screen collaboration.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Used solely when a user opts into remote multi-device WebRTC voice sessions routed through a self-hosted or external LiveKit SFU/Agents deployment—never as Sharbh's local desktop voice engine.
* **Zero restricted weight extraction:** Sharbh never downloads, embeds, or executes LiveKit's restricted turn-detection model weights outside LiveKit Agents. Local turn-taking in `srx-voice` uses `MIT` Silero VAD paired with configurable pause debounce, push-to-talk, and open-licensed local heuristics.
* **Isolated boundary:** Remote session commands cross explicit `MCP`, `ACP`, HTTP, or `srx-collab` interfaces gated by `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring a Go WebRTC SFU and Python/Node orchestration service for solo local microphone dictation.
* Violating the **LiveKit Model License Agreement** by reusing proprietary turn-detection weights inside a standalone Rust binary.
* Coupling solo offline desktop operation to cloud-only LiveKit Inference or managed noise-cancellation services.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
