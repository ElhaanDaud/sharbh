# Zed Delta & DeltaDB

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Zed](https://zed.dev)
* **Access & License:** **Proprietary** desktop/CLI (launched August 2026); `zed-industries/delta-claude` **AGPL-3.0**; DeltaDB closed *(no OSI release verified as of Dec 2026)*
* **Language / Stack:** Rust/GPUI (+ WASM for browser tabs), operation-level edit-to-prompt provenance log *(internal binary decomposition unverified)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Zed Delta & DeltaDB** (`delta.dev`)

---

## Core Concepts & Technical Mechanisms

Zed Delta (`delta.dev`, launched August 2026) shifts the IDE layout from a file-first buffer tree to a thread-first multiplayer workspace where humans and coding agents share live editing state.

* **Thread-First CRDT Worktrees:** Multiple humans and ACP/coding agents connect to a shared live worktree inside a GPUI desktop shell. Delta's need for embedded browser tabs drove the WebAssembly compilation expansion in standalone `gpui`.
* **DeltaDB Provenance Log:** DeltaDB records operation-level micro-edits between Git commits and binds modified code spans back to the generating AI prompt and conversation thread. This gives reviewers edit-to-prompt provenance at sub-commit granularity while keeping standard Git repositories readable alongside it.
* **Flexible Model Routing:** Supports bring-your-own-key (BYOK), subscription passthrough, and hosted Zed model routing.

Exact internal storage engine layout and runtime decomposition of the closed-source `delta.dev` binary are not publicly documented and could not be verified as of December 2026.

---

## Architectural Trade-offs & Limitations

* **Closed-source core and cloud tie-in:** Both the desktop binary and hosted Delta infrastructure are proprietary under Zed Industries Terms of Service and the Delta Early Access Agreement, conflicting with a local-first, fully open-source ADE.
* **AGPL companion boundary:** Companion integration repositories such as `zed-industries/delta-claude` use `AGPL-3.0` network copyleft.
* **Unverified DeltaDB openness:** Although Zed Industries stated plans to open-source DeltaDB over time, no OSI-licensed release existed by December 2026.
* **Git OID fragility if keyed naively:** Operation logs tied solely to Git commit SHA-1/SHA-256 OIDs break across rebases and amends unless anchored to an immutable logical change identifier.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Frames review around agent conversation threads and edit-to-prompt provenance rather than unattributed raw diffs.
* Captures micro-edit history between Git commits so reviewers can inspect why a span changed without scraping chat transcripts.
* Demonstrates that multiplayer humans and coding agents can operate over shared worktrees alongside standard Git repositories.

### How Sharbh Outperforms or Uses It
* **Clean-room `ChangeId` provenance store:** Sharbh implements edit-to-prompt provenance natively inside `srx-vcs` and `srx-audit.db` (single-writer SQLite) keyed on immutable `ChangeId` plus patch/AST hashes, paired with tagged `(oid_algo: u8, oid_bytes: BLOB)` OIDs so Git 3.0 (`SHA-256` + `reftable`) and `jj` rebases never orphan provenance links.
* **Append-only separation from rewindable state:** Raw prompts remain OFF by default in telemetry; encrypted raw thread stores stay separated from immutable attestations. Sharbh's two-phase `HolisticCheckpoint` manifest binds worktree tree OIDs, session log offsets, and DB branch refs without ever rewinding `srx-audit.db`, circuit-breaker counters, or `srx-oracle` probe records.
* **Local-first multiplayer airlock:** Collaborative rooms run in `srx-collab` using `iroh` + MLS with authenticated keypairs and `Srx::Peer` `Cedar` attenuation—airlocked away from `srx-sandbox` so remote peers never gain shell or daemon escalation.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary desktop binaries, closed cloud infrastructure, or unverified future open-sourcing promises for core provenance storage.
* `AGPL-3.0` companion plugins (`delta-claude`) inside or linked to the `MIT OR Apache-2.0` workspace.
* Storing unredacted prompts, secrets, or PII inside shared CRDT logs where peer access or distillation pipelines could leak them.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
