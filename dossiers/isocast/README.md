# Isocast

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/isocast](https://github.com/anomalyco/isocast)
* **Access & License:** Open-source, **Apache-2.0** (dual-licensed `Apache-2.0` / `MIT` upstream)
* **Language / Stack:** Pure Rust Cargo workspace (`isocast-engine`, `isocast-daemon`, `isocast-cli`, `isocast-client`, `isocast-ui` with `Slint`, `isocast-platform-macos`), macOS Apple Silicon hardware capture, `CLI` + `MCP`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Isocast** (`anomalyco/isocast`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/isocast` | SPDX `Apache-2.0` | release `v0.0.11` | stars `313` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `isocast-cli` controls `isocastd` recording state, scenes, sources, and markers via local JSON-RPC. |
| **TUI** | None | No full-screen terminal UI; uses CLI commands or `Slint` desktop UI. |
| **Desktop GUI** | Full | Native `Slint` interface (`isocast-ui`) on macOS Apple Silicon. |
| **IDE** | Partial | Agents trigger captures through `MCP` tools from coding ADEs/IDEs. |
| **Web** | None | No first-party web UI; targets local desktop recording. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Session manifest format:** Every recording bundle emits a `.session.json` sidecar tying `program.mov` and isolated source tracks to shared master-clock timestamps.
* **Platform abstraction:** `isocast-platform-stub` lets the workspace compile without macOS `ScreenCaptureKit`/`VideoToolbox` frameworks outside Apple Silicon hosts.
* **OBS websocket bridge:** Supports existing `obs-websocket` automation scripts alongside native `isocast-cli` and `MCP` commands.
* **TCC permissions:** Requires macOS Screen Recording and Microphone TCC grants; headless automation fails until granted interactively by the user.

---

## Core Concepts and Technical Mechanisms

`Isocast` (`v0.0.11`, `Apache-2.0` / `MIT` upstream, `303` stars) is a pure-Rust screen-recording and live-production alternative to OBS Studio built by `anomalyco` for Apple Silicon macOS (with stubbed/emerging Linux support). It records a live program mix alongside isolated raw tracks locked to one master clock.

* **Simultaneous ISO recording:** Captures the composed `program.mov` alongside uncropped per-source files (`screen.mov`, `camera.mov`) simultaneously on one timeline.
* **Master clock and `.session.json`:** Synchronizes parallel capture streams under one master clock and writes a `.session.json` manifest recording split points and track metadata.
* **NLE-ready handoff:** Outputs clean, uncropped source files that drop straight into DaVinci Resolve, Adobe Premiere, or Final Cut Pro without manual re-sync or re-encoding.
* **Daemon/engine separation:** Runs headless capture and encoding inside `isocastd` (`isocast-daemon`) backed by `isocast-engine`, keeping rendering resilient to GUI restarts.
* **Modular Rust workspace:** Separates `isocast-engine`, `isocast-daemon`, `isocast-cli`, `isocast-client`, `isocast-platform-macos`, `isocast-platform-stub`, and `isocast-ui` (`Slint`).
* **Local JSON-RPC IPC:** Drives `isocastd` over local sockets through `isocast-client` and `isocast-cli` for scripted scene switches, markers, and recording triggers.
* **`MCP` agent control:** Exposes recording lifecycle, markers, sources, and scene switches via `MCP` so coding agents record reproducible demos and bug proofs programmatically.
* **OBS compatibility:** Imports existing OBS scene collections and supports `obs-websocket` tooling for smooth migration.
* **Sandboxed `WASM` plugin model:** Executes filter plugins inside WebAssembly sandboxes capped at bounded memory (e.g., `64 MB` per component) with explicit capability manifests blocking unauthorized filesystem or network access.
* **Plugin fault isolation:** Bypasses and restarts panicking or leaking filter plugins without dropping live video frames or crashing `isocastd`.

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

---

## Release Notes and Feature Evolution

* **`v0.0.11` (`303` stars, pushed `2026-12-19`):** Early active `Apache-2.0` / `MIT` pure-Rust release with `Slint` UI, `WASM` filter sandboxes, `MCP` lifecycle control, and Apple Silicon hardware encoding.
* **Platform parity status:** macOS Apple Silicon runs production capture paths; Linux and `x86_64` rely on `isocast-platform-stub` or emerging backends.
* **Sharbh intake status (verified `2026-12-20`):** Optional macOS-only **`Interop`** target; zero video codecs or capture crates in `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.session.json` | Output file | Master-clock manifest & split metadata | Attached to PR/bug artifacts |
| `isocast-cli` / `MCP` | Control API | Start/stop recording, scenes, markers | Gated by `Cedar` + policy |
| `obs-websocket` | Bridge | Existing OBS script compatibility | External automation only |
| `WASM` filter cap | Plugin | Bounded memory (e.g. `64 MB`) + caps | Reference pattern for `srx` |
| macOS TCC grants | OS perm | Screen Recording + Microphone | User-confirmed interactive |

---

## Developer Workflow Analysis

1. **Interactive demo capture:** Developer grants macOS TCC permissions once and launches `isocastd` + `isocast-ui` (`Slint`).
2. **Agentic proof recording:** After explicit `Cedar` approval, a coding agent triggers `MCP` start/marker/stop commands during a PR walkthrough or UI bug repro.
3. **Artifact handoff:** `isocastd` writes `program.mov`, `screen.mov`, `camera.mov`, and `.session.json` cleanly for review or NLE editing.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `303` GitHub stars, release `v0.0.11`, pushed `2026-12-19`, license `Apache-2.0`.
* **CPU efficiency claim:** Upstream reports roughly half the CPU usage of OBS Studio for comparable Apple Silicon live recordings by leaning on native hardware encoders; Sharbh has not run an independent benchmark inside this workspace (`Unmeasured`).
* **Early maturity:** Version `v0.0.11` signals active early development with macOS-first hardware coverage.

---

## Security Posture, CVEs, and User Pain Points

* **macOS Apple Silicon anchor:** Production capture paths target Apple Silicon macOS; Linux and `x86_64` parity rely on `isocast-platform-stub` or unfinished platform backends.
* **Sensitive TCC privacy boundary:** Automated `MCP` access to screen and microphone capture creates severe privacy risk if an agent starts recording without explicit user confirmation.
* **Domain outside core ADE:** Video codecs, audio mixing, and NLE multi-track sync are specialized media workloads outside Sharbh's core editing, orchestration, and verification kernel.
* **Early `0.0.x` API churn:** Pre-1.0 CLI flags, `.session.json` fields, and `MCP` schemas change between minor releases.
* **CVE status:** `Undisclosed` in repo snapshot; keep capture `MCP` endpoints strictly loopback and user-confirmed.

---

## SWOT Analysis

* **Strengths:** Pure-Rust daemon/GUI architecture (`Slint`); bounded `WASM` plugin fault isolation; synchronized ISO tracks + `.session.json`; native `MCP` + `obs-websocket`.
* **Weaknesses:** macOS Apple Silicon only today; early `v0.0.11` API churn; niche media domain outside core ADE; high TCC privacy sensitivity.
* **Opportunities:** Invoke externally on macOS for PR walkthroughs and UI bug proofs; mirror its bounded `WASM` plugin fault-isolation design inside Sharbh.
* **Threats:** Silent background recording if `MCP` lacks policy confirmation; breaking schema changes across `0.0.x` releases.

### Strategic Takeaways

* Treat `Isocast` strictly as an optional macOS external `Interop` tool gated behind explicit `Cedar` + `AgentPolicyGate` confirmation.
* Keep media codecs, hardware capture APIs, and Apple-only frameworks out of Sharbh's cross-platform Rust core.

---

## Competitive Positioning and TCO

| Dimension | `Isocast` (`Apache-2.0` Rust) | `OBS Studio` (`GPL-2.0`) | Built-in OS screen capture | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0`/`MIT` (`$0`) | `GPL-2.0` (excluded link) | OS built-in (`$0`) | Core strictly `MIT` |
| **OS Coverage** | macOS Apple Silicon first | Cross-platform | Per-OS | Cross-platform core |
| **CPU / Footprint** | ~50% OBS (upstream claim) | Higher software encode | Low OS native | `<50 MB` `srxd` idle |
| **Agent `MCP` API** | Native `MCP` + `CLI` | Via `obs-websocket` | None | `Cedar`-gated only |
| **Sharbh Status** | Optional macOS `Interop` | Excluded | Manual fallback | Zero media crates |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS DevRel / Eng** | Record clean PR demo videos. | OBS CPU spin & manual track sync. | Low; imports OBS scenes. | Optional `srx doctor` `Interop`. |
| **QA / Bug Reproducer** | Capture timed UI bug proofs. | No `MCP` control or `.session.json`. | Low; `Cedar`-gated `MCP`. | Explicit approval gate. |
| **Linux Developer** | Stay cross-platform & lean. | Stubbed Linux capture backend. | Zero; core omits `Isocast`. | Platform-pure `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process invokes `isocastd` RPC. | Local socket permissions. | Bind UDS with strict UID checks. |
| **Tampering** | Buggy filter plugin crashes recorder. | `WASM` sandbox + restart. | Maintain bounded memory caps. |
| **Repudiation** | Unrecorded start of screen capture. | OS indicator + session log. | Log every `MCP` trigger in `srx-audit.db`. |
| **Information Disclosure** | Agent silently records screen/mic. | macOS TCC grants. | Require `Cedar` prompt per recording. |
| **Denial of Service** | Uncropped ISO tracks fill SSD. | Manual stop/cleanup. | Enforce duration/disk caps per run. |
| **Elevation of Privilege** | `WASM` filter accesses host files/net. | Capability manifest. | Verify zero ambient FS/net caps. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unconfirmed `MCP` recording** | Critical | Low | Screen/audio privacy breach | `AgentPolicyGate` + OS dot | Hard-block without user confirmation. |
| **Missing macOS TCC grant** | Low | High | Capture fails silently/early | Error from `isocastd` | Prompt user to enable in System Settings. |
| **Pre-1.0 `.session.json` break** | Low | High | Parser fails on metadata | Schema version check | Pin `v0.0.11` adapter parsing. |
| **Disk exhaustion from ISO `.mov`** | Medium | Medium | Low disk space on laptop | Disk-free preflight | Warn/abort before long capture. |
| **Linux build pulls macOS crate** | Medium | Low | Broken Linux CI compile | Policy / feature check | Zero `Isocast` dep in core workspace. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Apple Silicon macOS developers, DevRel authors, and QA teams who record high-FPS demos, isolated tracks, and scripted `MCP` bug proofs. |
| **Positioning & Messaging** | Pure-Rust, lower-CPU macOS screen recorder and live studio that replaces `OBS Studio` with master-clock `.session.json` ISO tracks. |
| **Distribution & Acquisition Channels** | GitHub open-source releases (`anomalyco/isocast`, `v0.0.11`, `313` stars), `obs-websocket` drop-in compatibility, and word of mouth among macOS agent builders. |
| **Pricing, Packaging & Monetization** | Dual-licensed `Apache-2.0` and `MIT` open-source workspace (`$0` download); commercial cloud tiers or support revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve developer adoption: install macOS binaries, grant Screen Recording and Microphone TCC permissions, import OBS scenes, and trigger `isocast-cli` or `MCP`. |
| **Ecosystem, Partnerships & Moats** | `Slint` desktop UI (`isocast-ui`), `WASM` plugin fault sandboxes (`64 MB` cap), `obs-websocket` bridges, and NLE exports (`program.mov`, `screen.mov`, `camera.mov`). |
| **Retention, Expansion & Risks** | Stickiness grows via `.session.json` NLE workflows and `MCP` scripts. Risks include Apple Silicon lock-in, `v0.0.11` API churn, and silent TCC exposure. |

### Sharbh Counter-GTM Playbook

* Position `Isocast` strictly as an optional macOS Apple Silicon `Interop` utility for DevRel walkthroughs and visual bug proofs (`FF-UI-004`).
* Land cross-platform developers with lean `<50 MB` pure-Rust `srxd` across Linux and macOS (`ADR-0001`, `ADR-0002`, `ADR-0005`). Invoke `isocast-cli` or `MCP` only after local TCC grants and `Cedar` `AgentPolicyGate` rules approve (`ADR-0003`, `ADR-0004`, `ADR-0008`).
* Keep media codecs and capture frameworks outside Sharbh's `MIT` Cargo workspace (`ADR-0006`). Linux builds and non-media loops carry zero `ScreenCaptureKit` bloat or silent capture risk.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines pure-Rust daemon architecture, `Slint` UI, and `WASM` plugin fault isolation with lower Apple Silicon CPU usage than OBS.
* Produces synchronized ISO tracks with `.session.json` manifests ready for NLE editing and reproducible bug reports.
* Exposes clean `CLI` + `MCP` surfaces aligned with agentic demo capture workflows.

### How Sharbh Outperforms or Uses It

* **Optional macOS-only `Interop` target:** Discovered externally on Apple Silicon hosts for PR walkthroughs, visual bug reproductions, and demo videos. Zero video-encoding or macOS capture crates enter Sharbh's core Cargo graph (`ADR-0001`, `ADR-0006`, `FF-UI-004`).
* **Explicit `Cedar` capture gating:** Requires `Cedar` policy approval and `AgentPolicyGate` confirmation before every start-recording or source-capture command so silent background capture cannot occur (`ADR-0003`, `ADR-0004`, `ADR-0008`).
* **Cross-platform core purity:** Linux builds and non-media workflows run untouched without `Isocast` or `ScreenCaptureKit` dependencies (`ADR-0002`, `ADR-0005`).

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
