# Yazi

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [sxyazi/yazi](https://github.com/sxyazi/yazi) *(`yazi-rs.github.io`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`, `LICENSE-ICONS`)
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.100.1`) async terminal file manager (`tokio`, `ratatui-core`, `ratatui-widgets`, `mlua` Lua `5.5`, `syntect` `regex-onig`, `image`, `russh`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Yazi** (`sxyazi/yazi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sxyazi/yazi` | SPDX `MIT` | release `v26.9.1` | stars `44,260` | pushed `2026-12-20` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ya` companion CLI (`yazi-cli`) for package/plugin management and IPC message passing. |
| **TUI** | Full | `yazi` (`yazi-fm`) async multi-column terminal file manager built on `ratatui-core`/`ratatui-widgets`. |
| **Desktop GUI** | None | Terminal emulator image protocols only (no standalone GUI window). |
| **IDE** | Partial | Embedded as file-picker wrapper inside Neovim, `Kaku`, and terminal workflows. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Stable vs nightly releases:** Publishes rolling `nightly` tags alongside dated stable tags (`v26.9.1` on `2026-09-01`, `v26.8.15` on `2026-08-15`).
* **Embedded Lua `5.5` runtime (`mlua`):** Links `mlua` (`0.12.3`) with `lua55`, `async`, and `userdata-wrappers` features for user plugins and previewers.
* **Built-in SSH client (`russh`):** Pulls `russh` (`0.66.2`) + `rustls` (`ring`) for remote file browsing.
* **Icon licensing note:** Ships separate `LICENSE-ICONS` alongside `MIT` `LICENSE` and root `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **Fully async Tokio I/O pipeline:** Uses `tokio` (`1.54.2`, `full`), `tokio-stream`, and `tokio-util` across `yazi-*` workspace crates (`yazi-actor`, `yazi-adapter`, `yazi-binding`, `yazi-boot`, `yazi-build`, `yazi-fm`, `yazi-cli`) to prevent UI freezes on slow disks.
* **Decoupled `ratatui` core:** Links `ratatui-core` (`0.1.2`) and `ratatui-widgets` (`0.3.2`) with `layout-cache` and `underline-color` rather than the monolithic umbrella crate.
* **Native image & syntax previewing:** Embeds `image` (`0.25.10`, 14 formats incl. `webp`, `exr`, `avif`/`tiff`) and `syntect` (`5.3.0`, `regex-onig`) for rich in-pane previews.
* **OS-native filesystem hooks:** Uses `rustix` (`1.1.6`) on Unix plus `objc2-disk-arbitration` (`0.3.2`) and `dispatch2` (`0.3.1`) on macOS for volume events.
* **Recent Rust toolchain baseline:** Targets Rust `edition = "2024"` and MSRV `1.100.1`, ahead of Sharbh's `1.92.0+` floor.
* **Why Sharbh supersedes `yazi`:** Sharbh integrates async file navigation, workspace tree views, and `tree-sitter`/image previews directly across TUI, Desktop GUI, and Web using **WASI 0.3** sandboxed plugins — avoiding embedded Lua `5.5` C runtimes and Oniguruma regex FFI.

```mermaid
flowchart LR
    FS["Local / CoW Worktree Files"] --> Nav["srx-search + Async Tokio Tree"]
    Nav --> Prev["tree-sitter / Safe Image Preview"]
    Prev --> Surf["srx-tui (Ratatui) / GUI / Web"]
```

---

## Release Notes and Feature Evolution

* **`nightly` (rolling, pushed `2026-12-20`, `44,260` stars, `MIT`):** Active Rust `1.100.1` workspace development with `mlua 0.12.3` (`lua55`), `russh 0.66.2`, `ratatui-core 0.1.2`, and `image 0.25.10`.
* **`v26.9.1` (`2026-09-01`):** Stable release tracked in `CHANGELOG.md#v2691`.
* **`v26.8.15` (`2026-08-15`):** Prior dated stable release tracked in `CHANGELOG.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `members = ["yazi-*"]`, `default-members = ["yazi-fm", "yazi-cli"]`, `edition = "2024"`, `rust-version = "1.100.1"`, `license = "MIT"`.
* **Key dependencies:** `tokio 1.54.2`, `mlua 0.12.3` (`lua55`), `ratatui-core 0.1.2`, `ratatui-widgets 0.3.2`, `syntect 5.3.0` (`regex-onig`), `image 0.25.10`, `russh 0.66.2`, `globset 0.4.22`.
* **Companion docs:** Ships `AGENTS.md`, `cspell.json`, `flake.nix`, `LICENSE-ICONS`, and `stylua.toml`.

---

## Developer Workflow Analysis

1. **Async tree without freezing:** Model directory enumeration and preview tasks on bounded Tokio channels inside Sharbh.
2. **Sandbox plugins with WASI 0.3:** Replace unsandboxed Lua `5.5` C plugins (`mlua`) with capability-gated WASI extensions.
3. **Decode images safely:** Bound memory and pixel dimensions when previewing untrusted repository images (`exr`, `tiff`, `webp`).
4. **Keep AST previews pure Rust:** Use `tree-sitter` instead of `syntect`/`regex-onig` for code previews.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `44,260` stars and `1,097` forks on `sxyazi/yazi` (`MIT`), `v26.9.1` / rolling `nightly`.
* **I/O throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed Lua `5.5` plugin surface:** `mlua` (`lua55`, `async`) embeds a C Lua interpreter allowing community plugins full host filesystem/process access outside strict capability sandboxes.
* **Image decoder attack surface:** Enabling `14` image formats (including `exr`, `dds`, `hdr`, `tiff`) increases parsing exposure on hostile repository assets unless bounded.
* **Oniguruma C regex (`regex-onig`):** Links C regex parsing for `syntect` syntax previews.
* **User pain points:** MSRV `1.100.1` rejects older Rust toolchains; Lua plugin API churn across dated releases; separate terminal image protocol quirks across emulators.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`44,260` stars, `MIT`), blazing async Tokio architecture, clean `yazi-*` workspace split, `ratatui-core 0.1.2`, `russh` remote browsing, and rich media previews.
* **Weaknesses:** Embeds C Lua `5.5` (`mlua`) and `regex-onig`; wide `14`-format image decoder footprint; `1.100.1` MSRV; terminal-only UI.
* **Opportunities:** Sharbh adopts async non-blocking file tree navigation natively across TUI, Desktop GUI, and Web with WASI 0.3 plugins and `tree-sitter` previews.
* **Threats:** Competes conceptually with built-in file explorers in ADEs and editors.

---

## Competitive Positioning and TCO

| Dimension | Yazi (`v26.9.1` / `nightly`) | Sharbh Explorer (`srx-tui` / `srx-ui`) |
| --- | --- | --- |
| Primary license | `MIT` (+ `LICENSE-ICONS`) | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.100.1` | `2024` / `1.92.0+` |
| Plugin runtime | Embedded C Lua `5.5` (`mlua`) | Capability-gated `WASI 0.3` |
| Syntax preview | `syntect` (`regex-onig` C) | Incremental `tree-sitter` AST |
| Remote access | Built-in `russh` | `srxd` + `iroh` E2EE relay |
| Surfaces | Terminal TUI + `ya` CLI | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Eliminates maintaining a Lua `5.5` plugin toolchain, Oniguruma C builds, and emulator-specific image protocol hacks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants instant async directory browsing, bulk rename, and live file/image previews without lag.
* **Remote operator:** Wants fast navigation across SSH/remote directories with responsive filtering.
* **Security team:** Wants capability-sandboxed plugins (no ambient Lua filesystem access) and memory-bounded image decoding.
* **Switching costs:** Low for navigation muscle memory; moderate for users with custom Lua plugins.

---

## STRIDE Threat Model

| Category | Risk in Yazi (`v26.9.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Control/bidi bytes disguise filenames | Sanitize names across TUI, GUI, Web |
| **Tampering** | Malicious Lua plugin modifies host files | Use capability-gated `WASI 0.3` plugins |
| **Repudiation** | Bulk file ops lack undo/audit trail | Record file ops + snapshots in `srx-audit.db` |
| **Information Disclosure** | Preview reads symlink outside workspace | Block symlinks exiting CoW worktree |
| **Denial of Service** | Hostile `exr`/`tiff` image spikes RAM | Enforce dimension/byte caps + timeout |
| **Elevation of Privilege** | Plugin executes arbitrary shell cmds | Deny host exec without explicit approval |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Malicious third-party Lua plugin | Host file theft | High | Plugin audit | Require `WASI 0.3` capability manifests |
| Oversized image preview triggers OOM | Crashed UI | Medium | Alloc cap | Limit decoded pixels and bytes |
| MSRV `1.100.1` blocks older build | Build failure | Low | CI matrix | Keep Sharbh core on rolling `1.92.0+` |
| Broken terminal image protocol | Garbled pane | Low | Capability probe | Fall back cleanly to text metadata |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, Vim/Neovim users, and Linux/macOS power users wanting a fast async replacement for `ranger`/`lf`/`nnn`. |
| **Positioning & Messaging** | Markets "blazing fast terminal file manager written in Rust, based on async I/O" (`yazi-rs.github.io`) under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `sxyazi/yazi` (`44,260` stars), crates.io, Homebrew, Nix flake, Linux distros, and Neovim plugin wrappers. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI/TUI (`$0`); no commercial SaaS tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral bottom-up PLG adoption fueled by terminal image previews, Lua extensibility, and dotfiles showcases. |
| **Ecosystem, Partnerships & Moats** | Fastest-growing Rust TUI file manager (`44,260` stars), active plugin registry via `ya`, and built-in `russh` remote support. |
| **Retention, Expansion & Risks** | Lua plugin configs add moderate stickiness; `1.100.1` MSRV churn and emulator image quirks remain maintenance friction. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship non-blocking async file exploration and previews natively in `srx-tui`/`srx-ui` without Lua `5.5` or `regex-onig` C dependencies.
* **Migration path to pure-Rust MIT Sharbh:** Preserve Miller-column speed, bulk actions, and remote browsing across CLI, TUI, Desktop GUI, and Web.
* **Auditability & governance counter-messaging:** Replace ambient-privilege Lua plugins with capability-gated `WASI 0.3` extensions and bounded image decoders (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Yazi Effective Today

* Combines `MIT` licensing (`44,260` stars), async Tokio I/O across modular `yazi-*` crates, `ratatui-core 0.1.2`, built-in `russh`, and instant previews.

### How Sharbh Outperforms or Uses It

* **Zero Lua C runtime:** Replaces `mlua` (`lua55`) with capability-gated `WASI 0.3` plugins.
* **Pure-Rust AST previews:** Uses `tree-sitter` instead of `syntect`/`regex-onig` and enforces pixel/byte caps on image decoding.
* **Cross-surface explorer:** Shares one async file-tree model across TUI, Desktop GUI, and Web.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding an unsandboxed C Lua interpreter for user plugins.
* Linking `regex-onig` and `14` unbounded image decoders inside the default file browser.
* Requiring Rust `1.100.1` just to inspect local directories.

---

## Primary Sources

* [sxyazi/yazi Repository (MIT)](https://github.com/sxyazi/yazi)
* [Yazi Official Website](https://yazi-rs.github.io)
* [Yazi `Cargo.toml`](https://github.com/sxyazi/yazi/blob/main/Cargo.toml)
* [Yazi `v26.9.1` Release](https://github.com/sxyazi/yazi/releases/tag/v26.9.1)

---

## Cross-References

* [Ratatui Dossier](../ratatui/README.md)
* [Kaku Dossier](../kaku/README.md)
* [zoxide Dossier](../zoxide/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
