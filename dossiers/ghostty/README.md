# Ghostty (`libghostty-vt`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [ghostty-org/ghostty](https://github.com/ghostty-org/ghostty) | [ghostty.org](https://ghostty.org)
* **Access & License:** Open-source, **MIT** (bundles `simdutf`, Highway, and Wuffs under permissive licenses)
* **Language / Stack:** **Zig** (`0.17+` pinned toolchain) + C ABI (`vt.h`); native Swift/AppKit/Metal on macOS and Zig/GTK 4/OpenGL on Linux
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ghostty-org/ghostty` | SPDX `MIT` | release `vt-1.1.0` | stars `65,426` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `ghostty` launcher flags (`+list-fonts`, `+list-themes`, `+show-config`, `+validate-config`) and shell integration scripts. |
| **TUI** | None | Desktop terminal emulator and embeddable VT library; no SSH multiplexer daemon. |
| **Desktop GUI** | Native | macOS (Swift/AppKit/SwiftUI + Metal with native GPU ligatures) and Linux/FreeBSD (Zig + GTK 4 + OpenGL). |
| **IDE** | Embedded | `libghostty-vt` powers integrated terminals in JetBrains IDEs (12.5M+ active users) and approved Neovim migrations. |
| **Web** | Library | `libghostty-vt` compiles to `wasm32` for browser terminal embeddings; no first-party hosted web app. |
| **Mobile** | Library | `libghostty-vt` builds cleanly as `xcframework` / native library for iOS and Android targets. |
| **Tablet** | Library | Embeddable via `libghostty-vt` (used by third-party clients such as Rex on iPadOS). |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config actions:** `+show-config --default --docs`, `+edit-config`, `+list-keybinds`, `+list-actions`, and `+crash-report` inspect live state without starting a GUI window.
* **Environment variables:** `GHOSTTY_RESOURCES_DIR`, `GHOSTTY_SHELL_FEATURES`, and `GHOSTTY_BIN_DIR` configure terminfo lookup and shell integration hooks.
* **Freestanding build mode:** `libghostty-vt` compiles with only `libc` or completely freestanding on bare-metal ARM and RISC-V targets.
* **Downstream wrappers:** Adopted by JetBrains IDEs, `opencode-pty`, ZenTerm, `cmux`, `Superlogical Rex`, Vercel Turborepo, and `devenv`.

---

## Core Concepts and Technical Mechanisms

* **Stable C ABI (`libghostty-vt` `vt-1.1.0`):** Exports opaque handles and enum-keyed getters/setters in `vt.h` with semver ABI stability guarantees introduced at `vt-1.0`. Host applications compiled against `1.0` link newer `1.x` minor releases without recompilation.
* **Multi-threaded per-terminal pipeline:** Separates the PTY read thread, write thread, and GPU render thread inside each terminal surface. Heavy byte floods do not stall keyboard input or frame presentation.
* **SIMD-accelerated UTF-8 and VT parser:** Integrates bundled `simdutf`, Highway, and Wuffs to scan plain ASCII/UTF-8 runs at vectorized speed before falling into escape-sequence state transitions.
* **Modern terminal protocol stack:** Implements Kitty graphics (`APC _ G ... ST`), Kitty keyboard (`CSI > flags u`), `OSC 133` semantic prompt marks, synchronized output (`DEC 2026`), and reflow-safe scrollback pages.
* **Strict non-renderer scope:** Intentionally omits font shaping, glyph atlases, and GPU draw calls from `libghostty-vt`. Hosts keep full control over CoreText, HarfBuzz, FreeType, Metal, Vulkan, or WebGPU pipelines.
* **Ecosystem bindings:** C ABI enabled community and vendor bindings across Rust, Zig, C++, Swift, Go, Python, and `.NET`.
* **Native macOS GPU ligatures:** Renders font ligatures directly inside the Metal shader path rather than falling back to slow CPU text shaping.
* **Config schema and live reload:** Uses plain `key = value` in `~/.config/ghostty/config.ghostty` with `Cmd + Shift + ,` / `ghostty +reload`, `+validate-config`, and `+show-config --default --docs`.
* **Automatic shell integration:** `shell-integration = detect` injects `OSC 133`, `jump_to_prompt`, cwd inheritance, and `ssh`/`sudo` terminfo wrapping for `bash`, `elvish`, `fish`, `nushell`, and `zsh`.
* **Security and Quick Terminal defaults:** Sets `clipboard-read = ask`, `clipboard-write = allow`, `clipboard-paste-protection = true`, and configurable `quick-terminal-position`/`quick-terminal-autohide` via global keybind.

```mermaid
flowchart LR
    Pty["PTY Byte Stream"] --> Reader["Read Thread (SIMD VT Parser)"]
    Reader --> Grid["libghostty-vt State Machine"]
    Grid --> Reflow["Scrollback Pages and Reflow"]
    Grid --> Host["Host Render Thread (Metal / OpenGL / Wasm)"]
    Input["Key / Mouse Events"] --> Writer["Write Thread (Kitty Keyboard)"]
    Writer --> Pty
