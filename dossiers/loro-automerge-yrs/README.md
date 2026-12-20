# Loro, Automerge, and Yrs (`loro-dev/loro`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [loro-dev/loro](https://github.com/loro-dev/loro) | [loro.dev](https://loro.dev)
* **Access & License:** Open-source, **MIT** (peers: `automerge` `MIT`, `yrs` `MIT`)
* **Language / Stack:** **Rust** core (`OpLog` + `DocState` DAG, `Fugue` text CRDT, `Peritext` rich text, `MovableList`, `LoroTree` + Fractional Indexing) + **WASM** (`loro-crdt`) + UniFFI (Swift/Python/Kotlin)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `loro-dev/loro` | SPDX `MIT` | release `loro.js@0.4.5` | stars `6,371` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Embeddable CRDT library; no standalone CLI app. |
| **TUI** | Library | Pure-Rust crate embeds directly in terminal/daemon state layers. |
| **Desktop GUI** | Library | Native Rust integration for multiplayer boards, plans, and annotations. |
| **IDE** | Library | Drives local-first document sync and undo/redo across collaborative editors. |
| **Web** | Library (`WASM`) | `loro-crdt` ships WebAssembly bindings with embedded source maps (`loro-wasm-tools`) for Vite/esbuild/rsbuild/Bun. |
| **Mobile** | Library (UniFFI) | Official Swift, Kotlin, and Python bindings via UniFFI. |
| **Tablet** | Library (UniFFI) | Shares mobile FFI builds. |
| **TV** | Library | Syncs lightweight read-only wallboard snapshots over `iroh`. |

### Hidden Flags, Environment Variables, and Wrappers

* **RFC 9535 JSONPath (`v1.8+`–`v1.9+`):** Ships Pest-parsed compliant JSONPath queries across Rust and WASM with `in` and `contains` filters.
* **Strict `v1.*` wire format:** Dropped legacy `v0.x` serialization shims in `1.x` releases to shrink payloads and speed encoding.
* **Reactive bridge (`loro-mirror`):** Maps CRDT containers into React/Jotai state trees with schema validation.
* **Shallow snapshots:** Truncates ancient causal history like a Git shallow clone for bounded cold-load memory.

---

## Core Concepts and Technical Mechanisms

* **Git-like `OpLog` vs. `DocState` split:** Separates the immutable causal DAG (`OpLog`, tracked with frontiers and version vectors) from the materialized state view (`DocState`), enabling time travel, branching, and shallow snapshots cleanly.
* **`Fugue` text CRDT + `Peritext` formatting:** Uses Matthew Weidner's *Fugue* algorithm for maximal non-interleaving concurrent text inserts (eliminating scrambled character merges) alongside *Peritext*-style span marks.
* **Movable Tree (`LoroTree`) + Fractional Indexing:** Implements Kleppmann's highly-available replicated tree move algorithm paired with Figma-style fractional indexing (`moveBefore`, `moveAfter`) — ideal for file trees, Kanban lanes, and nested plan outlines.
* **`MovableList` trade-off:** Supports deterministic concurrent element moves with no duplication or drops (~`50%` more memory and ~`80%` slower encode/decode than basic `List`).
* **Smart `UndoManager`:** Skips no-op history steps automatically when concurrent collaborators deleted or superseded the target item.
* **`O(log N)` / `O(N log N)` hot paths:** Eliminates `O(N^2)` scans across pending-update dependency checks, reversed deletes, list/tree diffs, and text style overlays.

```mermaid
flowchart LR
    Edit["Local / Remote Ops"] --> OpLog["OpLog (Causal DAG + Frontiers)"]
    OpLog --> State["DocState (Fugue / LoroTree / MovableList)"]
    State --> Query["RFC 9535 JSONPath / loro-mirror"]
    OpLog --> Snap["Shallow Snapshot / v1 Binary Export"]
    Snap --> Sync["srx-collab (iroh + MLS)"]
```

---

## Release Notes and Feature Evolution

