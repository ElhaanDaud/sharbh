# Changelog

All notable changes to Sharbh appear in this file.

The format follows Keep a Changelog (`https://keepachangelog.com/en/1.1.0/`).
This project follows SemVer (`MAJOR.MINOR.BUGFIX`). It starts at `0.0.1` in `VERSION`.

## [Unreleased]

### Added

* Added `cargo xtask version {show,check,sync}`, root/workspace/lockfile/backlog drift checks, `VERSION_INVALID` validation in `srx-docgen`, and the hard Usable ADE Readiness Gate blocking `>= 0.1.0-alpha.1` until core Desktop/TUI ADE crates and backlog tasks complete.
* Added `crates/srx-icons` (`53` semantic glyphs, WCAG AA/AAA palette tokens, BMP/ASCII fallbacks, and reduced-motion mapping) and `crates/srx-editor` (`ropey 1.6` buffer, `ADR-0004` offsets, `FenwickHeightIndex`, modal engine, line diff, `HashAnchoredAnnotation`, `TokenStore`, and search). Extended the CI dependency wall across `srx-icons` and `srx-editor`.
* Added `dossiers/kaku/README.md` (`tw93/Kaku`, `MIT`, `Supersede`). The catalog now holds `450` dossiers (`185 Supersede`, `60 Foundation`, `158 Interop`, `47 Disqualified`).
* Added bounded `OSC` parsing (`133`, `7501`, `7577`, `8`) and `DEF-001` wire/OSC fuzz tests in `srx-proto`. Extended the POSIX-portable `K-INV-15` CI wall across `srx-proto`, `srx-kernel`, and `srx-store`, and closed `DEF-001`.
* Added standalone zero-dependency `crates/srx-flow` (`scripts/flow.sh`) for persistent worktrees, single-writer bisecting Refinery queues, `CHANGELOG.d/` fragment folding, isolated Refinery build targets with optional `sccache`, Gate 1 dependency checks, SHA-256 wave promotion manifests, `AdeSpanEvent` JSONL with secret redaction, and `.githooks/{pre-commit,pre-push,reference-transaction}`.
* Added dynamic `.srx/ste-glossary.toml` banned-term loading and the `DEFERRED.md` non-increasing open-row gate (`srx-docgen deferred-check`), and wired `srx-flow` checks and `cargo-deny` into `.github/workflows/docs.yml`.
* Added pre-kickoff supply-chain and meta-tooling baseline (`deny.toml`, `.srx/ste-glossary.toml`, `rust-toolchain.toml`, `DEFERRED.md`), synced `srx-track` across all `449` dossiers, and added `srx-track`, TOML/SVG, and `cargo-deny` CI checks.
* Completed live GitHub GraphQL enrichment of `272` tail repos from `andyrewlee/awesome-agent-orchestrators`. All three Tier-1 sources now reach `100.0%` verified accounting (`449` total: `184 Supersede`, `60 Foundation`, `158 Interop`, `47 Disqualified`). Added `16` standalone dossiers, routed `249` repos into verdict-homogeneous clusters, and logged `6` `GONE` plus `8` alias rows.
* Added 22-source, `2,114`-repo index-first research rerun (`dossiers/sources.md`) and `50` standalone dossiers (`Canario`, `OpenChamber`, `OpenDesign`, `DESIGN.md`, `nvx`, `Herdr`, `OrcaReplay`, `Crit`, `Plannotator`). Added `19` verdict-homogeneous clusters and `12` stale refreshes (`433` total: `171 Supersede`, `60 Foundation`, `155 Interop`, `47 Disqualified`).
* Added `adr/microvm.md` (`ADR-0008`: out-of-process `microsoft/nvx` `Interop` for Windows `WHP` `Tier1MicroVm`, zero `GPL-2.0` kernel bundling).
* Added `design/renderer.md` detailing the two-stage `StranglerSeam`, 10-primitive `SrxDisplayList`, two-module `srx-web` split, and `W1`–`W5` GUI benchmark plan.
* Folded `12` Goldfish-verified contracts into `specs/` and `features/`. Covers `Invariant 3c` instruction-file protection, `INV-SURF-24` Punycode/`OSC 8` anti-spoof, Composer-State Guard, orphan MCP reap, `DESIGN.md` loader, and `V-INV-21` proof bundle. Adds replay tape, `LoopThrashGuard`, `file_edit_intents`, delta symbol index, `PolicyMode::Observe`, and `VER-SURF-57..59`. `VERSION` remains `0.0.1`.

