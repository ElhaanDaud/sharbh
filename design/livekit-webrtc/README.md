# livekit-webrtc

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** bindings + static `libwebrtc`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`livekit-webrtc`**

---

## Core Concepts & Technical Mechanisms

SFU client SDK (simulcast, FlexFEC, multi-party video/screen share). `webrtc-sys-build` downloads 40–100+ MB static `libwebrtc` (breaks offline builds unless `LK_CUSTOM_WEBRTC` is set) and bundles BoringSSL (collides with `openssl-sys`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** bindings + static `libwebrtc`.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Default-off Cargo feature (`collab-livekit`) in `ade-collab-worker` only; force `rustls` workspace-wide via CI `cargo tree` gate.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: SFU client SDK (simulcast, FlexFEC, multi-party video/screen share). `webrtc-sys-build` downloads 40–100+ MB static `libwebrtc` (breaks offline builds unless `LK_CUSTOM_WEBRTC` is set) and bundles BoringSSL (collides with `openssl-sys`).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default-off Cargo feature (`collab-livekit`) in `ade-collab-worker` only; force `rustls` workspace-wide via CI `cargo tree` gate.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** bindings + static `libwebrtc`).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
