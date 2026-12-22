# LiveKit SFU Server

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [livekit/livekit](https://github.com/livekit/livekit)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go single-binary WebRTC Selective Forwarding Unit (`SFU`), `Redis` cluster coordination, `UDP`/`TCP`/`TURN` fallback, `JWT` room tokens
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LiveKit SFU Server**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `livekit/livekit` | SPDX `Apache-2.0` | release `v1.14.1` | stars `22,789` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

LiveKit SFU Server (`v1.14.1`) is an open-source Go WebRTC Selective Forwarding Unit that routes real-time audio, video, screen-share, and data tracks across multi-party rooms without server-side MCU transcoding.

* **Selective track forwarding:** Forwards simulcast layers per subscriber according to receiver bandwidth and viewport visibility, cutting CPU load relative to MCU mixing.
* **Go goroutine concurrency:** Manages thousands of concurrent WebRTC peer sessions inside a single statically linked Go binary.
* **Distributed `Redis` clustering:** Synchronizes room state, signaling routing, and node discovery across multi-node or multi-region deployments using `Redis`.
* **Signaling and fallback transports:** Uses WebSockets or WebRTC data channels for signaling with graceful `UDP`, `TCP`, and `TURN` NAT traversal fallback.
* **`JWT` capability grants:** Mints short-lived room tokens encoding explicit publish, subscribe, and metadata permissions (`canUpdateOwnMetadata`).
* **v1.14 security hardening:** Deprecates legacy `publish=<suffix>` bypasses on `/rtc`, enforces `canUpdateOwnMetadata` for data blobs, and prevents agent worker tokens from scoping improperly to single rooms.
* **Agent dispatch and stream caps:** Adds `thread_session_channel` job tracking and hard worker stream limits (`agents.endpoints.max_streams`, default `256`, max `1024`).
* **Data-track dynacast:** Extends dynamic subscription pausing and stats optimization from audio/video streams to WebRTC data tracks in `v1.14`.
* **`FlexFEC` and spatial switching:** Improves header-extension zeroing before `FlexFEC` recovery and holds spatial layer switches past RTP markers to reduce visual glitches.
* **Ingress and egress companions:** Connects to separate LiveKit Ingress (`RTMP`, `WHIP`, URL pull) and Egress (recording/streaming to S3/GCS) services.
* **Broad client SDK ecosystem:** Interoperates with official SDKs in Rust, JS, Swift, Kotlin, Flutter, React Native, Unity, C++, and Go.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Single `livekit-server` binary (`--dev`, `--config`, `--bind`, `--node-ip`) for local or production rooms. |
| TUI | None | Logs structured JSON/text telemetry; no built-in TUI console. |
| Desktop GUI | None | Headless server daemon; clients connect through WebRTC SDKs. |
| IDE | None | No first-party IDE plugin. |
| Web | Partial | Ships signaling/metrics endpoints; management dashboards are external or LiveKit Cloud. |
| Mobile | Partial | Reached by mobile clients via Swift/Kotlin/Flutter SDKs. |
| Tablet | Partial | Reached by tablet clients via WebRTC SDKs. |
| TV | None | No first-party TV server or client app. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config and key env vars:** `LIVEKIT_CONFIG` accepts YAML configuration inline; `LIVEKIT_KEYS` defines `key: secret` pairs for signing JWT access tokens.
* **Network and `TURN` settings:** Production deployments expose UDP media port ranges (commonly `50000-60000`), RTC TCP fallback port `7881`, and optional embedded `TURN`/`TLS`.
* **Container/Helm packaging:** Distributed via Docker images and official Kubernetes Helm charts for horizontal autoscaling.
* **Token CLI helper:** Companion `lk` CLI generates room JWTs, dispatches agents, and inspects active rooms.

---

## Architecture

```mermaid
flowchart LR
  PeerA["Sharbh Peer A (collab-livekit)"] --> Sig["WebSocket Signaling + JWT Auth"]
  PeerB["Peer B / Browser / Mobile"] --> Sig
  Sig --> SFU["livekit-server (Go SFU, v1.14.1)"]
  SFU --> Media["Selective Forwarding (Simulcast + FlexFEC + Data Tracks)"]
  SFU --> Redis["Redis Cluster Coordination"]
  SFU --> Agents["Optional LiveKit Agent Workers"]
```

* Separating lightweight text/CRDT collaboration (`iroh` P2P) from optional SFU media relaying keeps single-developer machines free of Go server daemons and open UDP ranges.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`v1.14.1`, pushed `2026-12-20`):** Upstream maintains `22,767` GitHub stars under the permissive `Apache-2.0` license.
* **`v1.14` security hardening:** Deprecated legacy `publish=<suffix>` `/rtc` bypasses, enforced `canUpdateOwnMetadata` for data blobs, and tightened single-room agent token scoping.
* **Agent dispatch and stream caps:** Added `thread_session_channel` job tracking and hard worker limits (`agents.endpoints.max_streams`, default `256`, max `1024`).
* **Data-track dynacast:** Extended dynamic subscription pausing and stats optimization from audio/video tracks to WebRTC data tracks.
* **Media resilience improvements:** Improved header-extension zeroing before `FlexFEC` recovery and delayed spatial layer switches past RTP markers.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `LIVEKIT_CONFIG` | Env var | Supplies inline YAML configuration for rooms, codecs, and limits. | Configured externally; Sharbh enables via default-off `collab-livekit`. |
| `LIVEKIT_KEYS` | Env var | Defines `key: secret` pairs for signing short-lived room JWTs. | Mints short-TTL tokens mapped to `Srx::Peer` `Cedar` principals. |
| UDP `50000-60000` / TCP `7881` | Networking | Media port range, RTC TCP fallback, and optional `TURN`/`TLS`. | Avoided for solo and 1:1 sessions via `iroh` and `webrtc-rs`. |
| `agents.endpoints.max_streams` | Dispatch | Caps concurrent agent worker streams (default `256`, max `1024`). | Prevents unbounded media worker fan-out on external SFUs. |
| `lk` CLI / Helm charts | Ops tooling | Creates JWTs, dispatches agents, and scales clusters with `Redis`. | Out-of-process team infra only; zero Go binary in `srxd`. |

