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
* **Cross-device clipboard and staging:** Shares clipboard state and stages dropped local assets onto remote servers directly.
* **Non-opinionated agent integration:** Avoids bundling a proprietary LLM chat loop; instead tracks external CLI coding agents via `OSC 7501` badges and exposes `rex` CLI verbs for orchestration.
* **Account-free distribution:** Removed the preview waitlist with no mandatory account login or invite code required for individual downloads.
* **Scriptable process control (`rex` CLI):** Spawns named splits via `rex run`, blocks on completion via `rex wait`, reads scrollback via `rex capture`, and streams structured JSON events.
* **Standardized attention protocol (`OSC 7501`):** Surfaces `working`, `idle`, `failed`, and `blocked` agent states directly in tab and sidebar badges without vendor-specific LLM loops.
* **Remote asset staging:** Accepts drag-and-drop screenshots or local files, uploads them to the attached remote server, and pastes the remote path into the active shell.
* **Multi-OS daemon coverage:** Runs the headless Rex Server across macOS, Linux, Windows, and FreeBSD while limiting native GUI apps to Apple platforms.
* **Closed wire boundary:** Ships zero public SDK or documented wire schema, forcing external tools to shell out to the `rex` CLI rather than speak the daemon protocol.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Decoupled client-server Rex Server keeps PTYs alive across lid closes, restarts, and mobile handoffs. | Closed-source proprietary binary and undisclosed wire protocol block independent security audits and forks. |
| Built atop `MIT` `libghostty` (Zig + C ABI) for SIMD VT parsing, GPU rendering, and smooth split animations. | Native GUI clients cover macOS, iOS, and iPadOS only — excluding Linux, Windows, Android, Web, and TV. |
| Clean `rex run`, `rex wait`, `rex capture`, JSON event streaming, and `OSC 7501` agent status badges. | Omits integrated editor, LSP client, CoW worktrees, `Cedar` sandbox, `Refinery` queue, and blind oracle. |
| Free individual binary with no waitlist or mandatory account login; native SSH and Tailscale transports. | Undisclosed future enterprise licensing creates long-term pricing and sustainability uncertainty. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate `OSC 7501` badges and `run`/`wait`/`capture --json` ergonomics cleanly inside `MIT` pure-Rust `srx-pty`. | Proprietary daemon lock-in deters organizations requiring auditable source code and open SDKs. |
| Deliver full six-surface parity (including Linux, Windows, Android, Web `wasm32`, and TV) via `srx-proto` + `iroh`. | Open-source multiplexers (`zellij`, `velaterm`, Sharbh) close the remote-session gap with full transparency. |
| Pair crash-isolated PTY daemons with `Tier2OsSandbox`, `Cedar` capability policies, and CoW worktrees. | Future paid enterprise tiers could restrict previously free remote or team workflows. |
| Standardize `OSC 7501` + hook fusion across external agent CLIs (`Claude Code`, `Codex`, `srx-agent`). | Relying solely on SSH/Tailscale leaves local unsandboxed agent shells exposed to prompt injection. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `OSC 7501` badges and `rex`-style CLI verbs inside open `MIT` `srx-pty` + `srxd` with documented `srx-proto` framing.
* **WO (Weaknesses + Opportunities):** Ship native clients across all six surfaces (beyond Apple) backed by `iroh` P2P QUIC and optional `srx-relay`.
* **ST (Strengths + Threats):** Keep account-free local-first defaults under an auditable `MIT` license immune to closed pricing pivots.
* **WT (Weaknesses + Threats):** Never inherit closed wire protocols or unsandboxed remote PTYs; enforce `Cedar` policies and CoW worktree isolation.

## Competitive Positioning and TCO

