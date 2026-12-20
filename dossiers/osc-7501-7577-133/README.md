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
| **Web** | Full | Streamed seamlessly over WebTransport / WebSocket PTY mirrors to browser clients. |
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

* **Structured PTY telemetry without screen scraping:** Replaces brittle glyph/spinner regex heuristics with explicit in-band state transitions directly from shells and compliant CLIs.
* **Semantic command blocks:** Groups each command's prompt, input, stdout/stderr, and exit code into addressable blocks for copy, search, and jump navigation.
* **Accessibility throttling (`AccessKit`):** Debounces rapid `OSC 7501` updates to `10-15 Hz` so screen readers never choke during high-volume build output.
* **Display-only trust boundary:** Treats all in-band escape sequences from untrusted child processes strictly as untrusted UI metadata — never as policy approvals or prompt injections.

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
