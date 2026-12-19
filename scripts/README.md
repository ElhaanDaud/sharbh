# Cross-Platform Packaging Scripts

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** [VERSION](../VERSION) (`0.0.1`, SemVer `MAJOR.MINOR.BUGFIX`)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Surfaces Spec](../features/surfaces.md) | [README](../README.md) | [ADRs](../adr/README.md)

These scripts package Sharbh across all six interfaces (`CLI`, `GUI`, `Web`, `Mobile`, `Tablet`, `TV`) and all desktop operating systems (`macOS`, `Windows`, `Linux`).

> **Phase Note:** Sharbh is in Full Vision Induction. Run `--dry-run` (or `-DryRun` on PowerShell) to preview build steps until workspace `Cargo.toml` crates land.

---

## Release Pipeline

```mermaid
flowchart LR
    Ver["VERSION (0.0.1)"] --> Orch["package.sh Orchestrator"]
    Orch --> Cli["cli.sh (macOS, Linux, Windows)"]
    Orch --> Mac["macos.sh (.app, .dmg, .pkg)"]
    Orch --> Lin["linux.sh (.deb, .rpm, .AppImage, .tar.zst)"]
    Orch --> Win["windows.sh / windows.ps1 (.msi, .msix, .zip)"]
    Orch --> Web["web.sh (wasm32 + Containerfile)"]
    Orch --> Mob["mobile.sh (iOS .ipa, Android .apk/.aab)"]
    Orch --> Tab["tablet.sh (iPadOS .ipa, Android Tablet .aab)"]
    Orch --> Tv["tv.sh (tvOS .ipa, Android TV .aab, Kiosk)"]
    Cli --> Out["dist/v0.0.1/ + SHA256SUMS + Optional SSHSIG"]
    Mac --> Out
    Lin --> Out
    Win --> Out
    Web --> Out
    Mob --> Out
    Tab --> Out
    Tv --> Out
```

---

## Script Catalog

| Script | Interface / OS | Formats Produced | Required Host Tooling (Non-Dry-Run) |
| :--- | :--- | :--- | :--- |
| [package.sh](./package.sh) | All targets | `SHA256SUMS` and optional `SSHSIG` | POSIX `bash`, `shasum` or `sha256sum`, optional `ssh-keygen` |
| [cli.sh](./cli.sh) | CLI and TUI (`macOS`, `Linux`, `Windows`) | `.tar.gz`, `.zip`, Homebrew formula, Scoop manifest | `cargo`, `tar`, `zip` |
| [macos.sh](./macos.sh) | GUI Desktop (`macOS` Universal) | `Sharbh.app`, `.dmg`, `.pkg` | `cargo`, `lipo`, `sips`, `iconutil`, `hdiutil`, `pkgbuild` |
| [linux.sh](./linux.sh) | GUI Desktop (`Linux` `x86_64`/`aarch64`) | `.deb`, `.rpm`, `.AppImage`, `.tar.zst` | `cargo`, `cargo-deb`, `cargo-generate-rpm`, `appimagetool`, `zstd` |
| [windows.ps1](./windows.ps1) | GUI Desktop (`Windows` native) | `.msi`, `.msix`, `.zip`, `winget`/`scoop` manifests | PowerShell 7+, `cargo`, WiX v4, `makeappx`, optional `signtool` |
| [windows.sh](./windows.sh) | GUI Desktop (`Windows` POSIX wrapper) | Delegates to `pwsh` or runs `cargo-xwin` + `.zip` | `pwsh` or `cargo-xwin`, `zip` |
| [web.sh](./web.sh) | Web (`wasm32`) | `sharbh-web-v<VERSION>.tar.gz`, OCI `Containerfile` | `cargo`, `trunk` or `wasm-bindgen`, optional `wasm-opt` |
| [mobile.sh](./mobile.sh) | Mobile (`iOS`, `Android` phone) | XCFramework, `.ipa`, `.apk`, `.aab` | `cargo-ndk`, `xcodebuild` (macOS), Android SDK |
| [tablet.sh](./tablet.sh) | Tablet (`iPadOS`, `Android` tablet) | Adaptive `768 px+` `.ipa`, `.aab`, `.apk` | `cargo-ndk`, `xcodebuild` (macOS), Android SDK |
| [tv.sh](./tv.sh) | TV (`tvOS`, `Android TV`, Linux/Web kiosk) | 10-foot `.ipa`, Leanback `.aab`/`.apk`, kiosk `.tar.gz` | `cargo-ndk`, `xcodebuild` (macOS), Android SDK, `tar` |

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

* **Three isolated Cargo passes:** Build `srxd`, `srx-sandbox --bins --features proxy,kdf`, and GUI/worker binaries in separate commands to block feature unification.
* **`v0.2.0` binary set:** Bundle all `14` runtime binaries on desktop targets. Exclude `srx-drive` from every release bundle.
* **macOS signing:** Use inside-out codesign with `--timestamp` and transparent RGBA `.icns`. Never pass `--deep`.
* **Linux checks:** Verify `GLIBC <= 2.35` and confirm `ldd` lists zero `libwebkit*`, `libgtk*`, or `libssl*` in `srx-ui`.
* **Windows packaging:** Ship WiX v4 per-user `.msi` and schema-valid `winget` v1.6 manifests in `v0.2.0`. Add thin-launcher DLL split in `v0.4.0`.