* Added `dossiers/opentunnel/README.md` (`anomalyco/opentunnel`, `MIT`, `Supersede`). The catalog now holds `347` dossiers (`109 Supersede`, `57 Foundation`, `137 Interop`, `44 Disqualified`).
* Added blind-TLS port-443 SNI fallback specifications to `features/surfaces.md`, `features/collaboration.md`, and `features/matrix.md`.
* Added TV 10-foot interface (`srx-tv` and `scripts/tv.sh` for tvOS, Android TV, and Linux/Web kiosk), completing all six first-party surfaces.
* Added `features/frontier.md` and Section `1.18` in `features/matrix.md` (`101` rows total) covering 30 multi-surface tool families and 10 frontier capabilities.
* Added `features/defaults.md` codifying the principle of sensible defaults (zero-config startup, fail-closed precedence, progressive disclosure) and expanded `features/matrix.md` to `102` rows across `14` subsystem specs.
* Added clean-room pure-Rust routed remote compute (`srx compute` and `srx-remote`) to `features/compute.md`, `features/defaults.md`, `features/workloads.md`, and `features/matrix.md` (`106` rows total).
* Added nine normative Rust crate specifications and index in `specs/README.md` (`/egm-draft`), covering `proto`, `kernel`, `sandbox`, `pty`, `compute`, `agent`, `collab`, `surfaces`, and `verify`.
* Added `features/wishlist.md` with `84` sourced 2025–2026 internet ADE feature demands (`18` net-new, `16` partial) and `12` rejected anti-features.
* Folded all `14` wishlist gaps (`W-01`–`W-14`) and `12` upgrades (`U-01`–`U-12`) into `features/matrix.md` Section `1.19` and eight normative `specs/*.md` files.
* Published and approved master architecture document in `design/architecture.md` after 2-wave `/egm-review` (8 Wave-1 + 2 Wave-2 Goldfish audits) and cross-spec reconciliation. `VERSION` remains `0.0.1`.
* Added `16` Track 6 AppSec, code-quality, and CNAPP dossiers (`sonarqube`, `wiz`, and `14` peers). Refreshed `coderabbit` (`363` total: `114 Supersede`, `59 Foundation`, `145 Interop`, `45 Disqualified`).
* Folded 7-lens `/egm-brainstorm` AppSec contracts into `features/{matrix,security,verification}.md`, `specs/{verify,sandbox,agent}.md`, and `design/architecture.md` (`V-TEST-31..38`, `V-IDX-06`, shared secret matcher, 3-state reachability, `srx-advisory.db`, `CodeGraph`, package/build confinement).
* Added `design/roadmap.md` (`v0.1.0`–`v1.0.0`, `15 + 11 + 8 + 5 = 39` crates) and closed `Q5` (`Unicode-3.0` transitive data-table crates only, with `NOTICE` attribution). Fixed `WriteFile` Invariant 3c, `V-TEST-38`, and `V-IDX-06`. `VERSION` remains `0.0.1`.
* Folded 7-lens `/egm-brainstorm` Desktop GUI stack across specs, ADRs, design, iconography, features, and packaging (`41` crates: `15 + 13 + 8 + 5`). Added `wasm32`-clean `srx-kit`, dev/CI UDS `srx-drive`, `gpui_platform_apple` `cbindgen` patch, and throttled built-in `AccessKit`. Removed `v0.2.0` in-process OS WebViews (`srx-webview` in `v0.3.0`). Added `PackedViewportFrameV1` (`PTY-17`), 3-tier `ChangeId` provenance (`ReadProvenance`), `INV-GUI-01..12`, `VER-SURF-26..36`, and WCAG/IME/keybinding fixes. `VERSION` remains `0.0.1`.
* Added `scripts/sharbh.wxs` (WiX v4 per-user MSI definition for the `13` `v0.2.0` desktop runtime binaries, excluding `srx-drive.exe` and `srx-wasm.exe`).
* Added `features/voice.md` and `scripts/relay.sh`. Folded all 4 `/egm-brainstorm` subsystem waves plus Desktop GUI UX/DX contracts (`A1`–`A4`, historical `41`-crate slice: `16 + 12 + 5 + 8`). `VERSION` remains `0.0.1`.
* Re-sliced Sharbh after 7-lens ORCA-core + Mobile `/egm-brainstorm` (`44` crates: `25 + 9 + 2 + 8`). `v0.1.0` (`0A`–`0E`) ships a 3-OS Desktop + TUI + Mobile/Relay ADE (`srx-ui`, `srx-editor`, `srx-kit`, `srx-vcs`, `srx-mcp`, `srx-relay`, `srx-mobile`). Added `srx-webview` (`v0.2.0`), `srx-bots` (`v0.2.0`), and `srx-computer` (`v0.4.0`); moved `srx-voice` to `v0.4.0`. `VERSION` remains `0.0.1`.
* Added unified `ByoExecutionTier` (`NativeCedar`, `ByoProxyInjected`, opt-in `ByoOAuthEscrow`), `FencedSessionPivot`, `WorkspaceKind`, `WorkerLifecycle`, `HashAnchoredAnnotation`, `OwnedIpcHandle`, `SocketOwnershipProbe`, and `srx-kernel.db` ORCA/bot tables (`50` tables total across `user_version = 1..4`).
* Added standalone zero-dependency documentation tool `crates/srx-docgen`, `scripts/docs.sh`, `.githooks/pre-commit`, and `.github/workflows/docs.yml`. Auto-syncs guarded `<!-- srx:sync:* -->` blocks and checks headers, links, anchors, Mermaid, arXiv links, verdicts, and ASD-STE100 style.
* Added `features/freeze.md` locking the pre-code feature freeze (`FF-001`–`FF-120` plus `26` refused anti-features) across `ORCA`, `RSCode`, and `OpenCode v2.6.4`. Expanded `specs/{surfaces,agent,kernel,collab,compute,pty}.md` with `srx-webview`, `srx-design`, `srx-computer`, `srx-bots`, `srx-relay`, `srx-remote`, `ForgeProvider`, and RSCode perf gates. Added `4` `STRICT` `srx-kernel.db` tables (`54` tables across `user_version = 1..4`, plus `7` frozen `srx-audit.db` tables). `VERSION` remains `0.0.1`.
* Added `features/plan.md` defining Git-native Markdown + Mermaid project management (`plan/tasks/<key>.md`, `plan/epics/<key>.md`, `<!-- srx:plan:meta -->` fenced `toml` block, disjoint `<!-- srx:plan:start:* -->` markers, `Refinery` merge-boundary `plan/README.md` sync, `srx plan` CLI, `v0.1.0` lean wedge, `v0.2.0` interactive Kanban + off-thread Sugiyama DAG + one-way tracker import, and `v0.3.0` sharded `loro` CRDT subsuming `refs/sharbh/{issues,boards}/*`). Folded `FF-126`–`FF-131`, `plan_exec_links` (`54` `srx-kernel.db` tables: `46 + 3 + 1 + 4`), `PlanEngine`, `CAP_PLAN_V1`, `0x0130..=0x013F`, `Cedar` Invariant 3c `plan/**`, `DispatchPlanTask`, `ICONOGRAPHY.md` task glyphs, and `srx-docgen` fence/header guards. `VERSION` remains `0.0.1`.

