# Extraterm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [sedwards2009/extraterm](https://github.com/sedwards2009/extraterm)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript, `Qt 6` via `NodeGui` (post-`0.60.0`; legacy Electron builds deprecated), Python shell-integration helper scripts
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Extraterm**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sedwards2009/extraterm` | SPDX `MIT` | release `v0.82.0` | stars `2,838` | pushed `2026-12-12` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Helper shell commands (`from`, `show`, shell integration scripts) executed inside terminal panes. |
| **TUI** | None | Desktop graphical terminal emulator only; no standalone TUI multiplexer. |
| **Desktop GUI** | Full | `Qt 6` + `NodeGui` desktop app (`v0.82.0`); older Electron branch discontinued after `0.60.0`. |
| **IDE** | None | Not an IDE or code editor; lacks `LSP`, `DAP`, or worktree orchestration. |
| **Web** | None | No web client or browser-hosted terminal. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Side-by-side legacy installs:** Transition from Electron (`<0.60.0`) to `Qt 6` (`extratermqt`) lets users install old and new binaries concurrently during migration.
* **Shell integration helpers:** Requires sourcing Python/shell hooks in `bash`, `zsh`, or `fish` to emit proprietary command-frame markers and enable `from`/`show` transfers.
* **Extension ecosystem:** Loads TypeScript/JS extensions inside `Node.js` for themes, colorizers, and syntax helpers with full host process privileges.
* **Pre-1.0 cadence:** Active maintenance (`v0.82.0`, pushed `2026-12-12`) without a formal `1.0` API freeze.

---

## Core Concepts & Technical Mechanisms

Extraterm (`v0.82.0`) is an `MIT`-licensed "maximalist" terminal emulator that pioneered framed command outputs and reusable shell buffers. Versions after `0.60.0` migrated from `Electron` to `Qt 6` plus `Node.js` via `NodeGui`, while remaining pre-1.0.

* **Framed command output:** Wraps individual `bash`, `zsh`, and `fish` executions inside discrete visual frames carrying exit status badges that collapse, delete, or pop out into tabs.
* **Output reuse (`from` / `show`):** Supplies helper commands letting users pipe previous frame outputs across tabs into new commands or display inline files and graphics.
* **Command palette:** Exposes keyboard-driven discovery and execution for terminal actions without leaving the home row.
* **Keyboard cursor mode:** Supports full scrollback navigation, text selection, and clipboard copy using keyboard controls alone.
* **Built-in `SSH` client:** Ships cross-platform remote `SSH` connectivity (including `Windows`) inside the desktop terminal app.
* **Inline file transfers:** Moves files up and down across shell integration hooks, including over remote `SSH` sessions.
* **Terminal mini-map:** Renders a scrollback overview bar along the right margin for fast navigation through long outputs.
* **Regex colorizer:** Highlights warning, error, or custom keyword patterns automatically across live terminal output.
* **Rich text rendering:** Supports `24-bit` true color, color emoji, font ligatures, `iTerm2`-compatible inline images, and `iTerm2` themes.
* **Tabs, splits, and windows:** Provides tiling panes, movable windows, and tab organization inside `Qt 6` / `NodeGui` shells.

```mermaid
flowchart LR
  Shell["Shell (bash / zsh / fish + Python Helpers)"] --> PTY["PTY Stream + Proprietary Frame Markers"]
  PTY --> Node["Node.js Runtime (TypeScript Core + Extensions)"]
  Node --> Qt["Qt 6 / NodeGui Desktop Frontend"]
  Qt --> UI["Framed Blocks + Mini-Map + SSH + File Transfer"]
```

---

## Release Notes and Feature Evolution

* **Post-`0.60.0` toolkit shift:** Migrated from `Electron` to `Qt 6` + `Node.js` via `NodeGui` (`extratermqt`), allowing side-by-side legacy installs.
* **`v0.82.0` (pushed `2026-12-12`, `2,838` stars):** Active pre-1.0 `MIT` release maintaining framed blocks, `from`/`show` reuse, built-in `SSH`, mini-map, and regex colorizer.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` on multi-runtime stack weight (`Qt 6`/`NodeGui` + `Node.js` + `Python`) and bespoke frame markers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `from` / `show` helpers | Shell | Pipe framed outputs / inline files | Structured `srx-pty` block API |
| Shell integration hooks | `bash`/`zsh`/`fish` | Proprietary frame markers (`Python`) | Standard `OSC 133` / `7501` / `7577` |
| `Node.js` extensions | Plugins | Full-privilege JS/TS extensions | Capability-bounded `WASI 0.3` |
| `Qt 6` / `NodeGui` shell | GUI | Desktop window + tabs + splits | Native GPU `srx-ui` + `<15 MB` `srx-pty` |
| Built-in `SSH` / transfer | Remote | Remote pane + file transfers | `srxd` + encrypted `iroh` P2P |

---

## Developer Workflow Analysis

