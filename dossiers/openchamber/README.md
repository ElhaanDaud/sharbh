# OpenChamber

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [openchamber/openchamber](https://github.com/openchamber/openchamber)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Electron**, **React**, **Node.js**, **Capacitor** mobile wrapper, **VS Code** extension, over **OpenCode** SDK (HTTP/WS)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`openchamber`** (`openchamber/openchamber`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openchamber/openchamber` | SPDX `MIT` | release `v2.11.1` | stars `13,924` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages local server startup and configuration; delegates agent execution to `OpenCode`. |
| **TUI** | None | No native terminal UI; relies on `OpenCode` for terminal workflows. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app with built-in Browser Panel and visual page annotations. |
| **IDE** | Extension (VS Code) | Official VS Code and Open VSX extension with sidebar chat, selections, and diffs. |
| **Web** | Full | Browser/PWA client connects to the local OpenChamber server over HTTP and WebSocket. |
| **Mobile** | Companion (Capacitor) | Wraps the React web interface via Capacitor for remote access. |
| **Tablet** | Partial | Responsive web and Capacitor views adapt without bespoke multi-pane tablet layouts. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **UI password + passkeys:** `OPENCHAMBER_UI_PASSWORD` gates remote access initially; Face ID, Touch ID, and hardware passkeys authenticate follow-up sessions.
* **Multi-Run and Fusion:** Dispatches one prompt to up to `5` models in isolated sessions/worktrees, then fuses the best edits into one branch.
* **Session Goals:** Checks completion criteria after each turn until done, blocked, or token budget hits.
* **Desktop Browser Panel:** Clicks elements, selects regions, or sketches overlays to feed visual context back to `OpenCode`.

---

## Core Concepts & Technical Mechanisms

OpenChamber (`openchamber/openchamber`, `13,881` stars) is an `MIT` multi-client graphical workspace built atop the `OpenCode` SDK (HTTP/WebSocket). It ships Session Goals, 5-model Multi-Run/Fusion, Guided Diffs walkthroughs, passkey login, and desktop visual browser annotations.

* **`OpenCode` SDK client layer:** Acts as a graphical control plane over one or more `OpenCode` backend servers via HTTP and WebSocket.
* **Session Goals:** Evaluates user-defined finish criteria after each turn until completion, block, or token ceiling.
* **Multi-Run and Fusion:** Sends one prompt to up to `5` models in isolated Git worktrees and merges the winning edits.
* **Guided Diffs (Changes Walkthrough):** Orders large diffs logically in reading sequence and explains how edits connect.
* **Browser visual annotations:** Desktop Browser Panel lets users click elements, select regions, or sketch overlays for frontend agents.
* **Password + passkey auth:** Combines `OPENCHAMBER_UI_PASSWORD` bootstrap with WebAuthn passkeys (Face ID, Touch ID, hardware keys).
* **Broad client reach:** Delivers Electron desktop, browser/PWA, Capacitor mobile, and VS Code/Open VSX extension from one React UI.
* **Heavy JS/Chromium stack:** Electron, React, Node.js, and Capacitor drive high idle RAM and constant Chromium patching.
* **Single-engine lock-in:** Core workflows rely strictly on the `OpenCode` SDK instead of an engine-agnostic pure-Rust daemon.
* **No sandbox or blind proof core:** Lacks OS disposable worker isolation, default-deny `Cedar` policies, and blind `srx-oracle` verification.

```mermaid
flowchart LR
    OC["OpenCode Server(s) (HTTP / WebSocket)"] --> Srv["OpenChamber Server (Node.js / Passkeys)"]
    Srv --> Desk["Electron Desktop (Browser Panel + Annotations)"]
    Srv --> Web["Web / PWA + Capacitor Mobile"]
    Srv --> VSC["VS Code / Open VSX Extension"]
    Sharbh["Sharbh srxd (Engine-Agnostic + 6 Surfaces + Cedar + srx-oracle)"] -.supersedes.-> Srv
```

---

## Release Notes and Feature Evolution

* **`v2.11.0` (verified `2026-12-20`, `13,881` stars):** Active `MIT` release pushed `2026-12-20` featuring Session Goals, Multi-Run/Fusion, Guided Diffs, and passkey login.
* **Rapid UX innovation:** High star velocity reflects strong resonance around diff walkthroughs and visual frontend annotations.
* **Extension reach:** Ships simultaneously on VS Code Marketplace and Open VSX.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OPENCHAMBER_UI_PASSWORD` | Auth | Initial HTTP remote access password | Zero-password `iroh` + passkey pairing |
| WebAuthn passkeys | Auth | Face ID / Touch ID / hardware keys | Native passkey device identity (`srx-net`) |
| Session Goals | Orchestration | Finish check per turn + token limit | Typed `srx-kernel` DAG goal budgets |
| Multi-Run / Fusion | Parallel | Up to `5` models in worktrees -> merge | CoW fan-out + `srx-oracle` Refinery |
| Guided Diffs | Review | Ordered walkthrough tour of large diffs | `ChangeId` stacked-diff tours on 6 surfaces |
| Browser annotations | Frontend | Desktop Electron click/sketch overlay | Shared IR annotations across surfaces |

---

## Developer Workflow Analysis

1. **Connect backend:** Developer starts `OpenCode`, launches OpenChamber, and protects remote access with `OPENCHAMBER_UI_PASSWORD` plus passkeys.
2. **Run and compare:** Developer sets a Session Goal or triggers Multi-Run across up to `5` models inside isolated Git worktrees.
3. **Review and refine:** Developer walks through Guided Diffs, drops click/sketch notes in the desktop Browser Panel, and uses Fusion to land the best branch.
4. **Sharbh upgrade:** `<15 MB` `srxd` runs any `ACP v2` or local model with zero `OpenCode` lock-in, renders Guided Diffs and visual annotations across all six surfaces, and enforces `Cedar` + blind `srx-oracle` checks before Fusion merges (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `13,881` GitHub stars on `openchamber/openchamber`, release `v2.11.0`, pushed `2026-12-20`, SPDX `MIT`.
* **Multi-Run fan-out:** Up to `5` parallel model runs per prompt supported.
* **Idle RAM footprint:** Combined Electron, React, Node.js, and `OpenCode` memory usage remains `Unmeasured`.
* **Fusion merge pass rate:** Empirical verification accuracy of fused edits remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Passkey adoption strength:** Moving follow-up sessions onto Face ID/Touch ID/hardware passkeys beats static plaintext passwords.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `openchamber/openchamber` `v2.11.0` as of `2026-12-20`.
* **Password-gated HTTP bootstrap (pain point):** Starting remote security from `OPENCHAMBER_UI_PASSWORD` risks weak defaults compared with E2E P2P device pairing.
* **Desktop-locked annotations (pain point):** Visual element overlays exist only inside Electron, missing VS Code and Web clients.
* **Heavy JS/Capacitor stack (pain point):** Bundling Electron + Chromium + Node.js + Capacitor raises RSS and update overhead.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`13,881` stars, `v2.11.0`, `MIT`); Session Goals, 5-model Multi-Run/Fusion, and Guided Diffs walkthroughs; visual Browser Panel annotations; passkey login; Desktop/Web/VS Code/Mobile reach. |
| **Weaknesses** | Heavy Electron + Node.js + Capacitor footprint; locked strictly to `OpenCode` SDK; visual annotations trapped in Electron; password-bootstrapped HTTP; no TUI, TV, `Cedar` policies, or `srx-oracle` proofs. |
| **Opportunities** | Implementing Guided Diffs, Session Goals, and multi-model Fusion cleanly inside pure-Rust `srx-kernel` backed by blind `srx-oracle` ranking and zero-password `iroh` P2P. |
| **Threats** | `OpenCode` SDK breaking changes destabilizing wrapper UIs; pure-Rust ADEs delivering lower-RSS multi-model orchestration natively. |

### Strategic Takeaways

* **SO:** Ship Guided Diffs walkthrough tours, Session Goals, and Multi-Run/Fusion natively on top of `srx-vcs` `ChangeId` stacks and `srx-kernel`.
* **WO:** Represent visual element annotations in shared IR so Desktop, Web (`wasm32`), Tablet, and Mobile inspect them equally.
* **ST:** Pair Fusion branch selection with blind `srx-oracle` grading and `Cedar` policies rather than heuristic picking.
* **WT:** Never tie a multi-surface control plane exclusively to one external agent SDK or bootstrap auth from a shared password env var.

---

## Competitive Positioning and TCO

| Dimension | `OpenChamber` (`v2.11.0`) | `Paseo` (`v0.22.1`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `Apache-2.0` (`NOASSERTION`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Electron + Node + Capacitor | Electron + Node + Expo | `<15 MB` `srxd` + native UI | Low native RSS |
| **Offline / Air-Gap** | Local `OpenCode` + models | Local daemon + voice | Full `AirgapLocal` default | Zero cloud lock-in |
| **Agent Backend** | `OpenCode` SDK only | Harness-agnostic (`30+`) | Native + `mistral.rs` + `ACP v2` | Engine-agnostic |
| **Surfaces** | Desktop, Web, VS Code, Mobile | CLI, Desktop, Web, Mobile | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Engineer** | Annotate rendered pages directly for agent edits. | Annotations trapped inside Electron only. | Low; standard DOM/CSS output. | Shared-IR overlays across surfaces. |
| **Tech Lead** | Compare 5 model solutions and walk large diffs fast. | Fusion lacks blind verification proofs. | Low; standard Git worktrees. | Multi-Run + blind `srx-oracle`. |
| **Remote Operator** | Monitor goals securely from a phone/PWA. | `OPENCHAMBER_UI_PASSWORD` HTTP risk. | Zero; passkey-native pairing. | Direct `iroh` QUIC + passkeys. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Weak `OPENCHAMBER_UI_PASSWORD` guessed remotely. | WebAuthn passkeys post-bootstrap. | Zero-password `iroh` peer-key QR pairing. |
| **Tampering** | Fusion merge introduces subtle regression. | Worktree isolation + Guided Diffs. | Blind `srx-oracle` check prior to merge. |
| **Repudiation** | Disputed multi-model edit selection. | Session history logs. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Electron Browser Panel leaks cookies to agent. | Separate panel context. | Strict origin sandbox + `Cedar` rules. |
| **Denial of Service** | 5-model Multi-Run exhausts API quota fast. | Goal token limit check. | Hard `srx-llm` 5-breaker budget caps. |
| **Elevation of Privilege** | Wrapped `OpenCode` runs unsandboxed shell cmds. | Upstream CLI controls only. | `srx-sandbox` + `Cedar` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`OpenCode` SDK breaks API contract** | High | Medium | Control plane disconnects | Schema error | Engine-agnostic `srxd` + `ACP v2` core. |
| **Multi-Run 5x fan-out burns budget** | Medium | High | Unexpected token spend | Budget hit | Pre-flight `srx-llm` cost cap + pause. |
| **Fusion picks plausible but buggy edit** | High | Medium | Broken branch merged | Test failure | Blind `srx-oracle` ranking gate. |
| **Electron/Chromium memory bloat** | Low | High | Laptop swap pressure | RSS monitor | Pure-Rust `srx-ui` + `wasm32` web. |
| **Web user misses Electron annotation** | Low | Medium | Inconsistent UX across clients | Surface gap | Shared IR annotation schema. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, tech leads, and remote operators already running `OpenCode` who want visual diff tours and browser annotations. |
| **Positioning & Messaging** | Multi-client `MIT` graphical control plane adding Session Goals, 5-model Multi-Run/Fusion, Guided Diffs, and passkey security atop `OpenCode`. |
| **Distribution & Acquisition Channels** | Open-source GitHub (`13,924` stars at `v2.11.1`), `openchamber.dev`, VS Code Marketplace, Open VSX, and Capacitor mobile builds. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source distribution with zero listed commercial tiers; vendor monetization or ARR remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve local install attaches to running `OpenCode` HTTP/WebSocket backends and expands across desktop, browser PWA, IDE, and mobile. |
| **Ecosystem, Partnerships & Moats** | Tight integration with the `OpenCode` SDK, WebAuthn passkeys, and desktop Browser Panel visual element overlays creates UX loyalty. |
| **Retention, Expansion & Risks** | High Electron, Node.js, and Capacitor RSS (`Unmeasured`), `OpenCode` SDK breaking changes, and desktop-locked annotations risk user churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target teams hitting `OpenCode` SDK lock-in, Electron memory bloat, or missing browser annotations on Web and IDE surfaces.
* **Migration and proof-of-value:** Replace `OPENCHAMBER_UI_PASSWORD` HTTP shells with `<15 MB` `srxd`, `srx-ui` shared-IR annotations, `srx-vcs` `ChangeId` Guided Diffs, and `srx-oracle` Fusion gates (`ADR-0001`, `ADR-0006`).
* **Counter-messaging:** Keep multi-model Fusion, Session Goals, and visual frontend feedback across all six surfaces inside one engine-agnostic `MIT` Rust daemon with `Cedar` policies.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenChamber Effective Today

* Ships thoughtful supervision UX: Session Goals, 5-model Multi-Run/Fusion, and Guided Diffs walkthroughs (`13,881` stars, `v2.11.0`).
* Pairs a desktop Browser Panel with click-and-sketch visual annotations for frontend edits.
* Covers Electron, Web/PWA, Capacitor mobile, and VS Code/Open VSX with WebAuthn passkeys.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Low-RSS pure-Rust stack:** `srxd` (`<15 MB` base RSS) and `srx-ui` replace Electron, Node.js, and Capacitor with native binaries and `wasm32` web (`ADR-0001`).
* **Engine-agnostic Task DAG (`srx-kernel`):** Drives multi-model fan-out, Fusion merge gates, and goal budgets across any `ACP v2` or local `mistral.rs` model.
* **Six-surface diffs and zero-password P2P:** Renders `ChangeId` Guided Diffs and shared-IR visual annotations across all six surfaces over `iroh` QUIC + passkeys with `Cedar` policies (`ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* High memory footprint from bundled Electron, Chromium, Node.js, and Capacitor wrappers.
* Product state and orchestration bound strictly to the `OpenCode` SDK.
* Key visual annotation workflows locked inside one desktop wrapper instead of shared IR.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenChamber.

---

## Primary Sources

* [openchamber/openchamber GitHub repository](https://github.com/openchamber/openchamber)
* [OpenChamber Releases (`v2.11.0`)](https://github.com/openchamber/openchamber/releases)
* [OpenChamber Website](https://openchamber.dev/)

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
