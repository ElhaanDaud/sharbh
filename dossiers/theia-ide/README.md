# Theia IDE / Theia AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [eclipse-theia/theia](https://github.com/eclipse-theia/theia)
* **Access & License:** Open-source, **EPL-2.0** (weak copyleft with secondary GPLv2 classpath compatibility; Eclipse Foundation governance)
* **Language / Stack:** TypeScript, HTML/CSS, `Monaco` editor, `Electron` (desktop) or browser-hosted (cloud `Node.js` backend), `Theia AI` harness platform, `Open VSX`, `MCP`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Theia IDE / Theia AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eclipse-theia/theia` | SPDX `EPL-2.0` | release `v1.78.0` | stars `21,850` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.78.0`, pushed `2026-12-18`):** Upstream maintains `21,847` GitHub stars under weak file-level copyleft `EPL-2.0` (Eclipse Foundation governance).
* **Independent VS Code alternative:** Built its own TypeScript/`Monaco` plugin architecture compatible with VS Code extensions via vendor-neutral `Open VSX`.
* **`Theia AI` and `Theia Coder`:** Added an extensible multi-vendor AI registry, default coding assistant, `MCP` hosting, and `AGENTS.md` instruction loading.
* **Dual desktop and cloud parity:** Ships identical workspace layouts as Electron desktop apps and browser-hosted `Node.js` container IDEs with zero default telemetry.
* **Copyleft and runtime boundary:** `EPL-2.0` source terms and Electron/`Monaco`/`Node.js` memory weight restrict integration strictly to open protocol `Interop`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `Theia AI` preferences | Workspace UI | Configures cloud APIs, `Ollama`, `MCP` servers, and approval rules. | Connects to Sharbh strictly over external `MCP` endpoints. |
| `Open VSX` registry | Extensions | Defaults to `https://open-vsx.org` avoiding Microsoft Marketplace limits. | Protocol-compatible reference only; no embedded extension host. |
| `AGENTS.md` rules | Project | Reads standardized repo instruction markdown for AI agents. | Shared cleanly with Sharbh canonical `.agents/` rules. |
| `@theia/cli` / Docker | Packaging | Builds desktop Electron installers or browser cloud containers. | External enterprise portal target; zero JS/Electron inside `srxd`. |
| `LSP` / `DAP` | Editor protocols | Connects language servers and debuggers over standard JSON-RPC. | Shared open protocols supported natively by `srx-editor`. |

---

## Developer Workflow Analysis

