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

## Core Concepts & Technical Mechanisms

Lapce is a native Rust code editor built on Floem, a declarative reactive UI toolkit rendered through `wgpu` with Taffy flexbox/grid layout.

* **Floem Reactive UI (`MIT`):** Uses fine-grained reactive signals to drive partial view updates directly on `wgpu` without a DOM or Electron runtime. Floem continues to see more active maintenance than Lapce itself.
* **`lapce-proxy` Remote Split:** Separates filesystem watching, syntax parsing, terminal hosting, and LSP processes into a standalone `lapce-proxy` backend executable. The same binary runs locally or over SSH/remote hosts without stalling the UI thread.
* **Sandboxed WASI Plugin Model:** Extensions compile to WebAssembly targeting WASI (from Rust, C, AssemblyScript, or other toolchains) and communicate with the host through typed messages for LSP registration, diagnostics, and terminal actions.

---

## Architectural Trade-offs & Limitations

* **Maintenance-mode upstream:** `lapce/lapce` shifted primarily to bug fixes and dependency updates through 2025–2026, making direct adoption of the full editor a maintenance risk.
* **Small plugin catalog:** The WASI extension ecosystem remains far smaller than Open VSX or VS Code's marketplace.
* **Proxy-versus-buffer latency risk:** Moving too much editor-local parsing across an async proxy boundary can reintroduce the coordinate lag documented in `xi-editor` unless the buffer, cursor, and viewport remain synchronous in-process.
* **No agentic control plane:** Lacks multi-agent worktree orchestration, `Cedar` policy authorization, OS sandboxing for shell tools, blind holdout evaluation, or Git 3.0 `ChangeId` provenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates a permissive `MIT` Rust reactive UI toolkit (`floem`) using `Taffy` layout and `wgpu`.
* Cleanly isolates untrusted extensions inside sandboxed WASI WebAssembly instances rather than unrestricted Node.js scripts.
* Uses a single local/remote proxy executable pattern (`lapce-proxy`) to decouple heavy I/O and LSP processes from the UI render loop.

### How Sharbh Outperforms or Uses It
* **UI framework evaluation:** Sharbh evaluates `MIT` `floem` inside the `srx-ui` ADR alongside `Apache-2.0` `gpui`, `MIT` `rune`, and `iced`—keeping the chosen backend replaceable behind internal UI traits.
* **Hardened `srx-wasm` (replacing ad-hoc WASI glue):** Sharbh isolates `WASI 0.3` extensions in a lazy disposable `srx-wasm` running `wasmtime 48.0.x` LTS with strict `fuel` and memory caps, default-deny `srx-wit` capabilities, and immutable CAS file-descriptor execution verified by `sigstore` bundles.
* **Disciplined process split:** Sharbh keeps `srx-editor` strictly in-process per client for sub-16 ms atomic frames, while placing PTYs in crash-isolated `srx-pty` (surviving daemon restarts via `prepareHandover`), LSP/SCIP/DAP in LRU-evicted `srx-index`, and orchestration inside `<50 MB` idle `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Building a product core on a maintenance-mode upstream editor (`lapce/lapce`).
* Allowing proxy IPC latency or eventual-consistency caches to drift keystrokes, selections, or scrollbars on local files.
* Running un-metered or unsigned plugins without `fuel` bounds, `sigstore` attestation, or `Cedar` policy gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
