# Iroh (`n0-computer/iroh`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [n0-computer/iroh](https://github.com/n0-computer/iroh) | [iroh.computer](https://www.iroh.computer)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** *(pulls `webpki-roots` `CDLA-Permissive-2.0` transitively — scoped strictly per `AGENTS.md`)*
* **Language / Stack:** **Rust** + **`noq` `1.7.0`** (pure-Rust QUIC Multipath + post-quantum key exchange) + Magic Socket + WebSocket-over-TLS relays + `ALPN` muxing
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `n0-computer/iroh` | SPDX `Apache-2.0` | release `v1.7.0` | stars `13,384` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Companion tools (`iroh-relay`, diagnostics); primary artifact is an embeddable Rust networking crate. |
| **TUI** | None | Transport library only. |
| **Desktop GUI** | Library | Runs natively inside macOS, Linux, and Windows Rust apps. |
| **IDE** | Library | Embeds inside collaborative ADEs for P2P session sync and pairing. |
| **Web** | Library | Connects browser peers via WebSocket-over-TLS relays and WebTransport-compatible paths. |
| **Mobile** | Library | Compiles cleanly for iOS and Android (`srx-mobile` pairing). |
| **Tablet** | Library | Shares mobile builds seamlessly. |
| **TV** | Library | Supports low-footprint wallboard pairing and ESP32-class targets. |

### Hidden Flags, Environment Variables, and Wrappers

* **Decoupled sub-protocols (`1.x`):** Blobs (`iroh-blobs`), docs, and gossip (`iroh-gossip`) live in separate repositories to keep core `iroh` minimal.
* **Custom `ALPN` multiplexing:** Negotiates sub-protocols directly inside the TLS 1.3 handshake (`b"sharbh/collab/1"`, etc.) before opening application streams.
* **Post-quantum default (`v1.7.0`):** Enables post-quantum key exchange by default alongside `noq 1.7.0` to protect against harvest-now-decrypt-later threats.
* **Self-hostable relay:** `iroh-relay` runs strictly over standard WebSockets inside TLS (HTTPS) to traverse corporate firewalls and middleboxes.

---

## Core Concepts and Technical Mechanisms

* **"Dial keys, not IPs":** Identifies every endpoint cryptographically by an Ed25519 `NodeId` instead of static IP addresses or DNS names. Connections survive Wi-Fi/cellular roaming and IP changes.
* **Custom `noq` QUIC Multipath stack:** Replaced upstream `quinn` forks with `noq` (`1.7.0`), a pure-Rust QUIC implementation built with native **QUIC Multipath** and NAT traversal visibility.
* **Relay-as-a-Path (Magic Socket):** Treats WebSocket-over-TLS relay tunnels as *just another path* inside QUIC Multipath alongside direct hole-punched UDP paths. Seamless fallback drops zero application streams across symmetric NATs.
* **QUIC-bit=`0` hole-punching trick:** Distinguishes coordination/hole-punching datagrams from standard QUIC v1 packets (`QUIC bit = 1`) by clearing the first-byte QUIC bit to `0` inside Magic Socket.
* **Modular `1.x` footprint:** Replaced heavy DNS resolvers with `n0-dns-resolver`, cutting binary sizes by over `10%` — enabling embedded deployments on ESP32 (`4 MiB` flash).
* **End-to-end encrypted relays:** Relays forward opaque TLS 1.3 / QUIC ciphertext only and never decrypt application payloads.

```mermaid
flowchart LR
    PeerA["Device A (Ed25519 NodeId)"] --> Magic["Magic Socket (noq 1.7.0 Multipath)"]
    Magic -->|"Direct UDP (Hole-Punched)"| PeerB["Device B (Ed25519 NodeId)"]
    Magic -->|"Fallback Path (WS over TLS)"| Relay["iroh-relay / srx-relay"]
    Relay --> PeerB
```

---

## Release Notes and Feature Evolution

* **`1.x` modularization:** Split `iroh-blobs` and `iroh-gossip` into separate repositories and replaced heavy DNS code with `n0-dns-resolver`, cutting binary size by `>10%` (supporting ESP32 `4 MiB` flash targets).
* **`v1.4.x` audit hardening:** Patched WebSocket ping-flood DoS vectors, empty-datagram queue stalls, and reset-stream memory exhaustion bugs caught by automated OSS security audits.
* **`v1.7.0` (`pushed 2026-12-17`, `13,384` stars, `Apache-2.0 OR MIT`):** Enabled post-quantum key exchange by default atop pure-Rust `noq 1.7.0` QUIC Multipath.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Primitive / Binary / Policy | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Endpoint identity** | Ed25519 `NodeId` | Dials cryptographic keys, not static IPs or DNS names | QR device pairing (`srx-relay`) |
| **Protocol muxing** | `ALPN` (e.g., `b"sharbh/collab/1"`) | Negotiates sub-protocols inside TLS 1.3 + PQ handshake | `srx-collab` stream multiplexing |
| **Magic Socket paths** | Direct UDP (QUIC-bit=`0` probes) + WS-over-TLS relay | Seamless multipath failover across symmetric NATs | Roaming Wi-Fi/cellular transport |
| **Relay deployment** | `iroh-relay` / `Containerfile.relay` | Opaque TLS 1.3 ciphertext forwarding over HTTPS | Self-hosted `srx-relay` (`cargo xtask package --target relay`) |
| **License isolation** | `webpki-roots` (`CDLA-Permissive-2.0`) | Scoped strictly to `iroh` / `rustls` crates | Excluded from minimal `srxd` binary |

