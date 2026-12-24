# cmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [manaflow-ai/cmux](https://github.com/manaflow-ai/cmux)
* **Access & License:** Strong copyleft, **GPL-3.0-or-later** *(previously `AGPL-3.0`; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** `Swift` / `AppKit` (macOS 14+ only) embedding Zig-based `libghostty` + `WebKit` pane + Unix-socket JSON-RPC API + companion iOS app
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **cmux** (`manaflow-ai/cmux`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `manaflow-ai/cmux` | SPDX `NOASSERTION` | release `v0.65.2.2` | stars `29,262` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`cmux` (`v0.65.2.2`) is a native macOS terminal emulator and agent multiplexer built in `Swift`/`AppKit` atop `libghostty`. It targets developers running parallel coding agents (`Claude Code`, `Codex`, `Aider`, `Gemini CLI`, `OpenCode`) who suffer "wall-of-panes" blindness.

* **Vertical workspace telemetry sidebar:** Replaces bare tab titles with live per-workspace Git branch, PR status, working directory (`cwd`), and open listening TCP ports.
* **Smart notification rings:** Draws color-coded pane borders/rings surfacing agent state (blue for awaiting input, green on completion, red on error).
* **Global unread jump (`Cmd+Shift+U`):** Jumps across workspaces straight to the next pane awaiting human input, mirroring chat unread indicators.
* **`libghostty` GPU rendering:** Embeds Ghostty's Zig rendering core directly (reading `~/.config/ghostty/config`) for native speed, ligatures, and Kitty graphics without Electron.
* **Scriptable embedded `WebKit` pane:** Splits a browser preview beside terminals, supports importing cookies/sessions from 20+ browsers, and exposes a scriptable control API.
* **`cmux ssh` remote workspaces:** Launches remote workspaces where split browser panes route through the remote network (`localhost` works naturally) with drag-and-drop `scp` uploads.
* **Claude Code Teams (`cmux claude-teams`):** Spawns native teammate splits automatically with sidebar tracking from one command.
* **Unix-socket JSON-RPC API and CLI:** Lets scripts and agents create workspaces, split panes, send keystrokes, read terminal text, and post notifications.
* **Session restore:** Recovers workspace layouts, directories, and supported agent resume hooks (`Codex`, `Claude Code`, `OpenCode`) across relaunches.
* **Companion iOS app:** Mirrors Mac terminal sessions and agent notifications to iPhone/iPad over LAN or `Tailscale` (beta/Pro ecosystem).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `cmux` CLI drives workspaces, splits, notifications, browser panes, `cmux ssh`, and `cmux claude-teams`. |
| TUI | None | Native macOS `AppKit` graphical app only; no headless TUI multiplexer. |
| Desktop GUI | Full | macOS 14+ native `Swift`/`AppKit` + `libghostty` + `WebKit`; no Linux or Windows build. |
| IDE | None | Terminal multiplexer with embedded browser, not a full LSP/DAP code editor. |
| Web | None | No browser-hosted ADE; embeds `WebKit` locally as a pane. |
| Mobile | Partial | Companion iOS app mirrors sessions and alerts over LAN/`Tailscale` (TestFlight/Pro). |
| Tablet | Partial | iPad supported through companion iOS app mirroring. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Ghostty config reuse:** Reads `~/.config/ghostty/config` directly for fonts, themes, and keybinding ergonomics.
* **Global unread shortcut:** `Cmd+Shift+U` jumps immediately across workspaces to the next blocked or unread agent pane.
* **Remote workspace helper:** `cmux ssh` tunnels remote browser previews transparently and handles drag-and-drop `scp` file transfers.
* **License transition note:** Moved from `AGPL-3.0` to `GPL-3.0-or-later`; GitHub API returns `NOASSERTION`, requiring manual notice verification.

---

## Architecture

```mermaid
flowchart LR
  App["cmux macOS App (Swift / AppKit, GPL-3.0-or-later)"] --> Ghost["Embedded libghostty (Zig GPU Grid)"]
  App --> Web["Embedded WebKit Pane (Imported Cookies)"]
  App --> Side["Vertical Telemetry Sidebar (Branch / PR / Ports / Rings)"]
  App --> Sock["Local Unix-Socket JSON-RPC + CLI"]
  Sock --> Remote["cmux ssh + Companion iOS Mirror"]
```

* Embedding `libghostty` gives fast macOS GPU rendering, yet tying PTY lifetimes and browser cookies inside one `Swift`/`AppKit` process limits resilience and cross-platform reach.

---

## Release Notes and Feature Evolution

* **License transition (`AGPL-3.0` to `GPL-3.0-or-later`):** Moved to `GPL-3.0-or-later`; GitHub API reports `NOASSERTION`, blocking code reuse in Sharbh's `Apache-2.0` core.
* **`v0.65.2.2` (`pushed 2026-12-20`, `29,252` stars):** Pairs `Swift`/`AppKit` + `libghostty` with `cmux ssh` remote workspaces, `cmux claude-teams` teammate splits, session restore hooks (`Codex`, `Claude Code`, `OpenCode`), and the companion iOS mirror app.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Terminal visual config** | `~/.config/ghostty/config` | Reused directly for fonts, themes, and padding | Typed `.srx/config.toml` |
| **App settings** | `~/.config/cmux/cmux.json`, `Cmd+,` | Workspace layout, rules, and custom triggers | `srx-ui` settings pane |
| **Unix socket path & mode** | `/tmp/cmux.sock`, `CMUX_SOCKET_PATH`, `CMUX_SOCKET_MODE` | `cmuxOnly` default, `allowAll`, or `off`; newline JSON RPC | Partitioned `client`/`worker`/`admin` UDS |
| **Automation CLI** | `cmux ping`, `capabilities --json`, `list-workspaces`, `new-workspace`, `select-workspace`, `notify`, `custom-commands` | 1:1 CLI wrapper over local Unix socket | `srx` CLI over `srx-proto` |
| **Remote & team helpers** | `cmux ssh`, `cmux claude-teams` | Routes browser preview through remote host; spawns teammate splits | `srx-pty` + `srx-orchestrator` |
| **Global shortcuts** | `Cmd+Shift+U`, `Cmd+Shift+P` | Jumps to next unread/blocked agent pane; command palette | `srx-ui` blocked-agent jump |

---

## Developer Workflow Analysis

1. **Workspace launch:** Developer opens `cmux` reading `~/.config/ghostty/config` and groups parallel agents into sidebar workspaces showing Git branch, PR status, `cwd`, and open TCP ports.
2. **Unread triage:** When background agents turn blue (waiting), green (done), or red (error), developer presses `Cmd+Shift+U` to jump directly to the next blocked pane.
3. **Scripted control and remote preview:** Scripts call `cmux notify` or `cmux list-workspaces --json` via `CMUX_SOCKET_MODE=cmuxOnly`; `cmux ssh` tunnels remote browser previews alongside drag-and-drop `scp` uploads.
4. **Session restore:** On relaunch, `cmux` restores workspace layouts, directories, and supported agent resume hooks across macOS and companion iOS mirroring.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `29,252` GitHub stars, release `v0.65.2.2`, pushed `2026-12-20`, GitHub API SPDX `NOASSERTION` (`GPL-3.0-or-later`).
* **Platform coverage:** macOS 14+ only; zero native Linux or Windows builds.
* **Benchmark note:** Sharbh contains no measured idle-RSS or latency benchmark comparing `cmux` `v0.65.2.2` against `srx-pty` + `srx-ui`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0-or-later` copyleft:** Strictly blocks code reuse, vendoring, or linking inside Sharbh's `MIT` pure-Rust core.
* **macOS-only lock-in:** `Swift`/`AppKit` excludes Linux workstations and headless CI/SSH environments natively.
* **App-restart PTY fragility:** App updates or crashes can send `SIGHUP` to app-bound child PTYs; sleeping or closing the laptop halts local agents unless remote-hosted.
* **Browser cookie + socket exposure:** Importing cookies from 20+ browsers into a `WebKit` pane accessible from local automation sockets widens prompt-injection and credential-exfiltration blast radius.
* **No integrated editor, sandboxing, or merge queue:** Lacks `ropey`/LSP editing, OS sandboxing (`Landlock`/microVM), `Cedar` policies, and blind holdout verification (`srx-oracle`).

---

## SWOT Analysis

* **Strengths:** Crisp vertical telemetry sidebar (branch, PR, `cwd`, TCP ports), notification rings, `Cmd+Shift+U` unread jump, `libghostty` GPU rendering, `cmux ssh`, and `29,252` stars (`v0.65.2.2`).
* **Weaknesses:** **`GPL-3.0-or-later` copyleft (SPDX `NOASSERTION`)** blocks code reuse; macOS 14+ `Swift`/`AppKit` lock-in; app-restart `SIGHUP` PTY loss; browser-cookie exposure via local socket.
* **Opportunities:** Clean-room pure-Rust sidebar + `OSC 7501` rings run cross-platform on macOS and Linux inside crash-proof `srx-pty` ([ADR-0001](../../adr/0001-ui.md), [ADR-0005](../../adr/0005-vt.md)).
* **Threats:** Importing cookies from 20+ browsers into a `WebKit` pane reachable from local sockets widens credential-exfiltration blast radius.

---

## Competitive Positioning and TCO

| Dimension | `cmux` (`v0.65.2.2`) | Sharbh `srx-ui` + `srx-pty` |
| --- | --- | --- |
| Primary license | `GPL-3.0-or-later` (`NOASSERTION`) | Clean-room `MIT` core |
| Idle footprint | `Swift`/`AppKit` + `libghostty` + `WebKit` | Target `<15 MB` `srx-pty` base |
| OS coverage | macOS 14+ only | macOS, Linux, Windows, Web, Mobile |
| PTY persistence | App-bound (update `SIGHUP` risk) | Daemon-owned + `prepareHandover` |
| Socket isolation | `/tmp/cmux.sock` (`CMUX_SOCKET_MODE`) | Partitioned UDS + `Cedar` (`ADR-0007`) |
| Browser cookie boundary | 20+ browser imports in pane | Out-of-process `MCP`/`CDP` airlock |

* **Compliance and platform TCO:** Building a clean-room `MIT` Rust sidebar removes `GPL-3.0` obligations and supports Linux and SSH workstations natively.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Parallel-agent engineer:** Wants live branch, PR, port, and blocked-ring telemetry eliminating "wall-of-panes" tab hunting.
* **Mixed-OS team:** Wants identical workspace navigation on Linux and macOS instead of macOS-only `AppKit`.
* **Security engineer:** Wants terminal automation sockets isolated from personal browser cookies.
* **Switching costs:** Low; Sharbh preserves `Cmd+Shift+U`-style unread jumps and telemetry sidebars while removing macOS and `GPL-3.0` lock-in.

---

## STRIDE Threat Model

| Category | Risk in `cmux` (`v0.65.2.2`) | Mitigation in Sharbh (`srx-pty` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Local peer targets `/tmp/cmux.sock` if `allowAll` | Partitioned UDS + `SO_PEERCRED` + cap token |
| **Tampering** | Script sends keystrokes to unintended pane | Default-deny `Cedar` send/spawn policy |
| **Repudiation** | Automated CLI control lacks signed log | Append-only `srx-audit.db` |
| **Information Disclosure** | Imported cookies exposed to socket-driven `WebKit` | Isolated out-of-process `MCP`/`CDP` browser |
| **Denial of Service** | App update sends `SIGHUP` to live agents | Persistent `srx-pty` + N-1 handover (`ADR-0005`) |
| **Elevation of Privilege** | Combined browser + socket widens injection impact | Airlock cookies away from terminal sockets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| App upgrade sends `SIGHUP` | All live agent PTYs killed | High | Child exit on restart | Daemon-owned `srx-pty` (`ADR-0005`) |
| Cookie leak via `WebKit` pane | Account/session theft | High | Browser/socket policy check | Out-of-process `MCP`/`CDP` airlock |
| `GPL-3.0` code enters core | `MIT` license violation | High | CI / SPDX `NOASSERTION` audit | Strict clean-room study; zero copy |
| Linux developer blocked | Missing native client | Medium | OS support gap | Cross-platform `gpui` `srx-ui` (`ADR-0001`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS developers who supervise parallel CLI agents (`Claude Code`, `Codex`, `Aider`, `OpenCode`) and suffer "wall-of-panes" blindness. |
| **Positioning & Messaging** | Native `Swift`/`AppKit` terminal on `libghostty` pairs a branch/PR/port sidebar, notification rings, `Cmd+Shift+U` jumps, and `WebKit` splits. |
| **Distribution & Acquisition Channels** | Viral GitHub repository (`29,262` stars, `v0.65.2.2`), `cmux.com`, macOS releases, and TestFlight companion iOS builds. |
| **Pricing, Packaging & Monetization** | Open-source `GPL-3.0-or-later` (`NOASSERTION`) Mac app (`$0` core) paired with a Pro/TestFlight iOS mirroring ecosystem (`Undisclosed` Pro tier). |
| **Sales Motion & Adoption Loop** | Ghostty users reuse `~/.config/ghostty/config`, adopt `Cmd+Shift+U` unread triage and `cmux ssh`, and add iOS LAN/`Tailscale` mirroring. |
| **Ecosystem, Partnerships & Moats** | Embedded `libghostty` speed, `cmux claude-teams`, and cookie imports across 20+ browsers build strong personal Mac habit loops. |
| **Retention, Expansion & Risks** | Sidebar telemetry keeps daily users; `GPL-3.0-or-later` (`NOASSERTION`), macOS-only `AppKit`, app-restart `SIGHUP` drops, and cookie exposure block teams. |

### Sharbh Counter-GTM Playbook

* Displace `cmux` across mixed Linux/macOS orgs blocked by `Swift`/`AppKit` lock-in, `GPL-3.0-or-later` (`NOASSERTION`) rules, update `SIGHUP` drops, and cookie exposure.
* Replicate branch/`ChangeId`/port sidebars, `OSC 7501` status rings, and `Cmd+Shift+U` jumps inside cross-platform `MIT` `srx-ui` + daemon `srx-pty` (`<15 MB`, `ADR-0001`, `ADR-0005`).
* Replace `/tmp/cmux.sock` and shared `WebKit` cookie panes with partitioned `SO_PEERCRED` sockets, `Cedar` rules, and out-of-process `MCP`/`CDP` airlocks (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Surfaces branch, PR status, `cwd`, and listening ports inside one crisp vertical sidebar eliminating tab-hunting across parallel agents.
* Attention rings and `Cmd+Shift+U` global unread jump solve "wall-of-panes" blindness cleanly.
* `libghostty` integration and `cmux ssh` deliver responsive macOS UX.

### How Sharbh Outperforms or Uses It
* **Cross-platform pure-Rust sidebar:** Clean-room implements the vertical priority sidebar inside `srx-ui` on both macOS and Linux using live `gix` branch/`ChangeId` reads, `srx-pty` port inspection, optional PR adapters, and `OSC 7501` (`state=blocked:kind=...`, `done`, `error`) badges ([ADR-0001](../../adr/0001-ui.md)).
* **Update- and crash-proof PTY daemon:** Runs every shell inside `srx-pty` (`<15 MB` base RSS, N-1 `proto_minor` skew, `prepareHandover`) so UI updates, crashes, and reconnects never `SIGHUP` live agents ([ADR-0005](../../adr/0005-vt.md)).
* **Partitioned sockets + cookie airlock:** Separates `client`, `worker`, and `admin` Unix sockets with `SO_PEERCRED`/`LOCAL_PEERCRED` + `LOCAL_PEERPID`, per-launch capability tokens, and `Cedar` policies. Browser previews isolate cleanly behind out-of-process `MCP`/`CDP` bridges—never exposing personal cookies to terminal sockets ([ADR-0007](../../adr/0007-sandbox.md)).
* **Permissive `MIT` core:** Zero `GPL-3.0-or-later` source code, prompts, templates, or `Swift`/`AppKit` lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `GPL-3.0-or-later` copyleft code inside Sharbh's `MIT` codebase.
* No macOS-only `Swift`/`AppKit` architecture excluding Linux developers.
* No app-update `SIGHUP` loss of running agent PTYs or ambient browser-cookie exposure.

---

## Primary Sources

* [manaflow-ai/cmux GitHub repository](https://github.com/manaflow-ai/cmux)
* [cmux official website](https://cmux.com/)
* [manaflow-ai/cmux releases (v0.65.2.2)](https://github.com/manaflow-ai/cmux/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
