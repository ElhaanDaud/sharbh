# Cross-Platform Packaging Scripts

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.1.0-alpha.1` (SemVer `MAJOR.MINOR.BUGFIX`, source: [VERSION](../VERSION))
* **Status:** Active (Pre-Code Design Freeze)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Surfaces Spec](../features/surfaces.md) | [README](../README.md) | [ADRs](../adr/README.md)

<!-- srx:sync:start:scripts_index_summary -->
* **Version:** `0.1.0-alpha.1` | **Scripts and Manifests:** 16 (`cli.sh`, `design.sh`, `docs.sh`, `flow.sh`, `linux.sh`, `macos.sh`, `mobile.sh`, `package.sh`, `relay.sh`, `research.sh`, `sharbh.wxs`, `track.sh`, `tv.sh`, `web.sh`, `windows.ps1`, `windows.sh`)
<!-- srx:sync:end:scripts_index_summary -->

These scripts package Sharbh across all six interfaces (`CLI`, `GUI`, `Web`, `Mobile`, `Tablet`, `TV`) and automate documentation sync and validation.

> **Phase Note:** Runtime crates land in `v0.1.0` (`Checkpoint 0A`). Run `--dry-run` (or `-DryRun` on PowerShell) to preview package builds until each runtime crate lands. Run `./scripts/docs.sh sync` or `./scripts/docs.sh check` for documentation automation.

---

## Release Pipeline

```mermaid
flowchart LR
    Ver["VERSION (0.0.1)"] --> Orch["package.sh Orchestrator"]
    Orch --> Cli["cli.sh (macOS, Linux, Windows)"]
    Orch --> Mac["macos.sh (.app, .dmg, .pkg)"]
    Orch --> Lin["linux.sh (.deb, .rpm, .AppImage, .tar.zst)"]
    Orch --> Win["windows.sh / windows.ps1 (.msi, .msix, .zip)"]
    Orch --> Web["web.sh (wasm32 + srx web serve Containerfile)"]
    Orch --> Mob["mobile.sh (Universal iOS/iPadOS + Android Phone/Tablet)"]
    Orch --> Tv["tv.sh (Kiosk, Android TV, gated tvOS)"]
    Orch --> Rel["relay.sh (srx-relay + Containerfile.relay)"]
    Cli --> Out["dist/v0.0.1/ + SHA256SUMS + Optional SSHSIG"]
    Mac --> Out
    Lin --> Out
    Win --> Out
    Web --> Out
    Mob --> Out
    Tv --> Out
    Rel --> Out
