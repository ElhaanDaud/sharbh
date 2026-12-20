# Rex (Superlogical)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [superlogical.com/rex](https://superlogical.com/rex) (free binary; waitlist removed in late 2026)
* **Access & License:** **Proprietary / Closed-Source** (free individual binary; embeds MIT `libghostty`; wire protocol undisclosed)
* **Language / Stack:** Native macOS/iOS/iPadOS frontend + cross-platform background daemon (macOS, Linux, Windows, FreeBSD) atop **`libghostty`** (Zig + C ABI)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `GA (waitlist removed)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `rex` automation CLI (`rex run`, `rex wait`, `rex capture`, JSON event streaming). |
| **TUI** | Partial | Headless remote server manages sessions; native clients attach over SSH or Tailscale. |
| **Desktop GUI** | Native (macOS) | GPU-accelerated client built on `libghostty`; Windows and Linux desktop GUIs undisclosed/unshipped. |
| **IDE** | None | Terminal and multiplexer surface only; no built-in code editor or LSP client. |
| **Web** | None | No browser or `wasm32` client shipped. |
| **Mobile** | Native (iOS) | First-party iOS companion attaches live to any local or remote Rex server. |
| **Tablet** | Native (iPadOS) | First-party iPadOS client attaches to active panes and splits. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Scriptable `rex` CLI primitives:** `rex run` launches processes in named splits on remote hosts, `rex wait` blocks until exit, `rex capture` extracts scrollback text, and JSON event streaming drives external agent loops.
* **Agent status protocol:** Uses `OSC 7501` escape sequences so running agents (`Claude Code`, `Codex`) report `working`, `idle`, `failed`, or `blocked` states to tab and sidebar badges.
* **Drag-and-drop file staging:** Dropping a file or screenshot uploads it to the remote host or container and injects the remote path into the active shell.
* **No official public SDK or wire schema:** Wire protocol between client and Rex server remains undocumented and closed.

---

## Core Concepts and Technical Mechanisms

* **Decoupled client-server architecture:** Unlike `tmux` (nested inside a host terminal) or window-bound emulators, the Rex Server runs as a standalone daemon on macOS, Linux, Windows, or FreeBSD. Clients attach, disconnect, and reattach across laptop lid closes, app restarts, or mobile handoffs without terminating running shells.
* **Embedded `libghostty` core:** Built by Superlogical (founded by Mitchell Hashimoto with Jack Pearkes, Alasdair Monk, and Hector Simpson) directly on top of MIT-licensed `libghostty`, inheriting SIMD VT parsing, GPU rendering, and smooth split animations.
* **First-class remote transport:** Routes remote server attachments natively over **SSH** and **Tailscale** so remote dev boxes and homelabs appear alongside local sessions in one window.
* **Cross-device clipboard and staging:** Shares clipboard state and stages dropped local assets onto remote servers seamlessly.
* **Non-opinionated agent integration:** Avoids bundling a proprietary LLM chat loop; instead tracks external CLI coding agents via `OSC 7501` badges and exposes `rex` CLI verbs for orchestration.
* **Account-free distribution:** Removed the preview waitlist with no mandatory account login or invite code required for individual downloads.

```mermaid
flowchart LR
    Mac["macOS Client (libghostty)"] --> Net["SSH / Tailscale"]
    Ios["iOS / iPadOS Client"] --> Net
    Net --> Server["Rex Server Daemon (macOS / Linux / Win / BSD)"]
    Server --> Pty["Persistent PTYs + OSC 7501 Badges"]
    Cli["rex run / wait / capture"] --> Server
