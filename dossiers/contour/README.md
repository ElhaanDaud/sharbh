# Contour

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [contour-terminal/contour](https://github.com/contour-terminal/contour)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **C++** (`Qt 6`, OpenGL GPU rendering)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Contour** (`contour-terminal/contour`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `contour-terminal/contour` | SPDX `Apache-2.0` | release `v0.8.0.9335` | stars `3,126` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `contour generate integration shell` generator and automation/session flags. |
| **TUI** | None | Graphical terminal emulator host rather than a nested TUI app. |
| **Desktop GUI** | Native | Cross-platform `Qt 6` + OpenGL GPU terminal emulator (Linux, macOS, Windows, FreeBSD, OpenBSD). |
| **IDE** | None | Standalone terminal without embedded code-editor or LSP/DAP workspace. |
| **Web** | None | No browser or WebGPU build. |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No native tablet client. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shell integration generator:** `contour generate integration shell <bash|zsh|fish|nushell|powershell>` emits `OSC 133` prompt markers for five major shells.
* **Block-folding config keys:** Exposes `folding.enabled`, `show_markers`, `auto_collapse_on_new_command`, and `on_jump_into_fold: expand`.
* **Vi-normal jump motions:** Binds `[m` / `]m` and `ScrollMarkUp` / `ScrollMarkDown` to leap straight between semantic command blocks.
* **Context tracking (`OSC 3008`):** `v0.8` adds systemd `OSC 3008` context tracking alongside `OSC 133` command duration and exit statuses.

---

## Core Concepts & Technical Mechanisms

Contour is an `Apache-2.0`, C++ / `Qt 6` / OpenGL GPU-accelerated terminal emulator focused on strict VT standards compliance, inline graphics, and semantic command blocks.

* **`OSC 133;A` (prompt start):** Marks the start of a shell prompt, creating a vertical line mark, jump target, and new command block boundary.
* **`OSC 133;B` (command input):** Marks end of prompt and start of editable user input line.
* **`OSC 133;C` (execution start):** Marks start of command execution and captured output stream.
* **`OSC 133;D[;<exitcode>]` (completion):** Records command finish time, duration, and numeric exit status (`0` success, non-zero failure).
* **`OSC 3008` context tracking (`v0.8`):** Integrates systemd-compatible execution context metadata directly over VT streams.
* **Command output folding:** Collapses completed command blocks to prompt lines and expands on demand (`auto_collapse_on_new_command`, `on_jump_into_fold: expand`).
* **Gutter status marks & navigation:** Renders exit-status indicators in the gutter and supports `[m`/`]m` Vi jumps plus `ScrollMarkUp`/`ScrollMarkDown`.
* **Inline graphics protocols:** Supports **SIXEL**, **Kitty graphics** (including `v0.8` animation frames), and **ReGIS** vector graphics natively inside the grid.
* **GUI-native find bar & smart links (`v0.8`):** Adds fast in-terminal find and automatic URL/file-path detection (`Ctrl+click`).
* **Session persistence hooks:** Includes detach/reattach hooks for surviving window restarts across desktop platforms.
* **Optimized reflow & OpenGL throughput:** `v0.8` boosted text throughput and resize/reflow performance across high-DPI displays.

```mermaid
flowchart LR
    Shell["Shell / Remote PTY (bash/zsh/fish/nu/pwsh)"] -->|"OSC 133 A/B/C/D + OSC 7501"| Pty["srx-pty Authoritative Block Store"]
    Pty --> Index["Prefix-Sum / B-Tree Height Map"]
    Index --> UI["srx-ui / srx-tui Collapsible Blocks ([m / ]m)"]
    Pty --> A11y["AccessKit (10-15 Hz Coalesced Updates)"]
    Pty --> Kernel["srx-kernel.db Fallback Exit Codes"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.0.9335` (verified `2026-12-20`, `3,126` stars):** Late-2026 major milestone introducing semantic **Command Blocks** (`OSC 133` / `OSC 3008`), Kitty graphics animation frames, GUI find bar, `Ctrl+click` URL/path detection, and higher output/reflow throughput.
* **Graphics standard leadership:** Built full **SIXEL**, **Kitty graphics**, and **ReGIS** pipelines before most GPU terminals added inline image support.
* **Cross-platform `Qt 6` desktop:** Expanded packaging across Linux, macOS, Windows, FreeBSD, and OpenBSD.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `folding.enabled` | YAML config | Enables collapsible `OSC 133` blocks | Native default in `srx-pty` + `srx-ui` |
| `auto_collapse_on_new_command` | YAML config | Folds previous output on next prompt | Optional focus mode in `srx-ui` |
| `on_jump_into_fold: expand` | YAML config | Auto-expands block on jump navigation | Preserved in `srx-ui` / `srx-tui` |
| `[m` / `]m` | Vi-normal keys | Jumps between command block marks | Shared block-jump bindings |
| `ScrollMarkUp` / `ScrollMarkDown` | Key action | Scrolls viewport to adjacent mark | Mapped via prefix-sum height map |
| `contour generate integration shell` | CLI helper | Outputs shell `OSC 133` hooks | First-party `srx shell-init` scripts |

---

## Developer Workflow Analysis

1. **Shell hook init:** User sources generated `OSC 133` hooks inside Bash, Zsh, Fish, Nushell, or PowerShell.
2. **Command execution:** Each command emits `A`/`B`/`C`/`D` markers so Contour groups prompt, input, output, duration, and exit status into one block.
3. **Rapid navigation:** Operator folds noisy build output, spots red gutter marks, and hops across failures via `[m`/`]m` or `ScrollMarkUp`/`ScrollMarkDown`.
4. **Sharbh upgrade:** `srx-pty` stores block markers authoritatively so folds survive UI disconnects, correlating `OSC 133` with `OSC 7501` agent states and `OSC 7577` resume tokens.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,126` GitHub stars on `contour-terminal/contour`, release `v0.8.0.9335`, pushed `2026-12-14`, SPDX `Apache-2.0`.
* **Shell integration breadth:** Generates native hooks for `5` shells (`bash`, `zsh`, `fish`, `nushell`, `powershell`).
* **Throughput & RSS:** `v0.8` reports faster OpenGL rendering and reflow, but exact idle RSS and throughput deltas versus Sharbh `<15 MB` `srx-pty` + `alacritty_terminal` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **VT escape parser surface:** Complex VT, SIXEL, Kitty graphics, and ReGIS decoders written in C++ create classic memory-safety exposure on untrusted PTY output.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `contour-terminal/contour` `v0.8.0` as of `2026-12-20`; track C++ VT/image-decoder fuzzing hygiene.
* **Heavy C++ / Qt 6 build stack (pain point):** Embedding Contour inside a pure-Rust ADE adds heavy Qt/OpenGL dependencies and FFI friction.
* **Unmarked remote-shell fallback (pain point):** Plain SSH sessions lacking `OSC 133` scripts degrade to raw unmarked lines without block folding.
* **Zero agent orchestration (pain point):** Lacks parallel CoW worktrees, Task DAG IR, `Cedar` policies, and OS sandboxing.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strict VT compliance; polished `OSC 133` / `OSC 3008` command blocks + folding; `[m`/`]m` mark navigation; **SIXEL**, **Kitty graphics animations**, and **ReGIS**; `Apache-2.0`; BSD + desktop parity. |
| **Weaknesses** | C++ / `Qt 6` / OpenGL stack incompatible with pure-Rust embedding; depends on sourced shell scripts for blocks; lacks agent telemetry (`OSC 7501`), sandboxing, and multi-worktree ADE features. |
| **Opportunities** | Reimplementing Contour's observable `OSC 133` block UX cleanly in pure-Rust `srx-pty` + `srx-ui` gives developers collapsible blocks that survive daemon reconnects. |
| **Threats** | Modern GPU terminals (`Ghostty`, `Warp`, `WezTerm`, Sharbh) competing heavily on Metal/Vulkan/`wgpu` pipelines and native agent integration. |

### Strategic Takeaways

* **SO:** Mirror Contour's `OSC 133` block folding, gutter exit marks, and `[m`/`]m` jumps natively in pure-Rust `srx-pty` + `srx-ui` backed by a prefix-sum/B-tree height map.
* **WO:** Record exit codes and stdout/stderr offsets in `srx-kernel.db` when remote hosts lack `OSC 133` scripts so block tracking degrades gracefully.
* **ST:** Pair `OSC 133` with `OSC 7501` agent progress and token-authenticated `OSC 7577` resume metadata feeding `AccessKit`.
* **WT:** Copy zero C++/Qt code; keep terminal core pure Rust with memory-safe VT/graphics decoding.

---

## Competitive Positioning and TCO

| Dimension | `Contour` (`v0.8.0.9335`) | `Ghostty` | `Warp` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | Proprietary + SaaS | `MIT` (`$0`) |
| **Idle Footprint** | C++ / `Qt 6` / OpenGL (`Unmeasured`) | Zig / Metal / GTK | Native + cloud | `<15 MB` `srx-pty` + `<50 MB` `srxd` |
| **Offline / Air-Gap** | Fully offline | Fully offline | Account/cloud AI features | `AirgapLocal` default |
| **Extensibility** | YAML config + `OSC 133` scripts | Text config + `libghostty` | Workflows / AI SaaS | `OSC 133` + `7501` + `7577` |
| **Agent Native** | None | None (terminal only) | Cloud AI blocks | Full ADE + Task DAG + sandbox |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Systems Engineer** | Fold giant compiler logs and jump straight to failed commands. | Raw scrolling wastes time hunting exit codes. | Low; standard `OSC 133` markers carry across terminals. | Persistent `srx-pty` blocks surviving reconnects + `[m`/`]m`. |
| **Terminal Power User** | Render inline plots (SIXEL / Kitty) without extra windows. | Many terminals drop ReGIS or Kitty animation frames. | Low; standard VT graphic protocols. | Pure-Rust safe VT/graphics pipeline inside `srx-ui`. |
| **Agent Operator** | Correlate shell command blocks with live agent step state. | Contour shows exit codes only, zero agent metadata. | Low; standard shell hooks migrate directly. | Unified `OSC 133` + `OSC 7501` + `VerificationEnvelope`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious command output prints fake `OSC 133;D;0` hiding failure. | Shell hooks emit markers around command boundaries. | Untrusted stdout can spoof unmarked `OSC` sequences without nonces. |
| **Tampering** | Crafted VT/SIXEL escape corrupts C++ heap state. | Upstream bounds checks and test suites. | C++ memory unsafety remains higher risk than safe Rust. |
| **Repudiation** | Disconnected window loses block exit codes and history. | Session persistence hooks help retain state. | Sharbh commits block offsets authoritatively inside `srx-pty`. |
| **Information Disclosure** | Unauthenticated `OSC 52` or clipboard query leaks secret text. | Configurable terminal escape permissions. | Pair with token-authenticated `OSC 7577` and `Cedar` policies. |
| **Denial of Service** | Giant Kitty animation or runaway stdout stalls UI thread. | `v0.8` optimized output throughput and reflow. | Needs bounded frame/scrollback budgets in `srx-pty`. |
| **Elevation of Privilege** | Unsafe C++ parser or shell-integration injection escalates shell. | Non-root user execution. | Confine risky commands inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Fake `OSC 133;D;0` in hostile stdout** | High | Medium | Masked build/test failure | Nonce-verified `srx-pty` wrapper | Read true process exit code from `waitpid`, never stdout. |
| **Remote SSH lacks `OSC 133` hooks** | Low | High | Unfolded flat scrollback | Missing marker probe | Fall back cleanly to `srx-kernel.db` offset capture. |
| **Malformed SIXEL/Kitty payload crash** | High | Low | Terminal window crash | Fuzz tests / crash isolation | Keep `srx-pty` crash-isolated from `srx-ui` renderer. |
| **UI reconnect drops fold state** | Low | Medium | Lost operator context | Authoritative store check | Persist fold/mark offsets in `srx-pty`. |
| **Qt 6 / OpenGL driver mismatch** | Medium | Medium | Blank or glitchy rendering on Linux | GPU init check | Support `wgpu` + software/TUI fallback. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Systems engineers, Vi-motion terminal power users, and multi-OS (`Linux`, `macOS`, `Windows`, `FreeBSD`, `OpenBSD`) operators wanting strict VT compliance and inline graphics. |
| **Positioning & Messaging** | Markets `Contour` (`v0.8.0.9335`, `3,126` stars) as a modern `Apache-2.0` C++/`Qt 6`/OpenGL terminal pioneering `OSC 133`/`OSC 3008` command folding and inline graphics. |
| **Distribution & Acquisition Channels** | Distributes open-source builds via `contour-terminal/contour` GitHub releases, `contour-terminal.org`, and OS package managers across desktop and BSD platforms. |
| **Pricing, Packaging & Monetization** | Completely free `Apache-2.0` open-source terminal (`$0`); zero commercial SaaS, enterprise license, or paid account tier exists. |
| **Sales Motion & Adoption Loop** | Pure self-serve terminal adoption: install binary, run `contour generate integration shell` across five shells, and navigate folded blocks with `[m`/`]m`. |
| **Ecosystem, Partnerships & Moats** | Differentiates via **SIXEL**, **Kitty graphics animations**, and **ReGIS** support plus `OSC 133`/`OSC 3008` shell hooks without cloud lock-in. |
| **Retention, Expansion & Risks** | Retains VT purists, yet faces C++/`Qt 6`/OpenGL memory-safety and packaging weight, lost fold state on plain SSH, and zero native agent orchestration. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target `Contour` operators frustrated by plain-SSH sessions losing `OSC 133` blocks, fragile desktop-process fold state, or missing agent telemetry and worktrees.
* **Migration & proof-of-value:** Reuse existing `bash`/`zsh`/`fish`/`nushell`/`powershell` `OSC 133` habits via `srx shell-init`, running pure-Rust `srx-pty` (`alacritty_terminal` foundation) + `srx-ui`/`srx-tui` (`<15 MB` `srx-pty` plus `<50 MB` `srxd`), `waitpid` fallbacks in `srx-kernel.db`, `OSC 7501`/`7577`, and `AccessKit` updates.
* **Counter-messaging:** Keep `Contour`'s crisp collapsible command blocks and `[m`/`]m` jumps without `C++`/`Qt 6` memory risks, gained alongside persistent daemon reconnects and `srx-sandbox` agent execution.

---

## How Sharbh Surpasses or Uses This

### What Makes Contour Effective Today

* Turns standard `OSC 133` (`A`/`B`/`C`/`D`) and `OSC 3008` sequences into practical foldable command blocks, gutter exit-status marks, auto-collapse, and `[m`/`]m` jump motions alongside `SIXEL`, `Kitty`, and `ReGIS` graphics under `Apache-2.0`.

### How Sharbh Outperforms or Uses It

* **Pure-Rust semantic block engine:** Implements `OSC 133` folding, `auto_collapse_on_new_command`, gutter exit marks, and `[m`/`]m` navigation inside `srx-pty` + `srx-ui` (prefix-sum/B-tree height map) with zero C++ or `Qt 6` dependencies.
* **Agent-aware correlation (`OSC 7501` + `7577`):** Pairs `OSC 133` blocks with live `OSC 7501` agent states and token-authenticated `OSC 7577` resume metadata, feeding coalesced `10–15 Hz` updates through `AccessKit`.
* **Graceful fallback & authoritative persistence:** Stores block marks inside `srx-pty` so folds survive UI reconnects and records true exit codes via `waitpid` into `srx-kernel.db` when remote hosts omit shell hooks.

### Structural Weaknesses Sharbh Refuses to Inherit

* C++ / `Qt 6` / OpenGL runtime and packaging overhead inside a Rust workspace.
* Storing UI folding state exclusively in one fragile desktop window process.
* Trusting spoofable stdout `OSC 133;D` exit codes over OS `waitpid` results.

---

## Primary Sources

* [contour-terminal/contour GitHub repository](https://github.com/contour-terminal/contour)
* [Contour Terminal Official Website](https://contour-terminal.org/)
* [Contour Releases (`v0.8.0.9335`)](https://github.com/contour-terminal/contour/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
