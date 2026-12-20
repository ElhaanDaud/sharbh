# Theia IDE / Theia AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [eclipse-theia/theia](https://github.com/eclipse-theia/theia)
* **Access & License:** Open-source, **EPL-2.0** (weak copyleft with secondary GPLv2 classpath-exception compatibility; Eclipse Foundation governance)
* **Language / Stack:** TypeScript, HTML/CSS, Monaco editor, Electron (desktop) or browser-hosted (cloud); **not** a fork of VS Code
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Theia IDE / Theia AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eclipse-theia/theia` | SPDX `EPL-2.0` | release `v1.78.0` | stars `21,847` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Eclipse Theia is a vendor-neutral modular IDE platform supporting both desktop Electron and browser-hosted deployments without forking Microsoft's VS Code repository.

* **Modular AI Layer (`Theia AI`):** Provides a vendor-neutral AI agent registry, BYOK/local LLM routing (Ollama and OpenAI-compatible servers), `AGENTS.md` support, modular skills/flows (`Theia Coder`), and bridges to external agents (Claude Code, Copilot).
* **Open VSX & MCP Support:** Runs VS Code-compatible extensions sourced from Open VSX and acts as a native MCP host for external tool servers.

---

## Architectural Trade-offs & Limitations

* **`EPL-2.0` licensing boundary:** Weak copyleft requires care when modifying source files and prevents direct crate amalgamation into Sharbh's strictly `MIT` core.
* **Web/Electron footprint:** Relies on Monaco, Chromium/Electron, and Node.js backend services with higher idle RAM than native Rust editors.
* **No native Rust ADE kernel:** Lacks single-process `ropey`/GPU editing, OS `Landlock`/microVM sandboxing, `Cedar` policy graphs, and isolated `srx-oracle` holdouts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Vendor-neutral Eclipse Foundation governance avoids single-company VS Code fork risk.
* Clean browser-hosted or desktop deployment with Open VSX, BYOK/Ollama routing, and native MCP hosting.

### How Sharbh Outperforms or Uses It
* **Strict protocol-only `Interop`:** Because `EPL-2.0` and TypeScript/Electron preclude embedding, Sharbh interacts with Theia deployments exclusively across open `MCP` or Open VSX protocol boundaries when teams already operate browser-hosted Theia environments.
* **First-party native Rust core:** Sharbh delivers local editing (`srx-editor` + `srx-ui`), PTY persistence (`srx-pty`), and `srx-agent` natively in `MIT` Rust at a fraction of Electron/Monaco memory usage.

### Structural Weaknesses Sharbh Refuses to Inherit
* `EPL-2.0` source-file copyleft inside Sharbh's permissive Rust workspace.
* Monaco/Electron/Node.js runtime overhead for local desktop development.
* Browser-coupled UI assumptions that complicate native OS sandboxing and sub-16 ms frame guarantees.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
