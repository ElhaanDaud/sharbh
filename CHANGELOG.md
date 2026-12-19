# Changelog

All notable changes to Sharbh appear in this file.

The format follows Keep a Changelog (`https://keepachangelog.com/en/1.1.0/`).
This project follows SemVer (`MAJOR.MINOR.BUGFIX`). It starts at `0.0.1` in `VERSION`.

## [Unreleased]

### Added

* Added `design/opentunnel/README.md` (`anomalyco/opentunnel`, `MIT`, `Supersede`), bringing the catalog to `350` dossiers (`112 Supersede`, `57 Foundation`, `137 Interop`, `44 Disqualified`).
* Added blind-TLS port-443 SNI fallback specifications to `features/surfaces.md`, `features/collaboration.md`, and `features/matrix.md` (`90` rows).

### Changed

* Refreshed `design/opencode-mobile/README.md` (`MIT`, `opentunnel` remote pairing, `relay/`, and voice call mode) and `design/opencode-desktop/README.md` (`plugins/pairing/init.js` and `pin_drag.rs`).
* Fixed one residual `ade` label inside the `features/surfaces.md` Mermaid diagram.

## [0.0.1] - 2026-12-19

### Added

* Completed Full Vision Induction across 16 tracks with 349 dossiers (`111 Supersede`, `57 Foundation`, `137 Interop`, `44 Disqualified`).
* Froze 7 Architecture Decision Records in top-level `adr/` with trait boundaries, fork paths, trade-offs, and future enhancements.
* Indexed 63 verified arXiv papers in `research/` with BibTeX, metadata, Mermaid map, and 8 topic briefs.
* Added `features/` with an 89-row cross-ADE feature matrix, token-saving matrix, auth-rotation matrix, and 12 single-word subsystem specs (including `features/workloads.md` for hosting `trinity`, `mycelium`, and `yantra`).
* Added analysis of `Headroom`, `RTK`, `Context Mode`, `LLMLingua-2`, `Repomix`, `Code2Prompt`, `OpenCode` auth rotation, `Bifrost`, and `CLIProxyAPI`.
* Added editor dossiers for `Sublime Text`, `Neovim`, `LazyVim`, and `Doom Emacs`.
* Added zero-subscription Git and BitTorrent v2 (`BEP 52` / `BEP 27`) collaboration specs for `Radicle`, `librqbit`/`mtorrent`, `git-bug`, and `git-appraise`.
* Defined all five first-party interfaces (`CLI`, `GUI`, `Web`, `Mobile`, `Tablet`) in `features/surfaces.md`.
* Added `VERSION` (`0.0.1`) and `scripts/` cross-platform packagers for CLI, macOS, Windows, Linux, Web, Mobile, and Tablet.
* Added Sharabheshwara brand artwork, sculpted app icon suite (`icon.jpg`, `mark.svg`, `mono.svg`), and `design/ICONOGRAPHY.md`.
* Added a single `MIT` `LICENSE` and standard open-source files (`SECURITY.md`, `CONDUCT.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, and `.github/` templates).

### Changed

* Adopted single-word filenames across Sharbh-authored files in `design/`, `design/assets/`, `adr/`, `features/`, and `research/`.
* Renamed first-party binaries, crates, and config paths from `ade-*` / `.ade/` to `srb`, `srbd`, `srb-*`, and `.srb/` (optional `sharbh` alias on Ruby/Sorbet hosts).
* Set repo-local project contact and commit email to `sarvex.jatasra@gmail.com`.
