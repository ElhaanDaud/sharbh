# fzf

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [junegunn/fzf](https://github.com/junegunn/fzf) *(`junegunn.github.io/fzf`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.23.0`) command-line fuzzy finder (`fastwalk`, `tcell/v2`, `uniseg`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **fzf** (`junegunn/fzf`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `junegunn/fzf` | SPDX `MIT` | release `v0.76.0` | stars `85,056` | pushed `2026-12-21` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fzf` single Go binary supporting stdin pipelines, built-in `--walker`, and shell integrations (`--bash`, `--zsh`, `--fish`, `--nushell`). |
| **TUI** | Full | Interactive terminal picker (`tcell/v2`) with `--height`, `--border`, `--popup` (tmux 3.7+/Zellij), and `toggle-zoom` (`alt-z`, `v0.76.0`). |
| **Desktop GUI** | None | Terminal-only utility. |
| **IDE** | Partial | Vim/Neovim plugin (`README-VIM.md`, `plugin/`) and shell helpers wrapped by editor extensions. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shell integration env vars:** Reads `FZF_DEFAULT_OPTS`, `FZF_DEFAULT_COMMAND`, `FZF_CTRL_R_COMMAND`, and `FZF_ALT_C_COMMAND`.
* **Built-in directory walker:** `--walker`, `--walker-root`, and `--walker-skip` powered by `github.com/charlievieth/fastwalk` (`v1.0.14`).
* **Dynamic action bindings (`v0.75.0`):** Adds `{change,transform,bg-transform}-info-command` to execute shell commands when keybindings fire.
* **Popup zoom (`v0.76.0`):** Adds `toggle-zoom` (default `alt-z`) switching between `--height` area and full alternate screen or floating pane (`--popup` on tmux 3.7+ or Zellij).

---

## Core Concepts and Technical Mechanisms

* **Compact Go dependency graph (`go.mod`):** Relies on `fastwalk` (`v1.0.14`), `tcell/v2` (`v2.9.0`), `go-shellwords`, `go-isatty` (`v0.0.24`), `rivo/uniseg` (`v0.4.7`), and `golang.org/x/{sys,term,text}`.
* **Incremental streaming fuzzy matcher:** Filters arbitrary stdin lines concurrently while keeping cursor navigation responsive and preserving exact grapheme segmentation via `uniseg`.
* **Event-action binding DSL:** Maps keystrokes (`--bind`) to internal actions and external command runners (`execute`, `preview`, `transform`, `bg-transform-info-command`).
* **Multiplexer popup awareness:** Coordinates with tmux (`3.7`/`3.8+`) and Zellij floating panes via `--popup`; `v0.74.5` handles zoomed-pane restoration on tmux `3.8+`.
* **Zero-config shell hooks:** Ships built-in script generators (`--bash`, `--zsh`, `--fish`, `--nushell`) for `Ctrl-T`, `Ctrl-R`, and `Alt-C` workflows.
* **Why Sharbh supersedes `fzf`:** Sharbh ships a native pure-Rust incremental fuzzy picker shared across CLI, TUI, Desktop GUI, and Web palettes (`srx-term`/`srx-search`) with zero Go runtime, zero subprocess preview spawning, and policy-gated action bindings.

```mermaid
flowchart LR
    Source["Files / History / Symbols / Tasks"] --> Picker["srx Pure-Rust Fuzzy Engine (MIT)"]
    Picker --> Preview["In-Process AST Preview Pane"]
    Picker --> UI["CLI / TUI / Desktop GUI / Web Palette"]
```

---

## Release Notes and Feature Evolution

* **`v0.76.0` (`2026-12-14`, pushed `2026-12-21`, `85,056` stars, `MIT`):** Adds `toggle-zoom` (`alt-z`) using the alternate screen to expand `--height` or `--popup` panes to full screen.
* **`v0.75.0` (`2026-11-07`):** Adds `{change,transform,bg-transform}-info-command` dynamic info-line actions.
* **`v0.74.5` (`2026-10-11`):** Fixes `--popup` unzooming on tmux `3.8+` and fixes `--gap-line` grapheme slicing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/junegunn/fzf`, `go 1.23.0`, `LICENSE` (`MIT`, Copyright 2013–2026 Junegunn Choi).
* **Environment configuration:** `FZF_DEFAULT_OPTS`, `FZF_DEFAULT_COMMAND`, `FZF_CTRL_R_COMMAND`, `FZF_ALT_C_COMMAND`.
* **Core flags:** `--height`, `--border`, `--popup`, `--walker`, `--walker-root`, `--walker-skip`, `--bash`, `--zsh`, `--fish`, `--nushell`.

---

## Developer Workflow Analysis

1. **Unify pickers natively:** Replace ad-hoc `fd | fzf --preview 'bat ...'` pipelines with Sharbh's shared in-process fuzzy palette.
2. **Preserve keyboard muscle memory:** Support `alt-z` zoom toggle, multi-select, and history/file/directory jump modes inside `srx-term`.
3. **Eliminate shell-injection previews:** Render previews in-process via `srx-editor` instead of interpolating `{}` into shell command strings.
4. **Grapheme-safe layout:** Keep Unicode grapheme cluster handling intact across narrow panes and floating overlays.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `85,056` stars and `3,133` forks on `junegunn/fzf` (`MIT`), release `v0.76.0`.
* **Picker latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Shell execution via `--bind` / `--preview`:** Passing untrusted stdin items into `preview`/`execute`/`transform` strings risks command injection if placeholders are improperly quoted.
* **Ambient `FZF_DEFAULT_OPTS` injection:** Inherited environment variables can inject hidden `--bind` or command-execution flags into wrapper scripts.
* **Go binary overhead per spawn:** Spawning `fzf` alongside separate `fd` and `bat` binaries creates cross-process serialization overhead on every preview move.
* **User pain points:** Complex escaping rules inside `shellwords` bindings; tmux version drift (`3.7b` crash noted in `v0.74.5`); no native Desktop GUI or Web surface.

---

## SWOT Analysis

* **Strengths:** Iconic CLI UX (`85,056` stars, `MIT`), minimal Go deps (`fastwalk`, `tcell/v2`, `uniseg`), broad shell integration (`--bash`/`--zsh`/`--fish`/`--nushell`), and continuous polish (`toggle-zoom`).
* **Weaknesses:** Relies on shell string interpolation for previews and transforms; Go runtime separate from Rust ADE core; terminal-only (no GUI/Web palette).
* **Opportunities:** Sharbh delivers `fzf`-class responsiveness natively across CLI, TUI, Desktop GUI, and Web with typed Rust actions and zero shell escaping.
* **Threats:** Integrated command palettes in ADEs and modern terminals absorb the majority of interactive picking workflows.

---

## Competitive Positioning and TCO

| Dimension | fzf (`v0.76.0`) | Sharbh Palette (`srx-term` / `srx-search`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Go (`go 1.23.0`) | Pure Rust (`Edition 2024`) |
| Preview pipeline | External shell subprocess | In-process `tree-sitter` preview |
| Action dispatch | Shell-quoted `--bind` DSL | Typed Rust command registry |
| Env flag safety | `FZF_DEFAULT_OPTS` injectable | Explicit sandboxed config policy |
| Surfaces | CLI / TUI only | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Eliminates bundling Go binaries and debugging brittle cross-shell preview quoting scripts across OSes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants instant fuzzy switching across files, symbols, Git commits, and command history with live preview and zoom toggle.
* **Terminal operator:** Wants zero-latency keyboard navigation inside multiplexed panes without tmux version bugs.
* **Security team:** Wants zero shell-string interpolation of untrusted filenames or `FZF_DEFAULT_OPTS` action injection.
* **Switching costs:** Low; `fzf` muscle memory maps directly onto Sharbh's unified fuzzy palette while shell scripts remain unaffected.

---

## STRIDE Threat Model

| Category | Risk in fzf (`v0.76.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Control chars or ANSI escapes in stdin items | Sanitize control and bidi chars on render |
| **Tampering** | `FZF_DEFAULT_OPTS` injects unsafe `--bind` | Ignore untrusted ambient binding env vars |
| **Repudiation** | Ad-hoc `execute` leaves no audit record | Log executed actions in `srx-audit.db` |
| **Information Disclosure** | Preview hook reads unintended host files | Scope previews to active CoW worktree |
| **Denial of Service** | Unbounded stdin or slow preview command | Bounded ring buffer + cancellable async preview |
| **Elevation of Privilege** | Unquoted `{}` in `--preview` / `transform` | Typed zero-shell Rust action handlers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unquoted item in `--preview` runs shell cmd | Command injection | High | Static audit | Render previews in-process without shell |
| Grapheme split in narrow pane | Visual corruption | Low | Unicode test | Use Unicode grapheme width measurement |
| tmux `3.7b` popup crash (`v0.74.5` note) | Lost pane state | Medium | Multiplexer check | Use Sharbh's native multiplexer overlays |
| Giant stdin list spikes RAM | Picker stall | Medium | Memory cap | Bounded streaming index + eviction |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, SRE operators, and Vim/Neovim users seeking fast interactive filtering over files, history, and pipelines. |
| **Positioning & Messaging** | Markets the general-purpose command-line fuzzy finder (`junegunn.github.io/fzf`, `v0.76.0`) with Unix composability under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `junegunn/fzf` (`85,056` stars), GitHub releases, Homebrew, OS packages, `go install`, and Vim/shell plugin managers. |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` binary (`$0`); no commercial SaaS tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Iconic bottom-up PLG adoption powered by Unix pipe composability (`fd | fzf | xargs`), `Ctrl-R` history search, and dotfiles virality. |
| **Ecosystem, Partnerships & Moats** | Massive star count (`85,056`), rock-solid keyboard UX, zero-dependency Go binary, and universal shell integration. |
| **Retention, Expansion & Risks** | No commercial lock-in; risk of losing daily picking flows to unified ADE palettes that avoid subprocess preview hops. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship a zero-spawn pure-Rust fuzzy palette inside Sharbh with `tree-sitter` previews, grapheme safety, and `alt-z` zoom toggle.
* **Migration path to pure-Rust MIT Sharbh:** Match familiar `Ctrl-T`/`Ctrl-R`/`Alt-C` ergonomics across CLI, TUI, Desktop GUI, and Web without `FZF_DEFAULT_OPTS` scripts.
* **Auditability & governance counter-messaging:** Replace shell-interpolated `--preview`/`transform` hooks with typed Rust actions and `srx-audit.db` receipts (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes fzf Effective Today

* Sets the benchmark for fast, composable CLI fuzzy filtering (`85,056` stars, `MIT`, `v0.76.0`) with tiny Go dependencies, built-in shell scripts, grapheme-safe layout, and `toggle-zoom`.

### How Sharbh Outperforms or Uses It

* **Shared native picker:** Runs one pure-Rust incremental fuzzy engine across CLI, TUI, Desktop GUI, and Web command palettes.
* **In-process previews:** Connects directly to `srx-editor` and `srx-search` with zero subprocess startup overhead.
* **Shell-injection immune:** Replaces `--preview`/`transform` shell strings with typed Rust handlers and sandboxed policies.

### Structural Weaknesses Sharbh Refuses to Inherit

* Executing shell commands interpolated with untrusted stdin strings (`--preview` / `execute`).
* Accepting untrusted `FZF_DEFAULT_OPTS` environment variables that inject bindings.
* Coupling floating-pane geometry to external tmux version quirks.

---

## Primary Sources

* [junegunn/fzf Repository (MIT)](https://github.com/junegunn/fzf)
* [fzf `go.mod`](https://github.com/junegunn/fzf/blob/master/go.mod)
* [fzf `v0.76.0` Release Notes](https://github.com/junegunn/fzf/releases/tag/v0.76.0)
* [fzf `v0.74.5` Release Notes](https://github.com/junegunn/fzf/releases/tag/v0.74.5)

---

## Cross-References

* [fd Dossier](../fd/README.md)
* [bat Dossier](../bat/README.md)
* [starship Dossier](../starship/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
