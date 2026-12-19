# iroh

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`n0-computer/iroh`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`iroh`** (`n0-computer/iroh`)

---

## Core Concepts & Technical Mechanisms

`iroh` provides peer-to-peer QUIC networking addressed by Ed25519 public-key node IDs rather than DNS hostnames or stable IP addresses. Core mechanisms relevant to Sharbh include:

* **Direct QUIC transport with NAT traversal:** Establishes encrypted QUIC connections via UDP hole-punching, falling back automatically to DERP-style HTTP/WebSocket relay servers (`iroh-relay`) when symmetric NATs or restrictive firewalls block direct paths.
* **Content-addressed blob sync (`iroh-blobs`):** Moves immutable bytes verified by BLAKE3 hashes with incremental range requests and verified streaming, avoiding re-transmission of shared file snapshots, diffs, or bundle payloads.
* **WebRTC transport option (`iroh-webrtc-transport`):** Bridges browser or WebRTC-only environments onto the same peer identity layer where native UDP QUIC is blocked.
* **Offline store-and-forward pattern:** Because pure P2P drops packets when peers sleep or go offline, Sharbh layers blind, end-to-end encrypted mailboxes on top of `iroh-relay` / storage nodes so mobile approvals, comments, and thread updates survive disconnected laptops.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** async stack built on Tokio and QUIC (`quinn`). Isolated inside the lazy `ade-collab-worker` binary so relay sockets, blob caches, and P2P keepalives do not inflate `ade-daemon` (`<50 MB` idle RSS).
* **Licensing & supply-chain posture:** **MIT OR Apache-2.0** (`cargo-deny` allowlisted). Workspace TLS rules require `rustls` (no `openssl-sys`).
* **Symmetric NAT dependency:** Direct hole-punching fails behind carrier-grade or symmetric corporate NATs. Teams need a self-hosted `iroh-relay` deployment; public default relays introduce metadata leakage (IP addresses, connection timing, traffic volume) and external availability risk.
* **Security & airlock constraint:** Collaboration sockets must never sit inside the same OS network namespace or mount space as `ade-sandbox` untrusted agent execution.
* **Verdict rationale:** Primary P2P transport for `ade-collab-worker`, blind offline mailboxes, and desktop-mobile pairing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates central broker servers for encrypted peer-to-peer transport, NAT traversal, and BLAKE3-verified content transfer in pure Rust.
* Decouples peer identity (cryptographic node keys) from fluctuating laptop and mobile network addresses.
* Supports optional self-hosted `iroh-relay` fallback and `iroh-webrtc-transport` without pulling C++ `libwebrtc` into the core transport path.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation` inside `ade-collab-worker`:** Handles desktop-to-desktop multiplayer sync, desktop-mobile pairing, and encrypted store-and-forward offline mailboxes behind a dedicated internal transport trait so upstream `iroh` pre-1.0 churn stays isolated.
* **Airlocked from execution sandboxes:** `ade-collab-worker` operates outside `ade-sandbox`, enforcing the 3-tier OS egress lattice (`Airgap-Local` -> `LAN/VPN-Mesh` -> `Internet-Relay`). Solo local sessions disable relay sockets entirely when `Airgap-Local` is active.
* **Cryptographic peer authorization:** Pairs `iroh` node keypairs with MLS group state, device linking, key rotation, revocation, and `Ade::Peer` `Cedar` policy attenuation so remote peers or paired phones cannot raise agent autonomy or approve `Tier 3` destructive commands without local confirmation rules.
* **One-channel transport reuse:** Shares the same authenticated transport layer for CRDT deltas, content-addressed diff artifacts, and signed session handoffs instead of stacking separate WebSocket servers, REST relays, and proprietary sync SaaS clients.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No silent fallback to third-party public relays:** Enterprise and privacy-conscious deployments can pin self-hosted `iroh-relay` URLs or lock down `Airgap-Local`; metadata exposure to unconfigured external relays is rejected by default.
* **No unauthenticated peer trust:** Transport reachability never implies authorization; every inbound stream passes peer-identity lookup and `Cedar` capability checks, and inbound peer chat requires an explicit human gate before entering agent prompts.
* **No `ade-daemon` coupling:** Relay reconnect loops, blob verification I/O, and TLS handshakes live in `ade-collab-worker` (disposable worker topology), protecting live PTY sessions in `ade-pty-shim`.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16A, Section 17.1, Section 18)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
