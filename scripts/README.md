# Cross-Platform Packaging and Pure-Rust Automation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.1.0-alpha.2` (SemVer `MAJOR.MINOR.BUGFIX`, source: [VERSION](../VERSION))
* **Status:** Active (Pre-Code Design Freeze)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Surfaces Spec](../features/surfaces.md) | [README](../README.md) | [ADRs](../adr/README.md)

<!-- srx:sync:start:scripts_index_summary -->
* **Version:** `0.1.0-alpha.2` | **Pure-Rust Tooling and Manifests:** 2 (`crates/srx-xtask`, `sharbh.wxs`)
<!-- srx:sync:end:scripts_index_summary -->

Sharbh runs all repository automation and packaging through pure Rust in `crates/srx-xtask` (`cargo xtask`). Shell and PowerShell scripts are forbidden under `scripts/`. Only the WiX XML manifest [sharbh.wxs](./sharbh.wxs) remains in this directory.

> **Phase Note:** Runtime crates land in `v0.1.0` (`Checkpoint 0A`). Run `cargo xtask package --target all --dry-run` to preview builds until each runtime crate lands. Run `cargo xtask docs sync` or `cargo xtask docs check` for documentation automation.

---

## Release Pipeline

```mermaid
flowchart LR
    Ver["VERSION (0.1.0-alpha.1)"] --> Orch["cargo xtask package (crates/srx-xtask)"]
    Orch --> Cli["cli (macOS, Linux, Windows)"]
    Orch --> Mac["macos (.app, .dmg, .pkg)"]
    Orch --> Lin["linux (.deb, .rpm, .AppImage, .tar.zst)"]
    Orch --> Win["windows (.msi, .msix, .zip)"]
    Orch --> Web["web (wasm32 + srx web serve Containerfile)"]
    Orch --> Mob["mobile (Universal iOS/iPadOS + Android Phone/Tablet)"]
    Orch --> Tv["tv (Kiosk, Android TV, gated tvOS)"]
    Orch --> Rel["relay (srx-relay + Containerfile.relay)"]
    Cli --> Out["dist/v0.1.0-alpha.1/ + SHA256SUMS + Optional SSHSIG"]
    Mac --> Out
    Lin --> Out
    Win --> Out
    Web --> Out
    Mob --> Out
    Tv --> Out
    Rel --> Out
```

---

## Command Catalog

| Command | Interface / OS | Formats Produced | Required Host Tooling (Non-Dry-Run) |
| :--- | :--- | :--- | :--- |
| `cargo xtask package` | All targets | `SHA256SUMS` (pure Rust) and optional `SSHSIG` | `cargo`, optional `ssh-keygen` |
| `cargo xtask docs` | Docs sync and checks | Synced `<!-- srx:sync:* -->` blocks, validation report | `cargo`, `srx-docgen` (zero external crates) |
| `cargo xtask design` | Design dossier front-door | Research depth audit, refresh queue, metadata snapshots | `cargo`, `srx-dossier` (zero external crates), optional `gh`/`curl` |
| `cargo xtask site` | Pure-HTML/CSS static portal | `dist/gh-pages` (`.nojekyll`) and `dist/website` (`_headers`) with `0 B` JS/WASM | `cargo`, `srx-site` |
| `cargo xtask track` | Feature and pain-point tracker | `features/ledger.yaml`, `features/unified.md`, approval queue | `cargo`, `srx-track` (zero external crates), optional `curl`/`gh` |
| `cargo xtask flow` | Worktrees, Refinery queue, doors, reports | `~/Knowledge/worktrees/sharbh-<slug>`, `refinery/verified`, 6 runtime doors | `git`, `cargo`, `srx-flow` (zero external crates), optional `sccache`/`gh` |
| `cargo xtask backlog` | Git-native `plan/` feature backlog | `plan/epics/*.md`, `plan/tasks/*.md`, synced `plan/README.md` | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask release` | Guarded SemVer release helper | Updated `VERSION`, `Cargo.toml`, `CHANGELOG.md`, lockfiles, dry-run report | `cargo`, `git`, `srx-xtask` (zero external crates) |
| `cargo xtask research` | Academic research engine | `research/catalog.yaml`, `receipts.jsonl`, 12 domain briefs, BibTeX | `cargo`, `srx-research` (zero external crates), `curl`, optional `pdftotext` |
| `cargo xtask validate` | Pure-Rust repository check | Rejects `.sh`/`.ps1` under `scripts/`; checks TOML, WiX, SVGs, hooks | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask install-hooks` | Git hook setup | Configures `core.hooksPath=.githooks` and sets mode `0755` | `git`, `cargo` |
| `cargo xtask install-tools` | Local tool install | Builds and installs `srx-*` release binaries into `~/.local/bin` | `cargo` |
| `cargo xtask package --target cli` | CLI and TUI (`macOS`, `Linux`, `Windows`) | `.tar.gz`, `.zip`, Homebrew formula, Scoop manifest | `cargo`, `tar`, `zip` |
| `cargo xtask package --target macos` | GUI Desktop (`macOS` Universal) | `Sharbh.app`, `.dmg`, `.pkg` | `cargo`, `lipo`, `sips`, `iconutil`, `hdiutil`, `pkgbuild` |
| `cargo xtask package --target linux` | GUI Desktop (`Linux` `x86_64`/`aarch64`) | `.deb`, `.rpm`, `.AppImage`, `.tar.zst` | `cargo`, `cargo-deb`, `cargo-generate-rpm`, `appimagetool`, `zstd` |
| `cargo xtask package --target windows` | GUI Desktop (`Windows` native or `cargo-xwin`) | `.msi` ([sharbh.wxs](./sharbh.wxs)), `.msix`, `.zip`, `winget` v1.6.0 | `cargo` (or `cargo-xwin`), `zip`, WiX v4, `makeappx`, optional `signtool` |
| `cargo xtask package --target web` | Web (`wasm32`) | `sharbh-web-v<VERSION>.tar.gz` (`<= 2.0 MiB` payload), `Containerfile` | `cargo`, `trunk` or `wasm-bindgen`, `wasm-opt` (`>= 119`), `gzip` |
| `cargo xtask package --target mobile` | Universal Mobile and Tablet (`iOS`/`iPadOS`, `Android`) | `SrxMobile.xcframework` zip, `16 KB` ELF `cdylib` tar | `cargo-ndk` (`-P 26`), `xcodebuild` (macOS), `zip`, `llvm-readelf` |
| `cargo xtask package --target tv` | TV (Kiosk, `Android TV`, gated `tvOS` `>= 1.95.0`) | Kiosk `.tar.gz` (`srx-ui` + `wasm32` `srx-web`), Leanback tar | `cargo-ndk`, `xcodebuild` (macOS), web toolchain, `tar` |
| `cargo xtask package --target relay` | Self-hosted `srx-relay` (`iroh-relay 1.4.2`) | `sharbh-relay-v<VERSION>.tar.gz`, `Containerfile.relay` | `cargo`, `tar` |

