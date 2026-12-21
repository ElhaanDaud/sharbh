<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a299a0-1002-7000-8000-000000000312"
key = "t-crate-srx-collab"
kind = "task"
title = "Implement srx-collab loro CRDT workspaces, SSHSIG COBs, and P2P sync"
status = "done"
priority = "p2"
epic = "e-v03-collab-web"
depends_on = ["t-v03-schema-v3-sync"]
labels = ["v0.3.0", "collab", "crdt"]

[ext]
checkpoint = "3A"
crates = ["srx-collab", "srx-relay", "srx-store", "srx-policy"]
freeze = ["FF-105", "FF-131"]
milestone = "v0.3.0"
spec = "specs/collab.md"
```

# Implement srx-collab loro CRDT workspaces, SSHSIG COBs, and P2P sync

## Scope

Create the pure-Rust `srx-collab` crate for CRDT collaboration, signed Git COBs, and P2P synchronization.

* Implement `loro` CRDT workspaces, docs, and Kanban boards (`FF-105`).
* Shard `plan/` CRDT into one `plan-index:<genesis_oid_hex>` doc and at most `8` hot `LoroText` docs (`FF-131`).
* Verify Ed25519 or `SSHSIG` signatures on every peer delta before merge.
* Support `BEP 52/27` sync, audio-first WebRTC/P2P, and `srx-collab.db` foundation storage.

## Acceptance Criteria

* Disable `BEP 14` local discovery permanently in `AirgapLocal` mode.
* Quarantine cycle-creating remote `plan/` updates as full SCCs without silent data loss.
* Keep `export --materialize` deterministic across peer merge orders.

## Extensive Verification Plan

* Add unit tests for `SSHSIG` verification, shard limits, SCC cycle quarantine, and `AirgapLocal` `BEP 14` refusal.
* Add integration tests for multi-peer CRDT convergence and `srx-collab.db` persistence.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Verification

* Created pure-Rust `crates/srx-collab` with zero new external dependencies and zero `openssl-sys` linkage.
* Implemented convergent CRDT store (`srx:pins:v1`, undo barriers, anti-bomb guards) and sharded `plan/` CRDT with pinned genesis, `<= 8` hot shards, Tarjan SCC cycle quarantine, and `export_materialize`.
* Implemented `SSHSIG`-signed `CobStore` with causal peer revocation frontier and `VerificationEnvelope` badge attachment.
* Implemented `BEP 52` Merkle pointers (`<= 2048 B`), `BEP 27` private lock, `EgressTier` discovery matrix (`AirgapLocal` disables `BEP 5`/`BEP 14`), WAN 12-byte frame codec, blind mailboxes, `/teleport` manifests, and SDP glare resolution.
* Implemented `srx-collab.db` WAL store (`4` `STRICT` tables) and `KernelOfflineSyncReplay` over `sync_queue` (`user_version = 3`).
