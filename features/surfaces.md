# Feature Spec: All Five User Interfaces (CLI, GUI, Web, Mobile, Tablet)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade`, `ade-tui`, `ade-ui`, `ade-web`, `ade-mobile-core`, `ade-icons`
* **ADRs:** [ADR-0001](../design/adr/ui.md), [ADR-0002](../design/adr/crdt.md), [ADR-0004](../design/adr/buffer.md)
* **References:** [Features Index](./README.md) | [Feature Matrix](./matrix.md) | [Editor](./editor.md) | [Collaboration](./collaboration.md) | [Iconography](../design/ICONOGRAPHY.md)

Sharbh ships five first-party interfaces over one immutable `ade-daemon`, one framed `ade-proto` RPC schema, and one `ICONOGRAPHY` token system.

---

## 1. Shared Multi-Surface Architecture

```mermaid
flowchart TD
    Daemon["Immutable ade-daemon (ade-proto RPC + loro CRDT + Git Refs)"]
    Daemon -->|"UDS RPC"| Cli["CLI (ade scriptable JSON / SARIF) and Ratatui TUI"]
    Daemon -->|"UDS RPC"| Gui["GUI Desktop (gpui, macOS and Linux)"]
    Daemon -->|"TLS WebTransport / WebSocket"| Web["Web Thin Client (Rust wasm32 + WebGPU)"]
    Daemon -->|"iroh QUIC E2EE + QR Pair"| Mob["Mobile App (iOS / Android Phone, under 600 px)"]
    Daemon -->|"iroh QUIC E2EE + QR Pair"| Tab["Tablet App (iPadOS / Android Tablet, 768 px plus)"]
    Mob --- Core["Shared ade-mobile-core Rust FFI"]
    Tab --- Core
```

---

## 2. Five Surface Specifications

| Surface | Binary / Target | Primary Runtime | Key Workflows | Budget and Constraint |
| :--- | :--- | :--- | :--- | :--- |
| **CLI and TUI** | `ade`, `ade-tui` | Pure Rust + `Ratatui` (`MIT`) | Scriptable CI JSON/SARIF, SSH sessions, PTY attach, DAG view, issue triage. | Under `30 MB` RSS; BMP Unicode and `--ascii-icons`. |
| **GUI Desktop** | `ade-ui` | `gpui` (`Apache-2.0`, [ADR-0001](../design/adr/ui.md)) | Morphing multi-pane IDE, editor, PTY, Task DAG, diff review, docs/boards, A/V rooms. | Under `250 MB` base RSS; `AccessKit` at `10–15 Hz`. |
| **Web Thin Client** | `ade-web` | Rust `wasm32` (WebGPU / Canvas2D) | Browser access to self-hosted or local `ade-daemon`, docs, boards, diffs, and terminal attach. | Zero SaaS lock-in; ephemeral tokens only (no `localStorage` secrets). |
| **Mobile (Phone)** | `ade-mobile` | `ade-mobile-core` Rust FFI (iOS/Android) | One-hand `Cedar` approvals, `OSC 7501` DAG status, diff glance, voice coding, issue triage, A/V calls. | Under `600 px` portrait; `iroh` QUIC E2EE + QR pairing. |
| **Tablet** | `ade-tablet` | `ade-mobile-core` + `ade-editor-core` FFI | Adaptive split panes, stylus ink on docs/canvas, PTY attach, hardware keyboard parity, live review. | `768 px` and wider; live session handoff to desktop. |

---

## 3. Adaptive Breakpoints and Handoff Contract

* **Compact (`<600 px` phone):** Single-column navigation bar, bottom approval sheet, push-to-talk voice button, and swipe diff cards.
* **Medium (`600–1023 px` foldable / portrait tablet):** Two-pane split pairing file/issue list with active editor, doc, or PTY.
* **Expanded (`>= 1024 px` landscape tablet / desktop / web):** Full morphing multi-pane workspace matching desktop keybindings and palette commands.
* **Live session handoff:** Switch an active terminal, review, doc, or call cleanly between desktop, web, tablet, and phone via `SessionManifest` and `loro` sync.

---

## 4. Security and Offline Rules Across Surfaces

* **Zero SaaS relays required:** Desktop, web, mobile, and tablet connect directly over UDS, LAN TLS, or `iroh` QUIC E2EE.
* **QR pairing and device revocation:** Pair phones and tablets via short-lived QR keys stored in OS keychains. Revoke lost devices from `ade-daemon` immediately.
* **Biometric `Non-Reversible` gate:** Voice commands and mobile taps require explicit confirmation before destructive edits, pushes, or policy overrides.
* **Offline resilience:** Cache docs, issues, and pending approvals locally inside `loro` and `iroh` mailboxes (`Degraded-Queued` state).

---

## 5. Verification Targets

* Test `ade-proto` schema compatibility across `ade-tui`, `ade-ui`, `ade-web` (`wasm32`), and `ade-mobile-core`.
* Confirm `ade-web` stores zero bearer tokens or API keys inside browser `localStorage` or cookies.
* Verify responsive layout snapshots at `390 px`, `768 px`, and `1440 px` with `AccessKit` labels active.
