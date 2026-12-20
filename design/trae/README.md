# Trae

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Trae (ByteDance)](https://www.trae.ai)
* **Access & License:** **Proprietary** commercial product by ByteDance (`Code - OSS` / Electron fork)
* **Language / Stack:** TypeScript/Electron VS Code fork; closed cloud routing across frontier and ByteDance `Seed` models
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Trae**

---

## Core Concepts & Technical Mechanisms

Trae is ByteDance's commercial AI IDE built on `Code - OSS`, centered on two morphing workspace layouts tailored to different levels of autonomy.

* **Builder Mode:** Decomposes user goals into multi-step plans and scaffolds multi-file changes with structured diff review inside the traditional editor shell.
* **SOLO Mode (`SOLO Coder`):** Morphs the workspace into a responsive multi-agent orchestration layout integrating requirements, multimodal inputs (such as Figma screenshots), code editing, terminal output, and live browser preview with console inspection.
* **MCP Support:** Connects external tool servers via Model Context Protocol.

### Surfaces and Unofficial / Power-User Variations

* **Desktop IDE:** `Trae IDE` delivers a visual editor fork with Builder mode and structured diff review.
* **Autonomous Mode:** `Trae Solo` executes end-to-end tasks across requirements, code edits, terminal output, and browser preview.

---

## Architectural Trade-offs & Limitations

* **Closed-source ByteDance SaaS backend:** Proprietary desktop binaries and opaque cloud routing across frontier and `Seed` models raise regional data-governance, retention, and compliance issues incompatible with local-first `Airgap-Local` workflows.
* **Electron / Chromium footprint:** Heavy desktop RAM usage and slow startup from a hard VS Code fork.
* **No auditable security plane:** Does not expose open OS sandbox profiles, host credential-injecting egress proxies, or formally checked authorization policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Switching cleanly between a code-centric Builder layout and an agent-centric SOLO layout lets developers hide unused panels as autonomy shifts.
* Combining multimodal screenshot inputs, terminal logs, and live browser console inspection inside one view shortens UI iteration loops.

### How Sharbh Outperforms or Uses It
* **Progressive layout morphing inside `srx-ui`:** Sharbh implements Builder/SOLO-style layout morphing natively as progressive presets inside a single GPU-accelerated Rust client (*Code/Diff*, *Terminal/Agents*, *Review/Factory* plus unlockable *Design/Game*, *Data/DB*, *Security/Proof*, *Collab Room*, *CI/Obs/ML* presets) with tear-off windows and a deterministic key router.
* **Local-first multimodal & preview integration:** Screenshot/design-to-code flows route through open MCP adapters (Figma/Penpot/Playwright/CDP) and local/BYOK models in `srx-llm`—keeping images, prompts, and console logs on-machine under the 3-tier OS egress lattice.
* **Full daemon + sandbox guarantees:** Every autonomous layout shift runs atop `srxd`, CoW worktrees, `srx-sandbox` confinement, and `VerificationEnvelope` gates rather than opaque remote model rotation.

### Structural Weaknesses Sharbh Refuses to Inherit
* Closed-source ByteDance cloud routing, opaque model substitution, or external data-governance exposure.
* Electron/Chromium desktop overhead for workspace layout switching.
* Coupling preview/multimodal automation to proprietary SaaS servers instead of open `MCP` and `WASI 0.3` interfaces.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
