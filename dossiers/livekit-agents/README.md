# LiveKit Agents

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [livekit/agents](https://github.com/livekit/agents)
* **Access & License:** Open-source SDKs **Apache-2.0**; specialized turn-detection model weights restricted under the proprietary **LiveKit Model License Agreement**
* **Language / Stack:** Python (`livekit-agents`) and Node.js/TypeScript (`@livekit/agents`) orchestration SDKs connecting to Go LiveKit SFU rooms (`WebRTC`, `SIP`, `MCP`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit Agents**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/agents` | SPDX `Apache-2.0` | release `livekit-agents@1.9.6` | stars `15,934` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`livekit-agents@1.9.6`, pushed `2026-12-20`):** Upstream maintains `15,834` GitHub stars under `Apache-2.0` SDKs (turn-detection model weights restricted by proprietary **LiveKit Model License Agreement**).
* **Full-duplex `AgentSession` model:** Unifies voice dialogue state, tools, turn lifecycle, and `session.generate_reply()` across Python (`uv`/`ruff`) and TypeScript (`@livekit/agents`).
* **Modular and realtime pipelines:** Supports pluggable `STT`/`LLM`/`TTS` chains alongside end-to-end speech-to-speech APIs (OpenAI Realtime, Gemini Live).
* **Semantic turn detection and barge-in:** Keeps `VAD` live during `TTS` playback so natural speech interrupts output immediately while filtering short pauses.
* **Telephony and `MCP` reach:** Shares one worker codebase across web, mobile, `SIP` trunks, distributed worker pools, and external `MCP` tool servers.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `LIVEKIT_URL` / `API_KEY` / `API_SECRET` | Env vars | Authenticates Python/Node workers against SFU or LiveKit Cloud. | Configured externally; never bundled inside `srxd`. |
| `start` / `dev` / `console` | Worker CLI | Runs pool workers or local interactive terminal audio tests. | Out-of-process external worker only; local dictation uses `srx-voice`. |
| `download-files` | Model fetch | Downloads proprietary-licensed turn-detection weights. | Strictly prohibited inside Sharbh builds and `srx-voice`. |
| `livekit-plugins-*` | Extensions | Installs `Deepgram`, `OpenAI`, `Silero`, and `TTS` plugins separately. | Local `srx-voice` uses `MIT` Silero VAD and open heuristics. |
| `MCP` / `RPC` bridges | Integration | Connects voice rooms to external tools and UI data events. | Mediated through `Cedar`, `AgentPolicyGate`, and host egress proxy. |

---

## Developer Workflow Analysis

1. **Install worker SDK:** The engineer installs `livekit-agents` (Python) or `@livekit/agents` (Node.js) plus chosen `STT`/`LLM`/`TTS` plugins.
2. **Connect to SFU room:** Configure `LIVEKIT_URL`, `LIVEKIT_API_KEY`, and `LIVEKIT_API_SECRET` to dispatch workers into WebRTC or `SIP` rooms.
3. **Run full-duplex session:** `AgentSession` handles barge-in, streaming speech, and `MCP` tool calls across remote web and mobile callers.
4. **Keep local dictation pure in Sharbh:** Sharbh restricts `LiveKit Agents` to external multi-device voice rooms, skips restricted weights entirely, and runs solo voice inside native `srx-voice`.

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

## SWOT Analysis

* **Strengths:** Mature `Apache-2.0` Python/TS framework (`15,834` stars at `livekit-agents@1.9.6`), full-duplex barge-in UX, `SIP` telephony, and clean `MCP` tool integration.
* **Weaknesses:** Restricted proprietary turn-detection model weights, cloud-only LiveKit Inference options, heavy Go SFU + Python/Node stack, and no official Rust `Agents` SDK.
* **Opportunities:** Shows proven barge-in turn-taking patterns that Sharbh builds cleanly in `srx-voice` using `MIT` Silero VAD and open heuristics.
* **Threats:** Bundling or extracting proprietary turn-detection weights breaks license compliance, and cloud `STT`/`TTS` plugins leak raw developer speech externally.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Stolen `LIVEKIT_API_KEY` or `API_SECRET` lets rogue workers join rooms. | Keep keys outside child workspaces; gate remote rooms via `Srx::Peer`. |
| Tampering | Unconstrained voice commands trigger unintended tool calls over `MCP`. | Authorize every `MCP`/`ACP` tool action with `Cedar` and `AgentPolicyGate`. |
| Repudiation | External Python/Node worker traces stay isolated from ADE audit logs. | Record voice-triggered tool calls and policy decisions in `srx-audit.db`. |
| Information Disclosure | Cloud `STT`/`LLM`/`TTS` plugins upload raw voice audio externally. | Default local dictation to offline `srx-voice` (`Parakeet`/`Whisper`/`Kokoro`). |
| Denial of Service | Multi-runtime SFU + Python/Node workers consume large host RAM. | Run solo dictation in lightweight pure-Rust `srx-voice` worker only. |
| Elevation of Privilege | Voice-room `MCP` tools inherit full host rights if unscoped. | Confine voice-initiated actions inside `srx-sandbox` and `Cedar` policies. |

---

## Competitive Positioning and TCO

| Capability / Dimension | LiveKit Agents (`1.9.6`) | Cloud Voice APIs | Sharbh (`srx-voice` + Optional `Interop`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` SDK / restricted weights | Proprietary terms | Core `MIT` (`MIT` Silero VAD only) |
| Runtime stack | Go SFU + Python/Node workers | Closed cloud API | Native `srx-voice` worker |
| Solo desktop footprint | Heavy SFU + worker stack | Network-only | Lean local worker (`<50 MB` `srxd`) |
| Telephony / `SIP` | First-class built-in support | External bridges | Delegates `SIP`/rooms to external `LiveKit` |
| Air-gap / offline mode | Requires self-hosted local plugins | No offline mode | Fully offline local STT/TTS default |
| Operating cost / TCO | Server ops + cloud plugin cost | Per-minute voice pricing | Zero cloud cost for local dictation |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-device / telephony team:** Needs full-duplex `SIP` and WebRTC voice rooms with barge-in across browsers, phones, and external callers.
* **Solo coding developer:** Needs low-latency offline microphone dictation without operating a Go SFU or Python/Node agent pool.
* **Compliance reviewer:** Needs zero proprietary turn-detection weight artifacts inside redistributable `MIT` IDE binaries.
* **Switching friction and migration:** Connecting external `LiveKit` rooms over `MCP`/`ACP` keeps existing team voice deployments intact without changing local `srx-voice`.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Restricted weight violation | Running `download-files` bundles proprietary model | License breach in `MIT` releases | Critical | Ban LiveKit turn-detection weights; use `MIT` Silero VAD in `srx-voice`. |
| Developer audio leak | Cloud `STT` plugin transmits private speech | Confidential voice data exposure | High | Default solo voice to offline local models inside `srx-voice`. |
| Voice prompt mis-execution | Barge-in or noisy transcription fires risky tool | Unwanted file edit or shell command | High | Route voice tool calls through `Cedar` policies and step-up checks. |
| Excessive local RAM load | Running SFU + Python/Node for solo dictation | Laptop slows during builds/coding | Medium | Keep `LiveKit Agents` strictly external out-of-process `Interop`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Real-time voice AI and telephony teams who build multi-device WebRTC or `SIP` conversational agents across web, mobile, and PSTN callers. |
| **Positioning & Messaging** | Markets full-duplex `AgentSession` barge-in, semantic turn detection, `MCP` tool calls, and `STT`/`LLM`/`TTS` or OpenAI Realtime / Gemini Live parity (`livekit-agents@1.9.6`). |
| **Distribution & Acquisition Channels** | Driven by `15,934` GitHub stars on `livekit/agents`, Python (`uv`) and `@livekit/agents` TypeScript packages, `livekit-plugins-*` adapters, and LiveKit Cloud docs. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` Python/Node SDKs paired with proprietary **LiveKit Model License Agreement** turn-detection weights (`download-files`) and commercial LiveKit Cloud / Inference (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Developers build locally with `console` mode and `LIVEKIT_URL` against self-hosted SFUs or LiveKit Cloud, then scale into managed worker dispatch and LiveKit Inference. |
| **Ecosystem, Partnerships & Moats** | Deep `Deepgram`, `AssemblyAI`, `Cartesia`, `ElevenLabs`, and `SIP` plugin ecosystem plus proprietary turn-detection weights restricted to LiveKit Agents runtimes. |
| **Retention, Expansion & Risks** | Proprietary model weight restrictions block third-party IDE redistribution, while Go SFU + Python/Node stack weight and missing official Rust `Agents` SDKs deter solo local coding tools. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `LiveKit Agents` as an out-of-process `Interop` bridge (`ADR-0006`, `specs/collab.md`). Activate it only when teams connect external multi-device WebRTC or `SIP` rooms via `MCP`/`ACP` or `srx-collab`.
* **Zero-lock-in land-and-expand path:** Run solo dictation offline inside pure-Rust `srx-voice` (`ADR-0011`) with `MIT` Silero VAD, `Parakeet`/`Whisper`/`Kokoro`, and open heuristics. Route external room commands through `Srx::Peer`, `Cedar`, `AgentPolicyGate`, and `srx-audit.db` (`ADR-0007`, `specs/kernel.md`).
* **Boundary messaging:** Prohibit `download-files` proprietary turn-detection weights and cloud-only LiveKit Inference. Keep Sharbh's `<50 MB` `MIT` binary air-gap clean and legally pure.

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
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Collaboration Specification](../../specs/collab.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
