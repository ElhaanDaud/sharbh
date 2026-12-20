# OSC 7501 / 7577 / 133

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [FinalTerm / OSC 133](https://gitlab.freedesktop.org/Per_Bothner/specifications/-/blob/master/proposals/semantic-prompts.md)
* **Access & License:** Open terminal escape specs (7501 Oct 2026)
* **Language / Stack:** Terminal escape sequences
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OSC 7501 / 7577 / 133**

---

## Core Concepts & Technical Mechanisms

This triad of Operating System Command (OSC) terminal escape sequences turns raw PTY byte streams into structured lifecycle metadata without screen scraping:

* **OSC 7501 (Program Status Protocol, published Oct 2026 by Mitchell Hashimoto):** PTY-native agent status format: `ESC ] 7501 ; key=value:key=value ST` (or `BEL`), **max 4,096 bytes**. Keys include:
  * `state`: `idle`, `working`, `blocked`, `done`, `error`, `clear`
  * `kind`: `permission`, `question`, `auth`
  * `progress`: `0`–`100`
  * `id`: hierarchical slash-separated identifier (up to 8 segments)
  * `app`, plus base64-encoded `title` and `msg`
  * Capability query (`ESC ] 7501 ; ? ST`). Works across SSH, containers, and remote tmux/mux hops, and degrades safely in unsupported terminals. Automatically clears transient `working`/`blocked` states on shell prompt return (`OSC 133;A`) or process exit. Adopted by terminals (Ghostty, Otty, Rune) and tools (Claude Code, Terraform, Homebrew).
* **OSC 7577:** Session/agent resume hooks allowing terminal multiplexers and persistent daemons to reconnect cleanly to agent conversations across restarts.
* **OSC 133 (FinalTerm shell integration):** Marks shell prompt start (`A`), command input start (`B`), execution start (`C`), and command completion with exit code (`D`).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Implemented directly inside the `vte` (`0.15.x`) `Perform` hook wrapped by `srx-pty` (`<15 MB` base RSS, surviving `srxd` restarts).
* **Licensing & supply-chain posture:** Public open terminal specifications; formal license header of the OSC 7501 specification text itself is not separately declared beyond public documentation. No third-party code dependency required.
* **Parser abuse & prompt-injection risk:** Malicious CLI output or untrusted build logs can emit oversized, malformed, invalid-UTF-8, or forged `OSC 7501` status banners trying to spoof `permission` prompts or stall terminal parsers.
* **Legacy CLI gap:** Older CLI agents and scripts do not yet emit OSC 7501, requiring fallback status heuristics (or ACP for native/adapted agents).
* **Verdict rationale:** Default PTY metadata protocol inside `srx-pty`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces brittle regex/ANSI screen-scraping for tab badges, priority-sidebar inbox alerts, and blocked-agent detection.
* Survives SSH tunnels, containers, and remote jump hosts automatically because metadata travels inline on the PTY byte stream.

### How Sharbh Outperforms or Uses It
* **Hardened, fuzz-tested 4,096-byte cap inside `srx-pty`:** Enforces the 4,096-byte ceiling strictly in the `vte` parser, validates UTF-8/base64 decoding with zero panics, and continuously fuzzes the parser via `cargo-fuzz` / `bolero`.
* **Safe state-clearing & accessibility coalescing:** Pairs `OSC 7501` with `OSC 133;A` prompt return and process-exit watchers to clear stuck badges automatically. Coalesces PTY/log state updates for `accesskit` at **10–15 Hz** so screen readers never choke on high-volume output.
* **UI badge ≠ authorization:** Treats `OSC 7501` purely as untrusted display/routing metadata (priority sidebar, notifications). It can never approve a `Cedar` policy check, raise autonomy, or inject instructions into another agent's prompt.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unbounded OSC buffer allocations:** Caps sequences at 4,096 bytes and drops oversized payloads immediately.
* **No screen-scraping fragility for compliant tools:** Uses structured `OSC 133`/`7501`/`7577` natively, falling back to heuristics only when a child tool emits none.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
