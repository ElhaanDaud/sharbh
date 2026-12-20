# cmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [manaflow-ai/cmux](https://github.com/manaflow-ai/cmux)
* **Access & License:** Open-source, **GPL-3.0-or-later**
* **Language / Stack:** Swift/AppKit (macOS-only) + `libghostty` + WebKit
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **cmux** (`manaflow-ai/cmux`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `manaflow-ai/cmux` | SPDX `NOASSERTION` | release `v0.65.2.2` | stars `29,252` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Vertical Workspace Telemetry Sidebar:** Replaces plain tab titles with a live vertical workspace list surfacing per-workspace git branch, PR status, current working directory (`cwd`), and active listening TCP ports.
* **Blocked-Agent Notification Rings:** Draws high-contrast visual notification rings and tab highlights whenever a background coding agent pauses for approval, asks a question, hits an error, or finishes work.
* **Embedded Scriptable WebKit Pane:** Places a split WebKit browser pane inside the workspace (supporting cookie/session import) so developers and agents can preview local servers or inspect docs side-by-side with terminals.
* **Unix-Socket JSON-RPC Control API:** Exposes a local Unix domain socket + CLI allowing scripts and coding agents to query state, drive notifications, manage workspaces, and interact with browser/terminal panes.
* **Native macOS GPU Rendering:** Swift/AppKit macOS frontend embedding Zig-based `libghostty` (reading `~/.config/ghostty/config`) for Kitty graphics and ligature rendering, paired with a companion iOS app.

---

## Architectural Trade-offs & Limitations

* **GPL-3.0-or-Later Copyleft License:** Previously AGPL-3.0 and now **GPL-3.0-or-later** — strictly incompatible with code reuse or linking inside Sharbh's `MIT` core.
* **macOS-Only Platform Boundary:** Built with Swift/AppKit targeting macOS 14+ with no native Linux or Windows builds.
* **Fragile App-Restart PTY Persistence:** Live child PTYs can be disrupted during app updates or restarts that send `SIGHUP` to child processes; closing or sleeping the laptop also halts local agents unless hosted remotely.
* **Ambient Socket & Browser Risk:** Importing real browser cookies into an embedded WebKit pane accessible over a local automation socket expands prompt-injection and credential-exfiltration exposure unless strictly airlocked from agent sandboxes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Surfaces the exact telemetry developers need when supervising parallel agents — git branch, PR status, `cwd`, and listening ports — inside one scannable vertical sidebar.
* Uses crisp attention rings/highlights so blocked or completed agents never hide silently in background tabs.
* Provides a local Unix-socket JSON-RPC control surface and embeds `libghostty` for fast terminal rendering.

### How Sharbh Outperforms or Uses It
* **Cross-platform clean-room sidebar in pure Rust:** Sharbh independently implements the vertical priority sidebar inside `srx-ui` across both macOS and Linux, pulling live git branch/`ChangeId` state from `srx-vcs` (`gix` read path), listening ports from `srx-pty` process inspection, PR/check status from optional `Interop` adapters, and blocked-agent attention badges from **OSC 7501** (`state=blocked:kind=...`, `done`, `error`).
* **Crash- and update-proof PTY survival:** Unlike cmux's app-bound PTY lifetime (`SIGHUP` on updates), Sharbh runs every shell inside `srx-pty` (`<15 MB` base RSS, N-1 `proto_minor` skew, `prepareHandover`), so UI upgrades, crashes, and reconnects never kill live agent processes.
* **Hardened Unix-socket RPC & cookie airlock:** Sharbh partitions `client`, `worker`, and `admin` Unix domain sockets with kernel peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`), per-launch capability tokens, and `Cedar` policies. Browser/QA previews run through explicit out-of-process MCP/CDP bridges isolated from untrusted agent environments — never exposing personal browser cookies to arbitrary terminal sockets.
* **Zero copyleft contamination:** Pure-Rust `MIT OR Apache-2.0` implementation with zero GPL-3.0 code or Swift/AppKit platform lock.

### Structural Weaknesses Sharbh Refuses to Inherit
* **GPL-3.0-or-later** copyleft licensing incompatible with permissive distribution.
* macOS-only Swift/AppKit lock-in excluding Linux workstations and remote SSH workflows.
* App-update `SIGHUP` disruption of running agent PTYs and ambient browser-cookie exposure to local automation sockets.
* Clean-room boundary: zero GPL-3.0 source code, prompts, templates, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
