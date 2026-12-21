# t-crate-srx-collab

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

Added the pure-Rust `srx-collab` crate with convergent CRDT workspaces, `SSHSIG`-signed COBs, `BEP 52` swarm pointers, mesh framing, `srx-collab.db`, and `W-13` offline sync replay.

* Added `LocalCrdtStore` with deterministic `(lamport, peer_id, op_id)` merge, `srx:pins:v1`, compensating undo barriers, and anti-bomb guards (`COL-01`, `CLB-01`, `CLB-10`).
* Added `PlanShardIndex` with pinned genesis commits, `<= 8` hot prose shards, DFS-order-independent Tarjan SCC cycle quarantine, and `export_materialize` (`FF-131`, `CLB-03`).
* Added `SignedCobStore` and `PeerRegistry` enforcing `SSHSIG` signatures, causal peer revocation, and review badge attachment (`CLB-02`, `CLB-03`).
* Added `LocalBlobSwarm` enforcing `<= 2048 B` `BEP 52` Merkle pointers, `BEP 27` private locks, and `AirgapLocal` disabling of `BEP 5` and `BEP 14` (`COL-02`, `CLB-04`).
* Added 12-byte WAN framing, blind mailboxes, `/teleport` manifests, SDP glare resolution, `CollabDb`, and `KernelOfflineSyncReplay` over `sync_queue` (`CLB-07`, `CLB-08`, `W-13`).
