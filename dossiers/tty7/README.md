# tty7

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [l0ng-ai/tty7](https://github.com/l0ng-ai/tty7)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Pure **Rust** client-server, Zed **`gpui`** frontend, customized **`alacritty_terminal`** VT core, **`russh`** native SSH/SFTP
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`tty7`** (`l0ng-ai/tty7`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `l0ng-ai/tty7` | SPDX `Apache-2.0` | release `v26.10.0` | stars `1,618` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Exposes `tty7` CLI commands letting users and AI agents drive panes programmatically. |
| **TUI** | None | Focused on the `gpui` desktop client; no terminal-based SSH multiplexer UI exists. |
| **Desktop GUI** | Native | Cross-platform Rust and `gpui` window attached to a persistent background daemon. |
| **IDE** | None | Ships a multi-line `CmdEditor` for shell prompts, not a source editor or LSP host. |
| **Web** | None | No browser client or `wasm32` build ships upstream. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent lifecycle badges:** Tracks `Claude Code` and `Codex` panes with `working`, `needs input`, and `done` status indicators.
* **Conversation fork:** Splits panes and forks active agent sessions straight inside the terminal workbench.
* **Multi-line `CmdEditor`:** Adds multi-line shell composition, history ghost text, and explained tab completions.
* **Pure-Rust `russh` remote links:** Provides native SSH, port forwarding, and SFTP without spawning external OpenSSH binaries.

---

## Core Concepts & Technical Mechanisms

`tty7` (`l0ng-ai/tty7`, `1,614` stars) is an `Apache-2.0` pure-Rust persistent terminal workbench (`v26.10.0`) combining a crash-surviving daemon, `gpui` GPU frontend, customized `alacritty_terminal` VT core, built-in `russh` SSH/SFTP, `CmdEditor`, and agent pane scripting.

* **Persistent background daemon:** Owns PTYs, shells, and pane layouts independently so sessions survive closed windows and host reboots.
* **GPU rendering (`gpui` + `alacritty_terminal`):** Pairs Zed `gpui` frame speed with a customized `alacritty_terminal` VT parser.
* **Native SSH & SFTP (`russh`):** Manages remote workspaces, port forwards, and file transfers in pure Rust without external OpenSSH.
* **Agent status badges:** Surfaces `working`, `needs input`, and `done` states for `Claude Code`, `Codex`, and similar CLI agents.
* **Pane scripting (`tty7` CLI):** Lets humans and agents create splits, send input, and fork active agent conversations programmatically.
* **Multi-line `CmdEditor`:** Replaces raw single-line shell entry with multi-line editing, history ghost text, and explained tab completions.
* **Terminal-only boundary:** Omits a full `ropey` code editor, AST/`SCIP` index, `ChangeId` stacked diffs, and CoW worktrees.
* **Desktop-only client reach:** Lacks SSH TUI, Web (`wasm32`), Mobile, Tablet, and TV surfaces.
* **Upstream `gpui` coupling:** Visual layer tracks Zed `gpui` platform evolution and window-system constraints tightly.
* **No policy, proof, or collab plane:** Lacks `Cedar` capability policies on pane APIs, disposable sandboxes, blind `srx-oracle`, and CRDT peer sync.

```mermaid
flowchart LR
    CLI["tty7 CLI (Pane Scripting + Fork)"] --> Daemon["tty7 Persistent Daemon (PTYs / Shells / Panes)"]
    Daemon --> VT["Customized alacritty_terminal VT Core"]
    Daemon --> SSH["russh (Pure-Rust SSH / SFTP / Port Forwards)"]
    Daemon --> UI["gpui Desktop (CmdEditor + working / needs input / done)"]
    Sharbh["Sharbh srxd (Trait-Wrapped alacritty_terminal/russh + 6 Surfaces + Cedar)"] -.supersedes.-> Daemon
```

---

## Release Notes and Feature Evolution

* **`v26.10.0` (verified `2026-12-20`, `1,614` stars):** Active `Apache-2.0` CalVer release pushed `2026-12-19` with `russh` SSH/SFTP, `CmdEditor`, and agent status badges.
* **Pure-Rust discipline:** Avoids Electron, Node.js, Zig/C FFI, and external OpenSSH subprocesses.
* **Programmable UX:** Emphasizes CLI pane automation and conversation forking for agent workflows.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Persistent daemon | Lifecycle | Survives window close / reboot | `<15 MB` `srxd` + `srx-pty` |
| `alacritty_terminal` | VT core | Customized direct dependency | Wrapped behind first-party trait |
| `russh` | Remote | Pure-Rust SSH / SFTP / forwards | Trait-wrapped inside `srx-net` |
| `CmdEditor` | Shell input | Multi-line + ghost text + hints | Native prompt editor in `srx-ui` |
| `working`/`needs input`/`done` | Status | Agent pane state badges | Typed `OSC 7501` across 6 surfaces |
| `tty7` CLI scripting | Automation | Drives panes & forks sessions | `Cedar`-scoped `srx` daemon RPC |

---

## Developer Workflow Analysis

1. **Launch workbench:** Developer opens `tty7` (`gpui`), reattaching instantly to persistent local or `russh` remote panes.
2. **Compose & monitor:** Developer types complex commands in `CmdEditor` and watches `working`/`needs input`/`done` badges across agent splits.
3. **Script & fork:** `tty7` CLI splits panes or forks active agent sessions for side-by-side exploration.
4. **Sharbh upgrade:** `srxd` wraps `alacritty_terminal` and `russh` behind clean `Foundation` traits, extends parity across TUI, Web (`wasm32`), Mobile, Tablet, and TV, adds `srx-editor` + CoW worktrees, and gates pane scripting via `Cedar` (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,614` GitHub stars on `l0ng-ai/tty7`, release `v26.10.0`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Daemon & `gpui` RSS:** Verified idle memory footprint remains `Unmeasured`.
* **Reboot recovery fidelity:** Exact session restore coverage across active child processes remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Pure-Rust memory safety:** Using `alacritty_terminal` and `russh` avoids C/Zig terminal FFI and OpenSSH shell-wrapping risks.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `l0ng-ai/tty7` `v26.10.0` as of `2026-12-20`.
* **Unscoped pane-control API (pain point):** Programmatic `tty7` CLI access needs `Cedar` capability limits so untrusted agents cannot inject keystrokes into sibling panes.
* **Desktop-only client gap (pain point):** SSH-only hosts and mobile users lack TUI, Web, Mobile, Tablet, and TV interfaces.
* **No ADE/editor/proof layer (pain point):** Terminal-only scope leaves code editing, CoW worktrees, stacked diffs, and `srx-oracle` outside the workbench.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean pure-Rust architecture (`1,614` stars, `v26.10.0`, `Apache-2.0`); decoupled persistent daemon; `gpui` + `alacritty_terminal` + `russh`; `CmdEditor`; agent badges & conversation fork. |
| **Weaknesses** | Desktop-only client reach (no TUI, Web, Mobile, Tablet, TV); lacks `ropey` editor, `SCIP`, CoW worktrees, `ChangeId` diffs; no `Cedar` gating on pane scripting; no CRDT collab. |
| **Opportunities** | Adopting `CmdEditor` ergonomics and pure-Rust `russh` SSH/SFTP behind `Foundation` traits while adding six-surface parity, `srx-editor`, and `Cedar` policies. |
| **Threats** | Upstream `gpui` API churn impacting visual frontend maintenance; unscoped CLI pane injection risks in multi-agent sessions. |

### Strategic Takeaways

* **SO:** Wrap `alacritty_terminal` and `russh` strictly behind first-party `Foundation` traits so `srx-ui` stays decoupled from single-crate churn.
* **WO:** Deliver `CmdEditor`-style multi-line shell input, ghost text, and explained completions across both TUI and GPU surfaces.
* **ST:** Gate every programmatic pane-control RPC with `SO_PEERCRED` and `Cedar` policies so agents never inject into sibling panes unapproved.
* **WT:** Never bind a persistent pure-Rust PTY daemon exclusively to one desktop GUI client.

---

## Competitive Positioning and TCO

| Dimension | `tty7` (`v26.10.0`) | `Kaku` (`tw93/Kaku`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`, macOS only) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Pure Rust + `gpui` (`Unmeasured`) | WezTerm + Lua (macOS) | `<15 MB` `srxd` + native UI | Low native RSS |
| **Offline / Air-Gap** | Local + `russh` SSH | Local + `kaku remote` | Full `AirgapLocal` + `iroh` | Zero cloud needed |
| **Pane Scripting Auth** | CLI socket (no `Cedar`) | `kaku cli` | `SO_PEERCRED` + `Cedar` | Fail-closed IPC |
| **Surfaces** | CLI + Desktop GUI | CLI + Desktop (macOS) | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Systems Operator** | Keep local and `russh` SSH panes alive across restarts. | No SSH TUI or mobile client. | Low; standard SSH configs. | Six-surface `srxd` + `russh`. |
| **Agent Terminal Dev** | Spot `needs input` badges and fork sessions fast. | No `srx-editor`, diffs, or `Cedar` rules. | Low; standard CLI/VT habits. | Full ADE + `OSC 7501`. |
| **Security Engineer** | Stop one agent pane from scripting another. | Missing `Cedar` capability bounds. | Zero; native policy kernel. | `Cedar`-gated pane RPCs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue agent spoofs `done` / `needs input` badge. | Pane status tracking. | Authenticated `OSC 7501` boundary tokens. |
| **Tampering** | One pane uses `tty7` CLI to inject commands elsewhere. | Local user boundary. | Per-pane `Cedar` capability authorization. |
| **Repudiation** | Disputed scripted split or fork action. | Local pane history only. | Signed receipts inside `srx-audit.db`. |
| **Information Disclosure** | SFTP/SSH keys or scrollback leak locally. | Pure-Rust `russh` transit. | OS keychain vault + `srx-redact` options. |
| **Denial of Service** | Agent CLI spawns unbounded split panes. | Local host limits. | `srxd` Broker pane and PTY lease caps. |
| **Elevation of Privilege** | Forked agent pane runs unsandboxed commands. | Standard host shell perms. | `srx-sandbox` + `Cedar` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent injects keys into sibling pane** | High | Medium | Cross-session command execution | RPC audit | `Cedar` capability gate per target pane. |
| **Upstream `gpui` API breaks build** | Low | Medium | Delayed desktop release | CI failure | Trait-separated UI layers (`TUI`/`Web`/`gpui`). |
| **No TUI on SSH-only jump host** | Low | High | Remote operator blocked | Surface gap | Full `Ratatui` `srx-tui` parity. |
| **Host reboot loses active process RAM** | Medium | Medium | Child processes must restart | Restore prompt | Honest WAL state + command replay. |
| **Terminal-only lacks diff review** | Low | High | Context switch to IDE | UX friction | Integrated `srx-editor` + `ChangeId` diffs. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust-friendly terminal power users and multi-agent CLI developers on `Claude Code` or `Codex` who want persistent panes, `CmdEditor`, and native SSH. |
| **Positioning & Messaging** | Pure-Rust persistent terminal workbench (`v26.10.0`) that unites Zed `gpui`, `alacritty_terminal`, `russh` SSH/SFTP, agent status badges, and CLI scripting. |
| **Distribution & Acquisition Channels** | Open-source GitHub release stream (`l0ng-ai/tty7`, `1,618` stars, CalVer `v26.10.0`) aimed at terminal-centric desktop developers. |
| **Pricing, Packaging & Monetization** | Pure `Apache-2.0` open-source distribution (`$0` software price, `Undisclosed` commercial roadmap or enterprise plans). |
| **Sales Motion & Adoption Loop** | Developer self-serve adoption driven by crash-safe PTY daemons, multi-line `CmdEditor` prompts, and programmatic session forks. |
| **Ecosystem, Partnerships & Moats** | Zero Electron, Node.js, or OpenSSH subprocess overhead, native `russh` transport, and `working`/`needs input`/`done` badges for agent CLIs. |
| **Retention, Expansion & Risks** | Fast desktop feel meets zero SSH TUI, Web (`wasm32`), Mobile, Tablet, or TV surfaces, upstream `gpui` churn, and unscoped CLI pane injection risks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win teams who outgrow desktop-only terminal splitters when they need SSH TUIs, mobile/web approvals, integrated diff review, or `Cedar` isolation across agent panes.
* **Concrete migration & proof-of-value motion:** Keep pure-Rust speed via `<15 MB` `srxd`, trait-wrapped `alacritty_terminal` (`srx-pty`), and `russh` (`srx-net`, `ADR-0006`). Add six-surface `srx-ui` (`ADR-0001`), `CmdEditor` prompt UX, `OSC 7501` badges, `srx-editor`, CoW worktrees, and `SO_PEERCRED` + `Cedar` pane RPC gates.
* **Crisp counter-messaging:** Upgrade from a desktop-only terminal daemon to a full `MIT` pure-Rust ADE where PTY persistence, diffs, worktrees, and six-surface control run fail-closed.

---

## How Sharbh Surpasses or Uses This

### What Makes tty7 Effective Today

* Separates PTY lifetime from GUI windows with a clean pure-Rust daemon (`1,614` stars, `v26.10.0`).
* Combines `gpui` speed, `alacritty_terminal`, and built-in `russh` SSH/SFTP with zero OpenSSH subprocesses.
* Adds `CmdEditor` multi-line input, `working`/`needs input`/`done` badges, and CLI pane scripting/forking.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Full six-surface delivery:** Serves CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV from one `<15 MB` `srxd` daemon (`ADR-0001`).
* **Strict `Foundation` trait seams:** Wraps `alacritty_terminal` and `russh` behind first-party traits so core logic stays decoupled from single-crate churn.
* **Complete ADE + `Cedar` isolation:** Integrates `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, `srx-oracle` proofs, and `Cedar`-scoped pane control APIs (`ADR-0006`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Pure-Rust daemons bound solely to a desktop GUI with zero TUI, Web, or mobile clients.
* Terminal-only workflows omitting code editing, worktrees, stacked diffs, and verification gates.
* Agent pane-control APIs lacking capability-scoped authorization policies.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from `tty7`.

---

## Primary Sources

* [l0ng-ai/tty7 GitHub repository](https://github.com/l0ng-ai/tty7)
* [tty7 Releases (`v26.10.0`)](https://github.com/l0ng-ai/tty7/releases)
* [russh Pure-Rust SSH Crate](https://github.com/Eugeny/russh)

---

## Cross-References

* [Alacritty Dossier](../alacritty/README.md)
* [Zed Dossier](../zed/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
