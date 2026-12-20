# LiveKit SFU Server

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [livekit/livekit](https://github.com/livekit/livekit)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit SFU Server**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/livekit` | SPDX `Apache-2.0` | release `v1.14.1` | stars `22,767` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LiveKit SFU Server is an open-source Go Selective Forwarding Unit (SFU) that relays real-time WebRTC audio, video, and screen-share tracks across multi-party rooms without transcoding every stream into a single mix.

* **Selective track forwarding:** Routes simulcast layers per subscriber based on receiver bandwidth and viewport visibility, keeping server CPU usage lower than MCU transcoders.
* **Room & token coordination:** Issues short-lived JWT room grants defining publish/subscribe capabilities for each participant and optional data-track forwarding.
* **Self-hostable cluster deployment:** Runs as a single Go binary for small teams or scales horizontally across Redis-backed nodes for larger organizations.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Separate **Go** server daemon requiring UDP port ranges (or TURN relay configuration) and operational lifecycle management.
* **Licensing & supply-chain posture:** **Apache-2.0**; distributed out-of-process, never bundled into Sharbh's `MIT` desktop archives.
* **Solo-developer overhead:** Unnecessary for single-developer workflows or 1:1 text/CRDT collaboration, where `iroh` P2P and `webrtc-rs` handle traffic with no central media server.
* **Verdict rationale:** Out-of-process self-hosted or remote SFU binary for multi-party A/V rooms.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, horizontally scalable `Apache-2.0` SFU with simulcast, adaptive stream quality, and broad client SDK support.
* Self-hostable on team infrastructure without mandatory SaaS lock-in.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Only contacted when a team opens a multi-party audio/video or high-frame-rate screen-sharing room using the default-off `collab-livekit` feature in `srx-collab`.
* **Graceful offline & solo fallback:** Text, diff annotations, agent-session sharing, and mobile pairing continue to work offline or via direct `iroh` / `webrtc-rs` paths when no LiveKit SFU server is configured.
* **Bounded identity & policy:** Room join tokens are minted with short TTLs and restricted scopes mapped to `Srx::Peer` `Cedar` principals; media rooms never carry filesystem or tool-execution authority.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No mandatory SaaS media plane:** Teams retain full control over self-hosted SFU deployments; Sharbh does not route code diffs or private screen shares through vendor-locked media clouds.
* **No Go server embedded inside the ADE install:** Keeps local disk and memory footprint lean by leaving SFU deployment to cluster or team infrastructure.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
