# Lapce & Floem

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [lapce/lapce](https://github.com/lapce/lapce)
* **Access & License:** `lapce/lapce` **Apache-2.0** *(maintenance mode 2025–2026)*; `lapce/floem` **MIT**
* **Language / Stack:** Rust, Floem (reactive signals + Taffy layout on `wgpu`), `lapce-proxy`, WASI WebAssembly plugins
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Lapce & Floem** (`lapce/lapce`, `floem`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lapce/lapce` | SPDX `Apache-2.0` | release `v0.4.6` | stars `39,250` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launcher and `lapce-proxy` remote backend binary over SSH/local sockets. |
| **TUI** | None | Native GPU editor only; no standalone SSH terminal UI. |
| **Desktop GUI** | Full | Rust + Floem (`wgpu` + `Taffy`) across macOS, Linux, and Windows. |
| **IDE** | Full (Maintenance) | Built-in LSP, modal editing, terminal, and WASI plugins (`v0.4.6`). |
| **Web** | None | No browser frontend ships inside `lapce/lapce`. |
| **Mobile** | None | No mobile app ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV display surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Remote backend binary:** `lapce-proxy` runs identically on local hosts and remote SSH machines for filesystem watching, LSP, and terminals.
* **UI crate split:** `lapce/floem` (`MIT`) evolves independently from maintenance-mode `lapce/lapce` (`Apache-2.0`).
* **WASI plugin manifests:** Compile extensions to WebAssembly targeting typed LSP, diagnostics, and terminal host messages.

---

## Core Concepts and Technical Mechanisms

Lapce is a native Rust code editor built on Floem, a declarative reactive UI toolkit rendered through `wgpu` with `Taffy` flexbox/grid layout.

* **Floem reactive UI (`MIT`):** Uses fine-grained reactive signals to drive partial view updates directly on `wgpu` without a DOM or Electron runtime.
* **`lapce-proxy` remote split:** Separates filesystem watching, syntax parsing, terminal hosting, and LSP processes into a standalone executable running locally or over SSH.
* **Sandboxed WASI plugin model:** Compiles extensions from Rust, C, or AssemblyScript to WebAssembly communicating through typed host messages.
* **Built-in modal editing:** Provides Vim-style modal bindings natively without third-party emulation plugins.

```mermaid
flowchart LR
    Ui["Lapce GUI (Floem + Taffy + wgpu)"] --> Proxy["lapce-proxy (Local / SSH)"]
    Proxy --> Lsp["LSP / FS Watcher / PTYs"]
    Proxy --> Wasi["WASI WebAssembly Plugins"]
```

---

## Release Notes and Feature Evolution

* **`lapce/lapce` `v0.4.6` (`pushed 2026-12-20`, `39,250` stars, `Apache-2.0`):** Remained primarily in maintenance mode through 2025–2026 focusing on bug fixes and dependency updates.
* **`lapce/floem` (`MIT`):** Continues seeing more active independent maintenance as a pure-Rust reactive UI toolkit.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Component / Mechanism | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Reactive UI views** | `lapce/floem` (`wgpu` + `Taffy`) | Signal-driven partial repaints | Evaluated in `srx-ui` ADR |
| **Remote proxy** | `lapce-proxy` | Runs local or SSH remote host backend | `srx-pty` + `srx-index` split |
| **Plugin runtime** | WASI WebAssembly manifests | Typed messages for LSP, diagnostics, terminals | `srx-wasm` (`WASI 0.3` + `fuel`) |
| **Modal bindings** | Built-in Vim-style mode | Optional modal editing in editor core | Native `srx-editor` modal mode |

---

## Developer Workflow Analysis

1. **Local or SSH open:** Developer opens a workspace locally or connects remotely over SSH using `lapce-proxy`.
2. **Reactive GPU editing:** Floem paints editor splits via `wgpu` and `Taffy` with modal keybindings active.
3. **WASI LSP load:** Sandboxed WebAssembly plugins register language servers and surface diagnostics inside the editor.
4. **Maintenance boundary:** Teams track upstream `lapce/lapce` cautiously because core feature velocity slowed during 2025–2026.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `39,250` GitHub stars (`lapce/lapce`, release `v0.4.6`, pushed `2026-12-20`).
* **Latency and RSS:** Exact proxy-versus-buffer keystroke latency and idle RSS comparisons against `srx-editor` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Plugin boundary:** WASI plugins isolate memory better than Node.js extensions, yet lack Sharbh's `sigstore` attestation, `fuel` caps, and `Cedar` gates.
* **Maintenance slowdown (pain point):** Low feature cadence since 2025 raises long-term dependency risk.
* **Small extension catalog (pain point):** WASI catalog lags Open VSX and VS Code marketplaces significantly.

---

## Architectural Trade-offs and Limitations

* **Maintenance-mode upstream:** `lapce/lapce` shifted primarily to bug fixes and dependency updates through 2025–2026, making direct adoption of the full editor a maintenance risk.
* **Small plugin catalog:** The WASI extension ecosystem remains far smaller than Open VSX or VS Code's marketplace.
* **Proxy-versus-buffer latency risk:** Moving too much editor-local parsing across an async proxy boundary can reintroduce the coordinate lag documented in `xi-editor` unless the buffer, cursor, and viewport remain synchronous in-process.
* **No agentic control plane:** Lacks multi-agent worktree orchestration, `Cedar` policy authorization, OS sandboxing for shell tools, blind holdout evaluation, or Git 3.0 `ChangeId` provenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Shows a permissive `MIT` Rust reactive UI toolkit (`floem`) using `Taffy` layout and `wgpu`.
* Cleanly isolates untrusted extensions inside sandboxed WASI WebAssembly instances rather than unrestricted Node.js scripts.
* Uses a single local/remote proxy executable pattern (`lapce-proxy`) to decouple heavy I/O and LSP processes from the UI render loop.

### How Sharbh Outperforms or Uses It
* **UI framework evaluation:** Sharbh evaluates `MIT` `floem` inside the `srx-ui` ADR alongside `Apache-2.0` `gpui`, `MIT` `rune`, and `iced` — keeping the chosen backend replaceable behind internal UI traits.
* **Hardened `srx-wasm` (replacing ad-hoc WASI glue):** Sharbh isolates `WASI 0.3` extensions in a lazy disposable `srx-wasm` running `wasmtime 48.0.x` LTS with strict `fuel` and memory caps, default-deny `srx-wit` capabilities, and immutable CAS file-descriptor execution verified by `sigstore` bundles.
* **Disciplined process split:** Sharbh keeps `srx-editor` strictly in-process per client for sub-16 ms atomic frames, while placing PTYs in crash-isolated `srx-pty` (surviving daemon restarts via `prepareHandover`), LSP/SCIP/DAP in LRU-evicted `srx-index`, and orchestration inside `<50 MB` idle `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Building a product core on a maintenance-mode upstream editor (`lapce/lapce`).
* Allowing proxy IPC latency or eventual-consistency caches to drift keystrokes, selections, or scrollbars on local files.
* Running un-metered or unsigned plugins without `fuel` bounds, `sigstore` attestation, or `Cedar` policy gates.

---

## Primary Sources

* [lapce/lapce GitHub Repository](https://github.com/lapce/lapce)
* [lapce/floem GitHub Repository](https://github.com/lapce/floem)
* [Lapce Releases (`v0.4.6`)](https://github.com/lapce/lapce/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
