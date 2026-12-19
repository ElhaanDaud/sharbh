# Feature Spec: All Six User Interfaces (CLI, GUI, Web, Mobile, Tablet, TV)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx`, `srx-tui`, `srx-ui`, `srx-kit`, `srx-drive`, `srx-editor`, `srx-design`, `srx-web`, `srx-mobile`, `srx-tablet`, `srx-tv`, `srx-icons`
* **ADRs:** [ADR-0001](../adr/ui.md), [ADR-0002](../adr/crdt.md), [ADR-0004](../adr/buffer.md)
* **References:** [Features Index](./README.md) | [Feature Matrix](./matrix.md) | [Editor](./editor.md) | [Collaboration](./collaboration.md) | [Iconography](../design/ICONOGRAPHY.md)

Sharbh ships six first-party interfaces over one immutable `srxd`, one framed `srx-proto` RPC schema, and one `ICONOGRAPHY` token system. It supports macOS (Metal), Windows (DirectX), Linux (Vulkan), Web, Mobile, Tablet, and TV (10-foot UI). It uses ConPTY on Windows and Unix PTY on macOS and Linux.

---

## 1. Shared Multi-Surface Architecture

```mermaid
flowchart TD
    Daemon["Immutable srxd (srx-proto RPC + loro CRDT + Git Refs)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Cli["CLI (srx scriptable JSON / SARIF) and Ratatui TUI (macOS, Windows, Linux)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Gui["GUI Desktop (gpui: Metal, DirectX, Vulkan on macOS, Windows, Linux)"]
    Daemon -->|"TLS WebTransport / WebSocket"| Web["Web Thin Client (Rust wasm32 + WebGPU)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Mob["Mobile App (iOS / Android Phone, under 600 px)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Tab["Tablet App (iPadOS / Android Tablet, 768 px plus)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Tv["TV App (tvOS, Android TV, Kiosk, 10-Foot UI)"]
    Mob --- Core["Shared srx-mobile Rust FFI"]
    Tab --- Core
    Tv --- Core
```

---

## 2. Six Surface Specifications

| Surface | Binary / Target | Primary Runtime | Key Workflows | Budget and Constraint |
| :--- | :--- | :--- | :--- | :--- |
| **CLI and TUI** | `srx`, `srx-tui` | Pure Rust + `Ratatui` (`MIT`) | Scriptable CI JSON/SARIF, SSH sessions, Unix PTY/ConPTY attach, DAG view, issue triage. | Under `30 MB` RSS; BMP Unicode, `--ascii-icons`; macOS, Windows, Linux. |
| **GUI Desktop** | `srx-ui` | `gpui` (`Apache-2.0`, [ADR-0001](../adr/ui.md)) + `srx-kit` | Morphing `ThreadFirst <-> IdeFull`, editor, SHM GPU PTY, stacked diff review, `ChangeId` provenance, native `tui_fallback` `MCP Apps`. | `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` @ `1440p`); Metal, DirectX, Vulkan; built-in `AccessKit` (`0 ms` typing / `10–15 Hz` streams). |
| **Web Thin Client** | `srx-web` | Rust `wasm32` (WebGPU / Canvas2D) | Browser access to self-hosted or local `srxd`, docs, boards, diffs, and terminal attach. | Zero SaaS lock-in; ephemeral tokens only (no `localStorage` secrets). |
| **Mobile (Phone)** | `srx-mobile` | `srx-mobile` Rust FFI (iOS/Android) | One-hand `Cedar` approvals, `OSC 7501` DAG status, diff glance, voice coding, issue triage, A/V calls. | Under `600 px` portrait; `iroh` QUIC E2EE + QR pairing. |
| **Tablet** | `srx-tablet` | `srx-mobile` + `srx-editor` FFI | Adaptive split panes, stylus ink on docs/canvas, PTY attach, hardware keyboard parity, live review. | `768 px` and wider; live session handoff to desktop. |
| **TV (10-Foot)** | `srx-tv` | `srx-mobile` + `srx-tv` FFI (tvOS, Android TV, Kiosk) | War-room Task DAG wallboard, `OSC 7501` status tiles, diff cinema, Codemaps, Kanban boards, multi-party A/V rooms. | `1080p`/`4K`, `5%` overscan safe area, D-pad/Siri Remote focus ring, read-only kiosk `Cedar` role. |

---

## 3. Adaptive Breakpoints and Handoff Contract

