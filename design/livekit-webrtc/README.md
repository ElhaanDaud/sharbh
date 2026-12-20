# livekit-webrtc

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [livekit/rust-sdks](https://github.com/livekit/rust-sdks)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** bindings + static `libwebrtc`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`livekit-webrtc`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/rust-sdks` | SPDX `Apache-2.0` | release `livekit-session/v0.1.2` | stars `526` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`livekit-webrtc` provides Rust bindings over a prebuilt static C++ `libwebrtc` library tailored for LiveKit Selective Forwarding Unit (SFU) rooms.

* **Production multi-party A/V primitives:** Supplies simulcast video tracks, FlexFEC forward error correction, adaptive jitter buffers, acoustic echo cancellation (AEC), noise suppression (NS), and platform hardware video/audio codec paths required for multi-party video and screen-sharing rooms.
* **Build-time fetch (`webrtc-sys-build`):** By default, its build script downloads a **40–100+ MB** prebuilt static `libwebrtc` archive during compilation. Offline, hermetic, or airgapped CI builds fail unless **`LK_CUSTOM_WEBRTC`** points to a pre-staged local SDK directory.
* **Embedded BoringSSL hazard:** The bundled static `libwebrtc` archive statically links **BoringSSL**, which causes linker symbol collisions with `openssl-sys` anywhere in the same final binary.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** **Rust** FFI wrapper plus large static C++ `libwebrtc` binary artifact. Adds tens of megabytes to worker binary size and introduces non-Cargo C++ SBOM surface.
* **Licensing & supply-chain posture:** **Apache-2.0** for the Rust crate and LiveKit wrapper, while the downloaded static `libwebrtc` archive bundles third-party C/C++ libraries (including BoringSSL, codecs, and DSP code) that require tracking under Section 17.2 non-Cargo SBOM gates. Restricted LiveKit turn-detection weights are explicitly excluded from standalone Rust builds.
* **Offline build breakage:** Unpinned or network-dependent `webrtc-sys-build` downloads violate hermetic build guarantees unless `LK_CUSTOM_WEBRTC` is provisioned and hash-verified in CI caches.
* **Symbol collision risk:** Co-linking `livekit-webrtc` (BoringSSL) with any transitive `openssl-sys` crate fails at link time or causes subtle ABI crashes.
* **Verdict rationale:** Default-off Cargo feature (`collab-livekit`) in `srx-collab` only; force `rustls` workspace-wide via CI `cargo tree` gate.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers mature, multi-party SFU media capabilities (simulcast, FlexFEC, AEC/NS, screen share, hardware codecs) that pure-Rust `webrtc-rs` does not provide.
* Exposes an idiomatic Rust client surface matching the open-source `Apache-2.0` LiveKit SFU server.

### How Sharbh Outperforms or Uses It
* **Default-off Cargo feature isolation (`collab-livekit`):** Compiled exclusively inside `srx-collab` when explicitly enabled. Standard Sharbh builds, `srxd`, `srx-pty`, and `srx-editor` carry zero `libwebrtc` bytes, zero C++ build downloads, and zero BoringSSL symbols.
* **Hermetic offline builds via `LK_CUSTOM_WEBRTC`:** CI and release pipelines stage checksum-verified static `libwebrtc` archives and pass `LK_CUSTOM_WEBRTC`, preventing `webrtc-sys-build` from fetching unverified tarballs from the internet during `cargo build`.
* **Workspace-wide `rustls` enforcement:** A CI `cargo tree` gate blocks `openssl-sys` across the workspace so BoringSSL inside `libwebrtc` cannot collide with TLS dependencies.
* **Hardware codec slot arbitration:** Coordinates active video encode/decode sessions through the `srxd` Resource Lease Broker so screen sharing and video calls do not starve local LLM VRAM or unified memory on 16 GB laptops.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No silent network fetches in `build.rs`:** Hermetic builds fail explicitly rather than pulling opaque 40–100+ MB binaries dynamically.
* **No C++ `libwebrtc` crash blast radius in the core daemon:** Media-plane faults or decoder panics terminate only `srx-collab`, never `srxd` or live terminals in `srx-pty`.
* **No proprietary turn-detection weight bundling:** Restricted external turn-detection model weights remain excluded from Sharbh's `MIT` release archives; Sharbh's local voice loop uses Silero VAD inside `srx-voice`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