| Dimension | Rex (Superlogical) | Direct Rivals (`ghostty` / `zellij`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free individual binary (waitlist removed); future commercial/enterprise terms `Undisclosed`. | `ghostty`: `MIT`. `zellij`: `MIT`. | `MIT` pure-Rust core; \$0 license with zero hidden commercial protocol gate. |
| **Idle Footprint** | `Unmeasured` (closed proprietary binary; no published benchmark suite as of `2026-12-20`). | `ghostty`: native Zig GPU terminal. `zellij`: native Rust multiplexer. | `<50 MB` idle `srxd` daemon + native `gpui` / `Ratatui` across six surfaces. |
| **Offline / Air-Gap** | Local daemon works account-free offline; remote attach uses SSH or Tailscale. | Both operate 100% offline locally. | Full air-gapped local + LAN `iroh` P2P and SSH fallback. |
| **Extensibility** | `rex run`/`wait`/`capture` CLI, JSON events, `OSC 7501`; no public SDK or wire spec. | `ghostty`: `libghostty` C ABI. `zellij`: WASM plugins + KDL layouts. | Documented `srx-proto` (`N-1` skew), `MCP`, `ACP` v2, and `WASI 0.3` plugins. |
| **Governance / License** | Proprietary closed binary embedding `MIT` `libghostty`. | `ghostty`: `MIT`. `zellij`: `MIT`. | `MIT` pure-Rust core with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **macOS + iPad Operator** | Keep remote builds and coding agents alive across lid closes and inspect panes on iOS/iPadOS. | No integrated code editor, stacked diff review, or sandbox around remote shells. | Low: standard SSH/Tailscale hosts and `OSC 7501` sequences migrate cleanly. | Open `MIT` `srx-pty` + `srx-mobile` (iOS + Android) + full ADE review stack. |
| **Linux / Windows Engineer** | Attach to cross-platform persistent PTY daemons with native GPU UI parity. | Rex Server runs on Linux/Windows, but native GUI clients ship on Apple OSes only. | Low: zero proprietary config lock-in or mandatory cloud account. | Six-surface native parity (macOS, Linux, Windows, TUI, Web, Mobile, Tablet, TV). |
| **Agent Orchestrator Author** | Drive persistent panes programmatically (`run`, `wait`, `capture`) and watch agent attention badges. | Must shell out to `rex` CLI because wire protocol and SDK remain undisclosed. | Low: `OSC 7501` and CLI verb semantics map directly onto `srx pty` + `srx-proto`. | Open binary `srx-proto` with `CMD_FENCED_WRITE`, `prepareHandover`, and `Cedar` policies. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Rex | Current Mitigation (GA `2026`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue client attempts to attach to headless Rex Server or spoof remote host identity. | Delegates transport auth to SSH and Tailscale; wire details `Undisclosed`. | Mutual Ed25519 `iroh` `NodeId` authentication plus SSH fallback and pinned keys. |
| **Tampering** | Undisclosed wire framing or pasted drag-and-drop asset alters active remote shell input. | SSH/Tailscale transport encryption; no documented write fencing. | Framed `srx-proto` with `CMD_FENCED_WRITE`, `N-1` skew checks, and safe path quoting. |
| **Repudiation** | Scripted `rex run` calls execute remote commands with minimal structured provenance. | Scrollback capture and JSON event stream; no tamper-evident audit spec. | Hash-chained `srx-audit` WAL binding PTY leases, commands, and `OTLP` traces. |
| **Information Disclosure** | Drag-and-drop staging or shared clipboard leaks sensitive files onto wrong remote host. | Encrypted SSH/Tailscale transit; local permissions govern remote host files. | Explicit host-scoped `Cedar` egress and staging consent with zero ambient credential forwarding. |
| **Denial of Service** | Unbounded scrollback or noisy parallel agent streams overwhelm remote daemon or mobile link. | `libghostty` VT parsing performance; internals `Undisclosed`. | Backpressure-aware `srx-pty` ring buffers and lazy virtualized log streaming. |
| **Elevation of Privilege** | Prompt-injected CLI inside persistent PTY runs arbitrary commands with host user UID. | No `Cedar` policy engine, per-tool OS sandbox, or secret proxy inside Rex Server. | Wrap agent shells in `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` jails. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Closed daemon bug blocks audit or urgent fix** | High | Medium | Security defect stays unpatched pending proprietary binary release. | Vendor advisory or crash report with no source visibility. | Run auditable `MIT` pure-Rust `srx-pty` + `srxd` with reproducible builds. |
| **Platform gap strands Linux/Windows/Android users** | Medium | High | Mixed-OS teams fall back to inconsistent `tmux` + SSH scripts. | Team onboarding friction and missing client downloads. | Deploy native `srx-ui`, `srx-tui`, `srx-web`, and `srx-mobile` across all OSes. |
| **Future license change restricts free individual tier** | Medium | Medium | Teams must migrate off a closed tool without a fork path. | Updated commercial terms or license notice. | Keep core terminal daemon and wire protocol open under `MIT` (`srx-proto`). |
| **Unsandboxed agent inside PTY mutates host system** | Critical | Medium | Host dotfiles, SSH keys, and sibling repos compromised. | Unexpected file writes or outbound traffic from remote host. | Enforce `srx-sandbox` CoW worktrees and `Cedar` writable-path allowlists. |
| **Undisclosed protocol change breaks wrapper scripts** | Medium | Medium | External orchestrators fail on `rex` CLI output or JSON shifts. | JSON parse failure in wrapper automation. | Guarantee `N-1` `proto_minor` compatibility and versioned schemas in `srx-proto`. |
| **Network drop interrupts mobile monitoring mid-build** | Low | High | Stale pane view until SSH/Tailscale tunnel reconnects. | Dropped connection indicator on mobile client. | Persist PTY state in `srxd` and auto-resume via `iroh` QUIC migration. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS, iOS, and iPadOS engineers who run persistent remote devbox sessions over SSH or Tailscale and track CLI agents (`Claude Code`, `Codex`). Also attracts orchestrator authors scripting `rex run`, `rex wait`, and `rex capture`. |
| **Positioning & Messaging** | Markets Rex (Superlogical, founded by Mitchell Hashimoto and co-founders) as a native Apple client-server terminal atop `libghostty` with account-free remote persistence. Highlights `OSC 7501` agent badges and drag-and-drop remote file staging. |
| **Distribution & Acquisition Channels** | Distributed directly via `superlogical.com/rex` after waitlist removal in late 2026, paired with iOS and iPadOS app store companions. Founder pedigree (`libghostty`) and `terminaltrove.com` reviews drive organic developer awareness. |
| **Pricing, Packaging & Monetization** | Individual binary ships free under a proprietary closed-source license embedding `MIT` `libghostty`. Future commercial, team, or enterprise pricing and packaging remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Waitlist-free, account-free install removes trial friction on macOS and Apple mobile devices. Developers expand across Linux, Windows, macOS, and FreeBSD hosts via headless Rex Server daemons over existing SSH or Tailscale setups. |
| **Ecosystem, Partnerships & Moats** | Polished Apple UX, native `libghostty` speed, and first-mover branding around `OSC 7501` badges build mindshare. Closed wire protocol blocks third-party clients and forces automation through `rex` CLI verbs. |
| **Retention, Expansion & Risks** | Seamless lid-close survival and iPadOS attachment retain Apple-only users. Closed binaries, undisclosed protocol, zero Linux/Windows/Android/Web native clients, missing editor/sandbox, and future pricing uncertainty threaten team expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target mixed-OS engineering teams stranded by Apple-only native clients, security reviewers rejecting unaudited closed daemons, or teams worried about undisclosed future pricing tiers. Pitch transparent source availability and six-surface parity.
* **Migration & proof-of-value:** Migrate `rex run`/`wait`/`capture` scripts and `OSC 7501` agents directly to `srx pty` and documented `srx-proto` (`N-1` `proto_minor` skew, `ADR-0002`, `FF-004`). Pair `srx-pty` and `srxd` with `srx-mobile` (iOS plus Android), `srx-tui`, `srx-web`, and `iroh` P2P.
* **Counter-messaging:** Deliver Rex-grade daemon survival and `OSC 7501` clarity without closed wire lock-in or platform asymmetry. Keep `srx-editor`, `srx-vcs` CoW worktrees, `Refinery`, `srx-sandbox`, `srx-policy` (`Cedar`), and `srx-audit` open under `MIT`.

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
