# Isocast

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/isocast](https://github.com/anomalyco/isocast)
* **Access & License:** Open-source, **Apache-2.0** (dual-licensed `Apache-2.0` / `MIT` upstream)
* **Language / Stack:** Pure Rust Cargo workspace (`isocast-engine`, `isocast-daemon`, `isocast-cli`, `isocast-client`, `isocast-ui` with `Slint`, `isocast-platform-macos`), macOS Apple Silicon hardware capture, `CLI` + `MCP`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Isocast** (`anomalyco/isocast`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/isocast` | SPDX `Apache-2.0` | release `v0.0.11` | stars `303` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Isocast (`v0.0.11`) is an open-source, pure-Rust screen-recording and live-production alternative to OBS Studio built by `anomalyco` for Apple Silicon macOS (with stubbed/emerging Linux support). It records a live program mix alongside isolated raw tracks locked to one master clock.

* **Simultaneous ISO recording:** Captures the composed `program.mov` alongside uncropped per-source files (`screen.mov`, `camera.mov`) simultaneously on one timeline.
* **Master clock and `.session.json`:** Synchronizes parallel capture streams under one master clock and writes a `.session.json` manifest recording split points and track metadata.
* **NLE-ready handoff:** Outputs clean, uncropped source files that drop straight into DaVinci Resolve, Adobe Premiere, or Final Cut Pro without manual re-sync or re-encoding.
* **Daemon/engine separation:** Runs headless capture and encoding inside `isocastd` (`isocast-daemon`) backed by `isocast-engine`, keeping rendering resilient to GUI restarts.
* **Modular Rust workspace:** Separates `isocast-engine`, `isocast-daemon`, `isocast-cli`, `isocast-client`, `isocast-platform-macos`, `isocast-platform-stub`, and `isocast-ui` (`Slint`).
* **Local JSON-RPC IPC:** Drives `isocastd` over local sockets through `isocast-client` and `isocast-cli` for scripted scene switches, markers, and recording triggers.
* **`MCP` agent control:** Exposes recording lifecycle, markers, sources, and scene switches via `MCP` so coding agents record reproducible demos and bug proofs programmatically.
* **OBS compatibility:** Imports existing OBS scene collections and supports `obs-websocket` tooling for smooth migration.
* **Sandboxed `WASM` plugin model:** Executes filter plugins inside WebAssembly sandboxes capped at bounded memory (e.g., 64 MB per component) with explicit capability manifests blocking unauthorized filesystem or network access.
* **Plugin fault isolation:** Bypasses and restarts panicking or leaking filter plugins without dropping live video frames or crashing `isocastd`.
* **Dual permissive license:** Upstream ships under `Apache-2.0` / `MIT`, enabling clean optional interop and architectural reference.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `isocast-cli` controls `isocastd` recording state, scenes, sources, and markers via local JSON-RPC. |
| TUI | None | No full-screen terminal UI; uses CLI commands or `Slint` desktop UI. |
| Desktop GUI | Full | Native `Slint` interface (`isocast-ui`) on macOS Apple Silicon. |
| IDE | Partial | Agents trigger captures through `MCP` tools from coding ADEs/IDEs. |
| Web | None | No first-party web UI; targets local desktop recording. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Session manifest format:** Every recording bundle emits a `.session.json` sidecar tying `program.mov` and isolated source tracks to shared master-clock timestamps.
* **Platform abstraction:** `isocast-platform-stub` lets the workspace compile without macOS ScreenCaptureKit/VideoToolbox frameworks outside Apple Silicon hosts.
* **OBS websocket bridge:** Supports existing `obs-websocket` automation scripts alongside native `isocast-cli` and `MCP` commands.
* **TCC permissions:** Requires macOS Screen Recording and Microphone TCC grants; headless automation fails until granted interactively by the user.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent (MCP / CLI)"] --> RPC["JSON-RPC Local Socket"]
  UI["isocast-ui (Slint)"] --> RPC
  RPC --> Daemon["isocastd (isocast-daemon)"]
  Daemon --> Engine["isocast-engine + Master Clock"]
  Engine --> WASM["Sandboxed WASM Filter Plugins"]
  Engine --> Mac["isocast-platform-macos (HW Encode)"]
  Mac --> ISO["program.mov + screen.mov + camera.mov + .session.json"]
```

* Decoupling `isocastd` from `Slint` and isolating filter plugins inside bounded `WASM` sandboxes keeps capture frames reliable under scripted `MCP` control.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `303` GitHub stars, release `v0.0.11`, pushed `2026-12-19`, license `Apache-2.0`.
* **CPU efficiency claim:** Upstream reports roughly half the CPU usage of OBS Studio for comparable Apple Silicon live recordings by leaning on native hardware encoders; Sharbh has not run an independent benchmark inside this workspace.
* **Early maturity:** Version `v0.0.11` signals active early development with macOS-first hardware coverage.

---

## Architectural Trade-offs, Security & User Pain Points

* **macOS Apple Silicon anchor:** Production capture paths target Apple Silicon macOS; Linux and x86_64 parity rely on `isocast-platform-stub` or unfinished platform backends.
* **Sensitive TCC privacy boundary:** Automated `MCP` access to screen and microphone capture creates severe privacy risk if an agent starts recording without explicit user confirmation.
* **Domain outside core ADE:** Video codecs, audio mixing, and NLE multi-track sync are specialized media workloads outside Sharbh's core editing, orchestration, and verification kernel.
* **Early `0.0.x` API churn:** Pre-1.0 CLI flags, `.session.json` fields, and `MCP` schemas can change between minor releases.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines pure-Rust daemon architecture, `Slint` UI, and `WASM` plugin fault isolation with lower Apple Silicon CPU usage than OBS.
* Produces synchronized ISO tracks with `.session.json` manifests ready for NLE editing and reproducible bug reports.
* Exposes clean `CLI` + `MCP` surfaces aligned with agentic demo capture workflows.

### How Sharbh Outperforms or Uses It
* **Optional macOS-only `Interop` target:** Discovered externally on Apple Silicon hosts for PR walkthroughs, visual bug reproductions, and demo videos. Zero video-encoding or macOS capture crates enter Sharbh's core Cargo graph.
* **Explicit `Cedar` capture gating:** Requires `Cedar` policy approval and `AgentPolicyGate` confirmation before every start-recording or source-capture command so silent background capture cannot occur.
* **Cross-platform core purity:** Linux builds and non-media workflows run untouched without Isocast or ScreenCaptureKit dependencies.

### Structural Weaknesses Sharbh Refuses to Inherit
* No macOS Apple Silicon lock-in inside Sharbh's cross-platform Rust core.
* No multimedia codecs or live frame buffers linked into `srxd`.
* No unconfirmed agent access to screen or microphone capture.

---

## Primary Sources

* [anomalyco/isocast GitHub repository](https://github.com/anomalyco/isocast)
* [anomalyco/isocast releases (v0.0.11)](https://github.com/anomalyco/isocast/releases)
* [Apache License 2.0 specification](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
