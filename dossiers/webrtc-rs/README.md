# webrtc-rs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [webrtc-rs/webrtc](https://github.com/webrtc-rs/webrtc)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (GitHub SPDX `Apache-2.0`)
* **Language / Stack:** Pure **Rust** WebRTC stack (`ICE`, `STUN`/`TURN`, `DTLS`, `SCTP`, `SRTP`, `DataChannels`) with Sans-I/O protocol core (`rtc`) and async Tokio/smol driver
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`webrtc-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `webrtc-rs/webrtc` | SPDX `Apache-2.0` | release `v0.21.4` | stars `5,209` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`webrtc-rs` (`v0.21.4`) implements the WebRTC transport stack (`ICE`, `STUN`/`TURN`, `DTLS`, `SCTP`, `SRTP`, and `DataChannels`) in pure Rust without C++ `libwebrtc` bindings.

* **Layered transport stack:** Establishes NAT-traversed UDP/TCP paths via `ICE`, secures traffic with `DTLS`, and multiplexes reliable or partially reliable `DataChannels` via `SCTP` (`DCEP`).
* **Sans-I/O protocol core (`rtc`):** Decouples pure state machines (`ICE`, `DTLS`, `SCTP`) with virtual clocks from async runtime sockets inside a background `PeerConnectionDriver`.
* **True media vs data boundary:** Routes real-time `RTP`/`SRTP` media outside `SCTP` (no TCP-like throttling; uses `NACK`/`PLI`/`TWCC`), whereas `DataChannels` enforce `SCTP` SACK receiver-window backpressure preventing silent drops.
* **Zero C++ `libwebrtc` downloads:** Compiles cleanly via Cargo offline — skipping 40–100+ MB static `libwebrtc` tarballs and `gn`/`ninja` toolchains.
* **Browser interoperability:** Connects directly to standard Chromium, Safari, and Firefox WebRTC endpoints for cursor sync, diff annotations, and session mirroring.
* **Avoids crypto symbol collisions:** Uses pure-Rust crypto/TLS paths compatible with workspace `rustls` (no BoringSSL vs `openssl-sys` linkage conflicts).
* **Explicit media-plane ceiling:** Omits production acoustic echo cancellation (`AEC`), noise suppression (`NS`), simulcast tuning, `FlexFEC`, and hardware H.264/AV1/VP9 codecs.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | None | Library crate embedded inside `srx-collab`. |
| TUI | None | No TUI; used strictly for peer networking transport. |
| Desktop GUI | None | Feeds collaborative cursors/annotations to desktop UI over `srx-collab`. |
| IDE | None | Not a standalone IDE plugin. |
| Web | Full | Interoperates natively with browser `RTCPeerConnection` `DataChannels` over standard ICE/DTLS/SCTP. |
| Mobile | Partial | Pure-Rust library cross-compiles cleanly to mobile targets without `libwebrtc` build complexity. |
| Tablet | Partial | Same cross-compile and browser-interop path. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime flexibility:** Sans-I/O `rtc` separation supports pluggable async runtimes (`tokio`, `smol`) and deterministic virtual-clock simulation tests.
* **Default-off feature split:** Sharbh enables `webrtc-rs` strictly inside `srx-collab` and isolates multi-party A/V inside optional default-off `collab-livekit` (`livekit-webrtc`).
* **Solo-laptop zero tax:** On single-user machines without active collaboration rooms, `srx-collab` does not spawn at all.
* **TLS CI gate:** Automated `cargo tree` checks enforce `rustls` and reject `openssl-sys` drift across collaboration dependencies.

---

## Architecture

```mermaid
flowchart LR
  Peer["Browser / Remote Peer (RTCPeerConnection)"] --> ICE["ICE / STUN / TURN (NAT Traversal)"]
  ICE --> DTLS["DTLS Encrypted Transport"]
  DTLS --> SCTP["SCTP DataChannel (Backpressure Safe)"]
  SCTP --> Collab["srx-collab (Srx::Peer + Cedar Gate)"]
  Collab --> Air["Airlocked from srx-sandbox and srx-pty"]
  AV["Optional Multi-Party A/V"] --> LK["collab-livekit (Default-Off Feature)"]
```

* Separating `DataChannels` (`webrtc-rs`) from multi-party A/V (`livekit-webrtc`) keeps default Cargo builds fast, pure-Rust, and BoringSSL-free.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `5,209` GitHub stars, release `v0.21.4`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`webrtc-rs/webrtc`).
* **Build footprint:** Eliminates 40–100+ MB prebuilt C++ `libwebrtc` archives and `gn`/`ninja` toolchains from default builds.
* **Benchmark note:** Sharbh contains no measured `DataChannel` latency comparison between `webrtc-rs` `SCTP` and `iroh` `QUIC` streams across symmetric NATs.

---

## Architectural Trade-offs, Security & User Pain Points

* **No production A/V DSP:** Unsuitable for speakerphone calls, multi-party video, or crisp screen sharing lacking `AEC`, `NS`, `FlexFEC`, and hardware video encoders.
* **TURN relay ops cost:** Symmetric corporate NATs still require reachable `STUN`/`TURN` infrastructure when direct hole-punching fails.
* **Complex DTLS/SCTP surface:** Parsing untrusted UDP peer packets exposes network attack surface unless strictly isolated inside `srx-collab`.
* **Slow-consumer queue growth:** Unbounded application buffers above `SCTP` reassembly queues can still bloat RAM if backpressure signals are ignored.
* **API churn across `0.x` releases:** Tracking `v0.21.x` minor upgrades and the Sans-I/O `rtc` transition requires wrapping behind a first-party Sharbh trait.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust async WebRTC `DataChannels` (`ICE`, `DTLS`, `SCTP`) interoperable with browsers and standard peers under `MIT` / `Apache-2.0`.
* Offline-friendly Cargo build free of multi-gigabyte C++ `libwebrtc` trees or BoringSSL symbol clashes.

### How Sharbh Outperforms or Uses It
* **Default `Foundation` for data channels:** Powers browser-facing cursors, diff annotations, and control streams alongside `iroh` inside `srx-collab`.
* **Clean feature split for A/V:** Offloads multi-party audio/video, simulcast, and `FlexFEC` to optional default-off `collab-livekit` (`livekit-webrtc` + external LiveKit SFU).
* **Airlocked peer boundary:** Authenticates every channel via `Srx::Peer` and `Cedar` capability policies, isolating `srx-collab` sockets completely from `srx-sandbox` and `srx-pty`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No DIY `AEC`, `NS`, `FlexFEC`, or hardware codec reimplementation inside `webrtc-rs`.
* No `openssl-sys` or BoringSSL drift polluting default workspace crypto.
* No WebRTC process tax when running solo local sessions.

---

## Primary Sources

* [webrtc-rs/webrtc GitHub repository](https://github.com/webrtc-rs/webrtc)
* [webrtc-rs official documentation](https://webrtc.rs/)
* [RFC 8831 WebRTC Data Channels](https://www.rfc-editor.org/rfc/rfc8831)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16A, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
