# Zed

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Split: **`gpui` Apache-2.0** (`0.2.x–0.3.x`); editor/rope/`sum_tree` **GPL-3.0-or-later**; collab **AGPL-3.0-or-later**
* **Language / Stack:** Rust, GPUI (Metal/Vulkan/WASM), CRDT, built-in voice/text/screen-share
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Zed (`gpui`)** (`zed-industries/zed`)

---

## Core Concepts & Technical Mechanisms

Single-process multithreaded core avoiding `xi-editor` RPC lag; 120 fps GPU UI; multiplayer channels; `Zeta` edit prediction; native ACP host.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust, GPUI (Metal/Vulkan/WASM), CRDT, built-in voice/text/screen-share.
* Licensing & supply-chain posture: Split: **`gpui` Apache-2.0** (`0.2.x–0.3.x`); editor/rope/`sum_tree` **GPL-3.0-or-later**; collab **AGPL-3.0-or-later**.
* Verdict rationale: Standalone Apache-2.0 `gpui` is an ADR-gated UI framework candidate (vs `rune`/`iced`/`floem`); exclude GPL/AGPL editor/collab crates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Single-process multithreaded core avoiding `xi-editor` RPC lag; 120 fps GPU UI; multiplayer channels; `Zeta` edit prediction; native ACP host.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Standalone Apache-2.0 `gpui` is an ADR-gated UI framework candidate (vs `rune`/`iced`/`floem`); exclude GPL/AGPL editor/collab crates.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Rust, GPUI (Metal/Vulkan/WASM), CRDT, built-in voice/text/screen-share).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