1. **Deploy Theia workspace:** An enterprise or developer installs Electron Theia IDE or deploys a browser-hosted Docker container backed by `Node.js`.
2. **Attach extensions and AI:** Teams install extensions from `Open VSX`, configure `BYOK`/`Ollama` endpoints in `Theia AI`, and attach `MCP` servers.
3. **Edit and invoke tools:** Developers write code inside `Monaco`, debug via `LSP`/`DAP`, and run `Theia Coder` with `AGENTS.md` context.
4. **Interoperate cleanly with Sharbh:** Sharbh exposes `MCP` servers without embedding `EPL-2.0` code or `Electron`/`Monaco`, delivering native pure-Rust editing, `srx-sandbox`, and `srx-oracle` locally.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `21,847` GitHub stars, release `v1.78.0`, pushed `2026-12-18`, license `EPL-2.0`.
* **Runtime footprint:** `Electron` + `Chromium` + `Monaco` + `Node.js` backend consumes materially more idle RAM and cold-start time than pure-Rust `ropey`/GPU editors (`srx-editor` + `srx-ui`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or typing-latency benchmark recorded against Theia `v1.78.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`EPL-2.0` weak copyleft:** Requires maintaining license notices and disclosing modified EPL-2.0 source files, precluding direct amalgamation into Sharbh's `Apache-2.0` core.
* **`Electron`/`Monaco`/`Node.js` weight:** High memory usage, GC pauses, and browser-process overhead conflict with native `<16 ms` frame and `<50 MB` idle daemon budgets.
* **Browser-coupled security model:** Webview/Node.js extension hosts lack native Rust `Landlock`/`seccomp`/microVM sandboxing and `Cedar` capability mediation by default.
* **Missing CoW worktrees and holdout verification:** Lacks integrated APFS/`FICLONE` worktree DAGs and isolated blind holdout verification (`srx-oracle`).
* **Extension compatibility edge cases:** A subset of closed Microsoft extensions rely on proprietary VS Code APIs unavailable inside `Open VSX` / Theia.

---

## SWOT Analysis

* **Strengths:** Vendor-neutral Eclipse Foundation governance (`21,847` stars at `v1.78.0`), zero default telemetry, dual desktop/browser parity, `Open VSX`, and modular `Theia AI`.
* **Weaknesses:** `EPL-2.0` weak copyleft blocks direct `MIT` inclusion, heavy Electron/`Monaco`/`Node.js` RAM footprint, weak native OS sandboxing, and minor VS Code API gaps.
* **Opportunities:** Gives Sharbh a clean enterprise browser-IDE partner reachable strictly through `MCP`, `LSP`, `DAP`, and `AGENTS.md` standards.
* **Threats:** Webview/Node.js extension hosts widen local attack surface, and closed Microsoft extensions fail outside proprietary VS Code hosts.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Untrusted `Open VSX` extensions impersonate official tooling. | Keep extension execution external; never embed JS extension hosts in `srxd`. |
| Tampering | Unsandboxed `Node.js` backends let plugins mutate workspace files freely. | Gate external `MCP` requests from Theia through `Cedar` policies. |
| Repudiation | Browser IDE chats may omit durable tamper-evident verification records. | Log every `MCP` tool call and receipt inside `srx-audit.db`. |
| Information Disclosure | Cloud extension or LLM plugins read full open editor buffers. | Keep credentials behind host egress proxies; enforce local-first defaults. |
| Denial of Service | Electron + `Monaco` + `Node.js` GC spikes consume large RAM pools. | Run native pure-Rust `srx-editor` (`ropey`) + `srx-ui` (`<50 MB` `srxd`). |
| Elevation of Privilege | Webview/Node.js extension hosts lack `Landlock`/microVM defaults. | Confine Sharbh tool execution inside `srx-sandbox` and `Cedar` fail-closed. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Theia IDE (`v1.78.0`) | VS Code / Forks | Sharbh Native (`srx-editor` + `srx-ui`) |
| --- | --- | --- | --- |
| License | `EPL-2.0` (weak copyleft) | Mixed `MIT` / proprietary | Core `MIT` (zero `EPL-2.0` code) |
| Runtime stack | Electron + `Monaco` + `Node.js` | Electron + `Monaco` + `Node.js` | Pure-Rust `ropey` + `srx-ui` |
| Idle RSS / footprint | Heavy Chromium + Node (`Unmeasured`) | Heavy Chromium + Node | Target `<50 MB` idle `srxd` RSS |
| Browser cloud IDE | First-class native target | Remote/web variants | `wasm32` web + native desktop/mobile |
| Air-gap / offline mode | Full with `Ollama` + local `Open VSX` | Partial telemetry/marketplace friction | Full offline `Airgap-Local` default |
| Operating cost / TCO | Zero license fee; high RAM/JS ops | Marketplace / seat terms | Low RAM + unified sandbox/oracle |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise platform team:** Needs a vendor-neutral browser cloud IDE under Eclipse governance with custom domain diagramming (`GLSP`).
* **Privacy-conscious developer:** Needs zero default telemetry and `Open VSX` independence from single-vendor marketplaces.
* **Performance-focused engineer:** Needs `<16 ms` typing frames and low idle RAM without Electron GC pauses or Node.js backends.
* **Switching friction and migration:** Exposing Sharbh tools over `MCP` lets existing Theia portals integrate gradually without ripping out cloud deployments.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| `EPL-2.0` license mixing | Copying Theia source into `MIT` core | Disclosure obligations on Sharbh code | Critical | Enforce protocol-only `MCP`/`Open VSX` `Interop`; zero copied files. |
| Missing proprietary API | Extension requires closed VS Code hook | Broken tool workflow inside Theia | Medium | Support open `LSP`/`DAP`/`MCP` contracts natively in Sharbh. |
| High desktop RAM usage | Electron + `Monaco` + `Node.js` stack | Slow laptops under parallel agents | High | Ship native pure-Rust `srx-editor` and `<50 MB` idle `srxd`. |
| Unsandboxed plugin risk | `Node.js` host lacks `Landlock`/microVM | Arbitrary host filesystem access | Critical | Run Sharbh worker tools exclusively inside `srx-sandbox`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets enterprise platform teams and privacy-conscious organizations needing a vendor-neutral desktop or browser cloud IDE with custom tooling (`Arduino IDE 2.0`, `Eclipse GLSP`). |
| **Positioning & Messaging** | Positions as an independent, Eclipse-governed (`EPL-2.0`, `v1.78.0`, `21,850` stars) `Monaco`/TypeScript IDE platform free of single-vendor VS Code forks and telemetry. |
| **Distribution & Acquisition Channels** | Distributes via `eclipse-theia/theia` on `GitHub`, `@theia/cli`, official Docker cloud-IDE images, `theia-ide.org`, and `Open VSX` extensions. |
| **Pricing, Packaging & Monetization** | Ships `$0` OSS under `EPL-2.0`; commercial ecosystem vendors (`EclipseSource` and others) sell custom platform engineering and consulting (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Platform teams package domain-specific `Theia AI` and `GLSP` extensions over `Open VSX`, attach `BYOK`/`Ollama` endpoints, and deploy desktop or browser portals. |
| **Ecosystem, Partnerships & Moats** | Governed by `EclipseSource`, `Ericsson`, `Red Hat`, `STMicroelectronics`, and `Samsung` with native `MCP`, `AGENTS.md`, `LSP`, `DAP`, and `Theia Coder`. |
| **Retention, Expansion & Risks** | Expands via enterprise cloud portals; risks include `EPL-2.0` weak copyleft, heavy `Electron`/`Monaco`/`Node.js` RAM overhead, and missing `Landlock`/microVM extension confinement. |

### Sharbh Counter-GTM Playbook

* **Protocol-only bridge positioning:** Interoperate with existing browser-hosted `Theia` portals strictly across `MCP`, `LSP`, `DAP`, `Open VSX`, and `AGENTS.md` contracts with zero `EPL-2.0` source files in Sharbh's `MIT` workspace.
* **Zero-lock-in migration path:** Expose `srx` tools over `MCP` to `Theia AI` inside existing portals. Let developers adopt pure-Rust `srx-editor` (`ropey`), `srx-ui` (`ADR-0001`, `ADR-0004`), `srx-pty`, and `<50 MB` `srxd` locally.
* **Clear boundary messaging:** Explain that Sharbh keeps `Theia` external to prevent `EPL-2.0` disclosure duties and `Electron`/`Monaco` GC bloat while gating `MCP` calls through `Cedar`, `srx-sandbox` (`ADR-0007`), and `srx-audit.db`.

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
* [UI ADR](../../adr/0001-ui.md)
* [Buffer ADR](../../adr/0004-buffer.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
