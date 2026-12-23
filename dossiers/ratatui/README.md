# Ratatui

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [ratatui/ratatui](https://github.com/ratatui/ratatui) *(`ratatui.rs`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.88.0`) modular immediate-mode TUI library workspace (`ratatui-core`, `ratatui-widgets`, `ratatui-crossterm`, `ratatui-termina`, `ratatui-termwiz`, `ratatui-calendar`, `ratatui-macros`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Ratatui** (`ratatui/ratatui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ratatui/ratatui` | SPDX `MIT` | release `ratatui-v0.30.2` | stars `23,657` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library crate used to build CLI/TUI apps; ships `xtask` and `examples/apps/*`. |
| **TUI** | Full | Immediate-mode double-buffered terminal UI library across Linux, macOS, and Windows. |
| **Desktop GUI** | None | Terminal cell-grid rendering only (no GPU windowing layer). |
| **IDE** | None | Embedded inside terminal coding agents and ADE SSH/CLI clients. |
| **Web** | None | Core targets terminals (third-party WebAssembly backends exist outside core). |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `tui-rs-revival/ratatui` redirects cleanly to `ratatui/ratatui` on GitHub.
* **Modular multi-crate split (`0.30.x`):** Separates `ratatui-core`, `ratatui-widgets` (`v0.3.2`), `ratatui-crossterm`, `ratatui-termina`, `ratatui-termwiz`, `ratatui-termion` (excluded from default Windows members), `ratatui-calendar`, and `ratatui-macros`.
* **Wide ecosystem adoption:** Directly powers `gitui` (`0.30`), `yazi` (`ratatui-core 0.1.2`, `ratatui-widgets 0.3.2`), and `bottom` (`0.30.2`).
* **Workspace governance:** Ships `ARCHITECTURE.md`, `BREAKING-CHANGES.md`, `FUNDING.json`, `MAINTAINERS.md`, `SECURITY.md`, and `cliff.toml`.

---

## Core Concepts and Technical Mechanisms

* **Immediate-mode diffing renderer:** Draws widgets onto an offscreen `Buffer` of cells each frame and emits minimal ANSI delta updates to the terminal backend.
* **Decoupled `ratatui-core` ABI (`0.30.x`):** Lets library authors (such as `yazi` and `bottom`) depend on `ratatui-core` and `ratatui-widgets` without forcing one backend crate.
* **Pluggable terminal backends:** Supports `crossterm` (`0.29`), `termina`, `termwiz`, and Unix-only `termion` behind uniform `Backend` trait adapters.
* **Constraint-based layout engine:** Resolves `Flex`, `Margin`, `Rect`, and Cassowary-style constraints deterministically across resize events.
* **Low-RSS SSH baseline:** Operates cleanly without GPU drivers or WebViews, fitting Sharbh's `<30 MB` RSS budget for SSH and CLI TUI clients (`design/landscape.md`).
* **Why Sharbh uses it as Foundation:** Sharbh wraps `ratatui-core`/`ratatui-widgets`/`ratatui-crossterm` (`MIT`, zero copyleft, Edition `2024`, MSRV `1.88.0`) behind a first-party TUI surface trait rather than rebuilding terminal diffing and widget layout from scratch.

```mermaid
flowchart LR
    State["srxd Shared State Model"] --> Trait["srx-tui Trait Adapter (MIT)"]
    Trait --> Core["ratatui-core + ratatui-widgets"]
    Core --> CT["ratatui-crossterm (0.29)"]
    CT --> TTY["SSH / Local Terminal (Under 30 MB RSS)"]
```

---

## Release Notes and Feature Evolution

* **`ratatui-v0.30.2` / `ratatui-widgets-v0.3.2` (`2026-06-19`, pushed `2026-12-21`, `23,657` stars, `MIT`):** Advances the modular split workspace (`ratatui-core`, `ratatui-widgets`, `ratatui-termwiz v0.1.2`) on Rust Edition `2024` and MSRV `1.88.0`.
* **Ongoing `2026` maintenance:** Active commits continue through December 2026 across backend decoupling, layout caching, and documentation.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `resolver = "2"`, `edition = "2024"`, `rust-version = "1.88.0"`, `license = "MIT"`, `crossterm = "0.29"`, `ratatui = "0.30.2"`.
* **Default members:** `ratatui`, `ratatui-calendar`, `ratatui-core`, `ratatui-crossterm`, `ratatui-macros`, `ratatui-termina`, `ratatui-termwiz`, `ratatui-widgets`.
* **No ambient config files:** Pure Rust library; apps own keybindings, themes, and panic-hook terminal restoration.

---

## Developer Workflow Analysis

1. **Wrap behind a first-party trait:** Keep direct `ratatui` types inside `srx-tui` adapters so widget swaps remain localized.
2. **Guarantee panic-safe teardown:** Restore raw mode, alternate screen, and mouse capture in both `Drop` and panic hooks.
3. **Sanitize untrusted cell text:** Strip ANSI escape sequences and bidirectional override characters before inserting repo or agent strings into cells.
4. **Pin compatible modular crates:** Depend only on `ratatui-core`, `ratatui-widgets`, and `ratatui-crossterm` to avoid unnecessary backend deps.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `23,657` stars and `852` forks on `ratatui/ratatui` (`MIT`), `ratatui-v0.30.2`.
* **Target Sharbh budget:** `<30 MB` RSS for the SSH/CLI TUI client (`design/landscape.md`). Frame latency is `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Control-sequence injection in widgets:** Passing unsanitized external text (filenames, git logs, LLM output) into `Span`/`Paragraph` cells can emit raw terminal escapes on some backends unless stripped upstream.
* **Stuck raw-mode terminals on crash:** Unhandled panics or `SIGKILL` leave shells unusable with raw mode and mouse capture enabled.
* **Cross-version breaking changes:** Active `0.30.x` modularization requires tracking `BREAKING-CHANGES.md` when updating downstream widgets.
* **User pain points:** Immediate-mode apps must carefully manage scrollback/selection copy-paste and Unicode grapheme width consistency across diverse terminal emulators.

---

## SWOT Analysis

* **Strengths:** Dominant Rust TUI library (`23,657` stars, `MIT`), Edition `2024`, MSRV `1.88.0`, modular `ratatui-core` split, strong Windows/macOS/Linux support, and active maintenance.
* **Weaknesses:** No GPU rendering or native accessibility tree; breaking-change churn across minor releases; raw-mode crash recovery must be coded by every caller.
* **Opportunities:** Gives Sharbh a tiny, rock-solid `<30 MB` SSH/CLI client sharing state with Desktop GUI and Web surfaces.
* **Threats:** Emerging Zig/JS TUI frameworks (`opentui`) compete for mindshare, though none match pure-Rust integration for Sharbh.

---

## Competitive Positioning and TCO

| Dimension | Ratatui (`0.30.2`) | Sharbh `srx-tui` (`Foundation` Wrapper) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.88.0` | `2024` / `1.92.0+` |
| Backend | `crossterm` / `termina` / `termwiz` | `crossterm` via `srx-tui` trait |
| Escape sanitization | Caller responsibility | Mandatory cell sanitizer |
| Panic restore | Caller responsibility | Shared guard + signal handler |
| Role in Sharbh | Core TUI `Foundation` | SSH/CLI client under `<30 MB` |

* **Operational TCO:** Eliminates building and maintaining a bespoke terminal cell-diffing engine and layout solver inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SSH / CLI engineer:** Wants responsive, keyboard-driven multi-pane agent monitoring over slow remote SSH sessions without GUI dependencies.
* **Platform operator:** Wants low-memory (`<30 MB`) terminal dashboards that run cleanly on headless Linux hosts.
* **Security team:** Wants pure-Rust `MIT` rendering with zero Zig/JS FFI and mandatory sanitization of untrusted text before cell emission.
* **Switching costs:** Low; wrapping `ratatui-core`/`ratatui-widgets` behind `srx-tui` traits isolates future backend migrations cleanly.

---

## STRIDE Threat Model

| Category | Risk in Ratatui (`0.30.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Untrusted bidi chars spoof diff/status text | Strip bidi/control bytes before cell write |
| **Tampering** | Raw ANSI sequences mutate terminal state | Filter non-SGR escape codes in widget adapter |
| **Repudiation** | Ephemeral TUI hides audit history | Persist state transitions in `srx-audit.db` |
| **Information Disclosure** | Alt-screen exit leaks prior secrets | Clear sensitive buffers on exit/lock |
| **Denial of Service** | Giant log list stalls immediate-mode redraw | Virtualize rows + throttle frame rate |
| **Elevation of Privilege** | Crafted OSC sequences abuse host terminal | Block unsafe OSC writes from untrusted panes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Uncaught panic skips teardown | Broken raw-mode shell | Medium | Panic test | Install global panic/signal restore guard |
| `ratatui-core` minor API break | Build failure | Low | Cargo lock + CI | Pin minor version behind `srx-tui` trait |
| Unbounded list redrawn at 60 Hz | High CPU over SSH | Medium | Frame timer | Dirty-flag redraw + virtual viewport |
| Grapheme width mismatch | Misaligned borders | Low | Resize test | Use uniform Unicode width helper |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust CLI developers, infrastructure engineers, and AI-agent builders shipping interactive cross-platform terminal user interfaces. |
| **Positioning & Messaging** | Markets "a Rust crate for cooking up terminal user interfaces" (`ratatui.rs`, `0.30.2`) under `MIT` with modular backends and rich widgets. |
| **Distribution & Acquisition Channels** | Distributed via `ratatui/ratatui` (`23,657` stars), crates.io, `ratatui.rs` guides, templates, and flagship apps (`yazi`, `gitui`, `bottom`). |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source library (`$0`), supported via community sponsorships (`FUNDING.json`). Sponsor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Dominant Rust ecosystem PLG adoption: flagship TUIs prove reliability, drawing new Rust CLI projects to `ratatui-core` and `ratatui-widgets`. |
| **Ecosystem, Partnerships & Moats** | De facto standard Rust TUI ecosystem, modular `0.30.x` architecture, vibrant widget marketplace, and strong community docs. |
| **Retention, Expansion & Risks** | Low migration friction once an app adopts its layout/widget model; minor release breaking changes require disciplined upgrades. |

### Sharbh Counter-GTM Playbook

* **Foundation reuse positioning:** Embed `ratatui-core`, `ratatui-widgets`, and `ratatui-crossterm` (`MIT`) directly as Sharbh's SSH/CLI TUI `Foundation` under `<30 MB` RSS.
* **Zero-lock-in land-and-expand path:** Keep `srx-tui` wrapped behind first-party traits so CLI, Desktop GUI, and Web surfaces stay synchronized over one `srxd` state model.
* **Boundary messaging:** Enforce ANSI/bidi sanitization, virtualized redraws, and panic-safe terminal restoration across every Sharbh TUI pane (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Ratatui Effective Today

* Sets the pure-Rust standard for terminal UIs (`23,657` stars, `MIT`, `0.30.2`), offering Edition `2024`, MSRV `1.88.0`, decoupled `ratatui-core`/`ratatui-widgets`, and proven cross-OS reliability.

### How Sharbh Outperforms or Uses It

* **Direct `Foundation` reuse:** Powers Sharbh's SSH/CLI client inside `srx-tui` without inventing another cell-diffing engine.
* **Shared hardening wrapper:** Adds mandatory escape/bidi filtering, dirty-flag frame throttling, and panic-safe teardown.
* **Multi-surface parity:** Connects `Ratatui` seamlessly to the same `srxd` session state as Desktop GUI and Web clients.

### Structural Weaknesses Sharbh Refuses to Inherit

* Passing unsanitized repository or LLM strings directly into raw terminal cells.
* Leaving user shells stuck in raw mode or mouse-capture mode after crashes.
* Redrawing huge unvirtualized buffers continuously over slow SSH links.

---

## Primary Sources

* [ratatui/ratatui Repository (MIT)](https://github.com/ratatui/ratatui)
* [Ratatui Official Website](https://ratatui.rs)
* [Ratatui `Cargo.toml`](https://github.com/ratatui/ratatui/blob/main/Cargo.toml)
* [Ratatui `v0.30.2` Release Notes](https://github.com/ratatui/ratatui/releases/tag/ratatui-v0.30.2)

---

## Cross-References

* [gitui Dossier](../gitui/README.md)
* [Yazi Dossier](../yazi/README.md)
* [bottom Dossier](../bottom/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
