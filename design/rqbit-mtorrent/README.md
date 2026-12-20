# `rqbit` (`librqbit`) and `mtorrent` — Pure-Rust BitTorrent Engines

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repositories:** `https://github.com/ikatson/rqbit` (`crates/librqbit`) and `mtorrent` on `crates.io`
* **Access and License:** Open-source **`Apache-2.0`** (both workspaces)
* **Language / Stack:** Pure Rust async BitTorrent engines (`librqbit` zero-`unsafe` core; `mtorrent` native `BEP 52` BitTorrent v2, DHT, uTP, IPv4/IPv6, PEX)
* **Sharbh Verdict:** **`Foundation`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikatson/rqbit` | SPDX `NOASSERTION` | release `v9.1.0` | stars `2,080` | pushed `2026-11-03` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

`librqbit` and `mtorrent` provide permissive pure-Rust BitTorrent swarming for distributing large files without cloud object storage or Git LFS fees.

* **`librqbit` (`Apache-2.0`):** Modular zero-`unsafe` Rust core covering bencode, peer wire protocol, Kademlia DHT, async disk I/O, and streaming reads.
* **`mtorrent` (`Apache-2.0`):** Lightweight Rust engine that supports BitTorrent v1 only (not `BEP 52`). Sharbh drops `mtorrent` and pairs `iroh-blobs 0.105` (private swarms) with `librqbit 9.1` (`rust-tls`).
* **Verified chunk integrity:** Every downloaded block checks against its `SHA-256` Merkle root before writing to local `CAS`.
* **LAN and peer offloading:** Team laptops, build nodes, and CI runners seed large blobs directly to each other with zero egress charges.

---

## Architectural Trade-offs and Limitations

* **Public DHT leak hazard:** Unconfigured BitTorrent clients broadcast info-hashes onto the public DHT (`BEP 5`). Private team artifacts must never join public swarms.
* **NAT traversal gaps:** Corporate firewalls can block raw BitTorrent ports unless traffic runs over `iroh` QUIC relays, WireGuard, or LAN discovery (`BEP 14`).
* **`BEP 52` maturity check:** `librqbit` tracks full `BEP 52` support actively while `mtorrent` ships `BEP 52` today. Sharbh isolates the engine behind a single trait.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces paid Git LFS quotas, S3 egress bills, and Google Drive limits with content-verified P2P swarming.
* Ships clean `Apache-2.0` pure-Rust libraries compatible with Sharbh's Cargo allowlist.

### How Sharbh Outperforms or Uses It

* **`BlobSwarm` trait wrapper:** Sharbh wraps `iroh-blobs 0.105` (private teams) and `librqbit 9.1` (`rust-tls`, zero `openssl-sys`) inside `srx-collab` with a clean-room `BEP 52` v2 pointer validator.
* **Strict `BEP 27` privacy gate:** Private team manifests always set `private=1`, hard-disabling public DHT (`BEP 5`), PEX (`BEP 11`), LSD (`BEP 14`), UPnP, and WebSeeds (`BEP 19`).
* **`Egress Tier` alignment:** Under `AirgapLocal`, `BlobSwarm` restricts traffic to loopback only (`BEP 14` hard-disabled). Under `LanVpnMesh`, peers use authenticated `iroh-blobs` or WireGuard meshes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Broadcasting private repository metadata onto public DHT networks.
* Committing large binary weights, videos, or datasets directly into Git history.

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [iroh Dossier](../iroh/README.md)
* [Design Directory Index](../INDEX.md)
