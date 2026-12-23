# bat

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [sharkdp/bat](https://github.com/sharkdp/bat)
* **Access & License:** Open-source, **Dual `MIT OR Apache-2.0`** (`Cargo.toml`, `LICENSE-MIT`, `LICENSE-APACHE`)
* **Language / Stack:** **Rust** (`edition = "2021"`, MSRV `1.88`) syntax-highlighted `cat` clone and embeddable library (`bat` `0.27.0`, `syntect` + `regex-onig`, optional `gix` and `minus`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **bat** (`sharkdp/bat`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sharkdp/bat` | SPDX `Apache-2.0` | release `v0.27.0` | stars `61,949` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bat` binary (`v0.27.0`) targeting Linux, macOS, Windows (incl. ARM64), with automatic paging and Git gutter. |
| **TUI** | Partial | Embeds optional `minus` pager; no interactive file tree or editor. |
| **Desktop GUI** | None | Headless CLI and embeddable Rust crate. |
| **IDE** | Partial | Used as preview renderer inside `fzf`, `delta` (`bat 0.27.0`), and terminal workflows. |
| **Web** | None | Local terminal file viewer. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Library feature flags (`Cargo.toml`):** Separates `application`, `minimal-application`, `git` (`gix`), `paging` (`shell-words`, `grep-cli`, `minus`), `lessopen` (`execute` for `$LESSOPEN`), `build-assets`, and `regex-onig` (`syntect/regex-onig`).
* **Theme and pager env vars:** Reads `BAT_THEME`, `BAT_THEME_DARK`, `BAT_THEME_LIGHT`, `MANPAGER`, and `$LESSOPEN` (when built with `lessopen`).
* **Adaptive theme & line ranges (`v0.26.0`–`v0.27.0`):** Supports `--theme-dark`, `--theme-light`, negative relative `--line-range` (`bat -r :-10`), and context ranges (`bat -r 30::5`).
* **Auto-built cache (`v0.27.0`):** Automatically builds the syntax/theme cache on first run when custom assets exist without a cache.

---

## Core Concepts and Technical Mechanisms

* **Regex/TextMate highlighting via `syntect`:** Renders syntax colors using Sublime Text `.sublime-syntax` definitions and `.tmTheme` files compiled into serialized asset caches (`build/main.rs`).
* **Oniguruma regex engine (`regex-onig`):** Default application builds enable C-backed `syntect/regex-onig`, pulling native C build surface and backtracking exposure compared to pure-Rust AST parsing.
* **Git gutter via `gix`:** The default `git` Cargo feature links pure-Rust `gix` (`gitoxide`) to display added, modified, and removed line markers without invoking `git`.
* **Integrated paging and preprocessors:** Uses `minus` and `grep-cli` for paging (`--pager`), plus opt-in `lessopen` feature (`execute`) for external `$LESSOPEN` preprocessing commands.
* **Dotfile syntax mappings (`v0.27.0`):** Maps `.yamllint`, `.prettierrc`, `.eslintrc`, and `.clang-tidy` to YAML syntax highlighting out of the box.
* **Why Sharbh supersedes `bat`:** Sharbh already ships incremental `tree-sitter` AST grammars and native GPU/TUI rendering inside `srx-editor` and `srx-term`, eliminating Oniguruma C FFI, stale TextMate regexes, and subprocess pager hops.

```mermaid
flowchart LR
    File["Target Source File"] --> TS["tree-sitter AST Highlight (Pure Rust)"]
    TS --> Git["gix Diff Gutter (In-Process)"]
    Git --> View["srx-editor / srx-term Preview"]
    View --> Safe["Zero Oniguruma + Zero LESSOPEN"]
```

---

## Release Notes and Feature Evolution

* **`v0.27.0` (`2026-11-28`, pushed `2026-12-22`, `61,949` stars, `MIT OR Apache-2.0`):** Maps `.yamllint`, `.prettierrc`, `.eslintrc`, and `.clang-tidy` to YAML; auto-builds syntax/theme cache on first run with custom assets.
* **`v0.26.1` (`2025-12-02`):** Adds paging to `-h`/`--help` and fixes `--list-themes` hangs with explicit pagers and negative `<N:M>` line range parsing.
* **`v0.26.0` (`2025-10-19`):** Adds Windows/ARM64 builds, negative relative line ranges (`-r :-10`), and context ranges (`-r 30::5`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "bat"`, `version = "0.27.0"`, `license = "MIT OR Apache-2.0"`, `edition = "2021"`, `rust-version = "1.88"`.
* **Default features:** `default = ["application", "git"]` (`bugreport`, `build-assets`, `minimal-application`, `gix`).
* **Common flags:** `--plain`, `--line-range`, `--pager`, `--show-all`, `--theme-dark`, `--theme-light`, `--help`.

---

## Developer Workflow Analysis

1. **Replace regex previews with AST views:** Render code previews through `tree-sitter` inside Sharbh's shared document buffer.
2. **Keep pure-Rust Git gutters:** Use `gix` directly behind Sharbh's VCS trait for gutter marks without shelling out.
3. **Disable external preprocessors:** Never execute arbitrary `$LESSOPEN` shell commands on untrusted files.
4. **Unify dark/light theme tokens:** Drive preview colors from Sharbh's verified `brand/tokens.toml` palette rather than separate `.tmTheme` caches.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `61,949` stars and `2,008` forks on `sharkdp/bat` (`MIT OR Apache-2.0`), release `v0.27.0`.
* **Rendering benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **C regex engine (`regex-onig`):** Enabling `syntect/regex-onig` pulls the C Oniguruma library and permits expensive regex backtracking on hostile minified lines.
* **External `$LESSOPEN` command execution:** Optional `lessopen` feature executes external preprocessor commands configured via environment variables, creating command-injection risk on untrusted environments.
* **Cache staleness & asset size:** Custom syntaxes/themes require rebuilding binary caches (`v0.27.0` auto-builds, adding first-run latency).
* **User pain points:** Regex-based highlighting breaks on complex modern language constructs; spawning `bat` as a previewer inside `fzf` incurs per-keystroke process startup overhead.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`61,949` stars), dual `MIT OR Apache-2.0` license, pure-Rust `gix` Git gutter, adaptive light/dark themes, and reusable library crate (used by `delta 0.25.0`).
* **Weaknesses:** Relies on `syntect`/TextMate regexes instead of ASTs; default application build pulls C `regex-onig`; optional `$LESSOPEN` adds shell execution risk.
* **Opportunities:** Sharbh provides instant zero-fork `tree-sitter` file previews shared between CLI, TUI, Desktop GUI, and Web with unified themes.
* **Threats:** Built-in AST viewers inside modern ADEs replace standalone `cat` clones for interactive review.

---

## Competitive Positioning and TCO

| Dimension | bat (`v0.27.0`) | Sharbh Preview (`srx-editor` / `srx-term`) |
| --- | --- | --- |
| Primary license | `MIT OR Apache-2.0` | Clean-room `MIT` core |
| Highlighting engine | `syntect` (TextMate regex) | `tree-sitter` (incremental AST) |
| Native C FFI | `regex-onig` (default app build) | Pure Rust default |
| Git gutter | `gix` (`git` feature) | Shared `srx-git` (`gix` trait) |
| Theme source | `.tmTheme` binary cache | Shared `brand/tokens.toml` tokens |
| Preprocessor hook | Opt-in `$LESSOPEN` (`execute`) | Disabled by default |

* **Operational TCO:** Eliminates maintaining a second syntax grammar pack, Oniguruma C toolchain builds, and per-preview subprocess spawns.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants readable syntax-highlighted file previews with line numbers, line ranges, and Git change gutters.
* **Terminal operator:** Wants fast, theme-aware paging (`MANPAGER`, `--line-range`) that handles non-printable bytes via `--show-all`.
* **Security team:** Wants zero Oniguruma C surface and zero unreviewed `$LESSOPEN` command execution on untrusted repos.
* **Switching costs:** Low; `bat` is a stateless viewer, and Sharbh provides native AST-highlighted previews across every surface.

---

## STRIDE Threat Model

| Category | Risk in bat (`v0.27.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Control chars or ANSI escapes in file text | Escape non-printable bytes in preview pane |
| **Tampering** | Malicious custom syntax/theme cache | Verify theme tokens; avoid untrusted caches |
| **Repudiation** | Paged slice hides surrounding lines | Show explicit byte/line range header |
| **Information Disclosure** | `$LESSOPEN` reads extra host files | Disable arbitrary preprocessor hooks |
| **Denial of Service** | `regex-onig` backtracking on minified file | Use bounded `tree-sitter` incremental parsing |
| **Elevation of Privilege** | Crafted `$LESSOPEN` or `--pager` command | Never pass untrusted env vars to shell exec |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Hostile minified line stalls `regex-onig` | Hung preview | Medium | Timeout budget | Use `tree-sitter` + line length cap |
| Untrusted `$LESSOPEN` executes script | Arbitrary code run | High | Feature audit | Exclude `lessopen` / `execute` hooks |
| Custom pager blocks non-TTY pipe | Hung agent call | Medium | TTY check | Emit raw bounded text when non-interactive |
| Stale syntax cache misses dotfile | Plain unstyled view | Low | First-run check | Ship compiled `tree-sitter` queries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers, SRE operators, and terminal users wanting syntax-highlighted `cat` output with Git gutters and paging. |
| **Positioning & Messaging** | Markets "a `cat(1)` clone with wings" (`v0.27.0`) with automatic paging, Git integration, and theme support under `MIT OR Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `sharkdp/bat` (`61,949` stars), crates.io (`bat`), Homebrew, Linux distro packages, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free open-source dual `MIT OR Apache-2.0` CLI and crate (`$0`); no commercial enterprise tier. Sponsor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption via shell aliases (`alias cat=bat`), `MANPAGER`, `fzf` preview commands, and downstream embedding (`delta`). |
| **Ecosystem, Partnerships & Moats** | Broad OS packaging, huge TextMate syntax catalog via `syntect`, and pure-Rust `gix` integration. |
| **Retention, Expansion & Risks** | Zero lock-in; risk of losing interactive preview share to ADEs using incremental `tree-sitter` ASTs with shared theme tokens. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Render previews natively with `tree-sitter` and `gix` inside `srx-editor`/`srx-term` rather than shelling out to `bat`.
* **Migration path to pure-Rust MIT Sharbh:** Preserve line-range, plain, non-printable (`--show-all`), and adaptive light/dark ergonomics in one unified viewer.
* **Auditability & governance counter-messaging:** Drop Oniguruma C regex builds and `$LESSOPEN` shell execution hooks from the default viewing path (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes bat Effective Today

* Combines dual `MIT OR Apache-2.0` licensing (`61,949` stars, `v0.27.0`), `gix`-powered Git gutters, adaptive dark/light themes, negative relative line ranges, and library embedding (`delta 0.25.0`).

### How Sharbh Outperforms or Uses It

* **AST-grade highlighting:** Uses incremental `tree-sitter` grammars shared with the editor instead of TextMate regex definitions.
* **Zero-spawn previews:** Renders directly inside Sharbh's pane/palette buffer without launching `bat` per file switch.
* **Pure-Rust default posture:** Avoids C `regex-onig` dependencies and arbitrary `$LESSOPEN` shell preprocessors.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking Oniguruma C regex code (`regex-onig`) for default syntax highlighting.
* Allowing `$LESSOPEN` environment hooks to execute arbitrary shell commands.
* Maintaining a second disconnected theme cache apart from design tokens.

---

## Primary Sources

* [sharkdp/bat Repository (MIT OR Apache-2.0)](https://github.com/sharkdp/bat)
* [bat `Cargo.toml`](https://github.com/sharkdp/bat/blob/master/Cargo.toml)
* [bat `v0.27.0` Release Notes](https://github.com/sharkdp/bat/releases/tag/v0.27.0)

---

## Cross-References

* [fd Dossier](../fd/README.md)
* [delta Dossier](../delta/README.md)
* [ripgrep Dossier](../ripgrep/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
