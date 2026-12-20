# AccessKit (`AccessKit/accesskit`)

* **Category:** Section 12. Desktop UI, Rendering & Accessibility Foundations
* **Source / Distribution:** [AccessKit/accesskit](https://github.com/AccessKit/accesskit) | [accesskit.dev](https://accesskit.dev)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (core Rust crates; companion packages and GitHub repo SPDX report **BSD-3-Clause** — all allowed per `AGENTS.md`)
* **Language / Stack:** **Rust** (`accesskit`, `accesskit_windows`, `accesskit_macos`, `accesskit_unix`, `accesskit_android`, `accesskit_winit`) + C/Python bindings
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AccessKit/accesskit` | SPDX `BSD-3-Clause` | release `accesskit_winit-v0.34.3` | stars `1,589` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Embeddable accessibility-tree crate; no standalone CLI app. |
| **TUI** | None | Terminal emulators expose accessibility via native OS shells/screen readers. |
| **Desktop GUI** | Full | Adapts custom GPU UI trees to Windows **UIA**, macOS **NSAccessibility**, and Linux **AT-SPI**. |
| **IDE** | Library | Powers accessibility in custom-rendered editors, `egui`, `Slint`, `Bevy`, `Xilem`, and `gpui` hosts. |
| **Web** | None | Browsers expose native DOM/ARIA trees (`srx-web` handles ARIA directly). |
| **Mobile** | Partial | `accesskit_android` targets Android Java accessibility APIs. |
| **Tablet** | Partial | Shares Android path; iOS relies on Apple UIKit bridge layers. |
| **TV** | Indirect | Supports Android TV accessibility focus traversal. |

### Hidden Flags, Environment Variables, and Wrappers

* **Adapter split:** Isolates OS-specific glue inside `accesskit_windows` (UI Automation), `accesskit_macos` (`NSAccessibility`), `accesskit_unix` (`AT-SPI`), `accesskit_android`, and `accesskit_winit`.
* **Multi-language bindings:** Ships `accesskit-c` and `accesskit-python` (`BSD-3-Clause`) for non-Rust GUI hosts.
* **Ecosystem adoption:** Adopted by `egui`, `Slint`, `Bevy`, `Freya`, `Xilem`, and Wayland compositor `niri`.

---

## Core Concepts and Technical Mechanisms

* **Unified retained accessibility tree:** Represents UI elements as immutable `Node` snapshots addressed by typed `NodeId` values, exposing role, label, value, bounds, focus, and supported actions independently of OS APIs.
* **Incremental `TreeUpdate` diffs:** Ships only changed nodes and root/focus deltas each frame instead of rebuilding the entire accessibility hierarchy, lowering CPU cost during fast scrolling or agent output streaming.
* **Action-handler inversion:** Screen readers (VoiceOver, NVDA, Narrator, Orca) dispatch semantic actions (`Click`, `SetValue`, `Focus`, `Scroll`) back into the host toolkit through one unified `ActionHandler` trait.
* **Lazy activation:** Delays constructing full OS tree bridges until an assistive technology client actually queries the window, keeping overhead near zero when no screen reader runs.
* **Single abstraction across custom GPU UIs:** Lets GPU-rendered frameworks (`gpui`, `wgpu`, `Skia`) achieve native screen-reader compatibility without embedding Chromium or native GTK/AppKit widgets.

```mermaid
flowchart LR
    Ui["srx-ui Custom GPU Tree (gpui)"] --> Delta["Incremental TreeUpdate (Throttled)"]
    Delta --> Core["accesskit Core (NodeId / Role / Actions)"]
    Core --> Win["accesskit_windows (UIA)"]
    Core --> Mac["accesskit_macos (NSAccessibility)"]
    Core --> Lin["accesskit_unix (AT-SPI)"]
    Core --> And["accesskit_android"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `1,589` GitHub stars (`AccessKit/accesskit`, `accesskit_winit-v0.34.3`, pushed `2026-12-19`).
* **Tree-diff overhead:** Exact frame-time overhead under high-frequency terminal output floods inside `srx-ui` remains `Unmeasured` until Checkpoint `0B` (`srx-ui` applies throttled `TreeUpdate` coalescing to avoid saturating AT-SPI/UIA).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure UI accessibility bridge interacting with local OS assistive-technology IPC (`AT-SPI` D-Bus, `UIA`, `NSAccessibility`). Note that sensitive terminal/secret widgets must mark password/token fields explicitly (`Role::PasswordInput`) so screen readers or automation agents do not leak secrets.
* **CVEs and advisories:** No major standalone NVD CVE disclosed for `AccessKit/accesskit` as of `2026-12-20`.
* **Streaming-output churn (pain point):** High-frequency PTY or token streaming updates trigger heavy OS accessibility IPC traffic unless hosts throttle and coalesce `TreeUpdate` batches.
* **License metadata drift (pain point):** GitHub's SPDX detector reports `BSD-3-Clause` at the repo root while core Rust crates advertise `MIT OR Apache-2.0` — verify per-crate `LICENSE` headers via `cargo-deny`.

---

## Architectural Trade-offs and Limitations

* **Heavy streaming throttling required:** Needs explicit host-side coalescing (`~10–30 Hz`) so rapid agent logs do not stall AT-SPI/NVDA/VoiceOver threads.
* **No web DOM/ARIA target:** Browser clients (`srx-web`) must emit semantic ARIA trees directly rather than routing through OS AccessKit adapters.
* **Platform `unsafe` OS glue:** Windows COM/UIA and macOS Objective-C FFI stay encapsulated inside OS adapter crates (`accesskit_windows`, `accesskit_macos`).

---

## How Sharbh Surpasses or Uses This

### What Makes AccessKit Effective Today

* Eliminates writing three separate OS accessibility backends (UIA, NSAccessibility, AT-SPI) for custom GPU-rendered Rust desktop apps.
* Lazy activation and incremental `TreeUpdate` deltas fit `120 fps` (`8.33 ms`) desktop rendering cleanly.

### How Sharbh Outperforms or Uses It

* **`Foundation` accessibility bridge (`srx-ui`):** Wraps `accesskit` behind Sharbh's throttled `TreeUpdate` coalescer (`ADR-0001`, `ADR-0002`, `FF-014`) so VoiceOver, NVDA, and Orca navigate panes, diffs, approvals, and terminals smoothly without starving frame budgets during token floods.
* **Secret redaction flags:** Marks credential inputs and redacted secret blocks explicitly so assistive APIs and external UI-automation tools never read raw tokens. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Pushing unthrottled per-character PTY updates straight into OS AT-SPI / UIA IPC channels.
* Neglecting accessibility inside custom GPU desktop UIs.

---

## Primary Sources

* [AccessKit GitHub Repository](https://github.com/AccessKit/accesskit)
* [AccessKit Official Site](https://accesskit.dev)
* [AccessKit Crate Docs](https://docs.rs/accesskit)
* [AccessKit Releases](https://github.com/AccessKit/accesskit/releases)

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [RSCode Dossier](../rscode/README.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
