# Herdr

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/herdrdev/herdr` (companion repos: `herdrdev/herdr-core`, `herdrdev/herdr-app`, `sheprd-labs/sheprd`, `persiyanov/herdr-reviewr`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** background runtime (`herdr-core` / `hc`), **Ratatui** TUI client, native desktop shell (`herdr-app`), socket and CLI API
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `herdrdev/herdr` | SPDX `Apache-2.0` | release `v0.9.5` | stars `56,076` | pushed `2026-12-05` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Provides `herdr` and `hc` commands to spawn panes, send prompts, wait on state, and script sessions. |
| **TUI** | Full | Ratatui interface with tmux-style keys, split panes, workspaces, and multi-host SSH views. |
| **Desktop GUI** | Companion | Separate `herdr-app` desktop client and independent **Sheprd** Rust/GPUI workspace attach to `herdr-core`. |
| **IDE** | None | No integrated code editor, Tree-sitter index, or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

### Hidden Flags, Environment Variables, and Wrappers

* **Daemon CLI pair:** `herdr` and `hc` drive `herdr-core` panes, wait on agent state transitions, and script multi-host SSH workspaces over local sockets.
* **Companion ecosystem:** Separate repos host `herdr-app`, **Sheprd** (Rust/GPUI desktop workspace), and `herdr-plugin` add-ons such as `persiyanov/herdr-reviewr`.

---

## Core Concepts and Technical Mechanisms

* **Persistent daemon (`herdrdev/herdr-core`):** Runs `herdr-core` in `Rust` under `Apache-2.0` outside terminal windows so `PTY` sessions survive dropped `SSH` links.
* **Dual CLI control (`herdr` and `hc`):** Exposes `herdr` and `hc` commands to spawn panes, send prompts, and wait on state transitions.
* **Local socket API:** Routes `CLI` and peer-agent requests to `herdr-core` over a local socket for programmatic pane coordination.
* **Agent lifecycle states:** Marks each sidebar pane as `working`, `blocked`, or `idle` to surface input and permission prompts.
* **Terminal UI (`Ratatui`):** Renders split panes, workspace groups, and `tmux`-style keybindings inside the `herdrdev/herdr` `TUI` client.
* **Multi-host SSH views:** Combines local agent panes and remote `SSH` sessions inside grouped terminal workspaces.
* **Native desktop shell (`herdrdev/herdr-app`):** Connects the standalone `herdr-app` desktop client to `herdr-core` for graphical workspace control.
* **Sheprd GPUI client (`sheprd-labs/sheprd`):** Pairs `herdr-core` with the **Sheprd** `GPUI` desktop app for sidebar layouts and `Git` worktree views.
* **Topic-based plugin system (`herdr-plugin`):** Extends workspace panes through community repositories tagged under the `herdr-plugin` topic.
* **Diff review plugin (`herdr-reviewr`):** Adds a syntax-colored diff pane via `persiyanov/herdr-reviewr` and routes line comments back to the active agent.
* **Boundary and target scope:** Operates without default-deny `Cedar` socket policies, `LSP` integration, or `wasm32` browser targets.

```mermaid
flowchart LR
    Tui["Ratatui TUI / herdr-app / Sheprd (GPUI)"] --> Core["herdr-core Daemon (Rust, Apache-2.0)"]
    Cli["herdr / hc CLI + Socket API"] --> Core
    Core --> Pty["Persistent PTYs (working / blocked / idle)"]
    Core --> Ssh["Multi-Host SSH Workspaces"]
    Core --> Rev["herdr-reviewr Diff Plugin"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.5` (`pushed 2026-12-05`, `55,973` stars, `Apache-2.0`):** Pairs the Rust `herdr-core` / `hc` background runtime and `Ratatui` TUI with companion `herdr-app`, **Sheprd** (Rust/GPUI desktop), and `herdr-plugin` add-ons (`persiyanov/herdr-reviewr`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Plugin / State | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Core CLI & socket** | `herdr`, `hc` | Spawns panes, sends prompts, waits on state changes | `srx pty` + `srx-proto` UDS |
| **Sidebar lifecycle states** | `working`, `blocked`, `idle` | Marks panes awaiting input or approval | `OSC 7501` + hook fusion |
| **TUI navigation** | tmux-style keybindings | Splits panes and groups local/SSH workspaces | `srx-tui` non-colliding chords |
| **Desktop & review add-ons** | `herdr-app`, `Sheprd`, `herdr-reviewr` | Separate GUI and diff-comment plugin repos | Unified `srx-ui` + inline review |

---

## Developer Workflow Analysis

1. **Daemon start:** Developer starts persistent `herdr-core` so PTYs survive dropped SSH connections and client restarts.
2. **Multi-host grouping:** Developer groups local and remote SSH panes inside the `Ratatui` TUI (or **Sheprd** GPUI desktop).
3. **State triage:** Sidebar marks each agent `working`, `blocked`, or `idle` so operators respond to input requests promptly.
4. **Diff feedback:** Developer opens `persiyanov/herdr-reviewr`, leaves line comments, and sends feedback straight back to the owning agent pane.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `55,973` GitHub stars (`herdrdev/herdr`, release `v0.9.5`, pushed `2026-12-05`).
* **Daemon RSS:** Exact `herdr-core` baseline idle RSS versus Sharbh `srx-pty` (`<15 MB`) remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Socket boundary:** Agent-accessible local socket API lacks default-deny `Cedar` capability policies and per-pane OS sandbox wrappers.
* **Fragmented repos (pain point):** Daemon, TUI, `herdr-app`, **Sheprd**, and plugins ship across separate repositories with uneven release cadences.

---

## Architectural Trade-offs and Limitations

* **Fragmented client stack:** Process ownership, TUI, `herdr-app`, **Sheprd**, and plugins live in separate repos with uneven UX and release cadences.
* **No IDE or VCS core:** Herdr manages terminal panes only. It omits an integrated `ropey` editor, `ChangeId` stacked diffs, and native CoW worktrees.
* **Weak isolation boundary:** Socket API access lacks default-deny `Cedar` capability policies and OS sandbox wrappers per agent pane.
* **No web, mobile, tablet, or TV clients:** Remote supervision requires SSH access to the TUI or a desktop app link.
* **No blind verification loop:** Agent self-report and manual `herdr-reviewr` comments lack blind `srx-oracle` proofs, property tests, or SARIF gates.

---

## SWOT Analysis

* **Strengths:** Persistent Rust `herdr-core` daemon, clear `working`/`blocked`/`idle` agent states, agent-native socket API, multi-host SSH views, active **Sheprd**/`herdr-reviewr` ecosystem, `Apache-2.0`, and `55,973` stars (`v0.9.5`).
* **Weaknesses:** Fragmented across separate repos (`herdr`, `herdr-app`, **Sheprd**, plugins); weak socket `Cedar`/sandbox isolation; missing IDE editor, CoW VCS, and Web/Mobile/Tablet/TV clients.
* **Opportunities:** Unifies daemon, `Ratatui` TUI, `gpui` Desktop, inline review, and `OSC 7501` states inside one hardened `MIT` workspace ([ADR-0001](../../adr/0001-ui.md), [ADR-0005](../../adr/0005-vt.md)).
* **Threats:** Unrestricted pane-to-pane socket control lets a compromised agent spawn or steer peer panes unchecked.

---

## Competitive Positioning and TCO

| Dimension | Herdr (`v0.9.5`) | Sharbh `srx-pty` + `srx-ui` |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Idle footprint | Rust `herdr-core` (`unmeasured`) | Target `<15 MB` `srx-pty` base |
| Repo structure | Split daemon / app / Sheprd / plugins | Single unified Rust workspace |
| Socket auth | Local socket API (no `Cedar`) | Partitioned UDS + `Cedar` (`ADR-0007`) |
| Diff review | External `herdr-reviewr` plugin | Built-in `srx-vcs` + inline review |
| Surface reach | CLI, TUI, companion Desktop | All 6 surfaces incl. Web/Mobile/TV |

* **Operational TCO:** Shipping daemon, TUI, Desktop, and review together eliminates cross-repo release skew and plugin version drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SSH multiplexer engineer:** Wants persistent local and remote agent panes marked clearly as `working`, `blocked`, or `idle`.
* **Desktop operator:** Wants a fast GPUI workspace with integrated diff comments instead of juggling separate repos (`Sheprd`, `herdr-reviewr`).
* **Security engineer:** Wants capability-scoped socket APIs and OS sandboxes wrapping every spawned agent pane.
* **Switching costs:** Low; migrating from Herdr keeps Rust performance and tmux-style navigation while gaining built-in diffs, sandboxing, and mobile steering.

---

## STRIDE Threat Model

| Category | Risk in Herdr (`v0.9.5`) | Mitigation in Sharbh (`srx-pty` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Local peer sends prompts to agent socket unchecked | Partitioned UDS + `SO_PEERCRED` + cap token |
| **Tampering** | Compromised pane steers peer pane freely | Default-deny `Cedar` spawn/send policies |
| **Repudiation** | Ad-hoc socket prompts lack signed history | Log pane spawns and prompts in `srx-audit.db` |
| **Information Disclosure** | Peer pane reads output from another workspace | Per-pane OS sandbox + scoped handles |
| **Denial of Service** | Unbounded pane spawning exhausts host RAM | `srx-pty` leases + worker quotas (`ADR-0005`) |
| **Elevation of Privilege** | Agent-native socket spawns unconfined shell | Enforce `Cedar` + Seatbelt / Landlock |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Companion repo version skew | `Sheprd` or plugin breaks on upgrade | Medium | Socket API mismatch | Unified workspace + N-1 `proto_minor` |
| Unrestricted socket spawn | Rogue agent forks many panes | High | Quota / `Cedar` alert | Partitioned UDS + spawn policy gate |
| Missing editor/VCS core | Constant app switching | Low | Terminal-only workflow | Native `srx-editor` + `srx-vcs` (`ADR-0001`) |
| Dropped SSH link | Lost live terminal view | Low | Reconnect event | Persistent `srx-pty` actor + replay |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-agent terminal engineers and SSH multiplexer operators who coordinate parallel coding agents across local and remote hosts. |
| **Positioning & Messaging** | Positions `Herdr` (`v0.9.5`) as an agent-native persistent Rust daemon (`herdr-core` / `hc`) that tracks `working`, `blocked`, and `idle` panes across `Ratatui` TUI and GPUI (`Sheprd`). |
| **Distribution & Acquisition Channels** | Massive GitHub cluster (`herdrdev/herdr` at `56,076` stars across `5` companion repos: `herdr`, `herdr-core`, `herdr-app`, `sheprd-labs/sheprd`, `persiyanov/herdr-reviewr`) and `herdr-plugin` topics. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` (`$0`) daemon, TUI, and companion apps. Commercial hosts, enterprise tiers, and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | tmux users adopt persistent `herdr-core` and `hc` socket commands for resilient SSH agent sessions, then layer companion `Sheprd` GPUI and `herdr-reviewr` diff plugins. |
| **Ecosystem, Partnerships & Moats** | Agent-native socket API (`working`/`blocked`/`idle`), multi-host SSH views, and companion GPUI/diff plugins (`Sheprd`, `herdr-reviewr`) fuel rapid developer adoption. |
| **Retention, Expansion & Risks** | Multi-host scripts bind workflows. Fragmented `5`-repo release drift, weak socket `Cedar`/sandbox rules, and absent editor, CoW VCS, and mobile/web surfaces create churn risks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams hit by version skew across `herdr`, `herdr-app`, `Sheprd`, and `herdr-reviewr`, or security teams who flag unrestricted pane-to-pane socket spawns.
* **Migration & proof-of-value motion:** Consolidate daemon, `srx-tui` (`Ratatui`), `srx-ui` (`gpui`), `srx-editor`, `srx-vcs` CoW worktrees, and `srx-oracle` onto `<15 MB` `srx-pty` and `srxd`. Enforce `OSC 7501` states, `Cedar` UDS gates, and `srx-audit.db` (`ADR-0001`, `ADR-0005`, `ADR-0007`).
* **Counter-messaging:** Replace `5` split repos and un-sandboxed sockets with one `MIT` Rust workspace across all six surfaces, typed `srx-kernel` DAGs, and built-in `ChangeId` stacked diffs.

---

## How Sharbh Surpasses or Uses This

### What Makes Herdr Effective Today

* Replaces raw `tmux` text streams with an agent-aware Rust daemon that tracks `working`, `blocked`, and `idle` states.
* Exposes a clean CLI and socket API so agents spawn peer panes and coordinate work directly.
* Shows practical community extensions through **Sheprd** and `persiyanov/herdr-reviewr`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single `MIT` stack across six surfaces:** Sharbh ships one Rust workspace (`srxd`, `srx`, `srx-ui`) for CLI, TUI, Desktop, Web, Mobile, Tablet, and TV ([ADR-0001](../../adr/0001-ui.md)).
* **Hardened crash-isolated PTY daemon:** `srx-pty` (`<15 MB` base RSS) enforces default-deny `Cedar` policies, seccomp or Seatbelt sandboxes, and signed IPC sockets ([ADR-0005](../../adr/0005-vt.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Built-in review and VCS stack:** `srx-vcs` provides CoW worktrees and `ChangeId` stacked diffs. Native inline review replaces add-on plugins such as `herdr-reviewr`.
* **Typed orchestration DAG:** `srx-kernel` tracks structured Task DAG IR, budgets, approvals, and blind `srx-oracle` checks instead of ad-hoc socket text prompts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Split maintenance across daemon, TUI, desktop shell, third-party GUI clients, and external review plugins.
* Terminal-only scope that forces users to stitch external editors, diff tools, and sandboxes together.
* Unrestricted pane-to-pane socket control without capability-scoped authorization.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Herdr, Sheprd, or `herdr-reviewr`.

---

## Primary Sources

* [herdrdev/herdr GitHub Repository](https://github.com/herdrdev/herdr)
* [Herdr Releases (`v0.9.5`)](https://github.com/herdrdev/herdr/releases)
* [sheprd-labs/sheprd Companion Client](https://github.com/sheprd-labs/sheprd)

---

## Cross-References

* [Zellij Dossier](../zellij/README.md)
* [dmux Dossier](../dmux/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
