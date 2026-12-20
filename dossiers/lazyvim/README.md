# LazyVim (`LazyVim/LazyVim`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source / Distribution:** [LazyVim/LazyVim](https://github.com/LazyVim/LazyVim)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Lua configuration distribution atop **Neovim**, `lazy.nvim`, `which-key.nvim`, `flash.nvim`, `mason.nvim`, and modular `Extras`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LazyVim (`LazyVim/LazyVim`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `LazyVim/LazyVim` | SPDX `Apache-2.0` | release `v16.0.3` | stars `28,026` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LazyVim (`v16.0.3`) transforms bare `Neovim` into a fast, keyboard-first IDE distribution through lazy loading, discoverable leader menus, AST jumps, and modular `Extras`.

* **Event-driven lazy loading (`lazy.nvim`):** Defers loading 40–60 plugins until a matching keybind, command, or filetype fires, keeping cold startup responsive.
* **Mnemonic `which-key.nvim` HUD:** Displays categorized floating keybinding hints after pressing `<leader>` (Spacebar, for example `<leader>f` for files) so shortcuts stay discoverable.
* **2-keystroke jumps (`flash.nvim`):** Overlays target labels on `s` searches and enables Treesitter AST-node jumps/selection on `S`.
* **Modular `Extras` catalog (`:LazyExtras`):** Bundles language packs, formatters, linters, DAP adapters, and UI presets as toggleable slices (`x` key) without bloating base configs.
* **External tool manager (`mason.nvim`):** Automates downloading and updating LSP servers, DAPs, linters, and formatters inside `:Mason`.
* **Fuzzy file/grep/buffer pickers:** Integrates high-speed pickers for instant symbol, file, and diagnostic jumps.
* **Zero-boilerplate onboarding:** Gives developers working LSP, formatting, and syntax ergonomics immediately without authoring hundreds of lines of Lua.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Launched via `nvim` CLI with headless sync commands (`nvim --headless "+Lazy! sync" +qa`). |
| TUI | Full | Flagship terminal-native modal IDE running inside any terminal emulator or SSH session. |
| Desktop GUI | Partial | Runs inside external Neovim GUI wrappers (`Neovide`, `Goneovim`); no first-party GUI app. |
| IDE | Full | Complete LSP, Treesitter, DAP, formatting, and fuzzy-picker IDE distribution. |
| Web | None | No browser IDE surface. |
| Mobile | None | No official mobile app. |
| Tablet | None | No official tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Headless plugin sync:** `nvim --headless "+Lazy! sync" +qa` refreshes lockfiles (`lazy-lock.json`) inside dotfiles automation or CI.
* **Extras UI command:** `:LazyExtras` toggles curated language/framework/AI packs backed by `lazyvim.json`.
* **Mason dashboard:** `:Mason` inspects installed external LSP, linter, formatter, and debugger binaries outside OS package managers.
* **Plugin lockfile:** `lazy-lock.json` pins Git commits for 40–60 plugins yet leaves transitive `mason.nvim` binary pulls unverified by SBOM or Sigstore.

---

## Architecture

```mermaid
flowchart LR
  User["Keyboard-First Developer"] --> UI["srx-ui / srx-tui (Native Leader HUD + 2-Key Jumps)"]
  UI --> Core["8 Compiled Lazy Rust Workers (Exact Lock)"]
  Core --> Mods["Declarative Extras Modules (No 50 Git Repos)"]
  Mods --> Gate["srx sync + srx doctor (SBOM + Sigstore + MIT Allowlist)"]
  Gate --> Safe["No Unverified Mason Binary Pulls"]
```

* Compiling modular `Extras` and leader HUDs directly into lazy Rust workers keeps LazyVim's UX speed while eliminating Lua plugin drift and unverified binary downloads.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `28,026` GitHub stars, release `v16.0.3`, pushed `2026-12-17`, SPDX license `Apache-2.0` (`LazyVim/LazyVim`).
* **Plugin graph scale:** Typical configs coordinate 40–60 independent Git plugins alongside external `:Mason` binaries.
* **Benchmark note:** Sharbh contains no measured cold-start comparison between `LazyVim` LuaJIT startup and `srx-tui` / `srx-ui`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Multi-repo plugin version skew:** Updating 40–60 independent Git plugins triggers breaking API shifts, config drift, and noisy lockfile merges.
* **Unverified `mason.nvim` downloads:** Auto-installing external binaries skips SBOM validation, Sigstore verification, and license allowlist gates.
* **Single-threaded LuaJIT runtime:** Inherits Neovim's single-threaded plugin loop and unsandboxed filesystem/network extension permissions.
* **No agentic control plane:** Ships zero `Cedar` policies, Task DAGs, token compaction, or `srx-oracle` blind holdout verification.
* **Config fragility on upgrades:** Deeply customized user Lua overrides break silently when upstream `LazyVim` major versions (`v16.x`) rename plugin specs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves lazy activation, `which-key` leader HUDs, `flash.nvim` 2-keystroke AST jumps, and modular `Extras` make keyboard-first editors fast and intuitive.
* Keeps initial developer configuration concise and cohesive under permissive `Apache-2.0` terms.

### How Sharbh Outperforms or Uses It
* **Compiled lazy Rust workers:** Activates 8 disposable version-locked Rust workers on demand instead of synchronizing 40–60 external Git plugin repos.
* **Native leader HUD and 2-key jumps:** Builds discoverable `which-key`-style overlays and Treesitter-aware jump labels directly into `srx-ui` and `srx-tui`.
* **Verified declarative `Extras`:** Replaces ad-hoc `:Mason` binary pulls with module flags audited by `srx sync` and `srx doctor` against Sharbh's SBOM, Sigstore, and license allowlist.
* **Sandboxed control plane:** Adds `Cedar` policies, `srx-sandbox`, Task DAGs, and `srx-oracle` holdouts natively.

### Structural Weaknesses Sharbh Refuses to Inherit
* No fragile 50-repo Lua plugin graphs prone to breaking version skew.
* No unverified external binary auto-downloads bypassing `sigstore` and SBOM gates.
* No unsandboxed editor extensions carrying ambient host privileges.

---

## Primary Sources

* [LazyVim/LazyVim GitHub repository](https://github.com/LazyVim/LazyVim)
* [LazyVim official documentation](https://www.lazyvim.org/)
* [lazy.nvim plugin manager](https://github.com/folke/lazy.nvim)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [Neovim Dossier](../neovim/README.md)
* [ADR-0001: GPU UI Framework](../../adr/0001-ui.md)
* [Design Directory Index](../README.md)
