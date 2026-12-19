# Ghostty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zig (`0.17+` pinned toolchain) + C ABI; bundles `simdutf`, Highway, Wuffs
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Ghostty (`libghostty-vt`)** (`ghostty-org/ghostty`)

---

## Core Concepts & Technical Mechanisms

* **Zero-Dependency Embeddable C ABI (`libghostty-vt` `vt-1.0.2`):** Extracts Ghostty's VT parser, cell grid, text reflow, and formatter into a portable C library (`vt.h`) with formal semver ABI guarantees built on opaque handles and enum-keyed getters/setters. Adopted by JetBrains IDEs, ZenTerm, cmux, `opencode-pty`, and approved for Neovim.
* **Modern Terminal Protocol Coverage:** Implements the Kitty graphics protocol (`APC _ G ... ST`), Kitty keyboard protocol (`CSI > flags u`), OSC semantic sequences, and SIMD-accelerated UTF-8/parsing routines via bundled `simdutf`, Highway, and Wuffs.
* **Multi-Target Portability:** Compiles across macOS, Linux, Windows, mobile platforms, and WebAssembly. In full Ghostty, native UI shells wrap the core (Swift/AppKit/SwiftUI + Metal on macOS; Zig + GTK 4 on Linux).
* **No Embedded Renderer or Font Shaper:** `libghostty-vt` intentionally excludes font shaping, glyph atlases, and GPU draw calls so host applications retain full rendering control.

---

## Architectural Trade-offs & Limitations

* **Pinned Zig Toolchain Requirement:** While the runtime C ABI carries semver stability, compiling `libghostty-vt` from source requires an exact pinned minor Zig compiler (`0.17+`), adding build-toolchain friction and CI cache weight outside standard Cargo installs.
* **Bundled C/C++ Helper Libraries:** Ships bundled native dependencies (`simdutf`, Highway, Wuffs) that `cargo-deny` cannot inspect alone — requiring explicit auditing under Section 17.2's non-Cargo SBOM and license gate.
* **FFI Thread-Affinity Constraint:** Opaque handles from `libghostty-vt` are not freely `Send`/`Sync` across threads; hosts must confine creation, writes, queries, and drop to a single dedicated actor thread and emit owned snapshot structs across threads.
* **No Built-In Persistence Daemon:** Ghostty itself omits a persistent client-server multiplexer daemon, worktree orchestrator, code editor, or policy sandbox.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers a high-compliance MIT-licensed VT parsing, reflow, and formatting engine (`vt-1.0.2`) behind a stable semver C ABI validated across major IDEs and editors.
* Accelerates VT/UTF-8 parsing using SIMD helpers (`simdutf`, Highway, Wuffs) and includes mature support for Kitty graphics and Kitty keyboard protocols.

### How Sharbh Outperforms or Uses It
* **Optional ADR-gated `Foundation` behind `VtBackend`:** Sharbh defaults to pure-Rust `alacritty_terminal` inside `ade-pty-shim` so offline Cargo-only builds succeed with zero Zig compiler. `libghostty-vt` compiles strictly as an optional feature-gated C-ABI FFI crate implementing the exact same internal `VtBackend` trait — letting Sharbh benchmark reflow, throughput, and memory footprint directly against `alacritty_terminal`.
* **Strict actor confinement:** When enabled, `ade-pty-shim` pins every `libghostty-vt` handle to a single actor thread (no borrowed pointers cross threads, no blocking writes or IPC inside parser callbacks), matching the safe ownership invariant verified in `opencode-pty`.
* **Full SBOM & license auditing:** All bundled C/C++/Zig components (`simdutf`, Highway, Wuffs, Zig `0.17+`) pass through Sharbh's Section 17.2 `cargo-about` + non-Cargo SBOM gate before entering any optional release binary.
* **Host-provided GPU rendering & persistence:** Sharbh supplies the unified GPU renderer (`gpui`/`rune`/`iced` ADR), `Ratatui` SSH fallback, crash-isolated session persistence, `OSC 133`/`7501`/`7577` agent telemetry, and `Cedar`-governed worktrees around the VT engine.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory pinned Zig `0.17+` toolchain on the default contributor build path.
* Unaudited bundled C/C++ sub-dependencies bypassing `cargo-deny`.
* Cross-thread FFI handle unsafety or blocking IPC inside VT parser callbacks.
* Standalone terminal limitations (no persistent daemon, no editor, no sandbox/policy kernel).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