```

---

## Script Catalog

| Script | Interface / OS | Formats Produced | Required Host Tooling (Non-Dry-Run) |
| :--- | :--- | :--- | :--- |
| [package.sh](./package.sh) | All targets | `SHA256SUMS` and optional `SSHSIG` | POSIX `bash`, `shasum` or `sha256sum`, optional `ssh-keygen` |
| [docs.sh](./docs.sh) | Docs sync and checks | Synced `<!-- srx:sync:* -->` blocks, validation report | `cargo`, `srx-docgen` (zero external crates) |
| [design.sh](./design.sh) | Design dossier front-door | Research depth audit, refresh queue, metadata snapshots, unified sync | `cargo`, `srx-dossier` (zero external crates), optional `gh`/`curl` |
| [track.sh](./track.sh) | Feature and pain-point tracker | `features/ledger.json`, `features/unified.md`, approval queue | `cargo`, `srx-track` (zero external crates), optional `curl`/`gh` |
| [flow.sh](./flow.sh) | Worktrees, Refinery queue, canonical `.agents/` sync, reports, and issues | `~/Knowledge/worktrees/sharbh-<slug>`, `refinery/verified`, 6 runtime rules/doors/hooks, sanitized reports | `git`, `cargo`, `srx-flow` (zero external crates), optional `sccache`/`gh` |
| [research.sh](./research.sh) | Academic research engine | `research/catalog.json`, `receipts.jsonl`, 12 domain briefs, BibTeX, local cache | `cargo`, `srx-research` (zero external crates), `curl`, optional `pdftotext` |
| [cli.sh](./cli.sh) | CLI and TUI (`macOS`, `Linux`, `Windows`) | `.tar.gz`, `.zip`, Homebrew formula, Scoop manifest | `cargo`, `tar`, `zip` |
| [macos.sh](./macos.sh) | GUI Desktop (`macOS` Universal) | `Sharbh.app`, `.dmg`, `.pkg` | `cargo`, `lipo`, `sips`, `iconutil`, `hdiutil`, `pkgbuild` |
| [linux.sh](./linux.sh) | GUI Desktop (`Linux` `x86_64`/`aarch64`) | `.deb`, `.rpm`, `.AppImage`, `.tar.zst` | `cargo`, `cargo-deb`, `cargo-generate-rpm`, `appimagetool`, `zstd` |
| [windows.ps1](./windows.ps1) | GUI Desktop (`Windows` native) | `.msi` ([sharbh.wxs](./sharbh.wxs)), `.msix`, `.zip`, `winget` v1.6.0 | PowerShell 7+, `cargo`, WiX v4, `makeappx`, optional `signtool` |
| [windows.sh](./windows.sh) | GUI Desktop (`Windows` POSIX wrapper) | Delegates to `pwsh` or runs `cargo-xwin` + `.zip` | `pwsh` or `cargo-xwin`, `zip` |
| [web.sh](./web.sh) | Web (`wasm32`) | `sharbh-web-v<VERSION>.tar.gz` (`<= 2.0 MiB` payload), `Containerfile` | `cargo`, `trunk` or `wasm-bindgen`, `wasm-opt` (`>= 119`) |
| [mobile.sh](./mobile.sh) | Universal Mobile and Tablet (`iOS`/`iPadOS`, `Android`) | `SrxMobile.xcframework` zip, `16 KB` ELF `cdylib` tar | `cargo-ndk` (`-P 26`), `xcodebuild` (macOS), `zip`, `llvm-readelf` |
| [tv.sh](./tv.sh) | TV (Kiosk, `Android TV`, gated `tvOS` `>= 1.95.0`) | Kiosk `.tar.gz` (`srx-ui` + `wasm32` `srx-web`), Leanback tar | `cargo-ndk`, `xcodebuild` (macOS), `web.sh` toolchain, `tar` |
| [relay.sh](./relay.sh) | Self-hosted `srx-relay` (`iroh-relay 1.4.2`) | `sharbh-relay-v<VERSION>.tar.gz`, `Containerfile.relay` | `cargo`, `tar` |

---

## Usage

Preview every target without writing files:

```bash
./scripts/package.sh --target all --dry-run
```

Preview a single target:

```bash
./scripts/package.sh --target macos --dry-run
./scripts/package.sh --target windows --dry-run
./scripts/package.sh --target web --dry-run
```

Run the native Windows script on PowerShell:

```powershell
pwsh ./scripts/windows.ps1 -Arch all -DryRun
```

Sign generated checksums with an SSH key during release builds:

```bash
SHARBH_SIGNING_KEY="$HOME/.ssh/id_ed25519" ./scripts/package.sh --target all --out dist
```

---

## Packaging Invariants

* **Three isolated Cargo passes:** Build `srxd`, `srx-sandbox --bins --features proxy,jail`, and GUI/worker binaries separately to block feature unification.
* **`v0.1.0` binary set:** `cli.sh` bundles `9` CLI+TUI binaries. Desktop packagers bundle `14` `v0.1.0` runtime binaries (`srxd`, `srx-proxy`, `srx-jail`, `srx-ui`, `srx-pty`, `srx`, `srx-tui`, `srx-agent`, `srx-llm`, `srx-index`, `srx-verify`, `srx-oracle`, `srx-lint`, `srx-relay`; excluding `srx-drive`). `mobile.sh` and `relay.sh` ship in `v0.1.0`. `v0.2.0` expands desktop bundles to `16` (`+ srx-webview`, `srx-bots`).
* **macOS signing:** Use inside-out codesign with `--timestamp` and transparent RGBA `.icns`. Never pass `--deep`.
* **Linux checks:** Verify `GLIBC <= 2.35` and confirm `ldd` lists zero `libwebkit*`, `libgtk*`, or `libssl*` in `srx-ui`.
* **Windows packaging:** Ship WiX v4 per-user `.msi` (`sharbh.wxs`) and schema-valid `winget` v1.6.0 manifests in `v0.1.0`. Add thin-launcher DLL split in `v0.4.0`.
* **Regular-file checksums:** Archive `.xcframework` and `jniLibs` directories before hashing regular files inside `SHA256SUMS`.
