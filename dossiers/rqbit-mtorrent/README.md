# `rqbit` (`librqbit`) and `mtorrent` — Pure-Rust BitTorrent Engines

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [ikatson/rqbit](https://github.com/ikatson/rqbit) (`librqbit`) and `mtorrent` on `crates.io`
* **Access & License:** Open-source, **Apache-2.0** (`rqbit` GitHub API reports `NOASSERTION` due to license-file formatting; `librqbit` crates declare `Apache-2.0` on crates.io)
* **Language / Stack:** Pure Rust async BitTorrent workspace (`librqbit`, `librqbit-core`, `librqbit-dht`, Rust 2024 Edition in `v9.1.0`, optional `uTP`, `rust-tls`, HTTP API, Web UI / Tauri desktop app); `mtorrent` BitTorrent v1 crate
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rqbit` / `mtorrent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikatson/rqbit` | SPDX `NOASSERTION` | release `v9.1.0` | stars `2,080` | pushed `2026-11-03` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`librqbit` (`rqbit` `v9.1.0`) and `mtorrent` provide pure-Rust peer-to-peer BitTorrent swarming for distributing large binaries, datasets, or model weights without Git LFS fees or S3 egress charges.

* **Rust 2024 Edition (`rqbit` `v9.1.0`):** Upgraded workspace targeting modern stable Rust with modular reusable crates (`librqbit`, `librqbit-core`, `librqbit-dht`).
* **Embeddable `librqbit` engine:** Implements bencode parsing, peer wire protocol, Kademlia `DHT`, async disk I/O, and streaming file reads inside pure Rust.
* **`uTP` transport support:** `v9.x` adds toggleable Micro Transport Protocol (`uTP`) support alongside TCP peer connections.
* **Selective and sequential downloads:** Downloads individual files via regex filters and supports sequential piece fetching for streaming media or early model reads.
* **Local discovery and UPnP:** Includes Local Service Discovery (`LSD`), UPnP port forwarding (`--upnp-port-forward`), and mDNS advertising for the HTTP API.
* **Built-in HTTP API and CLI:** Exposes programmatic torrent creation, pause/resume, file deletion, and streaming endpoints over HTTP plus a terminal CLI.
* **Chunk-level integrity:** Verifies downloaded pieces cryptographically before committing blobs into Sharbh's local content-addressed store (`CAS`).
* **Privacy flag (`BEP 27`):** Requires setting `private=1` on internal team manifests to forbid leaking info-hashes to public `DHT` (`BEP 5`), `PEX` (`BEP 11`), or `LSD` (`BEP 14`).
* **`mtorrent` v1 scope correction:** `mtorrent` focuses on BitTorrent v1 (`DHT`, `PEX`, `uTP`, protocol encryption, HTTP/UDP trackers); `BEP 52` (BitTorrent v2) remains unchecked on its roadmap.
* **Private-swarm pairing (`iroh-blobs`):** Sharbh drops `mtorrent` and pairs `iroh-blobs` (private authenticated team swarms) with `librqbit` (`rust-tls`) behind a single `BlobSwarm` trait.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `rqbit` binary manages downloads, creation, `--upnp-port-forward`, and HTTP API server startup. |
| TUI | None | Command-line progress logs and HTTP API; no dedicated interactive TUI dashboard. |
| Desktop GUI | Full | Cross-platform desktop app wrapping the built-in Web UI with `Tauri`. |
| IDE | None | No first-party IDE extension. |
| Web | Full | Embedded browser Web UI served over HTTP alongside JSON management endpoints. |
| Mobile | None | No official mobile app. |
| Tablet | None | No official tablet app. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **TLS feature hygiene:** Enable `rust-tls` inside `librqbit` Cargo dependencies to avoid pulling `openssl-sys` (preserving `BoringSSL`/`rustls` workspace hygiene).
* **Privacy hard-locks:** Private team torrents must enforce `private=1` (`BEP 27`) and explicitly disable public `DHT`, `PEX`, `LSD`, UPnP, and `WebSeeds` (`BEP 19`).
* **SPDX `NOASSERTION` check:** GitHub API returns `NOASSERTION` on `ikatson/rqbit`; verify exact `LICENSE` text and `Cargo.toml` license metadata (`Apache-2.0`) during `cargo deny` audits.
* **Upstream `v9` note:** `uTP` transport may ship disabled by default or toggleable via CLI/config flags depending on the exact `v9.1.x` build.

---

## Architecture

```mermaid
flowchart LR
  Task["Sharbh Artifact Transfer (Large Weights / Assets)"] --> Trait["BlobSwarm Trait (srx-collab)"]
  Trait --> Iroh["iroh-blobs (Private Authenticated QUIC Swarms)"]
  Trait --> Rqbit["librqbit v9.1 (rust-tls + BEP 27 private=1)"]
  Rqbit --> Gate["Egress Tier Gate (Disable DHT / PEX / LSD / UPnP)"]
  Gate --> CAS["Verified Local CAS Store"]
  Iroh --> CAS
```

* Wrapping `iroh-blobs` and `librqbit` behind `BlobSwarm` lets Sharbh block public DHT leaks uniformly while offloading large team downloads onto LAN peers.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,080` GitHub stars, release `v9.1.0`, pushed `2026-11-03`, SPDX `NOASSERTION` on GitHub API (`ikatson/rqbit`).
* **Egress savings:** Peer-to-peer LAN swarming avoids cloud object-storage egress fees and Git LFS quotas for large shared blobs, though Sharbh has not run a local throughput benchmark comparing `librqbit` vs `iroh-blobs`.
* **Build footprint:** Pure-Rust workspace compiles cleanly under Edition 2024 without external C++ BitTorrent libraries like `libtorrent-rasterbar`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Public `DHT` leak hazard:** Default BitTorrent configurations broadcast info-hashes to public `DHT` (`BEP 5`), risking metadata leaks for private team repositories if `BEP 27` guards fail.
* **Corporate firewall NAT issues:** Raw BitTorrent TCP/uTP ports are routinely blocked on enterprise networks unless routed over `iroh` QUIC relays or WireGuard meshes.
* **`mtorrent` `BEP 52` gap:** Older notes confused `mtorrent`'s roadmap for shipped support; `BEP 52` (BitTorrent v2) remains unimplemented in `mtorrent`, making it unsuitable for SHA-256 v2-only pointers.
* **SPDX metadata discrepancy:** `NOASSERTION` on GitHub API requires explicit `LICENSE` review during automated compliance audits rather than blind allowlisting.
* **Tauri/Web UI unnecessary inside ADE:** Sharbh consumes only the headless `librqbit` library crate, never the standalone desktop or Web UI.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces paid Git LFS quotas and S3 egress bills with content-verified pure-Rust P2P swarming.
* Modern Rust 2024 `librqbit` (`v9.1.0`) provides clean library boundaries, selective file downloads, and `rust-tls` support.
* Eliminates C++ `libtorrent` FFI maintenance and cross-compilation pain.

### How Sharbh Outperforms or Uses It
* **`BlobSwarm` trait wrapper in `srx-collab` (`Foundation`):** Pairs `iroh-blobs` (private teams) with `librqbit` `v9.1` (`rust-tls`, zero `openssl-sys`) and a clean-room `BEP 52` v2 pointer validator. Drops `mtorrent`.
* **Mandatory `BEP 27` privacy gate:** Internal manifests always enforce `private=1`, hard-disabling public `DHT` (`BEP 5`), `PEX` (`BEP 11`), `LSD` (`BEP 14`), UPnP, and `WebSeeds` (`BEP 19`).
* **`Egress Tier` alignment:** Restricts `BlobSwarm` to loopback under `Airgap-Local` (`BEP 14` hard-disabled) and authenticated `iroh-blobs` or WireGuard meshes under `LanVpnMesh`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No public `DHT` broadcast of private repository info-hashes or metadata.
* No multi-gigabyte binary weights, videos, or datasets committed directly into Git history.
* No unverified `mtorrent` `BEP 52` assumptions inside Sharbh's pointer validator.

---

## Primary Sources

* [ikatson/rqbit GitHub repository](https://github.com/ikatson/rqbit)
* [ikatson/rqbit releases (v9.1.0)](https://github.com/ikatson/rqbit/releases)
* [librqbit crate on crates.io](https://crates.io/crates/librqbit)

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [iroh Dossier](../iroh/README.md)
* [Design Directory Index](../README.md)
