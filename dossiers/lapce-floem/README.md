# Lapce & Floem

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [lapce/lapce](https://github.com/lapce/lapce)
* **Access & License:** `lapce/lapce` **Apache-2.0** *(maintenance mode 2025–2026)*; `lapce/floem` **MIT**
* **Language / Stack:** Rust, Floem (reactive signals + Taffy layout on `wgpu`), `lapce-proxy`, WASI WebAssembly plugins
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Lapce & Floem** (`lapce/lapce`, `floem`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lapce/lapce` | SPDX `Apache-2.0` | release `v0.4.6` | stars `39,260` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **UI crate decoupling (`lapce/floem`):** Ships the `MIT` Floem reactive toolkit (`wgpu` + `Taffy`) independently from maintenance-mode `lapce/lapce` (`Apache-2.0`).
* **Unified local/SSH backend:** Runs the same `lapce-proxy` binary locally or over remote SSH for FS watching, terminals, and language servers.
* **Multi-language WASI guests:** Compiles plugin manifests from Rust, C, or AssemblyScript to WebAssembly communicating over typed LSP, diagnostics, and terminal messages.
* **Maintenance-mode reality (`v0.4.6`):** Focused primarily on bug fixes and dependency bumps through 2025–2026 while `floem` evolved faster separately.
* **Async proxy latency lesson:** Highlights `xi-editor`-style coordinate drift risks if synchronous buffer, cursor, and viewport math cross an async proxy hop.
* **Typed `wgpu` rendering pipeline:** Uses `Taffy` flexbox/grid layout paired with `wgpu` GPU surfaces so windows avoid DOM layout thrashing and Electron RAM bloat.
* **Single-source license split:** Keeps `lapce/lapce` (`Apache-2.0`) distinct from `lapce/floem` (`MIT`) so downstream Rust apps adopt reactive UI primitives without full editor baggage.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean Rust + Floem (`MIT`, `wgpu` + `Taffy`) reactive UI architecture (`39,250` stars, `v0.4.6`). | `lapce/lapce` (`Apache-2.0`) remained primarily in maintenance mode throughout 2025–2026. |
| Single `lapce-proxy` remote/local backend decouples FS watching, terminals, and LSP over SSH. | WASI extension catalog lags Open VSX and VS Code marketplaces significantly. |
| Sandboxed WASI WebAssembly plugins isolate memory better than unrestricted Node.js scripts. | Lacks `sigstore` attestation, `fuel` caps, memory ceilings, and `Cedar` policy gates. |
| Built-in modal bindings and decoupled `MIT` `floem` toolkit usable independently in Rust UIs. | No agentic orchestration, CoW worktrees, OS shell sandboxing, blind oracle, or `ChangeId` VCS. |

| Opportunities | Threats |
| :--- | :--- |
| Evaluate `MIT` `floem` alongside `gpui`, `rune`, and `iced` behind Sharbh's `srx-ui` traits. | Building a core ADE atop maintenance-mode `lapce/lapce` introduces long-term abandonment risk. |
| Upgrade Lapce's ad-hoc WASI glue to `srx-wasm` (`WASI 0.3`, `wasmtime 48.0.x` LTS, `fuel`, `sigstore`). | Pushing local buffer/cursor math across async proxy IPC reintroduces `xi-editor` coordinate lag. |
| Keep `srx-editor` synchronous in-process per client while isolating PTYs, LSP, and orchestration. | Tiny plugin ecosystem pushes developers back toward VS Code or AI-native ADEs (`cursor`, `zed`). |
| Ship Web, Mobile, Tablet, and TUI surfaces missing from desktop-only `lapce/lapce`. | Un-metered or unsigned WASI plugins risk CPU infinite loops and host-export bugs. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Evaluate `MIT` `floem` as a replaceable `srx-ui` backend candidate and adopt the clean local/remote backend split without forking `lapce/lapce`.
* **WO (Weaknesses + Opportunities):** Pair synchronous in-process `srx-editor` (`<16 ms`) with hardened `srx-wasm` (`WASI 0.3`, `fuel`, `sigstore`, `Cedar`) and crash-isolated `srx-pty`.
* **ST (Strengths + Threats):** Keep zero-Electron GPU rendering while adding `MCP`/`SKILL.md`/`ACP` breadth so small WASI catalogs never stall users.
* **WT (Weaknesses + Threats):** Never build Sharbh's core on a maintenance-mode editor or route keystrokes/selections across async proxy RPC.

## Competitive Positioning and TCO

| Dimension | Lapce (`v0.4.6`) & Floem | Direct Rivals (`zed` / `helix`) | Sharbh (`srx-ui` / `srx-editor` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `lapce`: `Apache-2.0`. `floem`: `MIT`. \$0 license, maintenance-mode editor. | `zed`: copyleft core. `helix`: `MPL-2.0` TUI. | `MIT` pure-Rust core; active ADE without maintenance-mode risk. |
| **Idle Footprint** | Proxy-vs-buffer latency and RSS remain `Unmeasured` in Sharbh CI. | `zed`: GPU desktop. `helix`: Rust TUI. | `<16 ms` in-process frames + `<50 MB` idle `srxd` daemon. |
| **Offline / Air-Gap** | 100% offline local and SSH editing via `lapce-proxy`. | Both operate offline locally. | 100% offline editing + local `srx-llm` + `iroh` P2P remote. |
| **Extensibility** | WASI WebAssembly plugins (`Rust`, `C`, `AssemblyScript`). | `zed`: WASM. `helix`: unmerged Steel fork. | `WASI 0.3` (`srx-wasm` + `fuel` + `sigstore`), `MCP`, `SKILL.md`. |
| **Governance / License** | `lapce`: `Apache-2.0` (maint.). `floem`: `MIT` (`39,250` stars). | Copyleft cores across both rivals. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust UI Toolkit Evaluator** | Pick a clean `MIT` reactive GPU toolkit (`wgpu` + `Taffy`) with zero Electron. | `lapce/lapce` slowed dramatically, leaving uncertainty around long-term upkeep. | Low: wrap chosen toolkit behind internal `srx-ui` traits cleanly. | Evaluates `floem` alongside `gpui`/`rune`/`iced` with zero lock-in. |
| **Remote SSH Developer** | Keep local-feeling GPU editing over SSH with LSP, terminals, and FS watching. | Async proxy drift if local cursor/buffer logic crosses IPC boundaries. | Low: standard SSH workflows and modal keys port directly. | In-process `srx-editor` + crash-isolated `srx-pty` (`prepareHandover`). |
| **Plugin Security Engineer** | Replace unrestricted Node.js extensions with sandboxed WebAssembly modules. | Missing `fuel` bounds, `sigstore` verification, and small WASI catalog. | Low: WASI concepts align directly with `srx-wasm` (`WASI 0.3`). | `wasmtime 48.0.x` LTS with `fuel`, `srx-wit`, `CAS`, and `sigstore`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Lapce / Floem | Current Mitigation (`v0.4.6`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue or tampered `.wasm` plugin impersonates an official extension. | Typed WASI plugin manifest; no built-in `sigstore` pinning. | Verify `sigstore` bundles and immutable `CAS` digests before load. |
| **Tampering** | Async proxy race drifts buffer coordinates and applies edit at wrong offset. | `lapce-proxy` separation over local/SSH sockets. | Keep `srx-editor` buffer/cursor synchronous in-process with `BufferRev` CAS. |
| **Repudiation** | Remote `lapce-proxy` runs terminal/LSP mutations without audit lineage. | Local session logs only; no hash-chained ledger. | Record mutations and plugin host calls inside `srx-audit` WAL. |
| **Information Disclosure** | Overly broad WASI host capability exposes workspace files or env secrets. | Typed host messages isolate memory better than Node. | Default-deny `srx-wit` capabilities gated by `Cedar` policies. |
| **Denial of Service** | Un-metered WASI plugin enters infinite loop or allocates unbounded memory. | Basic WebAssembly linear memory boundary. | Mandatory `fuel` metering, memory ceilings, and disposable `srx-wasm`. |
| **Elevation of Privilege** | Child terminal or LSP spawned by `lapce-proxy` runs with full host UID. | No OS sandbox or `Cedar` gate around proxy-spawned shells. | Confine spawned tools/agents inside `Tier2OsSandbox` or `Tier1MicroVm`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Upstream maintenance stall halts fixes** | Medium | High | Unpatched editor bugs and stale dependency graph. | Slow release/feature velocity through 2025–2026. | Never build core on `lapce/lapce`; keep `srx-editor` first-party `MIT`. |
| **Proxy IPC lag drifts cursor/scrollbars** | Medium | Medium | Misapplied edits or sluggish typing on large files. | Keystroke-to-frame p99 exceeds `16 ms` budget. | Keep buffer, cursor, and viewport strictly synchronous in-process. |
| **Infinite loop inside un-metered WASI plugin** | Medium | Medium | Frozen plugin worker or elevated CPU burn. | Missing `fuel` interruption timer. | Enforce `fuel` + epoch preemption inside disposable `srx-wasm`. |
| **Unsigned plugin runs tampered code** | High | Medium | Malicious extension abuses granted LSP/terminal messages. | Missing `sigstore` / `CAS` digest verification. | Require verified `CAS` FD execution and default-deny `srx-wit`. |
| **Small WASI catalog blocks required tooling** | Low | High | Developers switch back to VS Code for niche tools. | Missing plugin search hits. | Pair `WASI 0.3` with open `MCP`, `ACP` v2, and `SKILL.md` ecosystems. |
| **UI toolkit shift forces rewrite** | Medium | Low | Coupled widgets break when changing `floem`/`gpui`. | Architecture review on toolkit leakage. | Keep chosen UI framework strictly behind internal `srx-ui` traits. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust developers, modal Vim users, and remote SSH engineers who reject Electron RAM bloat and want GPU-rendered desktop editing (`v0.4.6`). |
| **Positioning & Messaging** | Promotes zero-Electron pure-Rust speed powered by `floem` (`wgpu` and `Taffy`), native modal bindings, `lapce-proxy` SSH separation, and sandboxed WASI plugins. |
| **Distribution & Acquisition Channels** | Organic developer traction via `39,260` GitHub stars on `lapce/lapce`, desktop binary releases, and downstream Rust library adoption of `lapce/floem`. |
| **Pricing, Packaging & Monetization** | Free open-source software (`lapce/lapce` under `Apache-2.0` and `lapce/floem` under `MIT`); commercial monetization or paid tiers are `Undisclosed` (none documented). |
| **Sales Motion & Adoption Loop** | Pure bottom-up desktop download and SSH `lapce-proxy` install; UI toolkit evaluators adopt `MIT` `floem` independently from maintenance-mode `lapce/lapce`. |
| **Ecosystem, Partnerships & Moats** | Decoupled `MIT` `floem` reactive signal crate and multi-language WASI extension manifests, offset by a small plugin catalog vs Open VSX and VS Code. |
| **Retention, Expansion & Risks** | Maintenance-mode cadence through 2025-2026, missing Web/Mobile/Tablet/TUI surfaces, and lack of agentic orchestration push active users toward modern AI ADEs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Capture `lapce/lapce` users stalled by 2025-2026 maintenance-mode velocity. Win teams blocked by sparse WASI extensions and absent multi-agent or SSH-TUI workflows.
* **Migration and proof-of-value motion:** Evaluate `MIT` `floem` behind `srx-ui` traits, run `srx-editor` synchronously (`<16 ms`), and isolate PTYs in `srx-pty` (`prepareHandover`). Upgrade extensions to `srx-wasm` (`WASI 0.3`, `wasmtime 48.0.x` LTS, `fuel`, `sigstore`, `CAS`).
* **Counter-messaging:** Deliver active `MIT` pure-Rust speed across CLI, TUI, Desktop, Web, Mobile, and Tablet. Pair `WASI 0.3` isolation with open `MCP`, `ACP` v2, and `SKILL.md` ecosystems.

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