### Changed

* Unified `srx-tui` into the single `srx` binary. Bare `srx` opens the interactive `Ratatui` UI on a TTY, while subcommands and piped I/O stay scriptable with zero alternate-screen escape codes. Updated CI walls, `srx-xtask` (`8` CLI / `13` desktop binaries), WiX, and core docs while keeping `srx-tui` as a library crate.
* Reset `VERSION`, root `Cargo.toml`, standalone crates (including `srx-pqc-sys` and `srx-sn`), lockfiles, `plan/README.md`, `brand/DESIGN.md`, and governed docs from premature `0.1.0-alpha.2` back to `0.0.1`. Codified pre-ADE (`0.0.x`) versus usable-ADE (`0.1.0`) SemVer policy across `.agents/rules/sharbh.md`, `.agents/doors/ship.md`, `design/roadmap.md`, and `plan/`.
* Reconciled all seven cold-context EGM Goldfish audits across `specs/`, `adr/README.md`, and `adr/sandbox.md`. Removed `MPL-2.0` `UniFFI`, unified `VerificationEnvelope` and `Sha384Digest`, fixed `Cedar` schema holes, fixed `PR_SET_PDEATHSIG`, and aligned `PtcRuntime` in `srx-wasm`.
* Changed default `EgressProxy` to `ProxyMode::ScopedReverseProxy` with explicit `ProxyMode::OptInLocalCaMitm` (`V-21`). Changed `Cedar` Invariants 3, 3b, and 3c to action-scoped `actionConsumesTaintedInput` gates.
* Aligned `scripts/cli.sh` (`9` `v0.1.0` bins) and desktop packagers (`13` `v0.2.0` bins, inside-out macOS signing, Linux `ldd`/`GLIBC`, `winget` v1.6.0). Merged `scripts/tablet.sh` into Universal `scripts/mobile.sh`, hardened `scripts/web.sh` (`<8 MB`) and `scripts/tv.sh` (`wasm32`, `rustc >= 1.95.0`).
* Reconciled `srx-proto` (`serde_repr` on unit `#[repr(u8)]` enums, canonical `PackedCell`/`PackedViewportFrameV1`), `srx-pty` (ConPTY/Job Objects/CVE-2024-24576), and `srx-sandbox`. Updated `srx-agent` (removed stale `fastembed-rs`/`rc.12`), `srx-collab` (`gix 0.90/0.91`, ReFS CoW), and `srx-surfaces` (removed stale `srx-tablet`/`srx-tv` rows).
* Updated desktop packagers (`macos.sh`, `linux.sh`, `windows.sh`, `windows.ps1`, `sharbh.wxs`, `scripts/README.md`) to bundle the `11` `v0.1.0` desktop runtime binaries (adds `srx-ui` and `srx-relay`; `v0.2.0` expands to `16`). Updated `NOTICE` with selective `Apache-2.0` RSCode, `MIT` Orca, and transitive `Unicode-3.0` attribution.
* Reconciled `srx-onnx` (`ort = "=2.0.0-rc.15"`), `srx-kernel.db` (`user_version = 1..4`), `srx-audit.db` freeze, `srx-pty-sys`, `srx-index-sys`, `srx-jail`, `loro 1.20` (`MIT`), `loqui-g2p 0.4`, `VER-SURF-37..52`, and `MAINTAINERS.md` (`TV`). Removed private reference submodules from `.gitmodules` while keeping local folders ignored. `VERSION` remains `0.0.1`.
* Rewrote `README.md` as a developer-first ASD-STE100 landing page. Removed internal workflow mentions and placed the `v0.1.0` CLI/TUI wedge and `0.0.1` status above `hero.jpg`. Synced `cvc5`, `gpui`, `loro` (`MIT`), `srx-collab.db`, `17` feature docs, and all-tier taint gates. `VERSION` remains `0.0.1`.
* Standardized metadata headers (`Author`, `Version`, `Status`, `Standard`) across `design/*.md`, `specs/*.md`, `adr/*.md`, `features/*.md`, `research/*.md`, and `scripts/README.md`. Reconciled live counts (`364` dossiers: `115/59/145/45`; `44` crates: `25 + 9 + 2 + 8`) and packager guards. Removed stale `Full Vision Induction` / `EGM` strings from public community docs.
* Promoted `srx-index`, `srx-index-sys`, `srx-onnx`, `srx-verify`, and `srx-oracle` into `v0.1.0` Checkpoint `0F` (`30 + 4 + 2 + 8 = 44`; `14` desktop binaries in `v0.1.0`, `16` in `v0.2.0`). Fixed `Q4` (`cvc5`), `v1.0.0` SQLite freeze list, removed dead `ptc_checkpoints` (`srx-kernel.db` `53` tables: `45/3/1/4`), aligned `crates/srx-track/Cargo.toml` to `0.0.1`, and added `CRATE_VERSION_DRIFT` checking in `srx-docgen`.
* Switched the three-letter binary, crate, and config prefix from `srb`/`srbd`/`srb-*`/`.srb/` to `srx`/`srxd`/`srx-*`/`.srx/`.
* Refreshed 32 dossiers across all official and unofficial CLI, TUI, Desktop GUI, IDE, Web, Mobile, and hidden-flag variations (plus `opencode-mobile` and `opencode-desktop`).
* Updated technology baseline to Rust Edition `2024`, Cargo resolver `3`, latest stable `1.100.x`, rolling MSRV `1.92.0+`, `WASI 0.3`, `MCP Apps`, `ACP v2`, and `Git 3.0`.
* Fixed one residual `ade` label inside the `features/surfaces.md` Mermaid diagram.

## [0.0.1] - 2026-12-19

### Added

* Completed Full Vision Induction across 16 tracks with 346 dossiers (`108 Supersede`, `57 Foundation`, `137 Interop`, `44 Disqualified`).
* Froze 7 Architecture Decision Records in top-level `adr/` with trait boundaries, fork paths, trade-offs, and future enhancements.
* Indexed 63 verified arXiv papers in `research/` with BibTeX, metadata, Mermaid map, and 8 topic briefs.
* Added `features/` with an 89-row cross-ADE feature matrix, token-saving matrix, auth-rotation matrix, and 12 single-word subsystem specs (including `features/workloads.md` to host large polyglot software factories).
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
