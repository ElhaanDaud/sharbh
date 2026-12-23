# eza

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [eza-community/eza](https://github.com/eza-community/eza) *(`eza.rocks`)*
* **Access & License:** Open-source copyleft, **`EUPL-1.2`** *(incompatible with Sharbh `MIT` allowlist; `Cargo.toml`, `REUSE.toml`, `LICENSE.txt`)*
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.90`) modern `ls` replacement CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **eza** (`eza-community/eza`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eza-community/eza` | SPDX `EUPL-1.2` | release `v0.23.5` | stars `24,408` | pushed `2026-08-06` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `eza` Rust binary replacing `ls` with tree view, colors, Git status, icons, and extended attributes. |
| **TUI** | None | Formatted terminal output only. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | None | Called inside user shells. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `EUPL-1.2` license metadata:** Declares `license = "EUPL-1.2"` in `Cargo.toml`, `REUSE.toml`, `LICENSE.txt`, and `LICENSES/` — excluded from Sharbh's permissive Cargo allowlist (`AGENTS.md`).
* **Clean-room boundary:** Zero source code, templates, icon tables, or crate linkage may enter Sharbh core (`MIT`).
* **Packaging & checks:** Ships `powertest.yaml`, `deny.toml`, `flake.nix`, `justfile`, `benches/`, `completions/`, and `deb.asc`.
* **2026 release pace:** `v0.23.5` shipped `2026-07-09` (pushed `2026-08-06`), following `v0.23.4` (`2025-10-03`).

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies `eza`:** `EUPL-1.2` is a European copyleft license with share-alike obligations incompatible with Sharbh's `MIT`-only core allowlist (`AGENTS.md` Section 1).
* **Observable UX reference only:** Publicly observable concepts — inline Git status badges, tree view (`--tree`), human-readable permissions/sizes, and hyperlink support — are implemented independently in pure-Rust `MIT` inside `srx-search`/`srx-term`.
* **Rust Edition `2024` baseline:** `Cargo.toml` sets `edition = "2024"`, `rust-version = "1.90"`, `version = "0.23.5"`.
* **Maintained successor to `exa`:** Community fork formed after original `exa` stopped receiving updates, retaining `EUPL-1.2` heritage.
* **Extended metadata display:** Surfaces symlinks, octal permissions, timestamps, inode/block counts, and Git state in column/grid/tree layouts.
* **Clean-room `MIT` alternative in Sharbh:** Build directory listing directly on `ignore`/`globset` (`Unlicense OR MIT`), `gix` (permissive upstream crate), and Sharbh's own `brand/ICONOGRAPHY.md` icons with zero `EUPL-1.2` code.

```mermaid
flowchart LR
    Dir["CoW Worktree Directory"] --> Ig["ignore + gix (MIT / Apache-2.0)"]
    Ig --> List["Clean-Room srx Directory View (MIT)"]
    List --> Safe["Bidi-Safe Names + Zero EUPL-1.2"]
```

---

## Release Notes and Feature Evolution

* **`v0.23.5` (`2026-07-09`, pushed `2026-08-06`, `24,404` stars, `EUPL-1.2`):** Maintenance release resuming after a nine-month gap since `v0.23.4`.
* **`v0.23.4` (`2025-10-03`):** Updates nixpkgs/Cargo dependencies and ships SHA-256 release checksums.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "eza"`, `version = "0.23.5"`, `license = "EUPL-1.2"`, `edition = "2024"`, `rust-version = "1.90"`.
* **License files:** `LICENSE.txt`, `LICENSES/`, `REUSE.toml` (SPDX `EUPL-1.2`).
* **Packaging metadata:** `[package.metadata.deb]` maps `target/release/eza` and manpage `man/eza.1`.

---

## Developer Workflow Analysis

1. **Enforce clean-room exclusion:** Block `eza` from `Cargo.toml`, `Cargo.lock`, prompts, and bundled toolchains via `cargo xtask` license gates.
2. **Re-implement concepts cleanly:** Build `srx` tree/list views over `ignore` and `gix` (`MIT`/`Apache-2.0`) with Sharbh's own icon tokens.
3. **Sanitize filenames uniformly:** Strip control and bidirectional override characters before printing directory entries on any surface.
4. **Integrate Git status in-daemon:** Pull cached `gix` flags inside `srxd` instead of spawning an external `ls` replacement per command.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `24,404` stars on `eza-community/eza` (`EUPL-1.2`), release `v0.23.5`.
* **Listing benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license risk (`EUPL-1.2`):** Linking `eza` code or themes/assets into `MIT` software violates Sharbh's strict clean-room license boundary.
* **Filename terminal injection:** Directory listings displaying unsanitized filenames risk ANSI escape or bidi spoofing unless filtered.
* **Slowed maintainer cadence:** Nine-month gap between `v0.23.4` (`2025-10-03`) and `v0.23.5` (`2026-07-09`), with maintainer noting personal bandwidth limits in release notes.
* **User pain points:** Requires Nerd Fonts for default icons; separate binary install with no GUI/Web explorer parity.

---

## SWOT Analysis

* **Strengths:** Popular modern `ls` UX (`24,404` stars), Edition `2024` Rust, inline Git status, tree views, and `REUSE.toml` license clarity.
* **Weaknesses:** **`EUPL-1.2` copyleft** disqualifies code/crate reuse in `MIT` core; slower single-maintainer release pace (`2026`); Nerd Font dependency.
* **Opportunities:** Gives Sharbh a clear observable UX benchmark for clean-room `MIT` directory and tree listings inside `srx-search`/`srx-term`.
* **Threats:** Built-in ADE explorers and file managers (`yazi`) subsume interactive directory browsing.

---

## Competitive Positioning and TCO

| Dimension | eza (`v0.23.5`) | Sharbh Listing (`srx-search` / `MIT`) |
| --- | --- | --- |
| Primary license | **`EUPL-1.2` (Disqualified)** | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.90` | `2024` / `1.92.0+` |
| Git status | Embedded CLI lookup | Cached `srxd` `gix` state |
| Icon set | Nerd Font glyphs | Verified `brand/ICONOGRAPHY.md` |
| Code reuse in Sharbh | Zero (excluded) | First-party `MIT` implementation |
| Surfaces | CLI only | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Eliminates copyleft legal review, Nerd Font patching issues, and external CLI installation drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants readable, colorized directory listings with tree view and Git modification indicators.
* **Compliance team:** Wants strict exclusion of `EUPL-1.2` copyleft code and assets from Sharbh's `MIT` codebase.
* **Security operator:** Wants bidi-safe filename display and zero terminal escape injection inside untrusted repositories.
* **Switching costs:** Zero; `eza` is stateless and Sharbh provides native directory listing and Git badges out of the box.

---

## STRIDE Threat Model

| Category | Risk in eza (`v0.23.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Bidi/control chars spoof filenames | Strip control/bidi bytes on all surfaces |
| **Tampering** | Copyleft code leaks into `MIT` repo | Enforce CI Cargo license allowlist |
| **Repudiation** | Missing symlink target visibility | Display canonicalized symlink targets |
| **Information Disclosure** | Hyperlink OSC 8 masks target path | Validate scheme + display target |
| **Denial of Service** | Unbounded `--tree` on giant repo | Enforce depth and entry count caps |
| **Elevation of Privilege** | Untrusted `eza` binary on `PATH` | Run native in-process `srx` listing |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `EUPL-1.2` crate enters `Cargo.lock` | License gate failure | High | `cargo xtask` check | Hard-exclude `EUPL-1.2` in allowlist |
| Huge monorepo `--tree` floods terminal | Hung pane | Medium | Entry cap | Bound depth and total lines |
| Malicious filename carries ANSI bytes | Terminal spoofing | High | Output sanitizer | Strip control/bidi chars unconditionally |
| Missing Nerd Font glyph | Broken icons | Low | Icon table | Use verified Sharbh icons |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux and macOS terminal users, dotfiles enthusiasts, and developers replacing POSIX `ls` with colorized, Git-aware listings. |
| **Positioning & Messaging** | Markets "a modern replacement for `ls`" (`eza.rocks`, `v0.23.5`) reviving `exa` with active maintenance under `EUPL-1.2`. |
| **Distribution & Acquisition Channels** | Distributed via `eza-community/eza` (`24,404` stars), crates.io, Homebrew, Nix flake, Linux distros, and DEB packages. |
| **Pricing, Packaging & Monetization** | Free `EUPL-1.2` open-source CLI (`$0`); no commercial tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up dotfiles PLG adoption (`alias ls=eza`) succeeding `exa` across terminal guides and shell presets. |
| **Ecosystem, Partnerships & Moats** | Strong `exa` legacy mindshare, crisp default flags, and broad OS packaging. |
| **Retention, Expansion & Risks** | Zero lock-in; `EUPL-1.2` blocks embedding inside permissive `MIT` ecosystems, and slower maintainer cadence raises bus-factor risk. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Build fast, Git-aware directory and tree listings natively inside `srx` under `MIT` using `ignore` and `gix` — zero `EUPL-1.2` code.
* **Migration path to pure-Rust MIT Sharbh:** Deliver crisp column, tree, and Git-badge ergonomics across CLI, TUI, Desktop GUI, and Web with no Nerd Font dependency.
* **Auditability & governance counter-messaging:** Guarantee 100% permissive `MIT` provenance, bidi-safe filename rendering, and bounded tree traversal (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes eza Effective Today

* Offers a clean, beloved `ls` replacement UX (`24,404` stars, `v0.23.5`) combining tree views, inline Git status, and `REUSE.toml` license transparency.

### How Sharbh Outperforms or Uses It

* **Permissive clean-room `MIT`:** Implements directory listing from `ignore` and `gix` (`MIT`/`Apache-2.0`) with zero `EUPL-1.2` linkage.
* **Unified multi-surface view:** Shares identical Git badges and file metadata across CLI, TUI, Desktop GUI, and Web.
* **Hardened traversal:** Caps `--tree` depth/entries and sanitizes control/bidi characters on every surface.

### Structural Weaknesses Sharbh Refuses to Inherit

* `EUPL-1.2` copyleft contamination inside a permissive `MIT` codebase.
* Single-maintainer release gaps delaying dependency and security updates.
* Nerd Font requirements for readable baseline file listings.

---

## Primary Sources

* [eza-community/eza Repository (EUPL-1.2)](https://github.com/eza-community/eza)
* [eza Official Website](https://eza.rocks)
* [eza `Cargo.toml`](https://github.com/eza-community/eza/blob/main/Cargo.toml)
* [eza `v0.23.5` Release Notes](https://github.com/eza-community/eza/releases/tag/v0.23.5)

---

## Cross-References

* [Yazi Dossier](../yazi/README.md)
* [fd Dossier](../fd/README.md)
* [ripgrep Dossier](../ripgrep/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
