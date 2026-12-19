# `rqbit` (`librqbit`) and `mtorrent` — Pure-Rust BitTorrent Engines

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repositories:** `https://github.com/ikatson/rqbit` (`crates/librqbit`) and `mtorrent` on `crates.io`
* **Access and License:** Open-source **`Apache-2.0`** (both workspaces)
* **Language / Stack:** Pure Rust async BitTorrent engines (`librqbit` zero-`unsafe` core; `mtorrent` native `BEP 52` BitTorrent v2, DHT, uTP, IPv4/IPv6, PEX)
* **Sharbh Verdict:** **`Foundation`**

---

## Core Concepts and Technical Mechanisms

`librqbit` and `mtorrent` provide permissive pure-Rust BitTorrent swarming for distributing large files without cloud object storage or Git LFS fees.

* **`librqbit` (`Apache-2.0`):** Modular zero-`unsafe` Rust core covering bencode, peer wire protocol, Kademlia DHT, async disk I/O, and streaming reads.
* **`mtorrent` (`Apache-2.0`):** Lightweight Rust engine implementing `BEP 52` BitTorrent v2 (`SHA-256` Merkle-tree piece hashing), hybrid torrents, uTP, IPv4/IPv6, and PEX.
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

* **`BlobSwarm` trait wrapper:** Sharbh wraps `librqbit` or `mtorrent` inside `ade-collab-worker` behind one `BlobSwarm` trait. Git commits store only `<2 KB` `.torrent` pointer files inside `.ade/blobs/`.
* **Strict `BEP 27` privacy gate:** Private team manifests always set `private=1`, hard-disabling public DHT (`BEP 5`) and public PEX.
* **`Egress Tier` alignment:** Under `Airgap-Local`, `BlobSwarm` restricts discovery strictly to loopback and LAN (`BEP 14`). Under `LAN/VPN-Mesh`, peers discover through authenticated `iroh` or WireGuard meshes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Broadcasting private repository metadata onto public DHT networks.
* Committing large binary weights, videos, or datasets directly into Git history.

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [iroh Dossier](../iroh/README.md)
* [Design Directory Index](../INDEX.md)