1. **Install & hook shell:** User installs `extratermqt` (`v0.82.0`) and sources Python/shell integration scripts in `bash`, `zsh`, or `fish`.
2. **Work in command frames:** Commands render inside collapsible frames with exit badges, mini-map overview, and `from`/`show` reuse.
3. **Connect remotely:** User opens built-in `SSH` tabs and transfers files inline across hosts.
4. **Sharbh approach:** Hosts structured foldable blocks inside crash-isolated `srx-pty` (`<15 MB` base RSS) and GPU `srx-ui` using standard `OSC 133` / `7501` / `7577` sequences.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,838` GitHub stars, release `v0.82.0`, pushed `2026-12-12`, license `MIT`.
* **Runtime weight vs Sharbh budgets:** Pairing `Node.js` + `Qt 6`/`NodeGui` + Python helper scripts exceeds Sharbh's native pure-Rust budgets (`<50 MB` idle `srxd`, `<15 MB` base `srx-pty`).
* **Benchmark note:** Sharbh holds no measured idle-RSS or input-latency benchmark run against Extraterm `v0.82.0` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Multi-runtime stack weight (pain point):** Carrying TypeScript/`Node.js`, `Qt 6` (`NodeGui`), and Python shell helpers creates packaging complexity, slower startup, and higher RSS than native GPU Rust terminals.
* **Superseded frame protocol (pain point):** Bespoke command-frame shell integration trails standard wire protocols (`OSC 133`, `OSC 7501`, `OSC 7577`) adopted across modern terminals.
* **No crash-isolated daemon:** Frame state lives coupled to desktop GUI processes with no persistent headless daemon surviving window crashes or restarts.
* **Unsandboxed JS extensions:** Extensions execute inside `Node.js` without capability-bounded `WASI 0.3` isolation.
* **Zero agentic ADE primitives:** Lacks CoW worktree orchestration, integrated code editing, `Cedar` policy gates, OS sandboxing, and blind holdout verification.
* **CVEs and advisories:** No major NVD CVE entries verified specifically for `sedwards2009/extraterm` `v0.82.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pioneered collapsible command frames, `from`/`show` output reuse, mini-map, built-in `SSH`, and keyboard cursor mode under `MIT` (`2,838` stars, `v0.82.0`). |
| **Weaknesses** | Heavy `Qt 6`/`NodeGui` + `Node.js` + `Python` multi-runtime stack; bespoke frame markers vs `OSC 133`; GUI-coupled state (no daemon); unsandboxed JS extensions. |
| **Opportunities** | Implementing foldable command blocks natively in `<15 MB` `srx-pty` + GPU `srx-ui` over standard `OSC 133` / `7501` / `7577` sequences. |
| **Threats** | High packaging fragility across `Qt 6`/`NodeGui` updates and host exposure from unsandboxed `Node.js` extensions. |

### Strategic Takeaways

* **SO:** Deliver foldable command blocks with prefix-sum height indexing in `srx-pty` (`<15 MB`) and GPU `srx-ui` (`FF-TRM-001`).
* **WO:** Standardize strictly on `OSC 133` (`A`/`B`/`C`/`D`), `OSC 7501` agent status, and `OSC 7577` resume records—zero bespoke markers.
* **ST:** Isolate future terminal extensions inside capability-bounded `WASI 0.3` rather than full-privilege `Node.js`.
* **WT:** Exclude `Qt 6`/`NodeGui` + `Node.js` + `Python` multi-runtime dependencies from Sharbh (`ADR-0001`, `ADR-0006`).

---

## Competitive Positioning and TCO