---

## Developer Workflow Analysis

1. **Identity bootstrap:** Desktop starts an `iroh` endpoint and prints a QR code encoding its Ed25519 `NodeId`.
2. **Encrypted dial:** Mobile or peer dials the `NodeId` using a custom `ALPN` token over TLS 1.3 with post-quantum key exchange enabled by default.
3. **Relay-to-direct upgrade:** Magic Socket connects immediately through the WebSocket-over-TLS relay path while running QUIC-bit=`0` UDP hole-punching in parallel.
4. **Roaming and app layers:** QUIC Multipath keeps streams alive across network switches while `Loro` CRDTs, MLS keys, and `Cedar` `ApprovalReceipt` objects ride inside opaque streams.

---

## Empirical Metrics and Benchmarks

* **Embedded footprint:** Runs on ESP32-class targets with `4 MiB` flash after `n0-dns-resolver` cut binary size by `>10%`.
* **Adoption and release pace:** `13,384` GitHub stars (`n0-computer/iroh`, `v1.7.0`, pushed `2026-12-17`).
* **Relay vs. direct throughput:** Exact LAN direct vs. cross-region relay throughput and handshake latency inside `srx-relay` remain `Unmeasured` until Checkpoint `0E`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure authenticated transport layer (TLS 1.3 + Ed25519 `NodeId` + PQ key exchange in `v1.7.0`). Application authorization (who may approve actions or read worktrees) stays the host's responsibility.
* **Disclosed hardening (`v1.4.x`):** Automated OSS security audits caught WebSocket ping-flood DoS vectors, empty-datagram queue stalls, and reset-stream memory exhaustion bugs — all patched ahead of `v1.7.0`.
* **No standalone NVD CVE crisis:** Tracked proactively inside `iroh` security advisories and `v1.4.x`+ releases.
* **Transitive `CDLA-Permissive-2.0` (pain point):** Pulls `webpki-roots` transitively, requiring explicit crate-scoped `cargo-deny` allowlisting per `AGENTS.md`.
* **Heavy `rustls` compile weight (pain point):** Must stay isolated inside `srx-relay` / `srx-collab`, never linked into minimal `srxd --no-default-features`.

---

## Architectural Trade-offs and Limitations

* **Transport only:** Requires pairing with `loro` CRDTs, MLS group keys, and `Cedar` auth rules for full collaborative ADE security.
* **Dependency isolation required:** `rustls`, `iroh`, and `webpki-roots` add binary weight and compile time if leaked into `srxd`.
* **Corporate UDP blocking:** Restrictive firewalls still push traffic onto WebSocket-over-TLS relay fallback, making self-hostable `srx-relay` mandatory for enterprise parity.
* **Fast `1.x` release cadence:** Rapid evolution from `1.0` to `1.7` requires disciplined version pinning and regression tests.

---

## How Sharbh Surpasses or Uses This

### What Makes Iroh Effective Today

* Eliminates centralized account servers and fragile port forwarding via Ed25519 `NodeId` dialing, Magic Socket UDP hole punching, and `noq` QUIC Multipath.
* `v1.7.0` delivers post-quantum key exchange by default, `ESP32`-class lean binaries, and WebSocket-over-TLS corporate firewall traversal.

### How Sharbh Outperforms or Uses It

* **`Foundation` P2P transport (`srx-relay` + `srx-collab`):** Isolates `iroh` + `rustls` + `webpki-roots` strictly outside `srxd` (`ADR-0004`, `ADR-0005`), enabling zero-SaaS QR pairing across Desktop, Web, Mobile (`srx-mobile`), Tablet, and TV.
* **Adds MLS + `Loro` + `Cedar`:** Layers MLS group encryption, `Loro` CRDT state sync, and signed `ApprovalReceipt` authorization atop Iroh `ALPN` streams.
* **Self-hostable `srx-relay`:** Ships `cargo xtask package --target relay` and `Containerfile.relay` so enterprises run private relays with zero third-party metadata leakage. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `iroh` or `rustls` directly into the minimal `<50 MB` `srxd` daemon.
* Allowing unpinned `webpki-roots` `CDLA-Permissive-2.0` to spread globally across `deny.toml`.
* Relying on third-party hosted relay clouds with no self-hostable container target.

---

## Primary Sources

* [Iroh GitHub Repository](https://github.com/n0-computer/iroh)
* [Iroh Official Documentation](https://www.iroh.computer/docs)
* [Iroh Blog — Iroh 1.7 / Post-Quantum & noq](https://www.iroh.computer/blog)
* [Iroh Releases (`v1.7.0`)](https://github.com/n0-computer/iroh/releases)

---

## Cross-References

* [Loro / Automerge / Yrs Dossier](../loro-automerge-yrs/README.md)
* [webrtc-rs Dossier](../webrtc-rs/README.md)
* [Collaboration Specification](../../specs/collab.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