* **`loro.js@0.4.5` & `1.x` series (verified `2026-12-19`, `6,371` stars):** Locks the strict `v1` binary wire format and drops legacy `v0.x` decoding paths.
* **RFC 9535 JSONPath (`v1.8+`–`v1.9+`):** Adds Pest-parsed JSONPath queries with `in` and `contains` filters across Rust and WASM builds.
* **Hot-path scaling fixes:** Moves dependency checks, reversed deletes, list/tree diffs, and style overlays to `O(log N)` or `O(N log N)` paths.
* **Reactive and mobile bridges:** Expands `loro-mirror` state mapping and UniFFI bindings for Swift, Kotlin, and Python consumers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OpLog` vs. `DocState` split | Core API | Separates immutable causal history DAG from materialized state | `CrdtDoc` trait storage model in `srx-collab` |
| Shallow snapshot export | Persistence | Drops ancient causal history to cap cold-load RAM | Periodic `.srx/collab/` compaction checkpoint |
| Strict `v1` binary format | Wire / Disk | Compact delta format; drops `v0.x` compatibility shims | Explicit `schema_version` header on store files |
| `Fugue` / `Peritext` text | Container | Non-interleaving concurrent text inserts and span marks | Shared plans, annotations, and review threads |
| `LoroTree` (`moveBefore`/`moveAfter`) | Container | Kleppmann movable tree with fractional indexing | Collaborative Kanban lanes and nested outlines |
| `MovableList` vs. `List` | Container | Concurrent reorder support (`~50%` RAM, `~80%` encode cost) | Selected only for user-reordered task lists |
| `UndoManager` & `loro-mirror` | UX / State | Skips superseded history steps; binds schema-checked UI trees | Local undo inside multiplayer boards |

---

## Developer Workflow Analysis

1. **Offline-first team planning:** Developers edit shared plans, review threads, and task boards locally with instant `DocState` updates and `UndoManager` rollback.
2. **Delta sync over `iroh`:** On reconnect, peers exchange compact `v1` binary deltas encrypted under `MLS` and authorized by `Cedar`.
3. **Bounded cold start:** Daemons load shallow snapshots (`~320 kB` WASM payload on web) instead of replaying full multi-month causal logs.
4. **Structured querying:** UI views query nested CRDT documents via RFC 9535 JSONPath or bind reactively with `loro-mirror`.

---

## Empirical Metrics and Benchmarks

* **WASM bundle size:** `~320 kB` compiled WebAssembly payload with bulk `Uint8Array` copy and single-pass UTF-8 `.toJSON()` streaming.
* **`MovableList` overhead:** `~50%` higher memory and `~80%` slower encode/decode vs. plain `List` (documented in `loro.dev` container guide).
* **Adoption:** `6,371` GitHub stars (`loro-dev/loro`, pushed `2026-12-19`). Exact Sharbh `srx-collab` sync latency vs. `Automerge` and `Yrs` remains `Unmeasured` until Checkpoint `0E`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-memory CRDT data structure library; zero networking, filesystem I/O, or authentication built in. Callers must encrypt and authorize updates externally (`MLS` + `iroh` + `Cedar`).
* **CVEs and advisories:** No major NVD CVE entries disclosed for `loro-dev/loro` as of `2026-12-20`. Supply-chain checks should cover malformed binary `v1` import fuzzing (bounded allocation against OOM bombs).
* **WASM bundle weight (pain point):** `~320 kB` WASM payload requires careful lazy loading inside size-constrained `wasm32` web shells (`<= 2.0 MiB` budget).
* **`v0` -> `v1` format break (pain point):** Removing `v0.x` decoding paths requires explicit version migration headers on persisted `.srx` collaboration stores.

---

## Architectural Trade-offs and Limitations

* **Not a source-code buffer replacement:** CRDT character histories carry higher memory overhead than `ropey` single-user buffers; code editing stays disk-canonical with `BufferRev` CAS while CRDTs govern collaborative metadata/plans/boards.
* **No built-in transport or auth:** Must pair with `iroh`, `MLS` group encryption, and signed peer identities.
* **Legacy `v0` drop:** Persisted archives require explicit `schema_version` checks before import.
* **WASM bridge cost:** High-frequency updates require batching across JS/WASM boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes Loro Effective Today

* Combines `Fugue` non-interleaving text, Kleppmann movable trees with fractional indexing, shallow snapshots, and `MIT` Rust licensing with zero `AGPL-3.0` (`zed/crates/collab`) taint.
* Active `1.x` engineering delivers `O(log N)` hot paths, RFC 9535 JSONPath, and clean UniFFI/WASM support.

### How Sharbh Outperforms or Uses It

* **`Foundation` CRDT behind `CrdtDoc` (`srx-collab`):** Wraps `loro` behind a first-party Sharbh trait (`ADR-0005`, `FF-040`) for collaborative task boards, review comments, and shared outlines — while keeping local code editing strictly on `MIT` `ropey` + `BufferRev` CAS.
* **E2EE transport & authorization:** Layers `iroh` (`v1.7.0` PQ QUIC) + `MLS` encryption + `Cedar` peer permissions over Loro `v1` delta exports, with strict byte-size import caps. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` collaboration servers (`zed/crates/collab`) contaminating core workspace licensing.
* Using heavyweight CRDTs for single-user large source-file editing buffers.
* Importing untrusted CRDT binary blobs without frame-size and allocation limits.

---

## Primary Sources

* [Loro GitHub Repository](https://github.com/loro-dev/loro)
* [Loro Official Documentation](https://loro.dev/docs)
* [Loro Movable Tree & List Docs](https://loro.dev/docs/tutorial/tree)
* [Fugue List CRDT Paper Notes](https://mattweidner.com)

---

## Cross-References

* [Iroh Dossier](../iroh/README.md)
* [Zed Dossier](../zed/README.md)
* [Radicle Dossier](../radicle/README.md)
* [Collaboration Specification](../../specs/collab.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
