# Isocast

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/isocast](https://github.com/anomalyco/isocast)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** macOS Apple Silicon native media stack + CLI + MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Isocast** (`anomalyco/isocast`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/isocast` | SPDX `Apache-2.0` | release `v0.0.11` | stars `303` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Isocast is an open-source macOS Apple Silicon OBS alternative from Anomaly (`anomalyco`) built around isolated multi-track recording and the `anomalyco` CLI + MCP dual-surface pattern.

* **Isolated Multi-Track (ISO) Recording:** Manages scenes and capture sources while recording each source simultaneously into its own isolated file (ISO track) locked to a shared master clock for exact post-hoc editing and synchronization.
* **Low CPU Overhead:** Targets roughly half the CPU usage of OBS on Apple Silicon by leaning on native macOS capture and encoding paths rather than cross-platform software compositing pipelines.
* **`anomalyco` MCP-First Control Surface:** Exposes scene selection, source toggles, recording start/stop, and status inspection over both CLI and MCP, enabling coding agents to produce reproducible demo videos, bug reproductions, and visual verification captures programmatically.

---

## Architectural Trade-offs & Limitations

* **macOS Apple Silicon Only:** No Linux or x86_64 parity, restricting Isocast strictly to Apple Silicon developer machines.
* **Media Capture Domain Outside Core ADE:** Screen/audio recording, master-clock sync, and video codecs are specialized media workloads outside Sharbh's core editing, orchestration, and verification kernel.
* **Privacy & Capture Permissions:** Automated recording touches macOS Screen Recording and Microphone TCC permissions, creating a high-sensitivity security boundary if exposed to autonomous agents without explicit gating.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves multi-source capture synchronization with ISO tracks under a master clock at lower Apple Silicon CPU overhead than OBS.
* Follows the `anomalyco` CLI + MCP pattern so agents can trigger clean, reproducible recordings of running apps or UI flows directly without clicking OBS buttons.
* Permissive `Apache-2.0` licensing enables clean optional interop.

### How Sharbh Outperforms or Uses It
* **Optional macOS-only `Interop` target:** Sharbh exposes Isocast exclusively as an optional external CLI/MCP recording target on Apple Silicon hosts for demo capture, PR walkthroughs, and visual bug reproductions — zero media framework dependencies enter Sharbh's core crates.
* **Explicit `Cedar` capture gating:** Because screen/microphone recording exposes sensitive host content, every recording start/source command passes `Cedar` policy evaluation and `AgentPolicyGate` confirmation before Isocast executes, preventing silent background capture.
* **Cross-platform independence:** Linux builds and non-media coding workflows run untouched without referencing macOS capture frameworks or Isocast binaries.

### Structural Weaknesses Sharbh Refuses to Inherit
* Platform lock-in to macOS Apple Silicon inside Sharbh's cross-platform Rust core.
* Heavy multimedia/video encoding pipelines linked directly into `srxd`.
* Unrestricted agent access to screen or microphone capture without explicit authorization policies and audit records.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
