# ADR-0002: CRDT Engine

* **Status:** Accepted
* **Date:** 2026-12-19
* **Scope:** `DeltaDB` provenance store and `ade-collab-worker` sync schema

## Context

Sharbh needs one Conflict-free Replicated Data Type (CRDT) engine for multiplayer buffers, chat, threads, undo history, and `DeltaDB` prompt-to-edit provenance. Linking multiple CRDT crates adds duplicate sync wire formats and state drift.

Three permissive Rust engines qualify: `loro`, `automerge`, and `yrs`.

## Decision

Sharbh adopts **`loro`** (`MIT OR Apache-2.0`) as its single CRDT engine behind an internal `CrdtStore` trait.

`loro` implements the Eg-walker algorithm documented in [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1). `ade-collab-worker` syncs `loro` deltas over `iroh` QUIC P2P streams and encrypted offline mailboxes. `ade-vcs` stores `loro` shallow snapshots keyed by immutable `ChangeId`.

## Consequences

### Positive

* `MIT OR Apache-2.0` matches Sharbh's exact workspace license.
* Native movable trees, lists, maps, and rich text cover both editors and workspace trees.
* Shallow snapshots cut memory and disk growth for long-lived repositories.
* One CRDT schema covers both `DeltaDB` provenance and multiplayer collaboration rooms.

### Trade-offs and Mitigations

* `loro` does not match Yjs wire bytes natively. Sharbh exposes JSON or OT exports at optional `Interop` edges instead of linking `yrs`.
* Collaborative undo interacts with agent checkpoints. `ade-kernel` separates local `Keystroke Undo` from two-phase `HolisticCheckpoint` rollback.
* Dense concurrent histories can expand memory inside `ade-collab-worker`. Background compaction caps snapshot size under the `<40 MB` idle RSS target.

## First-Party Library and Fork Path

If `loro` breaks wire compatibility, stalls, or exceeds RSS limits, Sharbh may fork `MIT OR Apache-2.0` `loro` with attribution. Sharbh may also build a clean-room pure-Rust `ade-crdt` crate from Eg-walker ([`2409.14252v1`](https://arxiv.org/abs/2409.14252v1)) and `ESBT` ([`2607.28101v1`](https://arxiv.org/abs/2607.28101v1)).

## Future Enhancements

* Stream incremental binary deltas over multiplexed `iroh` QUIC channels.
* Run automatic shallow-snapshot compaction keyed to immutable `ChangeId` commits.
* Replay MLS-encrypted offline mailbox entries deterministically after peer reconnect.
* Add an optional Yjs JSON/OT bridge strictly at external `Interop` boundaries.
* Build a causal prompt-to-hunk time-travel view in `DeltaDB` review panes.

## Alternatives Rejected

* **`automerge` (`MIT`):** Solid columnar storage, but lacks native movable-tree primitives required by workspace layouts.
* **`yrs` (`MIT`):** Matches Yjs wire bytes, but adds friction for movable trees and shallow provenance snapshots.

## Exit Trigger

Re-open this decision if `loro` exceeds the `<40 MB` idle RSS target for `ade-collab-worker`, or if an external product contract mandates native Yjs wire sync.

## Cross-References

* [ADR Index](./README.md)
* [Eg-walker Paper (`2409.14252v1`)](https://arxiv.org/abs/2409.14252v1)
* [ESBT Sequence CRDT Paper (`2607.28101v1`)](https://arxiv.org/abs/2607.28101v1)
* [CRDT Research Brief](../../research/07-crdts-and-local-first-collaboration.md)
* [Sharbh Concept Brief](../sharbh_modular_rust_ade.md)
