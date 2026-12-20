# Canario

* **Category:** Section 1. Agentic Terminals, Multiplexers and Persistent Session Daemons
* **Source / Distribution:** [Canario Terminal](https://sourceforge.net/projects/canario/) | [raphamorim/rio (Historical Lineage)](https://github.com/raphamorim/rio)
* **Access & License:** **Proprietary** closed-source binary (source closed August 2026; historical snapshots remain in `raphamorim/rio` Git history only)
* **Language / Stack:** Rust / Rio-derived GPU rendering engine + native macOS AppKit shell (macOS 14 Sonoma+ on Apple Silicon only)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Canario**
<!-- srx:research:start -->
* **Verified Snapshot:** source `Canario` (macOS Apple Silicon, Rio lineage; closed-source Aug 2026) | license `Proprietary` | verified `2026-12-20` (`manual`)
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
