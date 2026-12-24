# Canvas and Spatial IDEs

* **Category:** Section 3. AI-Native Code Editors and Spatial IDEs
* **Cluster Scope:** 5 spatial canvas IDEs, GPU-rendered agent editors, and VS Code panel frameworks
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, TypeScript, Tauri 2.0, GPU canvas renderers, and VS Code extension hosts
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [0-ai-ug/cate](https://github.com/0-ai-ug/cate) | [collabs-inc/collab-public](https://github.com/collabs-inc/collab-public) | [kyle-ssg/kyde](https://github.com/kyle-ssg/kyde) | [peterfei/ifai](https://github.com/peterfei/ifai)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `0-AI-UG/cate` | SPDX `MIT` | release `v2.1.3` | stars `2,289` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | `facadecode` exposes agent-to-agent control over SSH-linked terminals. |
| **TUI** | None | Spatial canvases and VS Code panels require graphical surfaces. |
| **Desktop GUI** | Strong | Four entries target desktop GUI via native GPU renderers or Tauri shells. |
| **IDE** | Strong | All five entries embed or extend code editors alongside agent panes. |
| **Web** | None | No entry provides a standalone browser client or `wasm32` build. |
| **Mobile** | None | No entry ships an iOS or Android companion layout. |
| **Tablet** | None | No entry adapts infinite-canvas controls for tablet touch screens. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Spatial canvas navigation:** Pan/zoom canvases group live editors, PTY panes, and agent logs on one infinite 2D plane instead of fixed sidebar tabs.
* **Tauri 2.0 hybrid shells:** Several entries wrap webview canvases around Rust system backends to shrink binary size relative to Electron.
* **Embedded panel hosts:** VS Code panel wrappers expose spatial views inside existing IDE tabs without standalone OS windowing.
* **License audit caution:** Entries carrying `NOASSERTION` or missing SPDX metadata are studied strictly for observable spatial UX concepts.

---

## Core Concepts and Technical Mechanisms

This cluster groups five IDE-class tools that arrange editors, terminals, and agents on spatial canvases or panel hosts. Their layout patterns guide the clean-room `srx-ui` spatial mode and `srx-editor` integration.

* **Infinite 2D viewport:** Pan-and-zoom planes place `editor`, `PTY`, diff, and browser tiles side by side instead of fixed tabs (`Cate`, `collaborator`).
* **Native GPU tile host:** `kyde` links per-worktree agent status to a Rust GPU editor and Git client without a browser runtime.
* **Tauri hybrid IPC:** `IfAI` connects a webview canvas to a Rust backend through `Tauri 2.0` IPC handlers and allowlists.
* **Embedded VS Code panel:** `Facade Code` renders agent terminals inside existing IDE panels rather than standalone OS windows.
* **Cross-host SSH bridge:** `Facade Code` forwards peer messages between local IDE panes and remote `SSH` build terminals.
* **Clean-room spatial boundary:** Repos with `NOASSERTION` or unstated SPDX terms inform observable UX only, never Sharbh `MIT` source code.

```mermaid
flowchart LR
    Plane["Infinite 2D Spatial Canvas"] --> Ed["Live Code Editor Panes"]
    Plane --> Term["Agent Terminal / PTY Nodes"]
    Plane --> Diff["Inline Diff & Review Cards"]
    Ed --> Shell["Tauri 2.0 / GPU / VS Code Host"]
    Term --> Shell
    Diff --> Shell
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cate** | `0-ai-ug/cate` | `MIT` (stated) | Canvas IDE | Places editor, terminal, and browser panels on an infinite zoomable canvas. | `awesome-agent-orchestrators.md`, `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **collaborator** | `collabs-inc/collab-public` | Unstated | Canvas IDE | Replaces browser-style tabs with pan-and-zoom tiles for terminals and files. | `awesome-agent-orchestrators.md` |
| **kyde** | `kyle-ssg/kyde` | `Apache-2.0` | Rust / GPU | Pairs per-worktree agent status with a native GPU editor and Git client. | `topic-git-worktree-agent.json` |
| **IfAI** | `peterfei/ifai` | `NOASSERTION` | TypeScript / Tauri 2.0 | Combines a code editor with a multi-agent orchestrator in a Tauri desktop app. | `topic-agent-orchestrator.json` |
| **Facade Code** | `y5ez3g/facadecode` | `MIT` | Rust / VS Code | Adds an agent terminal panel to VS Code with cross-host SSH messaging. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Spatial canvas wave (`Cate`, `collaborator`)** | Replaced browser-style tabs with pan-and-zoom 2D tiles for editors, terminals, and previews. | Showed side-by-side spatial grouping speeds multi-pane monitoring. |
| **Native GPU / Tauri shift (`kyde`, `IfAI`)** | Paired Rust backends with GPU renderers or Tauri 2.0 shells instead of Electron. | Trimmed binary and rendering overhead while keeping hybrid IPC risks. |
| **Cross-host SSH panel (`Facade Code`)** | Added agent terminal panels inside VS Code with SSH peer messaging. | Bridged local editor context to remote build hosts under `MIT`. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Mode | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| Infinite canvas zoom / pan | Desktop / IDE | Controls spatial tile layout and viewport navigation across open panes. |
| Tauri 2.0 IPC allowlist | Hybrid shell | Restricts webview JS calls to approved native FS and shell hooks (`IfAI`). |
| Cross-host SSH config | VS Code extension | Links `Facade Code` agent panels to remote build machines. |
| **Unified config schema** | Cluster-wide | Each repo uses distinct settings; no shared schema exists. |

---

## Developer Workflow Analysis

1. **Open spatial workspace:** Developer arranges editor, terminal, diff, and preview tiles on a 2D canvas or VS Code panel.
2. **Spawn parallel panes:** Operator opens multiple agent terminals beside live source buffers.
3. **Navigate by pan/zoom or panel:** User pans across tiles to watch logs, diffs, and browser previews side by side.
4. **Bridge remote hosts:** `Facade Code` forwards messages across SSH-linked terminals when builds run remotely.
5. **Handle missing guardrails:** Team manages sandboxing, worktree isolation, and verification manually outside the canvas UI.

---

## Empirical Metrics and Benchmarks

* **Frame-rate scaling:** Pan/zoom rendering over dozens of live PTYs and diff panes stresses webview DOM layouts compared to native GPU rendering (`Unmeasured` against `srx-ui` `<16 ms` frame budget).
* **Memory footprint:** Tauri webviews still spin OS browser engines per window; exact idle RSS versus pure-Rust `srx-ui` remains `Unmeasured`.
* **Keyboard ergonomics:** Spatial layouts often sacrifice fast modal keyboard navigation for pointer-driven canvas panning.

---

## Security Posture, CVEs, and User Pain Points

* **Webview IPC attack surface:** Hybrid JS/Rust shells require strict capability scoping to block untrusted content inside preview panes from calling native FS/shell commands.
* **Unverified SPDX metadata:** `NOASSERTION` or omitted licenses forbid copying source code, templates, or UI assets into Sharbh's `Apache-2.0` core.
* **No sandboxed worktree isolation:** Spatial arrangement groups multiple agents visually without guaranteeing OS-level `Landlock`/Seatbelt confinement or `Cedar` authorization.
* **Lost SSH/TUI continuity:** Canvas-only layouts drop remote terminal parity for headless developers.

---

## Architectural Trade-offs and Limitations

* **Canvas clutter without hierarchy:** Infinite pan-and-zoom boards lose clarity past eight open tiles unless structured workspaces group them.
* **Electron and WebView memory cost:** Tauri and VS Code hosts duplicate DOM runtimes and increase idle RSS relative to native Rust.
* **No persistent daemon boundary:** Window exit or editor reload often drops attached agent terminals unless detached manually.
* **Weak cross-surface reach:** Spatial layouts fail on phones, tablets, SSH TUIs, and wallboard TVs without semantic list views.
* **Absent verification and policy layers:** None of these IDEs integrate `Cedar` sandbox rules, blind holdout checks, or cryptographic merge receipts.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Side-by-side spatial grouping (`Cate`, `collaborator`); low-latency native GPU rendering (`kyde`); cross-host SSH messaging (`Facade Code`). |
| **Weaknesses** | Canvas clutter past eight tiles; Tauri/VS Code webview memory overhead; missing SSH TUI, mobile, tablet, and TV parity; `NOASSERTION`/unstated licenses; no daemon persistence or `Cedar` sandbox. |
| **Opportunities** | Pairing keyboard-first tiling with an optional zoomable canvas keeps power users fast while preserving spatial overview. |
| **Threats** | Single-daemon pure-Rust ADEs (`srx-ui` + `srx-editor` + `srx-pty`) supersede fragmented canvas tools on RSS, accessibility, and 6-surface parity. |

### Strategic Takeaways

* Ship keyboard-first tiling as default and infinite canvas strictly as an optional view backed by `srx-pty` and `srx-editor`.
* Keep `NOASSERTION`/unstated repos strictly clean-room concept studies with zero copied code or UI assets.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Canvas cluster (`5` repos)** | `MIT`, `Apache-2.0`, `NOASSERTION`, unstated | Tauri/VS Code webviews (`Unmeasured` RSS); offline local UI | Zero license fee; fragmented tools & missing license clarity |
| **Full Electron IDEs** | Mixed OSS/proprietary | High Chromium idle RAM per window | Ecosystem lock-in & high memory cost |
| **Sharbh (`srx-ui` + `srx-editor`)** | Pure-Rust **`MIT`** native stack | `<50 MB` `srxd` + `ropey` + optional canvas; full `Airgap-Local` | Zero license cost; unified 6-surface projection |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Visual multi-agent operator** | Watch editor diffs, terminals, and previews side by side on one plane. | Low switching cost: toggle optional canvas view inside `srx-ui`. |
| **Keyboard-first systems dev** | Jump cleanly across panes and remote SSH hosts without losing speed. | Strong pull off pointer-heavy canvases toward `srx-ui` tiling + SSH `Ratatui`. |
| **Security / OSS maintainer** | Audit every workspace binary free of `NOASSERTION` or webview IPC flaws. | High friction auditing Tauri/JS bridges; satisfied by pure-Rust `MIT` `srx-ui`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Canvas IDEs | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Webview preview panes can spoof host UI dialogs via weak IPC. | Enforce strict native `gpui` rendering with zero webview shell. |
| **Tampering** | Untrusted preview content invokes Tauri IPC FS/shell commands. | Isolate untrusted previews outside privileged `srxd` sockets. |
| **Repudiation** | Canvas actions lack linked `ChangeId` commit receipts. | Bind every tile edit to `ChangeId` and `HolisticCheckpoint`. |
| **Information Disclosure** | Shared panes expose sibling repo state without OS isolation. | Confine each tile's worktree inside `srx-sandbox` + `Cedar`. |
| **Denial of Service** | Rendering dozens of live PTYs in DOM stalls webview frames. | Render natively on GPU (`<16 ms` target) over `srx-pty`. |
| **Elevation of Privilege** | Unsandboxed shell commands inside panel hosts gain host rights. | Route shell execution behind `Cedar` + `Landlock`/`seccomp`/Seatbelt. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **GUI close kills running agent PTYs** | High | High | Session loss | Persist PTYs inside decoupled `srx-pty` / `srxd` daemon. |
| **Canvas becomes unusable past 8 tiles** | Medium | High | UX overload | Default to structured tiling + workspace grouping in `srx-ui`. |
| **`NOASSERTION` code enters `MIT` core** | Critical | Low | `cargo-deny` / audit | Study observable UX clean-room only; copy zero code. |
| **Webview IPC exposes host shell** | Critical | Medium | IPC audit | Eliminate webview IPC from core `srx-ui` desktop shell. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-agent visual developers, solo builders, and VS Code power users coordinating parallel terminals, code diffs, and previews across `5` clustered projects. |
| **Positioning & Messaging** | Cluster projects (`Cate`, `collaborator`, `kyde`, `IfAI`, `Facade Code`) pitch 2D zoomable planes or Tauri/GPU shells to replace cramped browser-style IDE tabs. |
| **Distribution & Acquisition Channels** | Open-source GitHub launches (`0-ai-ug/cate` at `v2.1.3` and `2,289` stars), awesome-agent lists, Tauri installers, and the VS Code marketplace (`Facade Code`). |
| **Pricing, Packaging & Monetization** | Distributed free across `MIT` (`Cate`, `Facade Code`), `Apache-2.0` (`kyde`), `NOASSERTION` (`IfAI`), and unstated (`collaborator`) repos. Commercial plans remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers install a desktop canvas or VS Code panel, spawn parallel agent PTYs beside files, and navigate visually by pan/zoom or SSH panel links. |
| **Ecosystem, Partnerships & Moats** | `Tauri 2.0`, VS Code extension hosts, and native GPU canvas renderers (`kyde`) lower entry friction for visual multi-agent orchestration. |
| **Retention, Expansion & Risks** | Tile clutter past `8` panes, window-bound PTY loss, weak keyboard/`AccessKit` flow, `NOASSERTION` licenses, and missing SSH TUI or mobile parity limit growth. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Capture visual multi-agent developers when infinite canvases clutter past `8` tiles, GUI closes kill PTYs, or teams need SSH TUI and `NOASSERTION`-free audits.
* **Migration and proof-of-value motion:** Move teams to `MIT` `srx-ui` (`FF-UI-001`, `ADR-0001`, `ADR-0002`), pairing keyboard-first tiling with an optional zoomable canvas. Back panes with `<50 MB` `srxd`, `srx-pty`, `ropey` (`ADR-0004`), and `ChangeId` CoW worktrees (`ADR-0003`, `ADR-0007`).
* **Counter-messaging:** Keep spatial canvas visibility without sacrificing `AccessKit` keyboard speed, six-surface parity (`Ratatui` SSH TUI, Mobile, Tablet, TV), crash-isolated PTYs, or pure-Rust `gpui` safety free of WebView IPC risks.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Spatial grouping (`Cate`, `collaborator`) lets operators see editor diffs, terminals, and live previews side by side.
* Native GPU rendering (`kyde`) keeps frame times low while many agents update output streams at once.
* Cross-host SSH agent messaging (`Facade Code`) connects local editor context to remote build machines.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Dual tiling and canvas view:** `srx-ui` pairs keyboard-first tiling with an optional zoomable canvas backed by the same `srx-pty` daemon (`ADR-0001`, `ADR-0002`, `FF-UI-001`).
* **Single `MIT` Rust editor core:** Embeds `ropey` buffers, `tree-sitter` syntax trees, and LSP clients with zero Electron or WebView overhead (`ADR-0004`).
* **Graceful degradation across surfaces:** Projects the same workspace graph onto SSH TUI, mobile inbox, tablet split, and TV status board (`ADR-0005`, `ADR-0006`).
* **Built-in worktree and review flow:** Links every editor tile to an isolated CoW worktree, `ChangeId` diff stack, and `srx-oracle` gate (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Infinite-canvas-only navigation that breaks keyboard productivity and accessibility (`AccessKit`).
* Editor-coupled agent processes that die when a GUI window closes or reloads.
* VS Code fork lock-in or unstated licenses that block clean-room maintenance.
* Heavy web-engine memory footprints across parallel agent workspaces.

---

## Primary Sources

* [0-ai-ug/cate](https://github.com/0-ai-ug/cate)
* [collabs-inc/collab-public](https://github.com/collabs-inc/collab-public)
* [kyle-ssg/kyde](https://github.com/kyle-ssg/kyde)
* [peterfei/ifai](https://github.com/peterfei/ifai)
* [y5ez3g/facadecode](https://github.com/y5ez3g/facadecode)

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [Helix Dossier](../helix/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [UI ADR](../../adr/0001-ui.md)
* [Buffer ADR](../../adr/0004-buffer.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
