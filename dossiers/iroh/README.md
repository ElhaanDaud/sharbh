# Iroh (`n0-computer/iroh`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [n0-computer/iroh](https://github.com/n0-computer/iroh) | [iroh.computer](https://www.iroh.computer)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** *(pulls `webpki-roots` `CDLA-Permissive-2.0` transitively — scoped strictly per `AGENTS.md`)*
* **Language / Stack:** **Rust** + **`noq` `1.7.0`** (pure-Rust QUIC Multipath + post-quantum key exchange) + Magic Socket + WebSocket-over-TLS relays + `ALPN` muxing
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `n0-computer/iroh` | SPDX `Apache-2.0` | release `v1.7.0` | stars `13,397` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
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
| **Tablet** | Library | Shares mobile builds directly. |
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
* **Relay-as-a-Path (Magic Socket):** Treats WebSocket-over-TLS relay tunnels as *just another path* inside QUIC Multipath alongside direct hole-punched UDP paths. Automatic fallback drops zero application streams across symmetric NATs.
* **QUIC-bit=`0` hole-punching trick:** Distinguishes coordination/hole-punching datagrams from standard QUIC v1 packets (`QUIC bit = 1`) by clearing the first-byte QUIC bit to `0` inside Magic Socket.
* **Modular `1.x` footprint:** Replaced heavy DNS resolvers with `n0-dns-resolver`, cutting binary sizes by over `10%` — enabling embedded deployments on ESP32 (`4 MiB` flash).
* **End-to-end encrypted relays:** Relays forward opaque TLS 1.3 / QUIC ciphertext only and never decrypt application payloads.
* **Custom `ALPN` stream multiplexing:** Negotiates sub-protocols (for example `b"sharbh/collab/1"`) directly inside the TLS 1.3 handshake before opening application streams.
* **Post-quantum default (`v1.7.0`):** Enables post-quantum key exchange atop pure-Rust `noq 1.7.0` QUIC Multipath to defend against harvest-now-decrypt-later collection.
* **Audit-hardened transport (`v1.4.x`+):** Resolved WebSocket ping-flood DoS, empty-datagram queue stalls, and reset-stream memory exhaustion bugs surfaced by automated OSS audits.
* **Crate-scoped license boundary:** Pulls `webpki-roots` (`CDLA-Permissive-2.0`) transitively, isolated strictly to `iroh`/`rustls` crates outside minimal `srxd`.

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
| **Magic Socket paths** | Direct UDP (QUIC-bit=`0` probes) + WS-over-TLS relay | Automatic multipath failover across symmetric NATs | Roaming Wi-Fi/cellular transport |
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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ed25519 `NodeId` dialing ("dial keys, not IPs") survives Wi-Fi/cellular roaming and IP changes cleanly. | Transport layer only — requires `loro` CRDTs, MLS keys, and `Cedar` rules for complete app security. |
| Pure-Rust `noq 1.7.0` QUIC Multipath + Magic Socket QUIC-bit=`0` hole-punching + WS-over-TLS relay fallback. | Pulls `webpki-roots` (`CDLA-Permissive-2.0`) transitively, needing crate-scoped `cargo-deny` allowlisting. |
| `v1.7.0` enables post-quantum key exchange by default (`13,384` stars, `Apache-2.0 OR MIT`). | Heavy `rustls` + `iroh` compile weight must stay isolated outside minimal `srxd --no-default-features`. |
| Lean `1.x` split (`n0-dns-resolver` cut size `>10%`, running on ESP32 `4 MiB` flash) with self-hostable relays. | Fast `1.0` -> `1.7` release cadence requires disciplined version pinning and regression testing. |

| Opportunities | Threats |
| :--- | :--- |
| Power zero-SaaS QR pairing across Desktop, Web, Mobile (`srx-mobile`), Tablet, and TV via `srx-relay`. | Restrictive corporate firewalls block raw UDP, pushing traffic onto WebSocket-over-TLS relays. |
| Ship `Containerfile.relay` and `cargo xtask package --target relay` so enterprises host private relays. | DoS vectors (WebSocket ping-floods, empty datagrams, reset-stream exhaustion) require active patching. |
| Layer `Loro` CRDTs, MLS group encryption, and `Cedar` `ApprovalReceipt` objects cleanly over `ALPN` streams. | Unscoped `webpki-roots` leakage would violate Sharbh's strict global dependency license allowlist. |
| Replace manual port forwarding and `rcgen` TLS PKI across remote terminal and ADE workflows. | Rapid `1.x` breaking changes could destabilize `srx-relay` / `srx-collab` without trait wrapping. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Embed `iroh` (`v1.7.0`, `noq`) as Sharbh's `Foundation` P2P transport strictly inside `srx-relay` and `srx-collab` (`ADR-0004`, `ADR-0005`).
* **WO (Weaknesses + Opportunities):** Isolate `iroh`, `rustls`, and `webpki-roots` out of minimal `srxd` and layer `Loro` + MLS + `Cedar` above `ALPN` streams.
* **ST (Strengths + Threats):** Ship self-hostable `srx-relay` containers for UDP-blocked corporate networks while preserving end-to-end opaque ciphertext.
* **WT (Weaknesses + Threats):** Pin `iroh` minor versions, track security advisories closely, and keep `CDLA-Permissive-2.0` strictly crate-scoped in `deny.toml`.

