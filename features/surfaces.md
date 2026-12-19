# Feature Spec: All Five User Interfaces (CLI, GUI, Web, Mobile, Tablet)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srb`, `srb-tui`, `srb-ui`, `srb-web`, `srb-mobile`, `srb-icons`
* **ADRs:** [ADR-0001](../adr/ui.md), [ADR-0002](../adr/crdt.md), [ADR-0004](../adr/buffer.md)
* **References:** [Features Index](./README.md) | [Feature Matrix](./matrix.md) | [Editor](./editor.md) | [Collaboration](./collaboration.md) | [Iconography](../design/ICONOGRAPHY.md)

Sharbh ships five first-party interfaces over one immutable `srbd`, one framed `srb-proto` RPC schema, and one `ICONOGRAPHY` token system. It supports macOS (Metal), Windows (DirectX), and Linux (Vulkan) desktops. It uses ConPTY on Windows and Unix PTY on macOS and Linux.

---

## 1. Shared Multi-Surface Architecture

```mermaid
flowchart TD
    Daemon["Immutable srbd (srb-proto RPC + loro CRDT + Git Refs)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Cli["CLI (srb scriptable JSON / SARIF) and Ratatui TUI (macOS, Windows, Linux)"]
    Daemon -->|"UDS / Named Pipe RPC + Unix PTY / ConPTY"| Gui["GUI Desktop (gpui: Metal, DirectX, Vulkan on macOS, Windows, Linux)"]
    Daemon -->|"TLS WebTransport / WebSocket"| Web["Web Thin Client (Rust wasm32 + WebGPU)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Mob["Mobile App (iOS / Android Phone, under 600 px)"]
    Daemon -->|"iroh QUIC E2EE + Blind-TLS 443 Fallback"| Tab["Tablet App (iPadOS / Android Tablet, 768 px plus)"]
    Mob --- Core["Shared srb-mobile Rust FFI"]
    Tab --- Core
```

---

## 2. Five Surface Specifications

| Surface | Binary / Target | Primary Runtime | Key Workflows | Budget and Constraint |
| :--- | :--- | :--- | :--- | :--- |
| **CLI and TUI** | `srb`, `srb-tui` | Pure Rust + `Ratatui` (`MIT`) | Scriptable CI JSON/SARIF, SSH sessions, Unix PTY/ConPTY attach, DAG view, issue triage. | Under `30 MB` RSS; BMP Unicode, `--ascii-icons`; macOS, Windows, Linux. |
| **GUI Desktop** | `srb-ui` | `gpui` (`Apache-2.0`, [ADR-0001](../adr/ui.md)) | Morphing multi-pane IDE, editor, Unix PTY/ConPTY, Task DAG, diff review, docs/boards, A/V rooms. | Under `250 MB` base RSS; Metal, DirectX, Vulkan; `AccessKit` at `10–15 Hz`. |
| **Web Thin Client** | `srb-web` | Rust `wasm32` (WebGPU / Canvas2D) | Browser access to self-hosted or local `srbd`, docs, boards, diffs, and terminal attach. | Zero SaaS lock-in; ephemeral tokens only (no `localStorage` secrets). |
| **Mobile (Phone)** | `srb-mobile` | `srb-mobile` Rust FFI (iOS/Android) | One-hand `Cedar` approvals, `OSC 7501` DAG status, diff glance, voice coding, issue triage, A/V calls. | Under `600 px` portrait; `iroh` QUIC E2EE + QR pairing. |
| **Tablet** | `srb-tablet` | `srb-mobile` + `srb-editor` FFI | Adaptive split panes, stylus ink on docs/canvas, PTY attach, hardware keyboard parity, live review. | `768 px` and wider; live session handoff to desktop. |

---

## 3. Adaptive Breakpoints and Handoff Contract

* **Compact (`<600 px` phone):** Single-column navigation bar, bottom approval sheet, push-to-talk voice button, and swipe diff cards.
* **Medium (`600–1023 px` foldable / portrait tablet):** Two-pane split pairing file/issue list with active editor, doc, or PTY.
* **Expanded (`>= 1024 px` landscape tablet / desktop / web):** Full morphing multi-pane workspace matching desktop keybindings and palette commands.
* **Live session handoff:** Switch an active terminal, review, doc, or call cleanly between desktop, web, tablet, and phone via `SessionManifest` and `loro` sync.

---

## 4. Security and Offline Rules Across Surfaces

* **Zero SaaS relays required:** Desktop, web, mobile, and tablet connect directly over UDS, Windows named pipe, LAN TLS, or `iroh` QUIC E2EE.
* **Blind-TLS port-443 SNI fallback:** When firewalls block UDP/QUIC, `srb-collab` opens an encrypted WebSocket or TCP/443 stream through a self-hosted blind-SNI relay. `srbd` terminates TLS locally with OS-keyring keys and never exposes plaintext payloads or public CT-log hostnames.
* **QR pairing and device revocation:** Pair phones and tablets via short-lived QR keys stored in OS keychains. Revoke lost devices from `srbd` immediately.
* **Biometric `Non-Reversible` gate:** Voice commands and mobile taps require explicit confirmation before destructive edits, pushes, or policy overrides.
* **Offline resilience:** Cache docs, issues, and pending approvals locally inside `loro` and `iroh` mailboxes (`Degraded-Queued` state).

---

## 5. Verification Targets

* Test `srb-proto` schema compatibility across `srb-tui`, `srb-ui`, `srb-web` (`wasm32`), and `srb-mobile`.
* Confirm `srb-web` stores zero bearer tokens or API keys inside browser `localStorage` or cookies.
* Verify responsive layout snapshots at `390 px`, `768 px`, and `1440 px` with `AccessKit` labels active.
* Verify Windows ConPTY attach and DirectX startup on `srb-tui` and `srb-ui`.
* Verify blind-TLS port-443 relay fallback forwards only ciphertext while OS-keyring keys never touch disk as plaintext PEM files.

---

## 6. Cross-Platform Packaging Targets

Sharbh builds all five interfaces for macOS, Windows, Linux, web, mobile, and tablet. See [scripts/README.md](../scripts/README.md) for the release orchestrator and dry-run usage.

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