---

## Developer Workflow Analysis

1. **Deploy team SFU:** Operations starts `livekit-server` with `LIVEKIT_CONFIG`, `LIVEKIT_KEYS`, `Redis` (if clustered), and open UDP/`TURN` ports.
2. **Mint scoped JWT:** The host issues a short-lived room token carrying explicit publish/subscribe grants mapped to `Srx::Peer`.
3. **Join multi-party room:** Desktop, web, and mobile peers connect through official WebRTC SDKs when multi-party audio/video or high-FPS screen share is enabled.
4. **Keep default path lean:** Solo edits, diffs, transcripts, and 1:1 pairing stay offline or on `iroh` P2P + `Loro` CRDTs with `collab-livekit` disabled by default.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,767` GitHub stars, release `v1.14.1`, pushed `2026-12-20`, license `Apache-2.0`.
* **Operational footprint:** Self-hosting requires managing a Go server daemon, open UDP ranges or `TURN`, TLS termination, and `Redis` for multi-node clustering.
* **Benchmark note:** Sharbh contains no internal LiveKit SFU throughput or bandwidth benchmark; solo and 1:1 sessions rely on `iroh` and `webrtc-rs` directly.

---

## Architectural Trade-offs, Security & User Pain Points

* **External Go server lifecycle:** Running a dedicated Go daemon plus UDP/`TURN` infrastructure is heavy overhead for solo developers or 1:1 pairing.
* **Firewall and NAT maintenance:** Corporate firewalls frequently block UDP port ranges, forcing TLS/`TURN` relay traffic that raises bandwidth cost and latency.
* **Token scoping risk:** Misconfigured long-lived JWTs or missing `v1.14` permission grants expose room metadata or unauthorized publishing paths.
* **No E2EE-by-default for transcoding/egress:** Server-side recording or egress services inspect decrypted media unless end-to-end encryption keys are explicitly configured on clients.
* **Unnecessary for text/CRDT:** Code diffs, cursors, and agent transcripts sync more cleanly over `iroh` + `Loro` CRDTs with zero central media server.

---

## SWOT Analysis

* **Strengths:** Battle-tested `Apache-2.0` WebRTC SFU (`22,767` stars at `v1.14.1`), simulcast/`FlexFEC`, hardened `v1.14` token checks, and broad cross-language SDKs.
* **Weaknesses:** Heavy external Go daemon, open UDP/`TURN` firewall ops, `Redis` clustering requirement, and non-E2EE server-side egress unless configured manually.
* **Opportunities:** Gives Sharbh a self-hostable multi-party media plane behind default-off `collab-livekit` without mandating SaaS media lock-in.
* **Threats:** Long-lived or over-scoped JWTs expose room metadata, and corporate firewalls force costly `TURN`/TLS relay bandwidth.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Weak or leaked `LIVEKIT_KEYS` secrets let attackers mint room JWTs. | Mint short-TTL tokens mapped to `Srx::Peer` keys inside OS keyrings. |
| Tampering | Legacy `/rtc` bypasses or broad grants alter room data blobs. | Require `v1.14+` hardened checks and `canUpdateOwnMetadata` enforcement. |
| Repudiation | Multi-node SFU logs sit outside local workspace audit trails. | Record room session grants and participant IDs in `srx-audit.db`. |
| Information Disclosure | Recording/egress sees decrypted media without client-side E2EE keys. | Keep code diffs/CRDTs on E2EE `iroh` P2P; opt into media E2EE for rooms. |
| Denial of Service | Unbounded streams or UDP floods degrade multi-party room quality. | Apply `agents.endpoints.max_streams` caps (`256` default, `1024` max). |
| Elevation of Privilege | Compromised media room session must not reach local tool execution. | Isolate media JWTs strictly from filesystem, PTY, and `Cedar` tool authority. |

---

## Competitive Positioning and TCO

| Capability / Dimension | LiveKit SFU (`v1.14.1`) | Managed Media SaaS | Sharbh (`iroh` + Optional `LiveKit`) |
| --- | --- | --- | --- |
| License | `Apache-2.0` | Proprietary SaaS | Core `MIT` (`collab-livekit` opt-in) |
| Server stack | Go SFU + `Redis` + `TURN` | Closed cloud SFU | Zero server for 1:1 / CRDT sync |
| Idle footprint | Dedicated Go + `Redis` infra | Cloud-only | `<50 MB` idle `srxd` when disabled |
| Air-gap / LAN mode | Requires local SFU + UDP ports | No offline mode | Direct LAN `iroh` P2P + offline CRDTs |
| Multi-party media scale | Strong simulcast + `FlexFEC` | Strong managed scale | Delegates group A/V to `LiveKit` |
| Operating cost / TCO | Self-host VM/TURN/`Redis` cost | Per-minute media pricing | Zero media cost for solo / 1:1 work |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Distributed team lead:** Needs reliable multi-party voice, video, and high-FPS screen share on self-hosted infrastructure without SaaS lock-in.
* **Solo / 1:1 developer:** Needs cursor sync, diff review, and pairing without running Go SFU daemons or opening UDP port ranges.
* **Security architect:** Needs short-lived room tokens completely isolated from ADE shell, Git, and filesystem execution rights.
* **Switching friction and migration:** Enabling `collab-livekit` connects cleanly to existing LiveKit clusters without changing core CRDT or `iroh` workflows.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Corporate UDP block | Firewall drops `50000-60000` UDP media ports | Multi-party call fails to connect | High | Fall back to RTC TCP `7881` / `TURN`/`TLS` on external SFU. |
| Over-privileged room token | Long-lived JWT omits publish/metadata limits | Unauthorized room publishing or spoofing | High | Mint short-TTL `v1.14` scoped JWTs tied to `Srx::Peer`. |
| Unintended media decryption | Egress/recording runs without client E2EE | Sensitive screen-share exposure | High | Keep code/diffs on E2EE `iroh`; isolate media from secret panes. |
| Unneeded daemon overhead | SFU deployed for solo or 1:1 coding tasks | Wasted RAM and firewall ops | Low | Default `collab-livekit` off; use `iroh` + `webrtc-rs` directly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Distributed engineering teams and real-time communications architects who need scalable self-hosted WebRTC audio, video, screen-share, and data routing (`v1.14.1`). |
| **Positioning & Messaging** | Frames `livekit-server` as a single Go WebRTC SFU binary with simulcast, `FlexFEC`, `Redis` clustering, hardened `v1.14` JWT grants, and broad multi-platform SDKs. |
| **Distribution & Acquisition Channels** | Acquires operators through `22,789` GitHub stars on `livekit/livekit`, official Docker images, Kubernetes Helm charts, companion `lk` CLI, and LiveKit Cloud sign-ups. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` self-hosted SFU core that acts as an adoption funnel into commercial LiveKit Cloud hosting and Ingress/Egress services (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Teams launch `livekit-server --dev` locally with `LIVEKIT_CONFIG` and `LIVEKIT_KEYS`, expand to `Redis`-clustered Kubernetes Helm deployments or migrate to LiveKit Cloud at scale. |
| **Ecosystem, Partnerships & Moats** | Cross-language official SDKs (Rust, JS, Swift, Kotlin, Flutter, Unity, Go, C++), `WHIP`/`RTMP` Ingress, and S3/GCS Egress create strong infrastructure standardization. |
| **Retention, Expansion & Risks** | Heavy Go daemon, `Redis` clustering, UDP `50000-60000` / `TURN` firewall ops, and default non-E2EE server-side egress create excess friction for solo or 1:1 pairing workflows. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Enable `LiveKit SFU Server` (`v1.14.1`) via the default-off `collab-livekit` flag inside `srx-collab` (`specs/collab.md`). Restrict its use to multi-party A/V or high-FPS screen-share rooms.
* **Zero-lock-in land-and-expand path:** Default solo edits and 1:1 pairing to offline or E2EE `iroh` P2P + `Loro` CRDTs and `webrtc-rs` (`ADR-0006`, `ADR-0010`). Mint short-TTL `v1.14` `Srx::Peer` JWTs isolated from `Cedar` tool rights and logged in `srx-audit.db` (`specs/kernel.md`).
* **Boundary messaging:** Keep Go SFU binaries, `Redis`, and open UDP port ranges completely outside Sharbh's `MIT` desktop release archives and `<50 MB` `srxd` baseline.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Battle-tested, horizontally scalable `Apache-2.0` WebRTC SFU with simulcast, `FlexFEC`, data-track dynacast, and hardened `v1.14` token checks.
* Self-hostable on team infrastructure without mandatory SaaS media lock-in.
* Supported by broad client SDKs spanning Rust, web, mobile, and desktop platforms.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Contacted strictly when a team opens a multi-party audio/video or high-frame-rate screen-share room using the default-off `collab-livekit` feature inside `srx-collab`.
* **Offline and 1:1 P2P fallback:** Text, diff annotations, agent-session sharing, and mobile pairing work offline or directly via `iroh` and `webrtc-rs` with zero LiveKit server configured.
* **Short-TTL `Cedar`-mapped tokens:** Mints short-lived room tokens mapped to `Srx::Peer` `Cedar` principals; media rooms never carry filesystem or tool-execution authority.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory SaaS media plane for private code diffs or screen shares.
* No Go SFU binary embedded inside Sharbh's desktop release archives.
* No open UDP server ports required for solo or 1:1 collaboration.

---

## Primary Sources

* [livekit/livekit GitHub repository](https://github.com/livekit/livekit)
* [LiveKit Server v1.14.1 release notes](https://github.com/livekit/livekit/releases)
* [LiveKit self-hosting documentation](https://docs.livekit.io/home/self-hosting/deployment/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Post-Quantum Cryptography ADR](../../adr/0010-pqc.md)
* [Collaboration Specification](../../specs/collab.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