```

---

## Release Notes and Feature Evolution

* **Ghostty `1.1`:** Added `copy_url_to_clipboard`, `quick-terminal-space-behavior`, and selection clipboard refinements post-`1.0`.
* **Ghostty `1.2`:** Rewrote the Linux GTK 4 frontend, brought native Quick Terminal support to Linux via Wayland `wlr-layer-shell`, added command palette, expanded SSH shell-integration terminfo wrapping, and reworked font rendering pipelines.
* **Ghostty `1.3` / `libghostty-vt` `vt-1.1.0` (2026):** Focused on deep performance tuning, plugged memory leaks triggered by heavy coding-agent output streams (such as Claude Code), fixed titlebar tabs and font glyph edge cases, and stabilized `vt-1.x` semver C ABI guarantees.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config file:** `~/.config/ghostty/config.ghostty` (also reads legacy `~/.config/ghostty/config`), plain `key = value` syntax.
* **Live reload:** `Cmd + Shift + ,` on macOS or `ghostty +reload` on Linux/CLI reloads configuration without restarting active shells.
* **Shell integration:** `shell-integration = detect` injects prompt-aware marks (`OSC 133`), `jump_to_prompt`, working-directory inheritance across splits, and automatic `ssh`/`sudo` terminfo wrapping for `bash`, `elvish`, `fish`, `nushell`, and `zsh`.
* **Clipboard security:** `clipboard-read = ask` (values: `allow`, `deny`, `ask`), `clipboard-write = allow`, and `clipboard-paste-protection = true`.
* **Quick Terminal:** `quick-terminal-position` (`top`/`bottom`/`left`/`right`/`center`), `quick-terminal-size`, `quick-terminal-screen = mouse`, `quick-terminal-autohide = true`. Requires explicit global keybind, for example `keybind = global:ctrl+grave_accent=toggle_quick_terminal`.

---

## Developer Workflow Analysis

1. **Instant global summon:** Developer presses the global Quick Terminal hotkey to drop down a GPU-accelerated shell over any app.
2. **Prompt-aware navigation:** Automatic shell integration marks prompts with `OSC 133`, letting users jump between command blocks and open splits in the current working directory.
3. **Heavy agent output stability:** Multi-threaded read/write/render pipeline and `1.3` memory-leak fixes keep interactive typing smooth during long agent log streams.
4. **Safe clipboard handling:** Default `clipboard-read = ask` and `clipboard-paste-protection = true` prevent untrusted TUI programs or pastes from silently reading secrets or running injected newlines.
5. **Config validation:** Developer edits `config.ghostty`, checks errors via `ghostty +validate-config`, and hot-reloads in place.

---

## Empirical Metrics and Benchmarks

* **Session density:** Upstream stress tests ran `10,000` active I/O-heavy `libghostty-vt` terminal sessions concurrently on a `4-core`, `8 GB` RAM Linux server.
* **Adoption scale:** Powers JetBrains IDE integrated terminals across more than `12.5 million` active users (`vt-1.0+`).
* **Frame target:** Targets `60 fps+` sustained under continuous animations and fast scrolling; macOS Metal pipeline avoids CPU ligature fallbacks.
* **Throughput and idle RSS:** Exact cross-emulator `vttest` byte/s and per-window idle RSS numbers inside Sharbh `srx-pty` remain `Unmeasured` until Checkpoint `0B` side-by-side benchmarks against `alacritty_terminal`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** `libghostty-vt` is a pure in-memory VT state machine with zero direct shell spawning, filesystem reads, or network calls. Full Ghostty runs child shells with ambient host user privileges.
* **CVEs and advisories:** No critical `libghostty-vt` `1.x` memory-corruption CVEs disclosed in NVD search as of `2026-12-20`. Review bundled C/C++ helpers (`simdutf`, Highway, Wuffs) explicitly through Sharbh's non-Cargo SBOM gate.
* **Pre-1.0 ABI churn (pain point):** Early embedders absorbed repeated breaking C ABI shifts before `vt-1.0` froze opaque handle contracts.
* **Cross-platform font metrics (pain point):** Matching CoreText on macOS against FreeType on Linux/FreeBSD triggered recurring Nerd Font sizing, CJK width, and DPI scaling bugs that drove the `1.2` font pipeline rewrite.
* **Zig build integration (pain point):** Integrating a pinned Zig `0.17+` toolchain into Cargo, CMake, and distro packaging pipelines adds CI cache weight and contributor setup friction outside pure-Cargo builds.

---

## Architectural Trade-offs and Limitations

* **External toolchain requirement:** Compiling `libghostty-vt` from source requires a pinned Zig `0.17+` compiler alongside Cargo, breaking zero-setup pure-Rust builds.
* **Non-Cargo transitive C/C++ code:** `simdutf`, Highway, and Wuffs sit outside `cargo-deny` inspection and require separate SBOM and license checks.
* **Thread-affinity requirement:** Opaque `libghostty-vt` handles are not `Send`/`Sync`. Hosts must pin creation, writes, queries, and drop to one actor thread and exchange owned snapshots across threads.
* **No session daemon or ADE surface:** Ghostty does not provide a crash-isolated multiplexer daemon, code editor, worktree orchestrator, or `Cedar` policy boundary.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Battle-tested `MIT` VT parser and reflow engine (`libghostty-vt` `vt-1.1.0`) behind a stable semver C ABI; proven at `10,000` concurrent server sessions (`4-core`, `8 GB` RAM) and `12.5M+` JetBrains users; SIMD UTF-8 (`simdutf`, Highway, Wuffs); Kitty graphics/keyboard, `OSC 133`, `DEC 2026`; safe clipboard defaults (`clipboard-read = ask`, paste protection). |
| **Weaknesses** | Requires pinned Zig `0.17+` toolchain outside Cargo; bundled C/C++ helpers (`simdutf`, Highway, Wuffs) sit outside `cargo-deny`; opaque handles are not `Send`/`Sync` (single-actor thread affinity required); cross-platform font metric drift (CoreText vs FreeType); zero session daemon, editor, or `Cedar` policy layer. |
| **Opportunities** | Standard embeddable VT engine across IDEs, terminals, `wasm32`, mobile, and iPadOS (`JetBrains`, `opencode-pty`, `ZenTerm`, `Rex`, `Turborepo`, `devenv`); optional high-speed `VtBackend` backend inside Sharbh `srx-pty`. |
| **Threats** | Pre-1.0 ABI churn memories deterring conservative embedders; CI weight and contributor friction from Zig `0.17+` builds; pure-Rust alternatives (`alacritty_terminal`) remaining simpler for offline zero-Zig Cargo builds. |

### Strategic Takeaways

* **SO:** Gate `libghostty-vt` as an optional `Foundation` backend behind Sharbh's `VtBackend` trait alongside pure-Rust default `alacritty_terminal`.
* **WO:** Wrap `libghostty-vt` inside a single-actor thread with owned snapshots to neutralize non-`Send`/`Sync` FFI hazards.
* **ST:** Audit `simdutf`, Highway, and Wuffs through Sharbh's non-Cargo SBOM gate before shipping optional prebuilt binaries.
* **WT:** Build crash-surviving `srx-pty`, `srx-ui`, and `Cedar` policies cleanly above the VT layer with zero Zig requirement on default builds.

---

## Competitive Positioning and TCO

| Dimension | Ghostty / `libghostty-vt` | Direct Category Rivals (`alacritty_terminal`, `wezterm-term`, `Kitty`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `MIT` OSS (extra Zig CI build cost) | `alacritty_terminal`/`wezterm-term` `MIT` pure Rust; Kitty `GPL-3.0` | `MIT` free core; zero-Zig default build |
| **Idle Footprint** | `10,000` headless sessions on `8 GB` RAM (desktop RSS `Unmeasured` here) | `Unmeasured` side-by-side until Checkpoint `0B` | `<15 MB` `srx-pty` base target |
| **Offline / Air-Gap** | Full offline; freestanding C/ARM/RISC-V builds | Full offline | `AirgapLocal` default |
| **Extensibility** | Stable C ABI (`vt.h`), `wasm32`, `xcframework`, shell integration | Rust crate APIs (`alacritty`, `wezterm`); Kitty socket API | `VtBackend` trait + `WASI 0.3` + `MCP` |
| **Governance / License** | `MIT` (+ permissive `simdutf`/Highway/Wuffs) | `alacritty` `Apache-2.0`/`MIT`; Kitty `GPL-3.0` | `MIT` core + non-Cargo SBOM gate |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Power User** | Summon a fast GPU terminal with Kitty graphics and safe clipboard defaults. | No crash-surviving multiplexer daemon or built-in agent orchestrator. | `config.ghostty`, themes, and `global:ctrl+grave_accent` habits. | Ghostty-grade protocols + persistent `srx-pty` + full ADE workspace. |
| **IDE / ADE Embedder** | Link a stable, fast VT state machine without writing a parser from scratch. | Pinned Zig `0.17+` build step, non-`Send`/`Sync` handles, C++ SBOM audit. | C ABI bindings (`vt.h`) and single-actor wrapper code. | Swappable `VtBackend` (`alacritty_terminal` default, `libghostty-vt` opt-in). |
| **Cross-Platform Packager** | Ship consistent Nerd Font and CJK rendering on macOS and Linux. | CoreText vs FreeType metric/DPI differences requiring `1.2` rework. | Distro packaging pipelines and Zig toolchain pinning. | Pure-Cargo default builds and shared `srx-icons` / glyph contracts. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious TUI sends forged escape sequence to spoof prompt marks or title. | `OSC 133` integration scoped to shell hooks; safe clipboard policy. | Terminal output shares channel with untrusted remote SSH output. |
| **Tampering** | Malformed escape sequence triggers memory corruption in C/Zig VT parser. | Fuzz-tested Zig safety checks; `libghostty-vt` memory-only scope. | Bundled C/C++ helpers (`simdutf`, Highway, Wuffs) outside Cargo checks. |
| **Repudiation** | Untracked shell commands run inside terminal window. | None inside pure VT library by design. | Host app must supply audit logging (`srx-audit.db`). |
| **Information Disclosure** | Untrusted TUI silently reads host clipboard via `OSC 52`. | Default `clipboard-read = ask` and `clipboard-paste-protection = true`. | Full Ghostty child shells inherit ambient host env/secrets. |
| **Denial of Service** | Coding agent floods stdout causing memory leak or UI freeze. | Multi-threaded read/write/render pipeline; `1.3` agent-stream leak fixes. | Host must enforce write-queue caps and backpressure. |
| **Elevation of Privilege** | Pasted newline or shell-integration quirk runs unintended command. | `clipboard-paste-protection = true` guards embedded newlines. | No OS sandbox around spawned user shells. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Zig `0.17+` build mismatch** | Medium | High | Contributor/CI compilation failure | Build error / version check | Keep `alacritty_terminal` default; pin Zig for opt-in feature. |
| **Cross-thread FFI handle misuse** | Critical | Low | Memory corruption / host crash | Rust `!Send`/`!Sync` + actor isolation | Pin handle to single dedicated thread; pass owned snapshots. |
| **Heavy agent output memory growth** | Medium | Medium | Terminal RSS spike | `1.3` regression suite / RSS monitor | Upgrade to `vt-1.1.0+`; enforce bounded scrollback pages. |
| **Font metric / DPI mismatch** | Low | High | Misaligned glyphs / CJK overlap | Visual inspection / bug reports | Manual font config override or `1.2+` renderer path. |
| **Desktop window crash** | High | Low | All active terminal tabs | Process exit event | Shells die (no standalone persistence daemon in Ghostty). |
| **Unaudited C/C++ helper CVE** | High | Low | Embedded VT parser security | Non-Cargo SBOM / advisory scan | Update pinned helper version and rebuild bindings. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal power users on macOS/Linux/FreeBSD who want native GPU rendering, plus IDE, tool, and mobile embedders linking `libghostty-vt` (`vt-1.1.0`). Targets platform teams standardizing VT semantics. |
| **Positioning & Messaging** | Positions Ghostty as a fast, native, standards-faithful emulator and `libghostty-vt` as a stable semver C ABI state machine. Highlights `10,000` concurrent server sessions (`4-core`, `8 GB` RAM) and `12.5M+` JetBrains users. |
| **Distribution & Acquisition Channels** | Powered by `65,359` GitHub stars (`ghostty-org/ghostty`, `vt-1.1.0`), `ghostty.org`, distro packages, and freestanding `wasm32`/`xcframework` builds. Downstream adopters (`JetBrains`, `opencode-pty`, `Rex`, `Turborepo`, `devenv`) multiply reach. |
| **Pricing, Packaging & Monetization** | Entire project ships free under `MIT` with permissive bundled helpers (`simdutf`, Highway, Wuffs). Commercial monetization or paid support offerings are absent (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-friction OSS adoption via plain `key = value` config (`config.ghostty`), `ghostty +validate-config`, and automatic shell integration. Embedders adopt `vt.h` once and upgrade `1.x` minor releases without recompilation. |
| **Ecosystem, Partnerships & Moats** | Stable C ABI with community bindings (Rust, Zig, C++, Swift, Go, Python, `.NET`) and Kitty protocol fidelity create a deep embedding moat. JetBrains adoption validates production reliability at scale. |
| **Retention, Expansion & Risks** | Safe clipboard defaults (`clipboard-read = ask`) and Quick Terminal workflows anchor user loyalty. Pinned Zig `0.17+` build requirements, non-Cargo C/C++ helpers, non-`Send`/`Sync` handles, and CoreText/FreeType drift raise maintainer cost. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Treat `libghostty-vt` (`MIT`, `vt-1.1.0`) as an optional `Foundation` backend behind Sharbh's `VtBackend` trait inside `srx-pty` (`ADR-0002`, `FF-004`), preserving upstream credit. Keep `alacritty_terminal` as the zero-Zig default offline Cargo build.
* **Fork/fallback hedge & supply-chain governance:** Pin every `libghostty-vt` handle to one dedicated actor thread with owned snapshots to isolate `!Send`/`!Sync` FFI state. Require `simdutf`, Highway, and Wuffs to pass Sharbh's non-Cargo SBOM gate alongside `cargo-deny` before shipping optional binaries.
* **Boundary messaging:** Sharbh wraps rather than forks `libghostty-vt` so downstream `vt-1.x` agent-stream memory fixes flow cleanly without maintenance drift. Meanwhile, Sharbh owns persistence (`srx-pty`), `srx-ui`, `srx-editor`, `srx-sandbox`, and `Cedar` policies under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Ghostty Effective Today

* Delivers a battle-tested, `MIT`-licensed VT parser and reflow engine (`vt-1.1.0`) behind a stable semver C ABI proven across `12.5M+` JetBrains users and `10,000` concurrent server sessions.
* Ships mature Kitty graphics, Kitty keyboard, `OSC 133`, and SIMD UTF-8 parsing with freestanding portability across desktop, mobile, and WebAssembly.

### How Sharbh Outperforms or Uses It

* **Optional `Foundation` behind `VtBackend` (`srx-pty`):** Sharbh keeps pure-Rust `alacritty_terminal` as the default offline Cargo build backend and gates `libghostty-vt` behind an optional feature flag implementing the exact same `VtBackend` trait (`ADR-0002`, `FF-004`).
* **Single-actor FFI confinement:** When enabled, `srx-pty` isolates every `libghostty-vt` handle on one dedicated actor thread with zero borrowed pointers crossing threads and zero blocking IPC inside parser callbacks.
* **Non-Cargo SBOM enforcement:** Bundles `simdutf`, Highway, and Wuffs only after passing Sharbh's non-Cargo SBOM and license gate alongside `cargo-deny`.
* **Full ADE layer above the VT core:** Wraps the VT engine with crash-isolated PTY persistence (`<15 MB` base RSS), `srx-ui` GPU rendering, `srx-editor`, CoW worktrees, and `Cedar`-enforced `srx-sandbox`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory pinned Zig `0.17+` toolchain on the default contributor build path.
* Unaudited bundled C/C++ helper libraries bypassing supply-chain gates.
* Cross-thread FFI handle unsafety or blocking writes inside VT callbacks.
* App-bound PTY lifetimes without crash-surviving session persistence or policy enforcement.

---

## Primary Sources

* [Ghostty GitHub Repository](https://github.com/ghostty-org/ghostty)
* [Ghostty Official Documentation](https://ghostty.org/docs)
* [Mitchell Hashimoto — libghostty-vt 1.0 Announcement](https://mitchellh.com)
* [Ghostty Release Notes](https://ghostty.org/docs/install/release-notes)

---

## Cross-References

* [Alacritty Dossier](../alacritty/README.md)
* [WezTerm Dossier](../wezterm/README.md)
* [Rex Dossier](../rex/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