```

---

## Release Notes and Feature Evolution

* **Late 2026 GA transition:** Removed the preview waitlist and shipped a free individual binary under a proprietary license embedding `MIT` `libghostty`.
* **Cross-platform server coverage:** Runs the headless Rex Server daemon on macOS, Linux, Windows, and FreeBSD while limiting native GUI clients to macOS, iOS, and iPadOS.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Protocol | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Automation CLI** | `rex run`, `rex wait`, `rex capture` | Spawns named splits, blocks on exit, reads scrollback, streams JSON events | `srx pty run` / `wait` / `capture --json` |
| **Agent attention** | `OSC 7501` sequences | Reports `working`, `idle`, `failed`, or `blocked` tab/sidebar badges | `srx-pty` `OSC 7501` + hook fusion |
| **Remote transports** | SSH, Tailscale | Authenticates and encrypts remote daemon connections | `iroh` Ed25519 `NodeId` + SSH fallback |
| **File staging** | Drag-and-drop upload | Copies local file or screenshot to remote host and pastes remote path | `srx-ui` / `srx-mobile` asset staging |
| **Closed wire boundary** | Undisclosed daemon protocol | No public SDK; no native Linux, Windows, Android, or Web clients | Open `srx-proto` across six surfaces |

---

## Developer Workflow Analysis

1. **Daemon-backed session persistence:** Developer launches long-running builds and agents inside Rex Server so lid closes and app updates never kill active PTYs.
2. **Multi-host attachment:** Developer attaches from macOS, iOS, or iPadOS over SSH or Tailscale to see local and remote sessions in one window.
3. **Agent badge monitoring:** External CLIs (`Claude Code`, `Codex`) emit `OSC 7501` escape sequences that surface `blocked` or `failed` badges immediately.
4. **Scripted control and asset drop:** External scripts drive panes via `rex run`, `rex wait`, and `rex capture`; developers drop screenshots onto panes to inject remote paths.

---

## Empirical Metrics and Benchmarks

* **Latency and RSS:** Exact idle RSS, cold-start latency, and wire serialization throughput for the proprietary Rex Server and macOS client are `Unmeasured` (closed binary, no published benchmark suite as of `2026-12-20`).
* **Base VT speed:** Inherits `libghostty` parsing characteristics documented in the [Ghostty Dossier](../ghostty/README.md).
* **Pricing posture:** Free individual binary with undisclosed future commercial or enterprise packaging.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Delegates remote authentication and encryption to SSH and Tailscale. Rex Server does not enforce `Cedar` capability policies, per-tool OS sandboxes, or secret-injecting egress proxies around agent shells.
* **CVEs and advisories:** No public CVE records found for Superlogical Rex as of `2026-12-20`. Closed-source binary prevents independent code auditing of the server daemon and wire protocol.
* **Platform asymmetry (pain point):** Native client apps cover macOS, iOS, and iPadOS only, excluding Linux, Windows, Android, Web, and TV users despite supporting Linux/Windows servers.
* **Undisclosed protocol lock-in (pain point):** External tools cannot speak the native client-server wire protocol directly and must shell out to the `rex` CLI.

---

## Architectural Trade-offs and Limitations

* **Closed source and unknown long-term licensing:** Proprietary binaries and an undisclosed wire protocol prevent forks, security audits, or open-ecosystem interoperability.
* **Apple-only client apps:** Excludes Linux and Windows desktop developers as well as Android mobile/tablet users.
* **Terminal-only ADE scope:** Omits an integrated `ropey` editor, stacked `ChangeId` diffs, CoW worktrees, blind `srx-oracle` verification, and fail-closed `Cedar` policy gating.
* **Unverified commercial sustainability:** Free binary with no published enterprise terms creates future pricing and license uncertainty.

---

## How Sharbh Surpasses or Uses This

### What Makes Rex Effective Today

* Proves decoupled client-server multiplexing atop `libghostty` works cleanly across macOS, mobile, SSH, and Tailscale with zero window-bound PTY loss.
* Popularizes clean `OSC 7501` agent attention badges and ergonomic scriptable verbs (`run`, `wait`, `capture`, JSON events).

### How Sharbh Outperforms or Uses It

* **Open `MIT` pure-Rust daemon (`srx-pty` + `srxd`):** Delivers the same crash-isolated client-server model under an auditable `MIT` license with documented `srx-proto` framing (`N-1` `proto_minor` skew, `prepareHandover`, `CMD_FENCED_WRITE`, lockless socket ownership) (`ADR-0002`, `FF-004`).
* **Six-surface parity beyond Apple:** Ships Desktop (macOS, Linux, Windows), SSH TUI (`Ratatui`), Web (`wasm32`), Mobile/Tablet (iOS and Android via `srx-mobile`), and TV wallboards using `iroh` P2P QUIC + optional `srx-relay`.
* **Native ADE controls:** Adds `srx-editor`, CoW worktrees (`srx-vcs`), `Refinery` merge queue, `Cedar` policy enforcement (`srx-policy`), and blind `srx-oracle` gates. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Closed-source server daemon and undisclosed wire protocol preventing independent security audits.
* Apple-only native client coverage excluding Linux, Windows, Android, and Web.
* Terminal-only workflows without sandboxing, worktree isolation, or policy-gated agent execution.

---

## Primary Sources

* [Superlogical Rex Product Page](https://superlogical.com/rex)
* [Superlogical Rex Launch Notes](https://superlogical.com/blog)
* [Ghostty / libghostty Core](https://ghostty.org)
* [Terminal Trove — Rex Review](https://terminaltrove.com)

---

## Cross-References

* [Ghostty Dossier](../ghostty/README.md)
* [Zellij Dossier](../zellij/README.md)
* [Herdr Dossier](../herdr/README.md)
* [VelaTerm Dossier](../velaterm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
