# Radicle and Collaborative Objects (`radicle-cob`)

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repository:** `https://radicle.xyz` (`radicle-cob` on `crates.io`)
* **Access and License:** Open-source **`MIT OR Apache-2.0`**
* **Language / Stack:** Pure Rust (`radicle-cob` CRDT Collaborative Objects stored inside Git object databases)
* **Sharbh Verdict:** **`Foundation`**

---

## Core Concepts and Technical Mechanisms

Radicle stores social collaboration objects inside Git repositories so teams coordinate without centralized SaaS hosts.

* **Collaborative Objects (`COBs`):** Encode issues, patches, discussions, and reviews as signed CRDT operation histories inside Git DAGs.
* **No central server lock-in:** Teams push, pull, and replicate issues alongside source commits over standard Git and peer-to-peer networks.
* **Cryptographic authorship:** Every operation binds to a signed identity key, keeping audit history verifiable offline.
* **Permissive Rust core:** `radicle-cob` uses `MIT OR Apache-2.0`, matching the Cargo license allowlist in [AGENTS.md](../../AGENTS.md).

---

## Architectural Trade-offs and Limitations

* **Custom identity layer:** Radicle introduces its own node identity (`DID:key`) and gossip network separate from Sharbh's `iroh` QUIC mesh and `SPIFFE` traits.
* **No large binary transport:** Git object graphs cannot hold multi-gigabyte model weights, datasets, or video recordings without bloat.
* **Separate CRDT model:** Running a second CRDT stack beside `loro` (per [ADR-0002](../../adr/crdt.md)) increases code surface and maintenance cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves that issues, patches, and threaded discussions sync cleanly as signed DAG objects inside Git.
* Eliminates monthly seat fees for Notion, Linear, Jira, and proprietary code-review hubs.

### How Sharbh Outperforms or Uses It

* **Trait-wrapped `CobStore` boundary:** Sharbh evaluates `radicle-cob` (`MIT OR Apache-2.0`) behind a first-party `CobStore` trait or builds a thin `srx-cob` adapter atop `loro`.
* **Unified `iroh` + Git transport:** Sharbh syncs Git refs (`refs/sharbh/issues/*`, `refs/sharbh/boards/*`, `refs/sharbh/docs/*`) directly over `iroh` QUIC and Git 3.0 remotes.
* **Paired with `BitTorrent v2`:** Large attachments move off Git into `BEP 52` Merkle-tree pointer manifests via `BlobSwarm`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Duplicate P2P networking stacks running alongside `iroh`.
* Storing multi-gigabyte media, recordings, or model files inside `.git/objects`.

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0002: CRDT Engine](../../adr/crdt.md)
* [Design Directory Index](../INDEX.md)
