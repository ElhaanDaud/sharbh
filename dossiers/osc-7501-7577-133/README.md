# OSC 7501 / 7577 / 133 (Terminal Lifecycle Protocols)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [FinalTerm / OSC 133 Semantic Prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/-/blob/master/proposals/semantic-prompts.md) | [OSC 7501 Program Status](https://otty.sh) | [OSC 7577 Resume Protocol](https://github.com/search?q=OSC+7577+terminal+resume)
* **Access & License:** Public open terminal escape-sequence specifications (`OSC 133` FinalTerm; `OSC 7501` published October 2026; `OSC 7577` proposed terminal program resume protocol)
* **Language / Stack:** In-band ANSI Operating System Command (`OSC`) PTY escape sequences parsed natively in pure Rust (`srx-proto` / `srx-pty`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OSC 7501 / 7577 / 133**
<!-- srx:research:start -->
* **Verified Snapshot:** open specs `OSC 133` (semantic prompts) + `OSC 7501` (Oct 2026 status) + `OSC 7577` (resume protocol) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Shells (`zsh`, `bash`, `fish`, `nushell`) and agent CLIs emit OSC markers in-band on stdout. |
| **TUI** | Full | Parsed natively by `srx-pty` and Ratatui clients for jump-to-prompt, block copy, and status badges. |
| **Desktop GUI** | Full | Drives `srx-ui` pane badges (`working`, `blocked`, `idle`), progress bars, and session restore. |
| **IDE** | Full | Powers integrated terminal prompt marks and agent attention counters inside Sharbh panes. |
| **Web** | Full | Streamed directly over WebTransport / WebSocket PTY mirrors to browser clients. |
| **Mobile** | Partial | Surfacing compact `OSC 7501` attention badges (`blocked` / `done`) without rendering full scrollback. |
| **Tablet** | Partial | Same structured state badges and command-output folding. |
| **TV** | Indirect | Clean wallboard fleet status strips without fragile regex scraping. |

### Hidden Flags, Environment Variables, and Wrappers

* **`OSC 133` (Semantic Prompts):** Marks prompt start (`133;A`), input start (`133;B`), command execution start (`133;C`), and command end with exit code (`133;D;<exit>`).
* **`OSC 7501` (Program Status / Attention):** Emits structured application status, task completion, and attention flags for sidebar badges and desktop notifications (distinct from `Cedar` authorization!).
* **`OSC 7577` (Terminal Program Resume Protocol):** Allows long-running TUIs and coding CLIs (`Neovim`, `lazygit`, `Claude Code`, `Codex`) to advertise a safe resume command and CWD so crashes or reboots respawn live sessions cleanly.
* **Parser hardening cap:** Sharbh caps every OSC payload at `4,096` bytes, dropping oversized or malformed sequences immediately to prevent unbounded memory DoS.

---

## Core Concepts and Technical Mechanisms

* **Structured PTY telemetry:** Explicit in-band `OSC` transitions replace fragile spinner and glyph regex scraping across `stdout` and `stderr` streams.
* **Prompt start and input markers (`OSC 133`):** Shells emit `133;A` before the prompt and `133;B` after the prompt when user command input starts.
* **Command execution and exit markers:** Shells emit `133;C` before command execution and `133;D;<exit>` when the process returns its exit status.
* **Semantic command blocks:** `srx-pty` groups prompt text, command input, output bytes, and exit code into addressable blocks for jump navigation.
* **Program status and attention (`OSC 7501`):** Compliant tools emit `working`, `blocked`, and `idle` state badges plus progress bars for `srx-ui` panes.
* **Terminal program resume (`OSC 7577`):** Long-lived TUIs (`Neovim`, `lazygit`, `Claude Code`, `Codex`) advertise a safe resume command and CWD for crash recovery.
* **Confirmation-gated respawn:** Sharbh displays `OSC 7577` restore hints as explicit user prompts and never executes resume strings automatically.
* **Hardened parser caps:** `srx-proto` caps every sequence at `4,096` bytes and drops unclosed `BEL` or `ST` payloads (`DEF-001`).
* **Accessibility throttling (`AccessKit`):** `srx-ui` debounces rapid `OSC 7501` updates to `10-15 Hz` so screen readers stay responsive during noisy builds.
* **Cross-emulator portability:** Shells (`zsh`, `bash`, `fish`, `nushell`) and terminals (`Ghostty`, `WezTerm`, `iTerm2`, `Alacritty`, `tmux`) share these sequences without sidecars.
* **Cross-surface PTY mirroring:** `srx-pty` and `Ratatui` stream parsed lifecycle events over `iroh`, `WebTransport`, and `WebSocket` to remote surfaces.
* **Display-only trust boundary:** `srxd` treats all child `OSC` payloads as untrusted UI hints that never bypass `Cedar` authorization (`ADR-0007`).

```mermaid
flowchart LR
    Child["Shell / TUI / Agent CLI"] --> Stream["Raw PTY Byte Stream"]
    Stream --> Parser["srx-proto OSC Parser (4096 B cap)"]
    Parser --> O133["OSC 133: Prompt / Input / Output / Exit"]
    Parser --> O7501["OSC 7501: Status Badge (10-15 Hz AccessKit)"]
    Parser --> O7577["OSC 7577: Resume CWD + Command"]
    O7501 --> Ui["UI Sidebar Badge ONLY (Never Auth!)"]
```

---

## Release Notes and Feature Evolution

* **`OSC 133` + `OSC 7501` (Oct 2026) + `OSC 7577` (verified `2026-12-20`):** Combines mature FinalTerm prompt markers with structured program status badges and crash-resume hints.
* **Structured PTY telemetry:** Replaces fragile spinner/glyph regex scraping with explicit `133;A/B/C/D;<exit>` transitions and `7501` status flags.
* **Resume protocol (`OSC 7577`):** Lets `Neovim`, `lazygit`, `Claude Code`, and `Codex` advertise CWD and resume commands for confirmation-gated respawn.
* **Hardened parser caps:** `srx-proto` enforces a `4,096`-byte sequence cap (`DEF-001` fuzz-tested) and `10–15 Hz` `AccessKit` update throttling.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OSC 133;A/B/C/D;<exit>` | PTY in-band | Marks prompt, input, run start, and exit code | Semantic command blocks & jump bindings |
| `OSC 7501` status/attention | PTY in-band | Reports `working`, `blocked`, or `idle` badges | Display-only sidebar badge (never `Cedar` auth) |
| `OSC 7577` resume hint | PTY in-band | Suggests CWD + resume command on exit/crash | User-confirmed restore prompt (never auto-exec) |
| `4,096`-byte OSC cap | `srx-proto` | Drops oversized or unclosed escape sequences | Always on; fuzz-tested anti-DoS limit |
| `10–15 Hz` throttle | `AccessKit` | Debounces rapid status bursts for screen readers | Default accessibility setting in `srx-ui` |

---

## Developer Workflow Analysis

1. **Zero-scraping navigation:** Developers jump between previous/next shell prompts (`OSC 133`) and copy exact command output blocks without mouse selection.
2. **Fleet attention rollups:** Desktop, TUI, Mobile, and TV surfaces render `working`/`blocked`/`idle` badges directly from `OSC 7501` over `iroh`.
3. **Safe crash recovery:** After reboot or daemon restart, Sharbh displays `OSC 7577` resume commands for explicit user confirmation instead of blind execution.
4. **Accessible status updates:** High-speed builds emit debounced `10–15 Hz` updates so screen readers remain responsive.

---

## Empirical Metrics and Benchmarks

* **Parser memory bound:** Hard `4,096`-byte sequence cap eliminates unbounded buffer allocation DoS (`srx-proto` fuzz-verified in `DEF-001` tests).
* **Screen-reader update rate:** Throttled to `10-15 Hz` for `AccessKit` accessibility surfaces.
* **False-positive idle rate:** Structured `OSC 133`/`7501` transitions remove spinner-glyph guesswork for compliant tools (`Unmeasured` fallback rate for non-emitting legacy CLIs).

---

## Security Posture, CVEs, and User Pain Points

* **Escape-sequence injection risk:** Untrusted repo files (`cat evil.log`) can emit forged `OSC 7501` or `OSC 7577` sequences! Sharbh **never** executes `OSC 7577` resume commands blindly or lets `OSC 7501` approve `Cedar` checks.
* **Unbounded OSC DoS:** Malformed terminators (`BEL`/`ST`) without byte caps stall or OOM naive parsers; `srx-proto` drops payloads `>4,096` bytes immediately.
* **Inter-agent prompt spoofing:** Raw OSC strings must never inject text into another pane's agent prompt.
* **Adoption fragmentation:** Legacy CLI tools that emit zero OSC markers still require optional graceful fallback heuristics.

---

## Architectural Trade-offs and Limitations

* **In-band untrusted channel:** Shares stdout bytes with arbitrary program output, forcing strict parser validation and display-only trust semantics.
* **Evolving spec drafts:** `OSC 7501` (Oct 2026) and `OSC 7577` remain newer specs compared to mature `OSC 133`; keep parsers extensible behind clean Rust enums.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-sidecar in-band PTY signaling; portable across `Ghostty`, `WezTerm`, `iTerm2`, `Alacritty`, and `srx-pty`; hard `4,096`-byte cap; `10–15 Hz` `AccessKit` throttling. |
| **Weaknesses** | Shares untrusted stdout byte stream with child output; `OSC 7501` (Oct 2026) and `OSC 7577` remain newer drafts; legacy CLIs emit zero markers. |
| **Opportunities** | Powers structured command blocks, multi-surface attention counters, and clean session restore across all 6 Sharbh UI surfaces. |
| **Threats** | Escape-sequence injection (`cat evil.log`) forging `OSC 7501` badges or `OSC 7577` exec strings; malformed `BEL`/`ST` DoS without byte caps. |

### Strategic Takeaways

* **SO:** Parse `OSC 133`, `7501`, and `7577` natively in safe Rust (`srx-proto`, `srx-pty`, `ADR-0001`, `ADR-0002`, `FF-PTY-001`).
* **WO:** Maintain clean fallback display states for legacy CLIs that do not emit newer `OSC 7501`/`7577` sequences.
* **ST:** Enforce strict display-only trust: never auto-execute `OSC 7577` strings and never treat `OSC 7501` as `Cedar` approval (`ADR-0004`, `ADR-0007`).
* **WT:** Keep the `4,096`-byte sequence cap and fuzz corpus active on every `srx-proto` parser edit.

---

## Competitive Positioning and TCO

| Dimension | `OSC 133 / 7501 / 7577` | Alternatives (Regex Screen Scraping, Custom Sidecar Sockets) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free open escape-sequence specs | Regex scraping breaks on every CLI update | Portable zero-sidecar parsing |
| **Idle Footprint** | `4,096`-byte bounded parser (`~0 MB`) | Extra IPC socket daemons add overhead | In-band inside `srx-pty` |
| **Offline / Air-Gap** | `100%` local in-band byte stream | Works locally | `AirgapLocal` native |
| **Extensibility** | Works over SSH, tmux, WebTransport, Mobile | Sidecar sockets break across SSH | Cross-surface sync via `iroh` |
| **Governance / License** | Public open specifications | Proprietary terminal protocols | `MIT` core parser + fuzz tests |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Power User** | Jump prompts and copy exact outputs fast | Scrolling thousands of raw lines manually | Low; works in `zsh`/`bash`/`fish`/`nushell` | Semantic `OSC 133` command blocks |
| **Parallel Agent Operator** | Spot blocked panes across 10 sessions | Spinner regexes misfire constantly | Low; display-only `OSC 7501` badges | Reliable Mobile/TV/UI status strips |
| **Screen-Reader User** | Hear clean status without log floods | Unthrottled PTY changes choke AT IPC | Low; automatic `10–15 Hz` debounce | `AccessKit`-safe throttled events |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | `cat evil.log` emits forged `OSC 7501` badge | Label strictly as untrusted UI hint | Misleading status icon until refreshed |
| **Tampering** | Malformed `OSC 7577` alters resume command | Never auto-execute; require user confirm | User approves spoofed command string |
| **Repudiation** | Child hides exit code by forging `133;D;0` | Track true process exit via `srx-pty` wait | Visual block exit mismatch |
| **Information Disclosure** | Crafted OSC leaks pane title or CWD | Redact sensitive titles; trust-gate sync | Visible local pane metadata |
| **Denial of Service** | Unclosed OSC sequence overflows parser RAM | Hard `4,096`-byte cap (`DEF-001` fuzz) | Dropped long legitimate OSC text |
| **Elevation of Privilege** | In-band OSC triggers shell exec or `Cedar` allow | Display-only trust separation (`ADR-0007`) | UI confusion if poorly badged |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unclosed OSC exhausts RAM** | High | Medium | `srx-pty` parser | `4,096`-byte sequence cap | Drop sequence; continue stream |
| **Auto-exec of spoofed `OSC 7577`** | Critical | Low | Host shell | Policy prohibition + UI confirm | Show command text for manual approve |
| **Screen reader chokes on bursts** | Medium | Medium | Accessibility UX | Rate limiter check | Throttle `AccessKit` to `10–15 Hz` |
| **Legacy CLI emits zero markers** | Low | High | One pane status | Missing marker detection | Show generic active/idle fallback |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal emulator authors, multiplexer maintainers, shell plugin developers, and coding-agent CLIs seeking reliable in-band status and resume metadata. |
| **Positioning & Messaging** | Positions as zero-sidecar open ANSI escape protocols (`OSC 133` prompts, `OSC 7501` status/attention, `OSC 7577` crash resume) replacing fragile regex scraping. |
| **Distribution & Acquisition Channels** | Distributes as open public specifications across `freedesktop.org`, `otty.sh`, shell configs (`zsh`, `bash`, `fish`, `nushell`), and terminal emulators (`Ghostty`, `WezTerm`, `iTerm2`, `Alacritty`). |
| **Pricing, Packaging & Monetization** | Public royalty-free open escape-sequence specifications with `$0` licensing and no commercial vendor entity (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ecosystem network-effect loop: terminals implement parsers while shells and tools (`Neovim`, `lazygit`, `Claude Code`, `Codex`) emit standard markers on stdout. |
| **Ecosystem, Partnerships & Moats** | Portable across local TTYs, SSH, `tmux`, and WebTransport mirrors without custom sidecar sockets or daemon protocols. |
| **Retention, Expansion & Risks** | Cross-emulator portability drives adoption, while draft status (`OSC 7501` Oct 2026, `OSC 7577`), forged `cat evil.log` streams, and unmeasured legacy fallback rates create risks. |

### Sharbh Counter-GTM Playbook

* Adopt `OSC 133`, `OSC 7501`, and `OSC 7577` as `Foundation` in-band protocols inside pure-Rust `srx-proto` and `srx-pty` (`ADR-0001`, `ADR-0002`, `FF-PTY-001`) so shells and external CLIs work unmodified.
* Harden upstream gaps with a `4,096`-byte sequence cap (`DEF-001`), `10-15 Hz` `AccessKit` debouncing, and display-only `Cedar` rules (`ADR-0004`, `ADR-0007`) blocking auto-exec.
* Standardize on open `OSC` enums behind `srx-proto` rather than inventing proprietary PTY sidecars, preserving `MIT` portability across `srx-tui`, `srx-ui`, Mobile, and TV over `iroh` (`ADR-0003`–`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Turns dumb character-grid PTYs into structured, navigable, accessibility-friendly command and agent sessions with zero sidecar sockets.
* Cross-emulator adoption (`Ghostty`, `WezTerm`, `iTerm2`, `Alacritty`, `srx-pty`) keeps shell configs portable.

### How Sharbh Outperforms or Uses It

* **First-party fuzz-tested `Foundation` parser (`srx-proto` + `srx-pty`):** Parses `OSC 133`, `7501`, and `7577` natively in safe pure Rust with a hard `4,096`-byte cap and `AccessKit` `10-15 Hz` throttling (`ADR-0001`, `ADR-0002`, `FF-PTY-001`).
* **Strict display-only trust separation:** Marks all OSC metadata untrusted — never auto-executing `OSC 7577` strings without user confirmation and never letting `OSC 7501` bypass `Cedar` (`ADR-0004`, `ADR-0007`).
* **Cross-surface structured sync:** Streams parsed events cleanly over `iroh` to CLI, TUI, Desktop, Web, Mobile, Tablet, and TV clients (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never allocate unbounded buffers for unclosed OSC escape sequences.
* Never treat in-band terminal escape sequences as trusted authorization signals or blind shell exec triggers.
* Never rely solely on fragile screen scraping for tools supporting structured OSC lifecycle events.

---

## Primary Sources

* [FinalTerm / OSC 133 Semantic Prompts Specification](https://gitlab.freedesktop.org/Per_Bothner/specifications/-/blob/master/proposals/semantic-prompts.md)
* [Otty Terminal Protocol Notes (OSC 133 / 7501)](https://otty.sh)
* [Ghostty / Terminal Resume Protocol Context](https://manig.dev)
* [tmux Multiplexers Dossier](../tmux-mux/README.md)

---

## Cross-References

* [tmux Multiplexers Dossier](../tmux-mux/README.md)
* [AccessKit Dossier](../accesskit/README.md)
* [VT ADR](../../adr/0005-vt.md)
* [PTY Specification](../../specs/pty.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16A, 17.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
