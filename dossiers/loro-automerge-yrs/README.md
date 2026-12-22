# Loro, Automerge, and Yrs (`loro-dev/loro`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [loro-dev/loro](https://github.com/loro-dev/loro) | [loro.dev](https://loro.dev)
* **Access & License:** Open-source, **MIT** (peers: `automerge` `MIT`, `yrs` `MIT`)
* **Language / Stack:** **Rust** core (`OpLog` + `DocState` DAG, `Fugue` text CRDT, `Peritext` rich text, `MovableList`, `LoroTree` + Fractional Indexing) + **WASM** (`loro-crdt`) + UniFFI (Swift/Python/Kotlin)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `loro-dev/loro` | SPDX `MIT` | release `loro.js@0.4.5` | stars `6,372` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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
* **RFC 9535 JSONPath queries (`v1.8+`–`v1.9+`):** Ships Pest-parsed JSONPath lookups with `in` and `contains` filters across Rust and WASM builds.
* **Strict `v1` binary wire format:** Drops legacy `v0.x` decoding paths to shrink delta payloads and enforce explicit `schema_version` headers on disk.
* **Shallow snapshot truncation:** Drops ancient causal history like a Git shallow clone so daemon cold-loads stay bounded in RAM.
* **Reactive bridge (`loro-mirror`):** Maps CRDT containers into schema-validated UI state trees alongside UniFFI Swift, Kotlin, and Python bindings.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` Rust CRDT (`6,371` stars, zero `AGPL-3.0` taint) with `Fugue` text and `Peritext` marks. | Higher memory overhead than `ropey` single-user buffers — unsuitable for large solo source files. |
| `LoroTree` + fractional indexing (`moveBefore`/`moveAfter`) fits Kanban lanes and outlines naturally. | Zero built-in transport, encryption, or authentication — requires pairing with `iroh`, `MLS`, and `Cedar`. |
| Shallow snapshots, `O(log N)` hot paths, strict `v1` binary format, and smart `UndoManager`. | `MovableList` costs `~50%` more RAM and `~80%` slower encode/decode than basic `List`. |
| RFC 9535 JSONPath, `loro-mirror`, UniFFI (Swift/Kotlin/Python), and `~320 kB` WASM payload. | Dropping legacy `v0.x` decoders requires explicit `schema_version` headers on persisted archives. |

| Opportunities | Threats |
| :--- | :--- |
| Wrap `loro` behind Sharbh's `CrdtDoc` trait (`srx-collab`) for boards, plans, and review threads. | Unbounded or crafted binary `v1` delta imports could trigger OOM allocations without frame caps. |
| Layer `iroh` (`v1.7.0` PQ QUIC) + `MLS` + `Cedar` peer authorization cleanly over `v1` deltas. | `~320 kB` WASM payload eats into `wasm32` web shell budgets (`<= 2.0 MiB`) unless lazy-loaded. |
| Keep local source-code editing on fast `ropey` + `BufferRev` CAS while CRDTs govern metadata. | High-frequency JS/WASM bridge calls degrade web UI frame times without update batching. |
| Use shallow snapshot compaction checkpoints inside `.srx/collab/` for fast daemon restarts. | Ecosystem alternatives (`automerge`, `yrs`) compete on tooling maturity and cross-language adopters. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Wrap `loro` (`MIT`) as Sharbh's `Foundation` `CrdtDoc` inside `srx-collab` (`ADR-0005`, `FF-040`) for multiplayer boards and plans.
* **WO (Weaknesses + Opportunities):** Pair `loro` with `iroh` + `MLS` + `Cedar`, lazy-load WASM builds, and keep single-user code buffers on `ropey`.
* **ST (Strengths + Threats):** Keep zero `AGPL-3.0` (`zed/crates/collab`) taint while enforcing strict byte-size and allocation caps on `v1` delta imports.
* **WT (Weaknesses + Threats):** Use `MovableList` only for user-reordered lists and require explicit `schema_version` migration headers on all `.srx/collab/` files.

## Competitive Positioning and TCO

| Dimension | Loro (`loro.js@0.4.5` / `1.x`) | Direct Rivals (`automerge` / `yrs` / `zed collab`) | Sharbh (`srx-collab` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source crate; \$0 license with zero server-license lock-in. | `automerge`/`yrs`: `MIT`. `zed/crates/collab`: `AGPL-3.0`. | `MIT` core wrapping `loro` over zero-SaaS `iroh` + `srx-relay`. |
| **Idle Footprint** | `~320 kB` WASM; `MovableList` `+50%` RAM. Sync latency `Unmeasured` until Checkpoint `0E`. | Comparable CRDT engines with varying encode costs. | Lazy-loaded WASM + periodic shallow snapshots inside `.srx/collab/`. |
| **Offline / Air-Gap** | 100% offline-first local `OpLog` and `DocState` merges. | All CRDTs support offline-first editing. | Full air-gapped LAN + `iroh` P2P merge with `MLS` encryption. |
| **Extensibility** | `Fugue`, `Peritext`, `LoroTree`, `MovableList`, JSONPath, UniFFI, WASM. | Similar text/map/list primitives; fewer movable-tree APIs. | `CrdtDoc` trait isolating `loro` behind `srx-collab` (`ADR-0005`). |
| **Governance / License** | `MIT` (`loro-dev/loro`, `6,371` stars). | `automerge`/`yrs`: `MIT`. `zed collab`: `AGPL-3.0`. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Local-First App Architect** | Sync Kanban boards, plans, and comment threads offline without `AGPL-3.0` server taint. | Must supply transport, E2EE, auth, and `v0`->`v1` migration headers separately. | Low: `OpLog` exports JSON/binary cleanly behind trait walls. | Turnkey `srx-collab` pairing `loro` + `iroh` + `MLS` + `Cedar`. |
| **Collaborative ADE Developer** | Co-edit review comments and nested outlines across Desktop, Web, and Mobile. | `~320 kB` WASM size and bridge batching need care inside lean web clients. | Low: UniFFI bindings and JSONPath share one schema across OSes. | Lazy WASM loading + batched delta sync + `ropey` source buffers. |
| **Performance Systems Engineer** | Keep cold-load RAM bounded on long-lived collaborative documents. | Ancient causal history bloats startup unless truncated; `MovableList` adds cost. | Low: `shallow snapshot` export keeps persisted files compact. | Scheduled `.srx/collab/` compaction + `List` default where moves are unneeded. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Loro | Current Mitigation (`1.x`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue peer injects forged CRDT ops pretending to be another collaborator. | Library omits authentication; trusts caller-supplied ops. | Authenticate every peer via `iroh` Ed25519 `NodeId` and `MLS` group membership. |
| **Tampering** | Crafted `v1` binary delta corrupts `DocState` or breaks causal frontiers. | Strict `v1` decoder validates structure; `O(log N)` checks. | Authenticate encrypted envelopes (`MLS`) and validate frame bounds before import. |
| **Repudiation** | Collaborator deletes or moves Kanban cards with disputed history. | Immutable `OpLog` causal DAG tracks logical op origins. | Bind `OpLog` frontiers to signed `NodeId` entries in `srx-audit` WAL. |
| **Information Disclosure** | Unencrypted CRDT deltas expose private plans/comments in transit or relays. | Pure data library; zero built-in encryption layer. | Encrypt all sync traffic end-to-end with `MLS` inside `iroh` PQ TLS 1.3. |
| **Denial of Service** | Malicious compressed `v1` delta triggers OOM bomb on import. | `O(log N)` / `O(N log N)` hot paths avoid `O(N^2)` CPU stalls. | Enforce strict byte-size, node-count, and decompression caps in `CrdtDoc`. |
| **Elevation of Privilege** | Read-only Mobile/TV viewer pushes mutating ops onto shared plan board. | No built-in role-based access check inside CRDT engine. | Enforce `Cedar` peer roles (`Viewer` vs. `Editor` vs. `Approver`) before merge. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Crafted `v1` blob triggers OOM on import** | High | Low | `srx-collab` crashes or stalls syncing peers. | Pre-import frame-size and allocation ceiling check. | Reject oversized delta fail-closed and disconnect offending peer. |
| **Unbounded `OpLog` slows cold start** | Medium | High | Long daemon restart and high RAM on aged boards. | Snapshot size and replay-time telemetry threshold. | Run periodic shallow-snapshot compaction in `.srx/collab/`. |
| **`v0` archive fails strict `v1` decoder** | Medium | Medium | Old saved boards refuse to open after upgrade. | `schema_version` header check error on load. | Detect legacy version explicitly and run offline migration or warn clearly. |
| **WASM payload blows web bundle budget** | Low | High | Slow initial load on `srx-web` (`<= 2.0 MiB` cap). | CI bundle-size assertion on `wasm32` build. | Lazy-load `loro-crdt` only when collaborative views open. |
| **`MovableList` chosen for large static list** | Low | Medium | `~50%` extra RAM and `~80%` slower encode/decode. | Memory profiling on board serialization paths. | Reserve `MovableList` strictly for user-reordered task lists. |
| **CRDT used for large solo code buffer** | Medium | Low | Sluggish editing and high RAM vs. plain text edits. | Editor architecture review and buffer RSS alert. | Keep solo source editing strictly on `ropey` + `BufferRev` CAS. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local-first app architects and collaborative ADE teams building offline-capable Kanban boards, nested outlines, and multiplayer review comments without `AGPL-3.0` server taint. |
| **Positioning & Messaging** | Loro (`loro.dev`, `1.x` / `loro.js@0.4.5`) positions a fast `MIT` Rust CRDT core combining `Fugue` text, `Peritext` marks, `LoroTree` fractional indexing, and `O(log N)` hot paths. |
| **Distribution & Acquisition Channels** | Acquires developers through `loro-dev/loro` (`6,372` stars), `crates.io`, `npm` (`loro-crdt` `~320 kB` WASM), `loro-mirror`, and UniFFI Swift, Kotlin, and Python packages. |
| **Pricing, Packaging & Monetization** | Core Rust, WASM, and UniFFI libraries ship at `$0` under `MIT` (matching `automerge` and `yrs`); commercial cloud relay or enterprise support revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Team embeds `OpLog` and `DocState`, queries state via RFC 9535 JSONPath or `loro-mirror`, and truncates cold-start history via shallow snapshots. |
| **Ecosystem, Partnerships & Moats** | Clean `MIT` licensing against `AGPL-3.0` `zed/crates/collab`, rich container breadth (`LoroTree`, `MovableList`, `UndoManager`), and cross-OS UniFFI/WASM support form a durable moat. |
| **Retention, Expansion & Risks** | Teams risk OOM on unbounded `v1` imports, `~50%` RAM cost on `MovableList`, `v0.x` format breakage, and missing built-in transport/E2EE/auth (`Undisclosed` retention). |

### Sharbh Counter-GTM Playbook

* Wrap `MIT`-licensed `loro` with clear attribution behind Sharbh's `CrdtDoc` trait inside `srx-collab` (`ADR-0005`, `FF-040`) for boards, plans, and review threads, avoiding `AGPL-3.0` taint.
* Retain `MIT` `automerge` and `yrs` as trait fallbacks, and enforce `schema_version` headers plus `v1` byte-size caps. Compact `.srx/collab/` shallow snapshots, and lazy-load WASM inside `srx-web`.
* State the architectural boundary plainly: `loro` governs collaborative metadata math while Sharbh supplies `iroh` (`v1.7.0` PQ QUIC) + `MLS` + `Cedar` transport. Solo code buffers stay on `ropey` + `BufferRev` CAS.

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
