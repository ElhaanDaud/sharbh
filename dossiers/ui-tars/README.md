# UI-TARS (`bytedance/UI-TARS`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [bytedance/UI-TARS](https://github.com/bytedance/UI-TARS)
* **Access & License:** Open-source, **Apache-2.0** (archived model repository; active stack continues in `bytedance/UI-TARS-desktop`)
* **Language / Stack:** Vision-language model (VLM) weights + Python evaluation scripts; companion TypeScript/Electron desktop stack (`UI-TARS-desktop`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **UI-TARS** (`bytedance/UI-TARS`, `bytedance/UI-TARS-desktop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytedance/UI-TARS` | SPDX `Apache-2.0` | stars `11,718` | pushed `2026-01-27` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

UI-TARS (`bytedance/UI-TARS`) is an archived ByteDance open-weight native GUI agent research repository. It trained vision-language models (UI-TARS, UI-TARS-1.5, UI-TARS-2) to perceive screenshots and execute mouse, keyboard, and touch actions without relying on fragile DOM or accessibility trees.

* **Archived repository status:** `bytedance/UI-TARS` became read-only after `2026-01-27`. Active desktop integration shifted to `bytedance/UI-TARS-desktop`, while web-focused automation points toward `Midscene.js`.
* **End-to-end screenshot grounding:** Maps raw desktop, browser, or mobile screenshots directly to normalized click coordinates, drags, scrolls, and keystrokes.
* **System-2 deliberate reasoning:** Generates intermediate thought traces before selecting UI actions to handle multi-step planning, error recovery, and dialog navigation.
* **End-to-end reinforcement learning:** Evolved through UI-TARS-1.5 and UI-TARS-2 using RL-based interaction loops across desktop OS, mobile apps, and game environments.
* **Unified action space:** Standardizes mouse clicks, double-clicks, drags, text input, hotkeys, and mobile gestures into one compact textual action syntax.
* **Open-weight local hosting:** Apache-2.0 model weights run locally on OpenAI-compatible inference servers such as `vLLM`, `Ollama`, or `llama-server`, avoiding mandatory cloud vendor APIs.
* **DOM-free fallback:** Operates on rendered pixels for canvas apps, Electron webviews, legacy desktop GUIs, or games where accessibility APIs expose incomplete trees.
* **Companion desktop harness:** `bytedance/UI-TARS-desktop` wraps VLMs with local terminal, browser, and OS-level execution adapters.
* **Multimodal trajectory history:** Feeds recent screenshots and actions back into context so the agent tracks progress across long workflows.
* **Visual QA potential:** Complements deterministic assertion tests by spotting layout overlaps, clipped labels, or broken visual states directly from pixels.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Research inference/evaluation scripts in archived repo; CLI tooling moved to `UI-TARS-desktop` packages. |
| TUI | None | No terminal UI. |
| Desktop GUI | Partial | Companion `bytedance/UI-TARS-desktop` ships an Electron GUI app for local computer-use workflows. |
| IDE | None | No first-party IDE extension. |
| Web | Partial | Companion repo controls browsers; ByteDance points web-only automation to `Midscene.js`. |
| Mobile | Partial | Model trained on Android/mobile GUI benchmarks; no native mobile app ships inside this repo. |
| Tablet | None | No dedicated tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Model serving separation:** Model weights deploy separately via Hugging Face checkpoints served over OpenAI-compatible HTTP endpoints (`vLLM`, `SGLang`, `llama-server`).
* **Coordinate normalization:** Different model checkpoints expect distinct screen-resolution scaling factors; mismatched scaling causes systematic off-target clicks.
* **Active successor repos:** Evaluators should track `bytedance/UI-TARS-desktop` and `web-infra-dev/midscene` rather than filing issues against archived `bytedance/UI-TARS`.
* **OS permissions:** Local computer-use execution requires macOS Screen Recording and Accessibility grants (or X11/Wayland input bridges on Linux), widening blast radius when un-sandboxed.

---

## Architecture

```mermaid
flowchart LR
  Screen["OS / Browser Screenshot"] --> VLM["UI-TARS VLM (vLLM / Ollama / llama-server)"]
  Task["Task Instruction + History"] --> VLM
  VLM --> Reason["System-2 Reasoning + Action Syntax"]
  Reason --> Exec["Desktop Adapter (UI-TARS-desktop / OS Input)"]
  Exec --> Target["Target GUI / Canvas / App"]
  Target --> Screen
```

* Separating the stateless VLM server from the local OS input adapter allows Sharbh to treat UI-TARS strictly as an optional visual-grounding endpoint.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`pushed 2026-01-27`, `ARCHIVED`):** `bytedance/UI-TARS` holds `11,716` GitHub stars under `Apache-2.0` as a read-only model research repo.
* **Three model generations:** Evolved `UI-TARS` -> `UI-TARS-1.5` -> `UI-TARS-2` with System-2 reasoning traces and end-to-end RL across desktop, mobile, and game environments.
* **Successor repo split:** Active desktop computer-use code moved to `bytedance/UI-TARS-desktop` (Electron), while web-only automation points toward `Midscene.js`.
* **DOM-free pixel grounding:** Maps raw screenshots straight to normalized clicks, drags, scrolls, hotkeys, and mobile gestures without accessibility trees.
* **Open-weight serving:** Ships `Apache-2.0` checkpoints deployable offline on OpenAI-compatible servers (`vLLM`, `SGLang`, `Ollama`, `llama-server`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| OpenAI-compatible VLM API | Serving | Serves checkpoints via `vLLM`, `SGLang`, `Ollama`, or `llama-server`. | Optional external fallback endpoint registered with Resource Lease Broker. |
| Coordinate scaling | Prompting | Model versions expect distinct resolution normalization factors. | Validate DPI and multi-monitor scaling before sending clicks. |
| Screen Recording / Accessibility | OS perms | macOS grants (or X11/Wayland input bridges) enable GUI control. | Never granted autonomously; requires explicit user + `srx-sandbox` approval. |
| `UI-TARS-desktop` | Successor | Active Electron desktop computer-use harness repo. | External reference only; zero Electron bundled in Sharbh. |
| Semantic tree priority | Strategy | Operates purely on pixels for canvas or legacy apps. | Sharbh tries `AccessKit` and Playwright DOM before pixel VLM fallback. |

---

## Developer Workflow Analysis

1. **Serve open-weight VLM:** Operators deploy `Apache-2.0` checkpoints externally on `vLLM`, `Ollama`, or `llama-server` registered with Sharbh's Resource Lease Broker.
2. **Prefer semantic trees first:** Automated QA runs fast deterministic `AccessKit` or Playwright DOM selectors before invoking slow screenshot loops.
3. **Fallback on opaque canvases:** When testing canvas apps or legacy GUIs without DOM trees, Sharbh queries the external VLM for normalized target coordinates.
4. **Gate every input action:** Explicit `srx-sandbox` and user approvals guard Screen Recording/Accessibility actions against screenshot prompt injection.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `11,716` GitHub stars, pushed `2026-01-27`, status `ARCHIVED`, license `Apache-2.0`.
* **Hardware requirement:** Local 7B+ VLM weights consume substantial VRAM or Apple Silicon unified memory, plus per-frame vision-encoder latency.
* **Benchmark note:** Sharbh does not reproduce upstream GUI benchmark claims locally; published UI-TARS paper scores live on [arXiv:2501.12326](https://arxiv.org/abs/2501.12326) rather than inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived upstream repo:** Frozen `bytedance/UI-TARS` receives no new patches; integrators must monitor successor repos for security and model updates.
* **Heavy Electron and VRAM footprint:** Bundling Electron (`UI-TARS-desktop`) and multi-gigabyte VLM weights contradicts Sharbh's native low-RSS pure-Rust desktop posture.
* **High OS privilege blast radius:** Pixel-driven mouse/keyboard control bypasses fine-grained API auth and requires Screen Recording plus Accessibility privileges; prompt injection inside a screenshot can hijack desktop actions.
* **Slower and less deterministic than accessibility trees:** Screenshot inference takes seconds per step and drifts under theme/DPI changes compared to `AccessKit` or Playwright DOM selectors.
* **Coordinate-scaling fragility:** Misconfigured DPI or multi-monitor offsets cause unintended clicks across unrelated windows.

---

## SWOT Analysis

* **Strengths:** `Apache-2.0` open-weight VLM (`11,716` stars), cloud-free local hosting, DOM-free grounding for canvas/legacy apps, and unified cross-OS action syntax.
* **Weaknesses:** Archived since `2026-01-27`, heavy Electron successor (`UI-TARS-desktop`) and 7B+ VRAM load, slow per-frame latency, and DPI coordinate drift.
* **Opportunities:** Gives Sharbh a local visual-QA fallback for opaque canvases after deterministic `AccessKit` and Playwright checks.
* **Threats:** Prompt injection embedded inside screenshots hijacks unrestricted OS input, and archived dependencies miss future security fixes.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Malicious UI overlays imitate trusted dialogs in screenshots. | Require explicit user approval before OS-level click or keystroke actions. |
| Tampering | Prompt injection inside rendered screenshots redirects clicks. | Gate all synthetic input behind `srx-sandbox` and human confirmation. |
| Repudiation | Pixel-driven loops leave weak audit links between actions and diffs. | Log screenshot hashes, coordinates, and approvals in `srx-audit.db`. |
| Information Disclosure | Full-screen captures expose unrelated open windows or secrets. | Scope capture tightly to target app windows on offline local VLM only. |
| Denial of Service | Multi-GB 7B+ VLM weights contend with coding LLMs for GPU VRAM. | Coordinate VRAM via Resource Lease Broker; prefer `AccessKit` first. |
| Elevation of Privilege | macOS Accessibility/Screen Recording grants give broad host control. | Never grant unrestricted OS input to autonomous visual loops. |

---

## Competitive Positioning and TCO

| Capability / Dimension | UI-TARS (`Apache-2.0`, archived) | Proprietary Computer-Use APIs | Sharbh (`AccessKit` + Optional VLM) |
| --- | --- | --- | --- |
| License | `Apache-2.0` (archived `2026-01-27`) | Proprietary SaaS | Core `MIT` (external VLM `Interop`) |
| Grounding method | Pixel-only VLM screenshots | Cloud pixel VLM loops | Semantic tree first, VLM fallback |
| Local footprint | Heavy 7B+ VRAM + Electron harness | Cloud-only | Zero bundled Electron/VLM weights |
| Air-gap / offline mode | Offline via `vLLM`/`llama-server` | No offline mode | Fully offline with local VLM sidecar |
| Reliability / speed | Seconds/step; DPI/theme sensitive | High RTT + API limits | Fast deterministic `AccessKit`/DOM |
| Operating cost / TCO | Local GPU VRAM + successor tracking | High per-image API pricing | Low cost; VLM only on canvas fallback |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Visual QA engineer:** Needs cloud-free regression checks on canvas apps, games, and legacy GUIs lacking accessibility trees.
* **Security team:** Needs Screen Recording and Accessibility actions strictly gated behind human approvals to block screenshot injection.
* **Local-first developer:** Needs fast deterministic `AccessKit`/DOM testing first so GPU VRAM stays free for coding models.
* **Switching friction and migration:** Serving `UI-TARS` over standard OpenAI-compatible HTTP lets teams swap in newer successor VLMs with zero IDE rewrite.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Screenshot prompt hijack | Untrusted text inside image instructs VLM | Malicious click or command injection | Critical | Require explicit user + `srx-sandbox` approval per input action. |
| Off-target click drift | DPI or multi-monitor scaling mismatch | Wrong window or button clicked | High | Validate resolution scaling and scope capture to single target window. |
| Unpatched archived stack | Relying on read-only `bytedance/UI-TARS` | Stale scripts and missing fixes | Medium | Track active successors (`UI-TARS-desktop`, `Midscene.js`) explicitly. |
| VRAM contention crash | 7B+ VLM runs alongside local coding LLM | OOM or severe laptop stalling | High | Broker GPU memory through `srx-kernel` Resource Lease Broker. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Visual QA engineers and AI automation teams who need DOM-free GUI grounding for canvas apps, legacy desktop UIs, or mobile benchmarks. |
| **Positioning & Messaging** | Open-weight (`Apache-2.0`) vision-language models (`UI-TARS`, `UI-TARS-1.5`, `UI-TARS-2`) that map raw screenshots to unified OS and browser actions. |
| **Distribution & Acquisition Channels** | Archived GitHub repo (`bytedance/UI-TARS`, `11,718` stars), Hugging Face weights, [arXiv:2501.12326](https://arxiv.org/abs/2501.12326), and successors `bytedance/UI-TARS-desktop` and `Midscene.js`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-weight research checkpoints deployed on user-funded local GPUs (`vLLM`, `SGLang`, `Ollama`, `llama-server`). |
| **Sales Motion & Adoption Loop** | Research-to-open-source funnel: teams test OpenAI-compatible HTTP VLM endpoints on opaque UIs and move production desktop loops to `UI-TARS-desktop`. |
| **Ecosystem, Partnerships & Moats** | ByteDance research backing, System-2 reasoning plus RL across desktop/mobile/game targets, and cloud-free local VLM deployment parity. |
| **Retention, Expansion & Risks** | Archived status since `2026-01-27` freezes upstream fixes. 7B+ VRAM load, slow pixel latency, DPI drift, and screenshot prompt injection limit production use. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect to external `Apache-2.0` `UI-TARS` (or successor `UI-TARS-desktop` / `Midscene.js`) HTTP endpoints strictly as an `Interop` fallback when `AccessKit` and Playwright DOM fail on opaque canvases.
* **Zero-lock-in land-and-expand path:** Run deterministic `AccessKit` and CDP selectors first inside `srx-verify` and `srx-browser` (`ADR-0001`, `ADR-0011`). Broker VLM VRAM via `srx-kernel` (`specs/kernel.md`) and gate OS input with `srx-sandbox` (`ADR-0007`).
* **Boundary messaging:** Keep multi-GB VLM weights, Electron (`UI-TARS-desktop`), and broad macOS Accessibility grants outside Sharbh's `MIT` archives while active successors stay tracked explicitly.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 open-weight VLM family provides local, cloud-free GUI grounding for visual surfaces lacking DOM or accessibility metadata.
* Active ecosystem continues through `UI-TARS-desktop` and `Midscene.js`.
* Unified action syntax decouples screenshot reasoning from OS-specific input injection.

### How Sharbh Outperforms or Uses It
* **Optional external sidecar (`Interop`):** Connects to externally served UI-TARS VLM endpoints (`vLLM`, `Ollama`, or `llama-server`) strictly as a fallback when `AccessKit` and Playwright MCP cannot inspect a rendered canvas.
* **Resource Lease Broker and sandbox approval:** Registers VRAM/compute leases with Sharbh's Resource Lease Broker and gates every OS-level click or keystroke behind explicit `srx-sandbox` and user approval.
* **Accessibility-first hierarchy:** Prefers fast deterministic semantic trees (`AccessKit`, CDP/DOM) before escalating to slow pixel-level VLM loops.

### Structural Weaknesses Sharbh Refuses to Inherit
* No bundled Electron runtime or multi-gigabyte VLM weights inside Sharbh release archives (Section 17.2).
* No unrestricted desktop Accessibility/input grants given to autonomous visual loops without explicit approval.
* No reliance on an archived repository without flagging active successor paths.

---

## Primary Sources

* [bytedance/UI-TARS archived GitHub repository](https://github.com/bytedance/UI-TARS)
* [bytedance/UI-TARS-desktop active successor repository](https://github.com/bytedance/UI-TARS-desktop)
* [UI-TARS technical report on arXiv](https://arxiv.org/abs/2501.12326)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [UI ADR](../../adr/0001-ui.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Inference ADR](../../adr/0011-inference.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