## Competitive Positioning and TCO

| Dimension | Iroh (`v1.7.0`) | Direct Rivals (`webrtc-rs` / Tailscale) | Sharbh (`srx-relay` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0 OR MIT`; \$0 license. Optional self-hosted `iroh-relay` avoids SaaS relay fees. | `webrtc-rs`: OSS library (complex ICE/SDP). Tailscale: SaaS coordination plane. | `MIT` core + self-hostable `srx-relay` container (`cargo xtask package --target relay`). |
| **Idle Footprint** | Runs on ESP32 (`4 MiB` flash) after `>10%` size drop; `srx-relay` throughput `Unmeasured` until Checkpoint `0E`. | `webrtc-rs`: heavier ICE/DTLS/SRTP stack. Tailscale: separate system daemon. | Zero `iroh` weight inside `<50 MB` `srxd`; isolated in `srx-relay` / `srx-collab`. |
| **Offline / Air-Gap** | Direct LAN peer discovery works fully air-gapped with zero cloud accounts. | Tailscale requires coordination server (or self-hosted Headscale). | Direct LAN P2P + private air-gapped `srx-relay` with zero external metadata. |
| **Extensibility** | Custom `ALPN`, `noq` QUIC Multipath, modular `iroh-blobs` / `iroh-gossip`, `iroh-relay`. | `webrtc-rs`: data channels/media. Tailscale: overlay IP networking. | `ALPN` `b"sharbh/collab/1"` carrying `Loro` CRDTs, MLS, and `Cedar` receipts. |
| **Governance / License** | `Apache-2.0 OR MIT` (+ transitive `webpki-roots` `CDLA-Permissive-2.0`). | `webrtc-rs`: permissive. Tailscale: mixed OSS/proprietary cloud. | `MIT` core repository with strictly scoped `CDLA-Permissive-2.0` exception. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Roaming ADE Operator** | Keep Desktop, Mobile, Tablet, and TV synced across Wi-Fi/cellular switches without VPN setup. | Corporate UDP blocks push connections onto relays; must authorize devices at app layer. | Low: Ed25519 `NodeId` pairing avoids static IPs and cloud account lock-in. | Zero-SaaS QR pairing with `iroh` + `srx-relay` + MLS + `Loro` CRDT sync. |
| **Enterprise IT / Security** | Self-host encrypted relay infrastructure with zero third-party metadata leakage or decryption. | Must monitor `iroh` `1.x` updates and `webpki-roots` license scope inside builds. | Low: `iroh-relay` runs over standard HTTPS WebSockets inside existing firewalls. | Ships `Containerfile.relay` + pinned crate-scoped `deny.toml` compliance. |
| **Embedded / Wallboard Builder** | Run low-footprint remote telemetry/approval endpoints on constrained hardware and TVs. | Transport library alone omits UI, authorization receipts, and session state sync. | Low: modular `1.x` split (`iroh-blobs`, `iroh-gossip`) avoids unneeded bloat. | Pairs lean `iroh` transport with `srx-tv` wallboards and `Cedar` `ApprovalReceipt`s. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Iroh | Current Mitigation (`v1.7.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Attacker impersonates a paired device or intercepts future PQ-vulnerable handshakes. | Ed25519 `NodeId` endpoint auth + post-quantum key exchange default (`v1.7.0`). | QR-verified Ed25519 pinning + MLS group epoch rotation + `Cedar` device roles. |
| **Tampering** | Compromised relay attempts to inspect or alter relayed session payloads. | Relays forward opaque end-to-end encrypted TLS 1.3 / QUIC ciphertext only. | Authenticated `Loro` updates + Ed25519-signed `ApprovalReceipt` verification. |
| **Repudiation** | Remote peer approves a risky action without attributable cryptographic record. | Transport authenticates `NodeId`; no built-in application audit schema. | Record `NodeId` + signed `ApprovalReceipt` inside hash-chained `srx-audit` WAL. |
| **Information Disclosure** | Third-party public relay observes connection timing/metadata across peers. | Ciphertext stays unreadable; relay sees source/target routing only. | Self-hosted private `srx-relay` (`Containerfile.relay`) eliminates third-party metadata. |
| **Denial of Service** | WebSocket ping-flood, empty datagrams, or reset-stream memory exhaustion (`v1.4.x`). | Patched in `v1.4.x`+ releases following automated OSS security audits. | Pin patched `>= 1.7.0`, add rate limits and connection caps on `srx-relay`. |
| **Elevation of Privilege** | Any device holding a peer's `NodeId` attempts unauthorized action execution. | Transport layer authenticates endpoint key only, not action scope. | Deny-by-default `Cedar` policies distinguish read-only TV/mobile vs. approver roles. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Corporate firewall blocks direct UDP hole-punching** | Medium | High | Direct P2P fails until relay path engages. | Magic Socket path telemetry shows relay-only mode. | Fail over automatically over WebSocket-over-TLS via private `srx-relay`. |
| **Relay DoS via ping-flood or reset-stream (`v1.4.x`)** | High | Low | Relay latency spikes or OOM crashes remote pairing. | Memory/CPU alert and dropped QUIC stream counters. | Pin patched `>= 1.7.0` and enforce per-client rate limits at `srx-relay`. |
| **`webpki-roots` leaks globally in `deny.toml`** | Medium | Medium | CI license gate fails across unrelated core crates. | `cargo deny` / `cargo xtask` license audit error. | Keep `iroh`/`rustls` isolated to `srx-relay`/`srx-collab` with scoped exception. |
| **Fast `1.x` upgrade breaks `ALPN` or `noq` API** | Medium | High | Compile error or wire incompatibility across clients. | CI build failure or version-skew handshake error. | Pin crate versions, wrap behind `srx-collab` trait, and test `N-1` skew. |
| **Stolen paired device retains approval privileges** | Critical | Low | Attacker approves queued agent actions remotely. | Unknown activity alert inside `srx-audit` WAL. | Revoke device `NodeId` immediately and rotate MLS group keys. |
| **`iroh` linked into minimal `srxd` bloats binary** | Low | Medium | Exceeds minimal daemon size and offline build budget. | Binary-size check and feature-flag CI matrix. | Enforce `srxd --no-default-features` CI gate excluding `iroh` and `rustls`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust application teams, roaming ADE operators, enterprise IT security leads, and embedded builders who need NAT-proof P2P transport without static IPs or VPN servers. |
| **Positioning & Messaging** | "Dial keys, not IPs" Rust library (`v1.7.0`) built on `noq 1.7.0` QUIC Multipath, post-quantum key exchange defaults, QUIC-bit=`0` hole-punching, and WebSocket-over-TLS relay fallback. |
| **Distribution & Acquisition Channels** | GitHub repo (`n0-computer/iroh`, `13,397` stars), crates.io, `iroh.computer` docs and blog, modular sibling repos (`iroh-blobs`, `iroh-gossip`), and self-hostable `iroh-relay`. |
| **Pricing, Packaging & Monetization** | `Apache-2.0 OR MIT` open-source library at zero royalty. Self-hosted `iroh-relay` avoids SaaS fees; hosted relay or commercial plans from `n0-computer` remain `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Developers embed `iroh` with custom `ALPN` tokens for instant prototype pairing across desktop, mobile, and ESP32 (`4 MiB` flash). Teams deploy private relays when corporate firewalls block UDP. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust `noq` QUIC Multipath stack, default post-quantum handshake, `>10%` smaller `n0-dns-resolver` builds, and end-to-end encrypted opaque relay forwarding. |
| **Retention, Expansion & Risks** | Ed25519 `NodeId` identity and `ALPN` muxing anchor transport layers. Risks include transitive `webpki-roots` (`CDLA-Permissive-2.0`), `rustls` compile weight, fast `1.0` to `1.7` churn, and `v1.4.x`-class relay DoS vectors. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Embed `iroh` (`v1.7.0`) as a `Foundation` transport inside `srx-relay` and `srx-collab` (`ADR-0004`, `ADR-0005`). Layer `Loro`, MLS, and `Cedar` `ApprovalReceipt` streams above `ALPN`.
* **Permissive fork and supply-chain hedge:** Isolate `iroh`, `rustls`, and `webpki-roots` (`CDLA-Permissive-2.0`) strictly out of `srxd --no-default-features` via crate-scoped `deny.toml` rules. Pin minor versions and test `N-1` handshake skew.
* **Boundary messaging:** Sharbh wraps `iroh` instead of reimplementing QUIC Multipath or post-quantum NAT traversal. Enterprises self-host `Containerfile.relay` (`cargo xtask package --target relay`) while Sharbh core stays `MIT`.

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
