# LazyVim (`LazyVim/LazyVim`)

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source Repository:** `https://github.com/LazyVim/LazyVim`
* **Access and License:** Open-source **`Apache-2.0`**
* **Language / Stack:** Lua configuration distribution atop `Neovim` and the `lazy.nvim` plugin manager
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `LazyVim/LazyVim` | SPDX `Apache-2.0` | release `v16.0.3` | stars `28,026` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

LazyVim turns raw Neovim into a batteries-included IDE with fast startup and discoverable keyboard workflows.

* **Event, key, and filetype lazy loading:** Defers plugin initialization via `lazy.nvim` until a keybinding, command, or file type fires.
* **Mnemonic `which-key` HUD:** Pops up live contextual keybinding hints after leader keys so users learn shortcuts without manuals.
* **Fuzzy pickers and 2-keystroke jumps:** Integrates fast fuzzy file/grep/buffer pickers and `flash.nvim`-style 2-keystroke screen-jump labels.
* **Modular Extras:** Organizes language packs, formatters, DAP adapters, and UI presets as toggleable configuration slices.

---

## Architectural Trade-offs and Limitations

* **Plugin version skew:** Coordinating 40–60 independent Git plugins causes breaking updates, config drift, and fragile lockfiles.
* **Unpinned binary downloads:** Common Mason tool installers pull external binaries outside Sharbh's SBOM, Sigstore, and license allowlist gates.
* **Lua runtime overhead:** Still inherits Neovim's single-threaded LuaJIT loop and unsandboxed plugin permissions.
* **No agentic control plane:** Ships zero `Cedar` policy, Task DAGs, token compaction, or `srx-oracle` holdout isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves lazy feature activation, `which-key` leader HUDs, 2-keystroke jumps, and modular Extras make keyboard-first IDEs fast to adopt.

### How Sharbh Outperforms or Uses It

* **Compiled lazy workers instead of 50 Git plugins:** Sharbh activates 8 disposable Rust workers on demand with exact version locks and zero plugin drift.
* **Native `which-key` HUD and 2-keystroke jumps:** Ships discoverable leader-key overlays and jump labels directly inside `srx-ui` and `srx-tui`.
* **Declarative Extras with SBOM checks:** Replaces ad-hoc Mason pulls with verified module flags checked by `srx sync` and `srx doctor` under the license allowlist.

### Structural Weaknesses Sharbh Refuses to Inherit

* Fragile multi-repo Lua plugin graphs prone to upstream version skew.
* Unverified external binary auto-installs outside `sigstore` and SBOM gates.
* Unsandboxed editor extensions lacking capability isolation.

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [Neovim Dossier](../neovim/README.md)
* [ADR-0001: GPU UI Framework](../../adr/0001-ui.md)
* [Design Directory Index](../README.md)
