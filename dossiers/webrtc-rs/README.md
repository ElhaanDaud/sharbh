# webrtc-rs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [webrtc-rs/webrtc](https://github.com/webrtc-rs/webrtc)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`webrtc-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `webrtc-rs/webrtc` | SPDX `Apache-2.0` | release `v0.21.4` | stars `5,209` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`webrtc-rs` is a pure-Rust, Tokio-based implementation of the WebRTC protocol stack (ICE, STUN/TURN, DTLS, SCTP, SRTP, and DataChannels) built without C++ `libwebrtc` bindings.

* **Data-channel transport:** Supports reliable ordered, reliable unordered, and unreliable low-latency SCTP data channels over DTLS/ICE for browser interop, screen-cursor broadcasts, ephemeral terminal mirroring, and collaborative session state.
* **No C++ toolchain dependency:** Compiles purely through Cargo without downloading prebuilt 40–100+ MB static `libwebrtc` archives or invoking `gn`/`ninja` build systems.
* **Media-plane boundary:** While RTP/RTCP packet plumbing exists, `webrtc-rs` does **not** ship production acoustic echo cancellation (AEC), noise suppression (NS) audio DSP, bandwidth-estimation simulcast tuning, FlexFEC, or hardware-accelerated video codec pipelines.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** inside `srx-collab`. Avoids BoringSSL symbol collisions (`openssl-sys` vs `rustls`) and keeps offline builds intact.
* **Licensing & supply-chain posture:** **MIT OR Apache-2.0**; zero hidden C++ media-library licensing traps inside the default collaboration build.
* **A/V quality ceiling:** Inadequate for multi-party video calls, high-frame-rate screen sharing, or speakerphone voice pairing where AEC/NS and hardware H.264/AV1/VP9 codecs are required.
* **Verdict rationale:** Data-channel foundation inside `srx-collab`; offload multi-party A/V media/codecs to optional `livekit-webrtc`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers pure-Rust async WebRTC data channels with ICE/DTLS/SCTP interoperability against standard web browsers and WebRTC clients.
* Keeps Cargo compile graphs clean, offline-buildable, and free of multi-gigabyte C++ `libwebrtc` source trees or opaque binary tarballs.
* Integrates directly with Tokio inside `srx-collab` under `MIT OR Apache-2.0`.

### How Sharbh Outperforms or Uses It
* **Default data-channel `Foundation`:** Powers browser-facing and cross-NAT collaborative data channels (cursors, diff annotations, lightweight control messages) alongside `iroh` inside `srx-collab`.
* **Clean split from heavy A/V:** Rather than forcing every Sharbh build to carry `libwebrtc` and BoringSSL for occasional multi-party video rooms, Sharbh keeps `webrtc-rs` enabled for lightweight collaboration and isolates multi-party A/V, simulcast, and FlexFEC inside the default-off `collab-livekit` feature (`livekit-webrtc`).
* **Unified security boundary:** All peer channels authenticate through `Srx::Peer` identity mappings and `Cedar` capability policies; `webrtc-rs` sockets stay strictly inside `srx-collab`, airlocked from `srx-sandbox` and `srx-pty`.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No DIY audio/video DSP stack:** Sharbh does not attempt to reimplement AEC, NS, FlexFEC, or hardware video encoding inside `webrtc-rs`; those workloads route to optional `livekit-webrtc` + external LiveKit SFU rooms.
* **No `openssl-sys` drift:** Workspace TLS stays pinned to `rustls` via CI `cargo tree` checks, avoiding mixed crypto libraries across collaboration transports.
* **No mandatory WebRTC overhead for solo local work:** On a single developer laptop without active collaboration rooms, `srx-collab` is not spawned at all.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
