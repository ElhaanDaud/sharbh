# Theia IDE / Theia AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [eclipse-theia/theia](https://github.com/eclipse-theia/theia)
* **Access & License:** Open-source, **EPL-2.0** (weak copyleft with secondary GPLv2 classpath compatibility; Eclipse Foundation governance)
* **Language / Stack:** TypeScript, HTML/CSS, `Monaco` editor, `Electron` (desktop) or browser-hosted (cloud `Node.js` backend), `Theia AI` harness platform, `Open VSX`, `MCP`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Theia IDE / Theia AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eclipse-theia/theia` | SPDX `EPL-2.0` | release `v1.78.0` | stars `21,847` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Eclipse Theia (`v1.78.0`) is a vendor-neutral modular IDE platform governed by the Eclipse Foundation—built independently rather than forked from Microsoft's VS Code repository. It runs both as a desktop `Electron` app and as a browser-hosted cloud IDE, paired with the modular `Theia AI` agent framework.

* **Not a VS Code fork:** Implements an independent TypeScript/`Monaco` plugin architecture compatible with the VS Code extension protocol while avoiding single-vendor upstream fork control.
* **`Theia AI` vendor-neutral harness:** Embeds an extensible AI registry inside the platform supporting custom domain-specific agents, interactive UI flows, and explicit data-sharing boundaries.
* **`Theia Coder` default agent:** Ships ready-to-use chat, inline code completions, and context-aware editing inside Theia IDE out of the box.
* **`BYOK` and local LLM routing:** Connects to cloud providers (`OpenAI`, `Anthropic`, `Google`), self-hosted servers, or local `Ollama` endpoints with zero proprietary telemetry.
* **`MCP` and Agent Skills:** Acts as a native `MCP` host for external tool servers and reads project instruction files such as `AGENTS.md`.
* **`Open VSX` extension marketplace:** Sources VS Code-compatible extensions from vendor-neutral `Open VSX` instead of Microsoft's proprietary Marketplace.
* **Dual desktop and browser targets:** Ships identical workspace UIs as downloadable `Electron` apps or containerized cloud IDEs.
* **Custom tool and diagram integration:** Hosts domain-specific products (for example `Arduino IDE 2.0` and `Eclipse GLSP` diagramming tools) via modular extension packages.
* **Multi-vendor governance:** Backed by EclipseSource, Ericsson, Red Hat, STMicroelectronics, and Samsung under neutral Eclipse Foundation rules.
* **`EPL-2.0` licensing boundary:** Allows commercial products built on top, yet weak file-level copyleft blocks direct source incorporation into Sharbh's strictly `MIT` core.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Build/packaging CLI (`@theia/cli`) and headless backend launcher flags. |
| TUI | None | Graphical `Monaco`/browser UI only. |
| Desktop GUI | Full | Cross-platform `Electron` desktop builds (`Theia IDE` on macOS, Linux, Windows). |
| IDE | Full | Full modular IDE supporting `LSP`, `DAP`, `Open VSX`, terminals, and `Theia AI`. |
| Web | Full | First-class browser-hosted cloud IDE served by a `Node.js` backend. |
| Mobile | None | No native mobile app. |
| Tablet | Partial | Browser-hosted deployments are reachable on tablet webviews without native touch IDE polish. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **AI configuration UI:** `Theia AI` settings register OpenAI-compatible/Ollama endpoints, `MCP` servers, prompt templates, and agent-specific approval policies inside workspace preferences.
* **Registry override:** Uses `Open VSX` (`https://open-vsx.org`) by default, avoiding Microsoft Marketplace terms restrictions on non-VS Code hosts.
* **Cloud container packaging:** Official Docker images deploy browser-hosted Theia workspaces behind reverse proxies for enterprise engineering portals.
* **Telemetry posture:** Ships without proprietary vendor telemetry tracking user code by default.

---

## Architecture

```mermaid
flowchart LR
  UI["Browser or Electron Shell (Monaco + TypeScript)"] --> BE["Theia Node.js Backend"]
  BE --> Ext["VS Code-Compatible Extensions (Open VSX)"]
  BE --> AI["Theia AI Registry + Theia Coder"]
  AI --> LLM["Cloud APIs / Local Ollama / OpenAI-Compatible"]
  AI --> MCP["External MCP Tool Servers (e.g., Sharbh)"]
  BE --> LSP["LSP / DAP / Local PTY"]
```

* Separating the `Monaco`/web frontend from the `Node.js` backend enables cloud hosting while carrying heavy JS/Chromium memory costs locally.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `21,847` GitHub stars, release `v1.78.0`, pushed `2026-12-18`, license `EPL-2.0`.
* **Runtime footprint:** `Electron` + `Chromium` + `Monaco` + `Node.js` backend consumes materially more idle RAM and cold-start time than pure-Rust `ropey`/GPU editors (`srx-editor` + `srx-ui`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or typing-latency benchmark recorded against Theia `v1.78.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`EPL-2.0` weak copyleft:** Requires maintaining license notices and disclosing modified EPL-2.0 source files, precluding direct amalgamation into Sharbh's `MIT` core.
* **`Electron`/`Monaco`/`Node.js` weight:** High memory usage, GC pauses, and browser-process overhead conflict with native `<16 ms` frame and `<50 MB` idle daemon budgets.
* **Browser-coupled security model:** Webview/Node.js extension hosts lack native Rust `Landlock`/`seccomp`/microVM sandboxing and `Cedar` capability mediation by default.
* **Missing CoW worktrees and holdout verification:** Lacks integrated APFS/`FICLONE` worktree DAGs and isolated blind holdout verification (`srx-oracle`).
* **Extension compatibility edge cases:** A subset of closed Microsoft extensions rely on proprietary VS Code APIs unavailable inside `Open VSX` / Theia.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Neutral Eclipse Foundation governance eliminates single-company VS Code fork control.
* Polished dual desktop/browser IDE platform with zero proprietary telemetry, `Open VSX`, `BYOK`/`Ollama` routing, and native `MCP` hosting.
* Mature `Theia AI` framework lets teams embed custom domain agents cleanly.

### How Sharbh Outperforms or Uses It
* **Strict protocol-only `Interop`:** Because `EPL-2.0` and `Electron`/`Node.js` preclude embedding, Sharbh interoperates with existing browser-hosted Theia environments strictly across open `MCP` or `Open VSX` protocol boundaries.
* **Pure-Rust native core:** Delivers local editing (`srx-editor` + `srx-ui`), crash-isolated PTY persistence (`srx-pty`), and `srx-agent` natively in `MIT` Rust at a fraction of `Electron`/`Monaco` memory overhead.
* **Integrated security and verification:** Adds OS-level `srx-sandbox`, `Cedar` policy gates, and blind `srx-oracle` holdouts missing from standard web IDEs.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `EPL-2.0` copyleft code inside Sharbh's permissive `MIT` Cargo workspace.
* No `Monaco`/`Electron`/`Node.js` runtime overhead for local desktop development.
* No browser-coupled UI assumptions limiting OS sandboxing or sub-16 ms frame guarantees.

---

## Primary Sources

* [eclipse-theia/theia GitHub repository](https://github.com/eclipse-theia/theia)
* [Theia IDE and Theia AI official site](https://theia-ide.org/)
* [eclipse-theia/theia releases (v1.78.0)](https://github.com/eclipse-theia/theia/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
