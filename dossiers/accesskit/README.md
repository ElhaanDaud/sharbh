# AccessKit (`AccessKit/accesskit`)

* **Category:** Section 12. Desktop UI, Rendering & Accessibility Foundations
* **Source / Distribution:** [AccessKit/accesskit](https://github.com/AccessKit/accesskit) | [accesskit.dev](https://accesskit.dev)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (core Rust crates; companion packages and GitHub repo SPDX report **BSD-3-Clause** — all allowed per `AGENTS.md`)
* **Language / Stack:** **Rust** (`accesskit`, `accesskit_windows`, `accesskit_macos`, `accesskit_unix`, `accesskit_android`, `accesskit_winit`) + C/Python bindings
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AccessKit/accesskit` | SPDX `BSD-3-Clause` | release `accesskit_winit-v0.34.3` | stars `1,592` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

* **Retained `Node` snapshot tree:** Represents UI widgets as immutable `Node` structs addressed by typed `NodeId` keys with `Role`, label, bounds, and focus state.
* **Incremental `TreeUpdate` diffs:** Transmits only changed `Node` entries, `Tree` root metadata, and focus deltas per frame to cut CPU overhead.
* **Lazy `ActivationHandler` bridge:** Defers OS bridge construction until an assistive client calls `request_initial_tree`, keeping idle overhead near zero.
* **Clean `DeactivationHandler` teardown:** Releases platform accessibility objects through `DeactivationHandler` when the active screen reader disconnects from the window.
* **Bidirectional `ActionHandler` dispatch:** Routes assistive actions (`Click`, `SetValue`, `Focus`, `Scroll`) via `ActionRequest` back into the host toolkit.
* **Windows `accesskit_windows` backend:** Maps `Node` roles, text ranges, and `TreeUpdate` events onto native Windows `UIA` COM providers.
* **macOS `accesskit_macos` backend:** Exposes `NodeId` hierarchies and `ActionRequest` callbacks through `NSAccessibility` protocol bridges on AppKit windows.
* **Linux `accesskit_unix` backend:** Publishes accessibility trees and focus events over `AT-SPI` `D-Bus` interfaces for Orca and Wayland hosts like `niri`.
* **Android `accesskit_android` backend:** Connects custom native surfaces to Android Java accessibility services across mobile and tablet targets.
* **Winit `accesskit_winit` adapter:** Binds window lifecycle events in `egui`, `Slint`, `Bevy`, `Freya`, and `Xilem` to OS adapters.
* **Cross-language FFI adapters:** Ships `accesskit-c` and `accesskit-python` packages so non-Rust `gpui`, `wgpu`, or `Skia` hosts share one accessibility tree.
* **Secret redaction and rate limits:** Uses `Role::PasswordInput` to hide credentials and throttles `TreeUpdate` batches inside `srx-ui` to protect frame budgets.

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

## Release Notes and Feature Evolution

* **`accesskit_winit-v0.34.3` (verified `2026-12-19`, `1,589` stars):** Advances cross-platform Rust accessibility adapters (`UIA`, `NSAccessibility`, `AT-SPI`, `accesskit_android`).
* **Incremental `TreeUpdate` model:** Transmits only changed `Node` deltas per frame instead of rebuilding full UI hierarchies.
* **Multi-language adapter crates:** Maintains `accesskit-c` and `accesskit-python` bindings alongside Rust crates (`egui`, `Slint`, `Bevy`, `Xilem`, `niri`).
* **License metadata check:** Repo root SPDX reports `BSD-3-Clause` while core Rust crates carry `MIT OR Apache-2.0`; both fit Sharbh's allowlist.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| OS adapters (`windows`/`macos`/`unix`/`android`) | Cargo crate | Bridges `UIA`, `NSAccessibility`, `AT-SPI`, Android | Enabled per target inside `srx-ui` |
| Lazy activation | Runtime | Builds full OS tree only when screen reader attaches | Zero idle overhead when no AT runs |
| `TreeUpdate` coalescing rate (`~10–30 Hz`) | Host config | Batches high-frequency output updates | Mandatory throttle inside `srx-ui` |
| `Role::PasswordInput` | Node attribute | Marks sensitive inputs so AT/agents hide values | Applied to all token/secret fields |
| `ActionHandler` trait | Host callback | Routes `Click`, `SetValue`, `Focus`, `Scroll` back | Mapped to `srx-ui` semantic actions |

---

## Developer Workflow Analysis

1. **Zero-cost idle state:** Developers without active screen readers pay near-zero overhead because AccessKit activates lazily on OS AT queries.
2. **Screen-reader navigation:** VoiceOver, NVDA, or Orca reads panes, diff drawers, and approval cards via semantic `NodeId` and `Role` trees.
3. **Throttled log streaming:** During heavy agent output floods, `srx-ui` coalesces `TreeUpdate` deltas (`~10–30 Hz`) so AT-SPI/UIA stays responsive.
4. **Secret field masking:** Password and API-key inputs carry `Role::PasswordInput` so assistive tools never speak or expose raw credentials.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Single Rust API over Windows `UIA`, macOS `NSAccessibility`, Linux `AT-SPI`, and Android; lazy activation; incremental `TreeUpdate` deltas; adopted by `egui`, `Slint`, `Bevy`, `Xilem`, and `niri` (`1,589` stars). |
| **Weaknesses** | No web DOM/ARIA target; unthrottled streaming floods saturate AT-SPI/UIA IPC; root SPDX `BSD-3-Clause` vs. crate `MIT OR Apache-2.0` metadata split. |
| **Opportunities** | Delivers native screen-reader accessibility for Sharbh's custom GPU `srx-ui` without Electron or GTK/AppKit widget rewrites. |
| **Threats** | High-frequency PTY/token output starving frame budgets if unthrottled; platform COM/Objective-C `unsafe` glue maintenance across OS upgrades. |

### Strategic Takeaways

* **SO:** Wrap `accesskit` inside `srx-ui` (`ADR-0001`, `ADR-0002`) for native cross-OS accessibility at `120 fps`.
* **WO:** Emit native DOM/ARIA trees directly inside `srx-web` to cover browser accessibility separately.
* **ST:** Coalesce `TreeUpdate` batches (`~10–30 Hz`) so heavy agent logs never stall VoiceOver, NVDA, or Orca.
* **WT:** Verify per-crate `LICENSE` headers in `cargo-deny` and enforce `Role::PasswordInput` on all secret fields.

---

## Competitive Positioning and TCO

| Dimension | `AccessKit` (`v0.34.3`) | Alternatives (3 Custom OS Backends, Electron/ARIA) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0` / `BSD-3-Clause`) | Custom OS glue carries high engineering cost | Zero license fee; single adapter layer |
| **Idle Footprint** | Near-zero via lazy activation | Electron adds hundreds of MiB baseline RSS | `<=250 MiB` `srx-ui` GPU target |
| **Offline / Air-Gap** | `100%` local OS IPC | Local only | `AirgapLocal` native IPC |
| **Extensibility** | Rust + C + Python; `gpui`/`winit` compatible | Tied to webview or toolkit | `FF-014` semantic UI actions |
| **Governance / License** | Permissive (`MIT`/`Apache-2.0`/`BSD-3-Clause`) | Proprietary OS SDK constraints | `MIT` core + `cargo-deny` check |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Screen-Reader Developer** | Operate panes, diffs, and approvals reliably | Custom GPU editors often ship zero AT support | Low; works with VoiceOver, NVDA, Orca | Native OS AT tree + `Role::PasswordInput` |
| **Desktop UI Engineer** | Ship accessibility on 3 OSes without Chromium | Maintaining UIA, NSAccessibility, and AT-SPI separately | Low behind `srx-ui` bridge | One incremental `TreeUpdate` trait |
| **Accessibility Auditor** | Verify secret masking and responsive updates | Token floods stall screen readers | Low via throttled coalescer tests | `~10–30 Hz` coalesced delta gate |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue AT client queries UI tree | OS-level accessibility permission prompts | Granted OS AT tools can read visible text |
| **Tampering** | Malicious automation injects `SetValue` actions | `ActionHandler` routes through `srx-ui` guards | Approved AT apps act as local user |
| **Repudiation** | Automated UI clicks trigger approvals silently | Log approval actions with origin in `srx-audit.db` | Local user-level input spoofing |
| **Information Disclosure** | Screen reader or UI script reads secret tokens | `Role::PasswordInput` + secret redaction flags | Unmarked custom secret labels |
| **Denial of Service** | Per-character PTY floods saturate AT-SPI/UIA | `~10–30 Hz` `TreeUpdate` coalescing | Brief lag spikes under huge dumps |
| **Elevation of Privilege** | Unsafe COM/ObjC FFI bug inside OS adapter | Confined inside adapter crates; updated regularly | Host UI process memory fault |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **AT-SPI/UIA stall on token flood** | High | Medium | Frozen desktop UI / reader | Frame-budget telemetry | Drop intermediate deltas; coalesce `10–30 Hz` |
| **Unmarked secret input exposed** | High | Low | Credential leak to AT IPC | UI widget lint check | Require `Role::PasswordInput` on secret nodes |
| **OS update breaks adapter FFI** | Medium | Low | Accessibility on one OS | Cross-OS smoke test | Pin/patch adapter crate promptly |
| **Missing web ARIA parity** | Low | Medium | Browser UI accessibility | `srx-web` ARIA audit | Generate semantic DOM directly in `srx-web` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust GPU GUI toolkit authors, desktop editor builders, and assistive-technology engineers who ship cross-OS desktop applications. |
| **Positioning & Messaging** | Single retained accessibility-tree abstraction (`NodeId`, `TreeUpdate`, `ActionHandler`) that unites Windows `UIA`, macOS `NSAccessibility`, Linux `AT-SPI`, and Android. |
| **Distribution & Acquisition Channels** | GitHub (`AccessKit/accesskit`, `1,592` stars), `accesskit.dev`, `crates.io` (`accesskit_winit-v0.34.3`), plus `accesskit-c` and `accesskit-python` packages. |
| **Pricing, Packaging & Monetization** | `$0` permissive open-source crates (`MIT OR Apache-2.0` core Rust crates; `BSD-3-Clause` repo SPDX and C/Python bindings; `Undisclosed` sponsorship). |
| **Sales Motion & Adoption Loop** | Library-first adoption in custom GPU UIs (`egui`, `Slint`, `Bevy`, `Freya`, `Xilem`, `niri`), zero-cost lazy activation, and immediate VoiceOver/NVDA/Orca compliance. |
| **Ecosystem, Partnerships & Moats** | De facto Rust GUI accessibility standard; deep OS FFI encapsulation (`accesskit_windows`, `accesskit_macos`, `accesskit_unix`) creates strong ecosystem migration inertia. |
| **Retention, Expansion & Risks** | Broad toolkit adoption locks in retention; unthrottled PTY token floods saturate AT-SPI/UIA IPC, license metadata splits (`BSD-3-Clause` vs `MIT OR Apache-2.0`), and web ARIA stays out of scope. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Credit `AccessKit` in `NOTICE` and wrap its `Node`/`ActionHandler` crates inside `srx-ui` (`ADR-0001`, `ADR-0002`, `FF-014`) for `120 fps` VoiceOver, NVDA, and Orca parity.
* **Fork hedge & supply-chain governance:** Gate crate licenses with `cargo-deny`, mark secret nodes `Role::PasswordInput`, and coalesce `TreeUpdate` deltas at `~10–30 Hz`. Keep permissive fork readiness if OS adapter FFI lags.
* **Boundary messaging:** Wrap `accesskit` for native desktop OS assistive bridges instead of a premature fork, while `srx-web` emits semantic DOM/ARIA trees directly.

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
