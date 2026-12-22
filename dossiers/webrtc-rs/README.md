# webrtc-rs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [webrtc-rs/webrtc](https://github.com/webrtc-rs/webrtc)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (GitHub SPDX `Apache-2.0`)
* **Language / Stack:** Pure **Rust** WebRTC stack (`ICE`, `STUN`/`TURN`, `DTLS`, `SCTP`, `SRTP`, `DataChannels`) with Sans-I/O protocol core (`rtc`) and async Tokio/smol driver
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`webrtc-rs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `webrtc-rs/webrtc` | SPDX `Apache-2.0` | release `v0.21.4` | stars `5,211` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.21.4` (verified `2026-12-20`, `5,209` stars):** Continues active pure-Rust WebRTC protocol maintenance under `MIT OR Apache-2.0` (`Apache-2.0` SPDX).
* **Pure-Rust ICE/DTLS/SCTP stack:** Maintains Tokio-native async data channels interoperable with standard browser `RTCPeerConnection` APIs.
* **Clean TLS separation:** Avoids BoringSSL/`openssl-sys` linkage collisions, aligning with Sharbh's workspace-wide `rustls` policy.
* **Scoped media boundary:** Keeps data-channel plumbing lean while leaving production AEC/NS/simulcast codecs to dedicated SFU stacks (`livekit-webrtc`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `SCTP` channel mode | Session config | Ordered, unordered, or unreliable low-latency | Selected per payload (`Loro` vs. cursors) |
| STUN/TURN relay URLs | Network config | Configures NAT traversal endpoints | Disabled under `AirgapLocal` mode |
| `collab-livekit` feature | Cargo build | Default-off feature for multi-party A/V | Keeps `webrtc-rs` lean for data channels |
| `Srx::Peer` + `Cedar` policy | Security gate | Authorizes peer channel reads and writes | Enforced inside `srx-collab` boundary |
| Solo-mode lazy spawn | Daemon policy | Skips `srx-collab` when no rooms exist | Keeps `<50 MB` `srxd` unaffected |

---

## Developer Workflow Analysis

1. **Solo zero-overhead start:** When working alone, `srx-collab` stays unspawned and `webrtc-rs` allocates zero sockets or threads.
2. **Browser-friendly room join:** To share a diff or cursor session, `srx-collab` opens an ICE/DTLS/SCTP channel compatible with native browser WebRTC.
3. **Authorized delta sync:** Peers verify `Srx::Peer` identities and `Cedar` policies before exchanging `Loro` deltas or terminal mirror frames.
4. **Heavy A/V handoff:** Multi-party voice/video rooms opt into external LiveKit SFUs via default-off `collab-livekit` rather than DIY DSP.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pure-Rust Cargo build (`5,209` stars, `v0.21.4`); zero `libwebrtc`/`gn`/`ninja` or BoringSSL drift; native browser `RTCDataChannel` interop; `MIT OR Apache-2.0` licensing. |
| **Weaknesses** | No production AEC/NS/FlexFEC or hardware video codecs; symmetric NATs still require TURN relays; less battle-tested for high-bitrate video than C++ `libwebrtc`. |
| **Opportunities** | Delivers lightweight browser-compatible data channels (cursors, diffs, `Loro` sync) inside `srx-collab` alongside `iroh`. |
| **Threats** | DTLS/SCTP parser bugs from untrusted remote peers; `openssl-sys` creep from transitive crates; over-extending data-channel stack into full video DSP. |

### Strategic Takeaways

* **SO:** Pair `webrtc-rs` data channels with `iroh` inside `srx-collab` (`ADR-0005`, `FF-040`) for browser and NAT interop.
* **WO:** Isolate heavy multi-party A/V inside default-off `collab-livekit` so standard builds stay pure Rust.
* **ST:** Keep `webrtc-rs` sockets airlocked inside `srx-collab` behind `Srx::Peer` + `Cedar` checks and workspace `rustls`.
* **WT:** Spawn `srx-collab` only when rooms activate so solo developers incur zero network surface or RAM cost.

---

## Competitive Positioning and TCO

| Dimension | `webrtc-rs` (`v0.21.4`) | Alternatives (`libwebrtc` C++, `iroh` QUIC-only) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`); TURN optional | `libwebrtc` high C++ build/CI cost | Zero license fee; lean Cargo CI |
| **Idle Footprint** | `0 MB` in solo mode (`srx-collab` unspawned) | `libwebrtc` adds `40–100+ MB` static binary | Lazy spawn on active room only |
| **Offline / Air-Gap** | LAN/disabled under `AirgapLocal` | `iroh` LAN discovery works offline | Zero egress unless user joins room |
| **Extensibility** | Standard browser `RTCDataChannel` interop | `iroh` non-browser native QUIC | `webrtc-rs` + `iroh` dual transport |
| **Governance / License** | `MIT OR Apache-2.0` (no BoringSSL clash) | `libwebrtc` BSD + heavy third-party deps | `MIT` core + `rustls` CI check |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Pairing Developer** | Share live cursors and diffs with browser guests | C++ `libwebrtc` breaks clean Cargo builds | Low behind `srx-collab` trait | Pure-Rust `RTCDataChannel` interop |
| **Build Maintainer** | Keep CI offline-friendly without `gn`/`ninja` | `40–100+ MB` static archive downloads | Low; no `libwebrtc` lock-in | Cargo-only build with `rustls` |
| **Security Engineer** | Keep solo sessions free of listening sockets | Always-on collab daemons enlarge attack surface | Low; opt-in room spawn | Airlocked `srx-collab` worker |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Impersonated peer joins WebRTC session | `Srx::Peer` key auth + DTLS fingerprint check | Compromised peer device key |
| **Tampering** | In-flight delta modification or replay | DTLS/SCTP encryption + `MLS`/`Loro` integrity | Malicious authorized peer |
| **Repudiation** | Disputed collaborative edits or approvals | Signed `Srx::Peer` entries in `srx-audit.db` | Unrecorded screen-share actions |
| **Information Disclosure** | SDP/ICE leaks local IP addresses to peers | Explicit room opt-in; disabled in `AirgapLocal` | Peer IP visible during direct ICE |
| **Denial of Service** | Flooded SCTP frames exhaust collab memory | Bounded channel queues + airlocked worker | TURN bandwidth amplification |
| **Elevation of Privilege** | Malformed DTLS/SCTP packet attacks host | Memory-safe Rust + isolated `srx-collab` worker | Logical auth bug in `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Symmetric NAT blocks direct ICE** | Medium | High | Room connection fails | ICE candidate timeout | Fall back to `iroh` relay or TURN |
| **Poor A/V if misused for video calls** | High | Low | Bad call quality | Architecture review gate | Route A/V to `collab-livekit` SFU |
| **Transitive `openssl-sys` creeps in** | Medium | Low | TLS mismatch / build break | CI `cargo tree` gate | Reject crate; enforce `rustls` |
| **Stale peer room stays open** | Low | Medium | Open network socket | Room idle heartbeat TTL | Auto-close channel and exit worker |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems engineers and collaboration-tool builders who need browser-interoperable WebRTC `DataChannels` without C++ `libwebrtc` toolchains. |
| **Positioning & Messaging** | Positions `webrtc-rs` (`v0.21.4`, `5,211` stars) as a pure-Rust `ICE`/`STUN`/`TURN`/`DTLS`/`SCTP` stack compiling via Cargo with zero `gn`/`ninja` or BoringSSL clashes. |
| **Distribution & Acquisition Channels** | Distributes as open-source Cargo crates from `webrtc-rs/webrtc` and `webrtc.rs` documentation for Tokio and `smol` runtimes. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT` or `Apache-2.0` (`Apache-2.0` GitHub SPDX); teams fund only external `STUN`/`TURN` relay servers (`Undisclosed` ops cost). |
| **Sales Motion & Adoption Loop** | Lands via pure-Rust `cargo build` speed (avoiding 40–100+ MB `libwebrtc` downloads), then embeds deeply via Sans-I/O `rtc` state machines and browser `RTCPeerConnection` tests. |
| **Ecosystem, Partnerships & Moats** | Anchored by `rustls` compatibility, RFC 8831 `DataChannel` conformance, and virtual-clock simulation across desktop, Web, and mobile cross-compiles. |
| **Retention, Expansion & Risks** | Risks include lacking production `AEC`/`NS`/`FlexFEC` and hardware video codecs, `TURN` relay cost on symmetric NATs, `v0.21.x` churn, and DTLS/SCTP attack surface. |

### Sharbh Counter-GTM Playbook

* Adopt `webrtc-rs` as Sharbh's trusted `Foundation` data-channel transport behind `srx-collab` traits (`ADR-0005`, `FF-040`) with explicit `MIT` / `Apache-2.0` attribution for browser cursor and `Loro` sync.
* Hedge `0.x` API churn by wrapping `rtc`/`PeerConnectionDriver` behind first-party traits. Enforce `rustls` in `cargo tree` CI gates and airlock sockets in lazy `srx-collab` workers behind `Srx::Peer` and `Cedar`.
* Wrap `webrtc-rs` strictly for `DataChannels` rather than forking it into a DIY A/V DSP engine. Offload multi-party audio/video to default-off `collab-livekit` (`livekit-webrtc`) alongside `iroh` QUIC relays.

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