| Dimension | `Extraterm` (`Qt 6`/`Node`) | `Alacritty` / `WezTerm` | `Sharbh` (`srx-pty` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (excluded stack) | Permissive Rust | `MIT` core (`$0`) | Pure Rust |
| **Idle Footprint** | `Node.js` + `Qt 6` + `Python` | Native GPU Rust | `<15 MB` `srx-pty` / `<50 MB` `srxd` | Minimal RSS |
| **Offline / Air-Gap** | Fully local + `SSH` | Fully local | Full `AirgapLocal` + `iroh` | Local-first |
| **Wire Protocol** | Bespoke frame markers | `OSC 133` / ANSI | `OSC 133` / `7501` / `7577` | Standards-based |
| **Sharbh Status** | **Disqualified** (stack) | Separate dossiers | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Power Terminal User** | Fold, search, and reuse command blocks. | Bespoke Python hooks + heavy stack. | Low; swap to `OSC 133` shell hooks. | Native `srx-pty` + GPU `srx-ui`. |
| **Remote Ops Engineer** | Survive window crashes during `SSH` runs. | GUI-coupled terminal loses state. | Low; persistent daemon model. | Crash-isolated `srxd` daemon. |
| **Plugin Author** | Extend colors/actions safely. | Unsandboxed `Node.js` host access. | Zero; capability-gated runtime. | Sandboxed `WASI 0.3` plugins. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Remote stdout fakes command frame marker. | Shell hook prefix. | Strict `OSC 133` nonce/boundary checks. |
| **Tampering** | Malicious JS extension edits terminal buffers. | User installs extension. | Capability-bounded `WASI 0.3` jail. |
| **Repudiation** | Disputed exit status or command history. | Ephemeral GUI frame. | Persistent `srx-audit.db` + `OSC 133 D`. |
| **Information Disclosure** | Inline file transfer exposes host files. | Manual `from`/`show` call. | `Cedar` + `srx-sandbox` path rules. |
| **Denial of Service** | Giant output floods `Node.js` + `Qt 6` RAM. | Manual frame delete. | Prefix-sum virtualized `srx-pty` ring. |
| **Elevation of Privilege** | Full-privilege JS extension runs host cmds. | None documented. | Zero full-privilege plugins in `srx`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **GUI crash destroys active sessions** | High | Medium | Lost shell state/output | Window exit | Decouple PTYs inside `srxd` daemon. |
| **`Qt 6`/`NodeGui` cross-OS build break** | Medium | High | Packaging/update failure | CI build error | Pure-Rust static binary + GPU UI. |
| **Malicious unsandboxed JS extension** | Critical | Low | Host user compromise | Security audit | Enforce `WASI 0.3` capability gates. |
| **Bespoke marker incompatibility** | Low | High | Breaks external tools | Escape noise | Standard `OSC 133` / `7501` / `7577`. |
| **Multi-runtime idle RAM bloat** | Medium | High | High workstation RSS | RSS monitor | `<15 MB` `srx-pty` + `<50 MB` `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power terminal users and remote operations engineers who want collapsible command output frames, `from`/`show` output piping, scrollback mini-maps, and built-in `SSH` file transfers. |
| **Positioning & Messaging** | Markets Extraterm (`sedwards2009/extraterm`, `extraterm.org`) as a maximalist `MIT` terminal emulator (`v0.82.0`) that treats shell output as structured, reusable visual blocks. |
| **Distribution & Acquisition Channels** | Organic developer word-of-mouth through GitHub releases (`2,838` stars, pushed `2026-12-12`) and `extraterm.org` desktop packages (`Qt 6`/`NodeGui` `extratermqt`). |
| **Pricing, Packaging & Monetization** | Distributes completely free under `MIT` (`$0`) with zero commercial cloud tier, SaaS backend, or disclosed revenue model. |
| **Sales Motion & Adoption Loop** | Self-serve OSS adoption: install `extratermqt`, source Python/shell hooks in `bash`, `zsh`, or `fish`, and adopt framed blocks, regex colorizers, and `iTerm2` theme/image compatibility. |
| **Ecosystem, Partnerships & Moats** | Relies on `iTerm2` theme/image compatibility and custom `TypeScript`/`Node.js` extensions, though bespoke frame markers diverge from standard `OSC 133` terminal ecosystems. |
| **Retention, Expansion & Risks** | `Qt 6`/`NodeGui` plus `Node.js` and Python packaging fragility, unsandboxed JS extensions, GUI-coupled crash loss, and pre-1.0 status drive users toward lighter Rust terminals. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Disqualify Extraterm from Sharbh's runtime. Remove `Qt 6`/`NodeGui`, `Node.js`, and Python multi-runtime bloat, bespoke shell hooks, and unsandboxed JS extensions (`ADR-0001`, `ADR-0006`).
* **Migration path to pure Rust:** Replace `from`/`show` helpers and GUI-coupled sessions with `<15 MB` `srx-pty` blocks (`FF-TRM-001`), `<50 MB` `srxd` persistence, `srx-ui`, and `iroh` P2P (`ADR-0007`).
* **Auditability & governance messaging:** Standardize strictly on `OSC 133`, `OSC 7501`, and `OSC 7577` sequences with `srx-audit.db` receipts and capability-bounded `WASI 0.3` plugins under `MIT` (`ADR-0004`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved early that structured, collapsible, copyable command frames plus inline file/image viewers beat flat raw scrollback buffers.
* Bundles useful built-in `SSH`, file transfer, mini-map, and keyboard-cursor workflows under permissive `MIT` licensing.
* Migrated away from Electron toward `Qt 6` (`NodeGui`) to trim Chromium weight.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Despite `MIT` licensing, Extraterm's `Qt 6`/`NodeGui` + TypeScript + Python stack conflicts with Sharbh's pure-Rust architecture and memory budgets (`ADR-0001`, `ADR-0006`).
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Native pure-Rust successor:** Delivers structured, foldable command blocks inside `srx-pty` (`<15 MB` base RSS) and `srx-ui` using standard `OSC 133` (`A`/`B`/`C`/`D`), `OSC 7501` agent status badges, `OSC 7577` resume records, and prefix-sum height indexing at native GPU speed (`ADR-0004`, `ADR-0007`, `ADR-0008`, `FF-TRM-001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Qt 6`/`NodeGui` + `Node.js` + Python multi-runtime packaging bloat.
* No bespoke proprietary frame protocol replacing standard `OSC 133` / `7501` / `7577` sequences.
* No GUI-coupled terminal state lacking crash-isolated daemon persistence.

---

## Primary Sources

* [sedwards2009/extraterm GitHub repository](https://github.com/sedwards2009/extraterm)
* [Extraterm official website and features](https://extraterm.org/)
* [sedwards2009/extraterm releases (v0.82.0)](https://github.com/sedwards2009/extraterm/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