---

## Usage

Preview every target without writing files:

```bash
cargo xtask package --target all --dry-run
```

Preview a single target:

```bash
cargo xtask package --target macos --dry-run
cargo xtask package --target windows --arch arm64 --dry-run
cargo xtask package --target web --dry-run
```

Sign generated checksums with an SSH key during release builds:

```bash
SHARBH_SIGNING_KEY="$HOME/.ssh/id_ed25519" cargo xtask package --target all --out dist
```

---

## Packaging Invariants

* **Pure-Rust tooling:** Keep all automation and packaging inside zero-dependency `crates/srx-xtask`. Keep `.githooks/*` as 4-line POSIX trampolines that call `cargo xtask hook`.
* **Three isolated Cargo passes:** Build `srxd`, `srx-sandbox --bins --features proxy,jail`, and GUI/worker binaries separately to block feature unification.
* **`v0.1.0` binary set:** Target `cli` bundles `9` CLI+TUI binaries. Desktop targets bundle `14` `v0.1.0` runtime binaries (`srxd`, `srx-proxy`, `srx-jail`, `srx-ui`, `srx-pty`, `srx`, `srx-tui`, `srx-agent`, `srx-llm`, `srx-index`, `srx-verify`, `srx-oracle`, `srx-lint`, `srx-relay`; excluding `srx-drive`). `mobile` and `relay` ship in `v0.1.0`. `v0.2.0` expands desktop bundles to `16` (`+ srx-webview`, `srx-bots`).
* **macOS signing:** Use inside-out codesign with `--timestamp` and transparent RGBA `.icns`. Never pass `--deep`.
* **Linux checks:** Verify `GLIBC <= 2.35` and confirm `ldd` lists zero `libwebkit*`, `libgtk*`, or `libssl*` in `srx-ui`.
* **Windows packaging:** Ship WiX v4 per-user `.msi` ([sharbh.wxs](./sharbh.wxs)) and schema-valid `winget` v1.6.0 manifests in `v0.1.0`. Add thin-launcher DLL split in `v0.4.0`.
* **Web payload cap:** Assert zero `wgpu`, `naga`, or `vello` dependencies and enforce `<= 2.0 MiB` (`2,097,152 B`) gzip hard cap on `*.wasm`, `*.js`, and `*.html`.
* **Regular-file checksums:** Archive `.xcframework` and `jniLibs` directories before pure-Rust SHA-256 hashing inside `SHA256SUMS`.