* **Compact (`<600 px` phone):** Single-column navigation bar, bottom approval sheet, push-to-talk voice button, and swipe diff cards.
* **Narrow Desktop (`600–767 px`):** Collapsible slide-over rail drawer and single active pane inside `srx-ui`.
* **Medium (`768–1023 px` foldable / portrait tablet):** Two-pane split pairing file/issue list with active editor, doc, or PTY.
* **Expanded (`>= 1024 px` landscape tablet / desktop / web):** Full morphing multi-pane workspace matching desktop keybindings and palette commands.
* **TV / 10-Foot (`>= 1920 px`, 3 m viewing):** High-contrast D-pad focus rings, `>= 24 sp` body text, `>= 40 sp` headers, voice remote briefings, and companion phone handoff.
* **Live session handoff:** Switch an active terminal, review, doc, or call across desktop, web, tablet, phone, and TV via `TransferManifest` and `loro` sync. `v0.2.0` ships zero in-process OS WebViews; optional out-of-process `srx-webview` arrives in `v0.3.0`.

---

## 4. Security and Offline Rules Across Surfaces

* **Zero SaaS relays required:** Desktop, web, mobile, and tablet connect directly over UDS, Windows named pipe, LAN TLS, or `iroh` QUIC E2EE.
* **Blind-TLS port-443 SNI fallback:** When firewalls block UDP/QUIC, `srx-collab` opens an encrypted WebSocket or TCP/443 stream through a self-hosted blind-SNI relay. `srxd` terminates TLS locally with OS-keyring keys and never exposes plaintext payloads or public CT-log hostnames.
* **QR pairing and device revocation:** Pair phones and tablets via short-lived QR keys stored in OS keychains. Revoke lost devices from `srxd` immediately.
* **Biometric `Non-Reversible` gate:** Voice commands and mobile taps require explicit confirmation before destructive edits, pushes, or policy overrides.
* **Read-only TV kiosk role and companion step-up:** Shared office TVs run under a read-only `Cedar` wallboard identity. Destructive `Non-Reversible` approvals require companion phone or tablet biometric confirmation, never a TV remote click.
* **Offline resilience:** Cache docs, issues, and pending approvals locally inside `loro` and `iroh` mailboxes (`Degraded-Queued` state).

---

## 5. Verification Targets

* Test `srx-proto` schema compatibility across `srx-tui`, `srx-ui`, `srx-web` (`wasm32`), and `srx-mobile`.
* Confirm `srx-web` stores zero bearer tokens or API keys inside browser `localStorage` or cookies.
* Verify responsive layout snapshots at `390 px`, `768 px`, and `1440 px` with `AccessKit` labels active.
* Verify Windows ConPTY attach and DirectX startup on `srx-tui` and `srx-ui`.
* Verify blind-TLS port-443 relay fallback forwards only ciphertext while OS-keyring keys never touch disk as plaintext PEM files.
* Verify D-pad focus traversal, `5%` overscan safe-area margins, and read-only TV kiosk `Cedar` denials on `srx-tv`.

---

## 6. Cross-Platform Packaging Targets

Sharbh builds all six interfaces for macOS, Windows, Linux, web, mobile, tablet, and TV. See [scripts/README.md](../scripts/README.md) for the release orchestrator and dry-run usage.

| Script | Interface / OS | Formats Produced |
| :--- | :--- | :--- |
| [scripts/README.md](../scripts/README.md) | All targets (`package.sh` orchestrator) | `SHA256SUMS` and optional `SSHSIG` |
| [scripts/cli.sh](../scripts/cli.sh) | CLI and TUI (`macOS`, `Linux`, `Windows`) | `.tar.gz`, `.zip`, Homebrew formula, Scoop manifest |
| [scripts/macos.sh](../scripts/macos.sh) | GUI Desktop (`macOS` Universal, Metal) | `Sharbh.app`, `.dmg`, `.pkg` |
| [scripts/linux.sh](../scripts/linux.sh) | GUI Desktop (`Linux` `x86_64`/`aarch64`, Vulkan) | `.deb`, `.rpm`, `.AppImage`, `.tar.zst` |
| [scripts/windows.ps1](../scripts/windows.ps1) | GUI Desktop (`Windows` native, DirectX) | `.msi`, `.msix`, `.zip`, `winget`/`scoop` manifests |
| [scripts/windows.sh](../scripts/windows.sh) | GUI Desktop (`Windows` POSIX wrapper) | `pwsh` delegation or `cargo-xwin` `.zip` |
| [scripts/web.sh](../scripts/web.sh) | Web (`wasm32`, WebGPU) | `sharbh-web-v<VERSION>.tar.gz`, OCI `Containerfile` |
| [scripts/mobile.sh](../scripts/mobile.sh) | Mobile (`iOS`, `Android` phone) | XCFramework, `.ipa`, `.apk`, `.aab` |
| [scripts/tablet.sh](../scripts/tablet.sh) | Tablet (`iPadOS`, `Android` tablet) | Adaptive `768 px+` `.ipa`, `.aab`, `.apk` |
| [scripts/tv.sh](../scripts/tv.sh) | TV (`tvOS`, `Android TV`, Linux/Web kiosk) | 10-foot `.ipa`, Leanback `.aab`/`.apk`, kiosk `.tar.gz` |
