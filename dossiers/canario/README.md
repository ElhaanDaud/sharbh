# Canario

* **Category:** Section 1. Agentic Terminals, Multiplexers and Persistent Session Daemons
* **Source / Distribution:** [Canario Terminal](https://sourceforge.net/projects/canario/) *(historical lineage tracked separately in [Rio Dossier](../rio/README.md))*
* **Access & License:** **Proprietary** closed-source binary (source closed August 2026; historical snapshots remain in `raphamorim/rio` Git history only)
* **Language / Stack:** Rust / Rio-derived GPU rendering engine + native macOS AppKit shell (macOS 14 Sonoma+ on Apple Silicon only)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Canario**
<!-- srx:research:start -->
* **Verified Snapshot:** source `sourceforge.net/projects/canario` | license `Proprietary` (closed Aug 2026; historical lineage in `raphamorim/rio`) | verified `2026-12-21` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Inherits Rio execution flags (`-e`/`--command`, `-w`/`--working-dir`) plus confirmation-gated `canario://` deep links. |
| **TUI** | None | No SSH or headless terminal interface. |
| **Desktop GUI** | Full | Native macOS 14 Sonoma+ on Apple Silicon only (no Intel macOS, Linux, or Windows build). |
| **IDE** | None | Terminal workspace only; no integrated code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deep-link automation (`canario://`):** Supports `canario://quick` and `canario://new?space=Work&cwd=~/api` for Raycast and Shortcuts while requiring explicit user confirmation before executing commands.
* **Punycode phishing guard:** Hovering any URL displays resolved ASCII hostnames; `Shift+Cmd+U` launches keyboard link hints to thwart lookalike IDN attacks.
* **Picture-in-Picture (`PiP`) panes:** Pops any live terminal pane into an always-on-top floating window and docks it back with one click.
* **Zero-telemetry claim:** Author states Canario collects zero telemetry; network requests perform update checks only.

---

## Core Concepts and Technical Mechanisms

* **Browser-style Spaces + live hover previews:** Groups tabs and resizable splits into color-coded Spaces with pointer-hover live pane previews so operators monitor agents without switching tabs.
* **Inline image peek + Live Text OCR:** Supports Sixel, iTerm2 (`OSC 1337`), and Kitty graphics with text/QR extraction and direct drag-out to Finder, Slack, or Figma.
* **AI agent attention tracking:** Monitors `Claude Code`, `Codex`, and `OpenCode` sessions and triggers dock/menu-bar alerts when agents await input.
* **Quick Terminal + `Cmd+K` palette:** Summons a global drop-down overlay and fuzzy command palette for fast pane jumps.
* **Confirm-gated deep links:** Handles `canario://quick` and `canario://new?space=Work&cwd=~/api` for `Raycast` and `Shortcuts` with explicit user confirmation.
* **Punycode URL safety:** Displays resolved ASCII hostnames on hover and uses `Shift+Cmd+U` link hints to block lookalike `IDN` phishing.
* **Picture-in-Picture (`PiP`) panes:** Pops live terminal panes into always-on-top floating windows and docks them back in one click.
* **Inherited Rio launch flags:** Retains `-e`/`--command` and `-w`/`--working-dir` execution flags from the `raphamorim/rio` lineage.
* **Zero-telemetry posture:** Collects zero usage telemetry, running update checks only on `macOS 14` Apple Silicon hardware.
* **Pure-Rust `srx-pty` upgrade:** Sharbh replaces closed window-bound `AppKit` shells with cross-OS `MIT` `srx-pty` (`<15 MB` base RSS) and `sharbh://` links.

```mermaid
flowchart LR
    User["macOS Apple Silicon User"] --> Gui["Canario App (AppKit + Rio GPU, Proprietary)"]
    Gui --> Spaces["Color-Coded Spaces + Live Tab Previews"]
    Gui --> Pip["PiP Always-on-Top Pop-Out Pane"]
    Gui --> Safety["Punycode Hover Card + Confirm-Gated canario://"]
    Gui --> Img["Sixel / Kitty / OSC 1337 + Live Text OCR"]
    Gui --> Agents["Agent Alerts (Claude / Codex / OpenCode)"]
```

---

## Release Notes and Feature Evolution

* **August 2026 source closure:** Closed source into a proprietary macOS 14 Sonoma+ Apple Silicon binary distributed on SourceForge (historical lineage in `raphamorim/rio`).
* **Agentic terminal ergonomics:** Shipped browser-style Spaces, pointer-hover live pane previews, PiP pop-out panes, punycode phishing cards, Live Text OCR, and confirm-gated `canario://` deep links.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Shortcut / URI | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI launch flags** | `-e`/`--command`, `-w`/`--working-dir` | Inherited Rio execution and cwd flags | `srx` launch flags |
| **Deep links** | `canario://quick`, `canario://new?space=Work&cwd=~/api` | Requires explicit confirmation before executing commands | Confirm-gated `sharbh://` links |
| **Link safety** | `Shift+Cmd+U`, hover card | Shows resolved ASCII punycode hostnames to block IDN phishing | `Cmd+Shift+U` link hints (`srx-ui`) |
| **Command palette & PiP** | `Cmd+K`, Quick Terminal, PiP pop-out | Fuzzy pane jump, global drop-down, always-on-top pane | `srx pane float` + Quick Terminal |
| **Inline graphics** | Sixel, Kitty, `OSC 1337` | Inline preview plus Live Text OCR and drag-out | `srx-ui` image peek |

---

## Developer Workflow Analysis

1. **Space organization:** Developer sorts projects into color-coded Spaces and checks agent tabs (`Claude Code`, `Codex`, `OpenCode`) via live hover previews.
2. **PiP monitoring:** Developer pops a long-running build or agent log into an always-on-top PiP window while editing elsewhere.
3. **Safe link handling:** Developer inspects suspicious URLs with punycode hover cards and `Shift+Cmd+U` keyboard link hints.
4. **Launcher automation:** Raycast or Shortcuts opens workspaces via confirm-gated `canario://` URLs with zero telemetry collected.

---

## Empirical Metrics and Benchmarks

* **Platform coverage:** macOS 14+ Apple Silicon only (`0%` native Linux, Windows, Intel macOS, SSH, Web, Mobile, Tablet, TV coverage).
* **Idle RSS vs. `srx-pty`:** Exact side-by-side GPU + AppKit RSS remains `Unmeasured` inside Sharbh CI; Sharbh targets `<15 MB` daemon base RSS for `srx-pty`.
* **Crash survival:** Window exit or crash terminates live child processes despite scrollback restoration.

---

## Security Posture, CVEs, and User Pain Points

* **August 2026 source closure:** Closing the source blocks independent security audits, reproducible builds, and community CVE patches.
* **Window-bound PTY lifetime:** App crash or upgrade kills active agent shells and builds immediately.
* **macOS Apple Silicon lock-in:** Excludes Linux servers, Intel Macs, Windows developers, and remote SSH TUI workflows.
* **No ADE policy/sandbox boundary:** Tracks agent notifications visually without enforcing `Cedar` authorization or OS confinement per pane.

---

## Architectural Trade-offs and Limitations

* **Closed binary distribution:** Incompatible with `MIT` auditable open-source packaging.
* **Terminal-only surface:** Missing `ropey` editor, `ChangeId` stacked diffs, CoW worktrees, blind `srx-oracle` proofs, and P2P collaboration.
* **Single-OS native lock-in:** Heavy AppKit coupling prevents cross-platform portability.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Native `macOS 14` Apple Silicon GPU UX, browser-style Spaces, hover previews, `PiP` float panes, `Sixel`/`Kitty`/`OSC 1337` Live Text OCR, punycode hover cards, and confirm-gated `canario://` links. |
| **Weaknesses** | Closed-source proprietary binary since August 2026, Apple Silicon macOS-only lock-in, window-bound PTYs dying on crash/upgrade, and no `Cedar` policy or OS sandbox. |
| **Opportunities** | Clean-room build punycode hints, `PiP` float panes (`srx pane float`), SHM live hover previews, and confirm-gated `sharbh://` links cross-platform in `MIT` `srx-ui`. |
| **Threats** | Closed source blocks security audits, reproducible builds, and community CVE patches; AppKit lock-in excludes Linux, Intel macOS, Windows, and SSH TUI users. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Canario`** | Proprietary closed binary (Aug 2026; exact pricing `Undisclosed`) | macOS Apple Silicon terminal with Spaces, `PiP`, and punycode URL guards. | Zero source audit; `0%` Linux, Windows, Intel Mac, or SSH coverage. |
| **`Rio` (lineage)** | Open-source historical base (`raphamorim/rio`) | Upstream cross-platform GPU terminal reference. | Lacks Spaces, `PiP`, and agent attention features. |
| **`Sharbh srx-ui` + `srx-pty`** | `MIT` (`$0` core software) | Auditable 6-surface pure-Rust terminal/ADE with `<15 MB` persistent `srx-pty`. | Clean-room UI parity built across macOS, Linux, Windows, and Web. |

* **Operational TCO:** Pricing beyond free/SourceForge distribution is `Undisclosed`; side-by-side GPU + AppKit idle RSS vs. `<15 MB` `srx-pty` remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS Terminal Operator Persona:** Tracks `Claude Code`, `Codex`, and `OpenCode` panes across color-coded Spaces with hover previews and `PiP` floats.
* **Security-Minded Developer:** Uses punycode hover cards, `Shift+Cmd+U` link hints, and confirm-gated `canario://` deep links to stop lookalike URL attacks.
* **Cross-Platform Engineering Team:** Moves off closed macOS-only binaries to auditable `MIT` `srx-ui` + `srx-pty` across Linux, Windows, and SSH.
* **Switching costs:** Low for CLI launch flags (`-e`, `-w`) and Raycast shortcuts; moderate when rebinding Space workflows to `sharbh://` links and `srx pane float`.

---

## STRIDE Threat Model

| Threat | Mechanism in `Canario` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Lookalike IDN URLs or forged `canario://` deep links spoof trusted targets. | Ship punycode hover cards, `Cmd+Shift+U` hints, and confirm-gated `sharbh://` links. |
| **Tampering** | Closed binary updates from external mirrors cannot be audited or rebuilt reproducibly. | Build auditable `MIT` releases from source with signed tags. |
| **Repudiation** | Window-local alerts lack durable task logs or policy decision receipts. | Record `OSC 7501` agent events and `Cedar` verdicts inside `srx-audit.db`. |
| **Information Disclosure** | Inline OCR drag-out or unverified binary behavior lacks source verification. | Keep telemetry off by default and verify behavior across open `MIT` crates. |
| **Denial of Service** | App crash or upgrade terminates all window-bound agent PTYs immediately. | Decouple PTYs inside crash-isolated `srx-pty` (`<15 MB` base RSS). |
| **Elevation of Privilege** | Terminal panes run agents with ambient user privileges and no `Cedar` gate. | Enforce per-pane OS confinement inside `srx-sandbox` and `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Active agent shells killed by GUI crash** | High | Medium | Child PID loss on restart | Persist live shells inside detached `srx-pty` daemon. |
| **Unpatched flaw in closed-source binary** | High | Low | Advisory / audit gap | Use auditable open `MIT` pure-Rust `srx-ui` and `srx-pty`. |
| **Linux / Intel Mac / Windows exclusion** | Medium | High | Onboarding failure | Build cross-platform Rust binaries for all target OSes. |
| **Phishing via IDN lookalike link** | High | Low | Hover card / hint mismatch | Resolve ASCII punycode before opening links. |
| **Unsafe deep-link command injection** | High | Low | Confirmation prompt gate | Require explicit human confirmation on `sharbh://` actions. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual `macOS 14` Apple Silicon developers who run parallel `Claude Code`, `Codex`, and `OpenCode` terminals alongside `Raycast` or `Shortcuts`. |
| **Positioning & Messaging** | `Canario` pitches zero-telemetry Apple Silicon speed with browser-style Spaces, hover live previews, `PiP` panes, punycode guards, and Live Text OCR. |
| **Distribution & Acquisition Channels** | Direct proprietary binary downloads hosted on SourceForge alongside historical developer discovery via `raphamorim/rio` Git lineage. |
| **Pricing, Packaging & Monetization** | Distributed as a closed-source binary since August 2026. Exact commercial licensing or paid tier pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Mac users install the AppKit binary, bind `canario://` deep links and `Cmd+K` palettes, organize agent Spaces, and monitor dock alerts. |
| **Ecosystem, Partnerships & Moats** | Differentiates on `Raycast` and Apple `Shortcuts` deep links, `Sixel`/`Kitty`/`OSC 1337` drag-out OCR, and Rio-derived GPU text rendering. |
| **Retention, Expansion & Risks** | Closed source blocks audits, window-bound PTYs kill live builds on crash, and zero Linux, Windows, Intel Mac, or SSH support caps expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Win teams and security-conscious developers blocked by August 2026 source closure, Apple Silicon macOS lock-in, or lost agent shells after GUI crashes.
* **Migration and proof-of-value motion:** Adopt cross-platform `MIT` `srx-ui` plus `<15 MB` detached `srx-pty` (`FF-PTY-002`, `ADR-0003`, `ADR-0005`). Match Spaces, `srx pane float` `PiP`, `Cmd+Shift+U` punycode hints, and confirm-gated `sharbh://` links (`ADR-0004`, `ADR-0006`).
* **Counter-messaging:** Deliver every terminal ergonomics craft across six surfaces in auditable pure-Rust `MIT` code with crash-isolated PTYs and per-pane `srx-sandbox` plus `Cedar` enforcement (`ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines browser-style Spaces, live hover previews, PiP pop-out panes, and a summonable Quick Terminal cleanly.
* Ships thoughtful safety ergonomics: punycode URL hover cards, keyboard link hints, and confirmation-gated `canario://` deep links.

### How Sharbh Outperforms or Uses It

* **Auditable `MIT` pure-Rust stack across six surfaces:** Ships cross-platform on macOS, Linux, Windows, Web, Mobile, Tablet, and TV (`ADR-0001`, `ADR-0002`, `FF-PTY-002`).
* **Crash-isolated PTY persistence (`srx-pty`):** Keeps shells and agents running across UI crashes, upgrades, and `srxd` restarts under `<15 MB` base RSS (`ADR-0003`, `ADR-0005`).
* **Clean-room terminal crafts (`srx-ui`):** Implements punycode hover cards (`Cmd+Shift+U` hints), PiP float panes (`srx pane float`), live SHM hover previews, inline Kitty/OSC 1337 image peek, and confirm-gated `sharbh://` links (`ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never close terminal source code or block independent security audits.
* Never bind live agent PTY lifetimes to a single GUI window process.
* Never copy proprietary Canario code, assets, or binaries; Sharbh stays strictly clean-room `MIT`.

---

## Primary Sources

* [Canario Listing (SourceForge)](https://sourceforge.net/projects/canario/)
* [raphamorim/rio Repository (Historical Lineage)](https://github.com/raphamorim/rio)
* [Rio Dossier](../rio/README.md)

---

## Cross-References

* [Rio Dossier](../rio/README.md)
* [cmux Dossier](../cmux/README.md)
* [Ghostty Dossier](../ghostty/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
