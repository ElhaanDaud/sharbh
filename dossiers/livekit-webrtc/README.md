# livekit-webrtc

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [livekit/rust-sdks](https://github.com/livekit/rust-sdks)
* **Access & License:** Open-source, **Apache-2.0** (Rust bindings; prebuilt static `libwebrtc` bundles third-party C/C++ codecs and `BoringSSL` tracked in SBOM)
* **Language / Stack:** Rust FFI crates (`livekit`, `livekit-api`, `livekit-protocol`, `livekit-signaling`, `livekit-rpc`, `livekit-session/v0.1.2`) wrapping prebuilt static C++ `libwebrtc` (`webrtc-sys`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`livekit-webrtc`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/rust-sdks` | SPDX `Apache-2.0` | release `livekit-session/v0.1.2` | stars `526` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`livekit-webrtc` (`livekit/rust-sdks`) provides official `Apache-2.0` Rust bindings over a prebuilt static C++ `libwebrtc` library tailored for LiveKit Selective Forwarding Unit (`SFU`) rooms across desktop and mobile platforms.

* **Modular Rust workspace:** Separates `livekit`, `livekit-api`, `livekit-protocol`, `livekit-signaling`, `livekit-rpc`, and `livekit-session` (`v0.1.2`) for granular dependency selection.
* **Production multi-party A/V:** Exposes simulcast video tracks, `SVC` codecs (`AV1`, `VP9`), adaptive streaming, and dynacast bandwidth scaling that pure-Rust `webrtc-rs` lacks.
* **Proactive `FlexFEC-03`:** Negotiates forward error correction on video tracks to recover packet loss without waiting on round-trip retransmissions.
* **Audio DSP pipeline:** Ships acoustic echo cancellation (`AEC`), noise suppression (`NS`), and adaptive jitter buffers inside `libwebrtc`.
* **Hardware video acceleration:** Hooks platform encoders/decoders such as Apple `VideoToolbox` on macOS and iOS.
* **Cross-platform targets:** Covers macOS, Linux, Windows, iOS, and Android from one shared Rust core.
* **Build-time fetch (`webrtc-sys-build`):** Downloads a `40–100+ MB` prebuilt static `libwebrtc` tarball by default during compilation unless `LK_CUSTOM_WEBRTC` points to a local SDK archive.
* **Embedded `BoringSSL` conflict:** Static `libwebrtc` bundles `BoringSSL`, which triggers linker symbol collisions if `openssl-sys` enters the same final binary.
* **Data channels:** Supports low-latency peer- or SFU-routed data messages alongside audio/video tracks.
* **Session abstractions (`livekit-session/v0.1.2`):** Structures room connection states, context propagation, and worker handshakes cleanly across Rust clients.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Library crate usable from Rust CLI bots and headless media workers. |
| TUI | None | No built-in TUI surface. |
| Desktop GUI | Partial | Embeddable in macOS, Linux, and Windows desktop apps (`srx-collab` feature). |
| IDE | None | No standalone IDE extension. |
| Web | None | Native `libwebrtc` bindings; browsers use LiveKit JS SDKs instead. |
| Mobile | Full | Targets iOS and Android via `libwebrtc` mobile builds. |
| Tablet | Full | Shares iOS/Android target support. |
| TV | None | No dedicated TV target documentation. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Hermetic SDK override (`LK_CUSTOM_WEBRTC`):** Mandatory env var in air-gapped or reproducible CI pipelines so `webrtc-sys-build` consumes a pre-staged, checksum-verified `libwebrtc` directory instead of fetching online tarballs.
* **TLS linker rule:** Must pair strictly with `rustls` across the Cargo workspace; any transitive `openssl-sys` crate collides with `libwebrtc`'s embedded `BoringSSL`.
* **Workspace feature isolation:** Sharbh gates this stack behind a default-off `collab-livekit` Cargo feature strictly inside `srx-collab`.
* **Restricted weights excluded:** LiveKit's proprietary turn-detection model weights remain excluded from standalone Rust builds.

---

## Architecture

```mermaid
flowchart LR
  Collab["srx-collab (default-off collab-livekit)"] --> Session["livekit / livekit-session v0.1.2"]
  Session --> Sys["webrtc-sys FFI Bridge"]
  Sys --> Lib["Prebuilt Static libwebrtc (LK_CUSTOM_WEBRTC)"]
  Lib --> Boring["Embedded BoringSSL + VideoToolbox + AEC/NS"]
  Lib --> SFU["External LiveKit SFU Server"]
  Broker["srxd Resource Lease Broker"] --> Collab
```

* Isolating `libwebrtc` inside a default-off `srx-collab` worker keeps C++ binary bloat, `BoringSSL` symbols, and decoder crash domains out of `srxd`, `srx-pty`, and `srx-editor`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `526` GitHub stars, release `livekit-session/v0.1.2`, pushed `2026-12-20`, license `Apache-2.0`.
* **Artifact size:** Prebuilt static `libwebrtc` archives add roughly `40–100+ MB` at build time and materially inflate binaries compiled with `collab-livekit`.
* **Benchmark note:** Sharbh has not run a local CPU/VRAM comparison of `libwebrtc` hardware encoding vs software codecs inside `srx-collab`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-hermetic default `build.rs`:** Default internet downloads during `cargo build` break offline builds and raise supply-chain verification requirements unless pinned via `LK_CUSTOM_WEBRTC`.
* **`BoringSSL` vs `openssl-sys` collision:** Link-time failures or ABI corruption happen if any crate in the same binary pulls `openssl-sys`.
* **Large C++ SBOM surface:** Bundling `libwebrtc` imports dozens of third-party C/C++ codecs, DSP routines, and `BoringSSL` requiring Section 17.2 non-Cargo SBOM tracking.
* **Memory/codec contention:** Active multi-party video decoding competes with local LLM inference on 16 GB laptops unless arbitrated by the Resource Lease Broker.
* **Crash blast radius:** C++ decoder bugs inside `libwebrtc` must never take down the core daemon or live terminal sessions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Supplies production-grade SFU media features (simulcast, `SVC`, `FlexFEC-03`, `AEC`/`NS`, `VideoToolbox`) unavailable in pure-Rust `webrtc-rs`.
* Clean `Apache-2.0` Rust crate wrappers aligned with LiveKit SFU servers and `livekit-session`.
* Broad desktop and mobile platform reach from one shared Rust core.

### How Sharbh Outperforms or Uses It
* **Default-off `collab-livekit` feature:** Compiled strictly inside `srx-collab` when explicitly enabled. Standard Sharbh builds (`srxd`, `srx-pty`, `srx-editor`) contain zero `libwebrtc` bytes and zero `BoringSSL` symbols.
* **Hermetic `LK_CUSTOM_WEBRTC` staging:** CI and release builds pass checksum-verified local SDK paths, forbidding silent internet fetches inside `build.rs`.
* **CI `cargo tree` `rustls` gate:** Blocks `openssl-sys` workspace-wide so `BoringSSL` never collides with TLS stacks.
* **Resource Lease Broker arbitration:** Schedules hardware video encode/decode leases so calls do not starve local LLM VRAM or unified RAM.

### Structural Weaknesses Sharbh Refuses to Inherit
* No silent internet tarball downloads during `cargo build`.
* No C++ `libwebrtc` crash blast radius inside `srxd` or live `srx-pty` terminals.
* No proprietary LiveKit turn-detection weights bundled inside Sharbh `MIT` archives.

---

## Primary Sources

* [livekit/rust-sdks GitHub repository](https://github.com/livekit/rust-sdks)
* [livekit crate documentation on docs.rs](https://docs.rs/livekit/latest/livekit/)
* [LiveKit Rust SDK documentation](https://docs.livekit.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
