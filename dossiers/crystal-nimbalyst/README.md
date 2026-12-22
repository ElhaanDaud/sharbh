# Crystal (`stravu/crystal`, deprecated)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [stravu/crystal](https://github.com/stravu/crystal)
* **Access & License:** Open-source, **`MIT`** (deprecated February 2026; active successor **`nimbalyst/nimbalyst`** tracks separately)
* **Language / Stack:** **TypeScript** monorepo, **Electron** desktop shell, `React` + `Jotai`, `Monaco Editor`, `Lexical`, `Excalidraw`, `PGLite` / `SQLite`, `node-pty`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crystal** (`stravu/crystal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stravu/crystal` | SPDX `MIT` | release `v0.3.5` | stars `3,134` | pushed `2026-02-26` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wrapper only; launches external `claude` and `codex` CLIs from desktop shell. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | Deprecated | Electron desktop app (`v0.3.5`) for macOS, Windows, and Linux; deprecated Feb 2026. |
| **IDE** | Partial | Embeds `Monaco Editor` diffs inside Electron (not a VS Code extension). |
| **Web** | None | Local desktop shell only inside `stravu/crystal`. |
| **Mobile** | None | iOS companion shipped in successor **Nimbalyst**, not deprecated Crystal. |
| **Tablet** | None | No tablet interface inside `stravu/crystal`. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecation redirect:** Active development, issues, and releases moved to `nimbalyst/nimbalyst` (`https://nimbalyst.com`).
* **Native addon rebuilds:** `node-pty` requires Electron ABI rebuilds whenever Node or Electron versions bump.
* **Local DB modes:** Alternates between `PGLite` (WASM Postgres) and `SQLite` for session history persistence.

---

## Core Concepts & Technical Mechanisms

Crystal (`stravu/crystal`) was an early `MIT`-licensed Electron GUI for launching parallel `Claude Code` and `Codex CLI` sessions isolated inside separate Git worktrees. In **February 2026**, maintainers deprecated `stravu/crystal` and shifted active work to **Nimbalyst** (`nimbalyst/nimbalyst`).

* **Parallel worktree sessions:** Created one dedicated `git` worktree and branch per active agent session to avoid working-tree overwrites.
* **Electron multi-pane desktop:** Bundled `Chromium`, `React`, and `Jotai` state management across `macOS`, `Windows`, and `Linux`.
* **Embedded `Monaco Editor`:** Displayed syntax-highlighted source files and inline diff reviews beside running agent terminals.
* **Rich-text planning (`Lexical`):** Embedded `Lexical` editors for markdown specs, notes, and task drafts within the workspace.
* **Visual diagramming (`Excalidraw`):** Integrated `Excalidraw` canvases for sketching architecture flows beside code changes.
* **Dual local storage (`PGLite` / `SQLite`):** Stored session metadata in Postgres-in-WASM (`PGLite`) or local `SQLite`.
* **`node-pty` CLI wrapping:** Spawned `Claude Code` and `Codex CLI` subprocesses inside `node-pty` pseudo-terminals with native C++ addon builds.
* **February 2026 deprecation:** Froze `stravu/crystal` at `v0.3.5` (last push `2026-02-26`) and redirected users to successor `nimbalyst/nimbalyst`.
* **Successor expansion (`Nimbalyst`):** Added session Kanban boards, inline AI diff reviews, visual mockup/diagram editors, and an iOS companion app in `nimbalyst/nimbalyst`.
* **No reusable Rust library surface:** Pure `TypeScript`/`Electron` desktop app offering zero linkable crates for a Rust control plane.

```mermaid
flowchart LR
    User["Developer"] --> Electron["Electron Shell (React + Jotai, Deprecated)"]
    Electron --> Monaco["Monaco Editor + Lexical + Excalidraw"]
    Electron --> Pty["node-pty Subprocess Wrapper"]
    Pty --> Agents["External Claude Code / Codex CLIs"]
    Agents --> WT["Isolated Git Worktrees"]
    Electron --> DB["PGLite (WASM Postgres) / SQLite"]
```

---

## Release Notes and Feature Evolution

* **Initial wave (`v0.3.5`, `3,134` stars):** Delivered parallel Git worktree sessions wrapping `Claude Code` and `Codex CLI` inside `Electron` + `Monaco` + `Lexical` + `Excalidraw`.
* **Deprecation freeze (`2026-02-26`):** Final push to `stravu/crystal`; maintainers shifted active development to successor `nimbalyst/nimbalyst`.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified`; active successor tracked separately in [Nimbalyst dossier](../nimbalyst/README.md).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Worktree allocator | VCS | One Git worktree per agent session | APFS/FICLONE CoW worktrees (`srx-vcs`) |
| `node-pty` runner | Terminal | Native C++ addon wrapping external CLIs | Pure-Rust `srx-pty` daemon |
| `PGLite` / `SQLite` | Persistence | Local WASM-Postgres or SQLite metadata | Single native `srx-kernel.db` (`SQLite`) |
| `Monaco Editor` | Diffs | Embedded browser-engine editor | Native `ropey` + `tree-sitter` (`srx-editor`) |
| `Lexical` / `Excalidraw` | Docs / UI | Embedded JS note and diagram editors | Lean native panes in `srx-ui` |

---

## Developer Workflow Analysis

1. **Legacy setup:** Developer installed deprecated `stravu/crystal` desktop app (`v0.3.5`) alongside external `claude` or `codex` CLIs.
2. **Parallel session launch:** User spawned separate Git worktree tabs with `node-pty` terminals and reviewed edits inside `Monaco Editor`.
3. **Current migration state:** Frozen since `2026-02-26`; users migrate to successor `nimbalyst/nimbalyst` or alternative worktree orchestrators.
4. **Sharbh approach:** Unifies CoW worktrees (`srx-vcs`), Task DAG Kanban views (`srx-kernel`), native editing (`srx-editor`), and crash-isolated PTYs (`srx-pty`) inside `<50 MB` idle `srxd`.

---

## Empirical Metrics and Benchmarks

* **Repository baseline:** Reached `3,134` GitHub stars at final tag `v0.3.5` (last pushed `2026-02-26`).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, startup-latency, or `PGLite` memory-overhead benchmarks against native Rust multiplexers (`Unmeasured` Chromium + WASM-Postgres RAM total).
* **Successor pointer:** Active `nimbalyst/nimbalyst` holds separate tracking inside [Nimbalyst dossier](../nimbalyst/README.md).

---

## Security Posture, CVEs, and User Pain Points

* **Deprecated upstream repo:** Frozen since February 2026 with zero ongoing security fixes for bundled `Electron`, `Chromium`, or `node-pty` dependencies.
* **Extreme stack bloat (pain point):** Stacking `Electron` + `Chromium` + `Monaco` + `Lexical` + `Excalidraw` + `node-pty` + `PGLite` inflates idle RAM far beyond `<50 MB`.
* **Native `node-pty` rebuild fragility (pain point):** Cross-platform Electron ABI mismatches break builds and auto-updates routinely.
* **No unified `Cedar` / sandbox boundary:** Wraps host CLIs directly without default-deny OS sandboxing or host-sealed credential proxies.
* **Zero reusable Rust crates:** Shares no permissive Rust runtime primitives with Sharbh.
* **CVEs and advisories:** Frozen `Electron`/`Chromium` stack accumulates inherited runtime CVE exposure with zero patches after `2026-02-26`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validated parallel Git-worktree agent UX (`3,134` stars, `v0.3.5`); combined diff review, planning docs, and diagrams in one shell (`MIT`). |
| **Weaknesses** | Deprecated February 2026 (zero patches since `2026-02-26`); extreme `Electron` + `Monaco` + `PGLite` bloat; fragile `node-pty` ABI rebuilds; zero sandboxing. |
| **Opportunities** | Delivering the same parallel worktree + Kanban + inline diff UX inside `<50 MB` pure-Rust `srxd` with zero Electron/WASM-Postgres tax. |
| **Threats** | Unpatched `Chromium`/`Electron` CVEs for users remaining on frozen `v0.3.5` binaries instead of migrating. |

### Strategic Takeaways

* **SO:** Ship native CoW worktrees (`srx-vcs`), Task DAG Kanban (`srx-kernel`), and `ropey` inline diffs in pure Rust (`FF-ORC-001`).
* **WO:** Replace `node-pty` ABI addons and `PGLite` WASM Postgres with crash-isolated `srx-pty` and native `SQLite`.
* **ST:** Keep deprecated `stravu/crystal` excluded from Sharbh; track active successor work strictly in [Nimbalyst](../nimbalyst/README.md) (`ADR-0001`, `ADR-0006`).
* **WT:** Never bundle `Chromium`, `Monaco`, and `PGLite` inside a local worktree orchestrator.

---

## Competitive Positioning and TCO

| Dimension | `Crystal` (Deprecated) | `Nimbalyst` (Successor) | `Sharbh` (`srx-vcs` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (frozen `2026-02-26`) | Active successor dossier | `MIT` core (`$0`) | Active pure Rust |
| **Idle Footprint** | `Electron` + `Monaco` + `PGLite` | Desktop successor stack | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Wraps external CLIs | Separate review | Full `AirgapLocal` default | Local-first |
| **Maintenance Status** | Deprecated Feb 2026 | Actively maintained | First-party pure Rust | Zero patch debt |
| **Sharbh Status** | **Disqualified** (deprecated) | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Dev** | Run parallel CLIs without file clashes. | Frozen `v0.3.5` lacks security updates. | Low; migrate worktrees/branches cleanly. | CoW worktrees + `srx-kernel` DAG. |
| **Low-RAM Laptop User** | Orchestrate agents without fan spin. | `Electron` + `PGLite` bloat idle RAM. | Zero; native binary replaces shell. | `<50 MB` `srxd` + `srx-pty`. |
| **Security Lead** | Patch bundled runtime CVEs promptly. | Deprecated `Chromium`/`Electron` tree. | Low; remove deprecated desktop binary. | Zero-Electron pure-Rust stack. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo script hijacks wrapped CLI. | Manual user launch. | Committed-`HEAD` `.srx/` trust gate. |
| **Tampering** | Agent mutates sibling worktree or `.git`. | Separate worktree dirs. | `srx-sandbox` path confinement per job. |
| **Repudiation** | Disputed agent command across tabs. | Local `SQLite`/`PGLite` log. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | Wrapped CLI reads host secrets/env. | None by default. | Host credential-injecting egress proxy. |
| **Denial of Service** | `PGLite` + Chromium tabs exhaust laptop RAM. | Manual tab closure. | `<50 MB` `srxd` + Broker lease caps. |
| **Elevation of Privilege** | Unpatched `Chromium`/`Electron` RCE. | Frozen `2026-02-26` release. | Zero Electron/Chromium in Sharbh. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched `Electron`/`Chromium` CVE** | Critical | High | Host compromise via webview | Advisory scan | Uninstall frozen `v0.3.5`; use native stack. |
| **`node-pty` ABI rebuild breakage** | Medium | High | Build or update failure | Native build error | Pure-Rust `srx-pty` with zero C++ addons. |
| **`PGLite` memory bloat / corruption** | Medium | Medium | Slow UI or lost session DB | High RSS / DB error | Single native `SQLite` WAL (`srx-kernel.db`). |
| **Unconfined wrapped CLI edit** | High | Medium | Cross-repo file mutation | `git status` diff | Mandatory `srx-sandbox` + `Cedar` gates. |
| **Abandoned fork drift** | High | Confirmed | Missing bug/security fixes | Last push `2026-02-26` | Move to maintained pure-Rust runtime. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Early desktop adopters of parallel `Claude Code` and `Codex CLI` sessions who want visual `Git` worktree tabs, `Monaco` diffs, and `Lexical` notes. |
| **Positioning & Messaging** | Positioned as an `MIT` desktop worktree wrapper (`v0.3.5`) until February 2026 deprecation redirected active users toward `nimbalyst/nimbalyst`. |
| **Distribution & Acquisition Channels** | Historical GitHub growth (`3,134` stars) across macOS, Windows, and Linux Electron installers; current repo routes traffic to `nimbalyst.com`. |
| **Pricing, Packaging & Monetization** | `stravu/crystal` shipped free under `MIT`; monetization or paid tiers in successor `Nimbalyst` stay `Undisclosed` inside this deprecated dossier. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download: open Electron shell, spawn `node-pty` agent tabs in separate worktrees, review `Monaco` diffs, then migrate to `Nimbalyst`. |
| **Ecosystem, Partnerships & Moats** | Early worktree-per-session UX plus `Excalidraw` and `PGLite` integration; zero Rust library moat and frozen since `2026-02-26`. |
| **Retention, Expansion & Risks** | Frozen maintenance exposes `v0.3.5` users to unpatched `Electron`/`Chromium` CVEs, `node-pty` ABI rebuild breaks, and multi-runtime RAM bloat. |

### Sharbh Counter-GTM Playbook

* **Clean-room archive-risk wedge:** Move teams off frozen `stravu/crystal` (`v0.3.5`, last pushed `2026-02-26`) to remove unpatched `Electron`/`Chromium` CVEs, `node-pty` ABI fragility, and `PGLite` bloat.
* **Pure-Rust `MIT` migration path:** Map worktree tabs, Kanban boards, diffs, and notes straight onto `srx-vcs` CoW worktrees, `srx-kernel` DAGs, `srx-editor`, `srx-pty`, and `srx-ui` inside `<50 MB` `srxd` (`FF-ORC-001`, `ADR-0001`–`ADR-0004`).
* **Governance counter-messaging:** Keep Sharbh `MIT`, free of Electron/Chromium runtime debt, and strictly separated from active successor evaluation in the `Nimbalyst` dossier (`ADR-0005`–`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated parallel Git-worktree agent sessions combined with inline diff review, planning docs, and visual boards (carried forward by Nimbalyst).

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes deprecated `stravu/crystal` from its `MIT` workspace, Cargo graph, and interop list (`ADR-0001`, `ADR-0006`).
* **Pure-Rust native replacement:** Sharbh delivers CoW worktrees (`srx-vcs`), Task DAG Kanban views (`srx-kernel`), `ropey` + `tree-sitter` editing, and native PTY hosting (`srx-pty`) inside `<50 MB` idle `srxd` with zero Electron or `PGLite` (`ADR-0002`, `ADR-0003`, `ADR-0004`, `FF-ORC-001`).
* **Separate active tracking:** Ongoing evaluation of the active successor lives strictly in [Nimbalyst](../nimbalyst/README.md) (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on a repository deprecated in February 2026.
* Bundling Electron, Monaco, `node-pty`, and WASM-hosted Postgres (`PGLite`) inside a local worktree orchestrator.

---

## Primary Sources

* [stravu/crystal GitHub repository (deprecated)](https://github.com/stravu/crystal)
* [Nimbalyst official website (active successor)](https://nimbalyst.com)
* [Crystal v0.3.5 release page](https://github.com/stravu/crystal/releases/tag/v0.3.5)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Nimbalyst (`nimbalyst/nimbalyst`)](../nimbalyst/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
