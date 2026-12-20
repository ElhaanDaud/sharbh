# Zed Delta & DeltaDB

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Zed](https://zed.dev) / [Delta](https://delta.dev)
* **Access & License:** **Proprietary** desktop and CLI (launched August 2026); `zed-industries/delta-claude` **AGPL-3.0**; DeltaDB closed *(no OSI release verified as of December 2026)*
* **Language / Stack:** Rust / GPUI (with WebAssembly for browser tabs), CRDT multiplayer threads, virtual worktrees, and operation-level edit-to-prompt provenance log
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Zed Delta & DeltaDB** (`delta.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `delta.dev` (launched August 2026) | license `Proprietary` (`delta-claude` `AGPL-3.0`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Companion bridges (`delta-claude`) connect terminal agents such as Claude Code into DeltaDB and ACP flows. |
| **TUI** | None | Delta targets a thread-first graphical desktop shell rather than a terminal UI. |
| **Desktop GUI** | Full | Standalone Rust/GPUI multiplayer application for agentic coding threads, virtual worktrees, and embedded browser tabs. |
| **IDE** | Full | Acts as an agent-first IDE and forge; standard Git teammates stay interoperable without switching to Delta. |
| **Web** | Partial | Uses shareable links for multiplayer thread access; exact standalone web parity remains `Undisclosed`. |
| **Mobile** | None | No native mobile client verified as of December 2026. |
| **Tablet** | None | No native tablet client verified as of December 2026. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`delta-claude` bridge (`AGPL-3.0`):** Routes Claude Code tool calls, edits, and conversations into DeltaDB over Agent Client Protocol (ACP) hooks.
* **GPUI WebAssembly path:** Embedded browser tab support inside Delta drove WebAssembly compilation work in standalone `gpui`.
* **Internal binary opacity:** Exact storage-engine layout and wire decomposition of the closed-source `delta.dev` binary remain `Undisclosed` as of December 2026.
* **Model routing options:** Supports bring-your-own-key (BYOK), subscription passthrough, and hosted Zed model routing.

---

## Core Concepts and Technical Mechanisms

* **Thread-first multiplayer workspace:** Replaces a static file-tree layout with live CRDT-backed conversation threads shared by humans and coding agents.
* **Virtual worktrees:** Isolates each agent session inside a lightweight repository clone so concurrent threads avoid workspace collisions.
* **DeltaDB provenance store:** Captures micro-operations, edits, and messages between Git commits to link every modified code span back to the exact prompt and reasoning step ("Agent Blame").
* **Continuous engineering model:** Preserves live causal history instead of relying on manual context-handoff notes or static prompt summaries.
* **Git interoperability layer:** Keeps standard Git repositories readable for teammates outside Delta while storing richer provenance underneath.

```mermaid
flowchart LR
    Human["Human Reviewers (GPUI)"] --> Thread["CRDT Multiplayer Thread"]
    Claude["Claude Code (delta-claude)"] --> Thread
    Thread --> Tree["Virtual Worktree"]
    Tree --> DeltaDB["DeltaDB Operation Log"]
    DeltaDB --> Blame["Agent Blame (Edit-to-Prompt)"]
    DeltaDB --> Git["Standard Git Repository"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and latency:** Exact active user counts, DeltaDB write amplification, and CRDT sync latency remain `Undisclosed`.
* **Storage overhead vs. `srx-audit.db`:** Disk footprint per 10,000 agent operations compared to Sharbh `ChangeId`-keyed SQLite WAL logs remains `Unmeasured`.
* **Provenance survival across rebase:** Automated measurements of Agent Blame retention after complex Git rebases remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified:** No public CVE list exists for the closed-source Delta binary as of December 2026; audit visibility stays restricted.
* **`AGPL-3.0` copyleft hazard:** Companion repository `zed-industries/delta-claude` carries `AGPL-3.0` network copyleft and cannot link into or copy into Sharbh's `MIT` core.
* **Closed-source DeltaDB risk:** Despite public plans to open-source DeltaDB later, no OSI-licensed release existed by December 2026.
* **Shared-log data exposure:** Storing full unredacted prompts and tool transcripts inside replicated multiplayer CRDT logs creates secret-leakage and PII risk unless redacted at ingestion.
* **Cloud service tie-in:** Hosted Delta collaboration services bind teams to Zed Industries Terms of Service and the Delta Early Access Agreement.

---

## Architectural Trade-offs and Limitations

* **Proprietary desktop shell:** Closed binary distribution conflicts with a fully auditable, local-first open-source ADE.
* **OID fragility risk:** Provenance keyed naively to Git SHA-1 or SHA-256 commit OIDs breaks after rebases and amends unless anchored to an immutable change identifier.
* **Conversation-first bias:** Optimizing heavily for chat threads reduces ergonomics for manual deterministic debugging, low-level diff inspection, and headless CI runs.
* **No unified blind holdout verifier:** Lacks an independent `srx-oracle` verification lane, `Cedar` policy engine, or sequential Refinery merge queue.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Elevates code review from raw unattributed diffs to edit-to-prompt provenance ("Agent Blame") inside live threads.
* Captures sub-commit edit history between Git snapshots while keeping standard Git repositories readable.
* Proves multiplayer humans and ACP agents can co-edit over isolated virtual worktrees.

### How Sharbh Outperforms or Uses It

* **Clean-room `ChangeId` provenance (`srx-vcs` + `srx-audit.db`):** Stores edit-to-prompt provenance keyed on immutable `ChangeId` plus patch and AST hashes with tagged `(oid_algo, oid_bytes)` entries so Git 3.0 (`SHA-256` + `reftable`) and `jj` rebases never orphan attribution (`ADR-0001`, `ADR-0003`, `FF-VCS-002`).
* **Strict separation of rewindable and immutable logs:** Keeps raw prompts disabled by default in telemetry, encrypts optional raw thread stores separately, and prevents `HolisticCheckpoint` rollbacks from rewinding `srx-audit.db`, circuit breakers, or `srx-oracle` probes (`ADR-0004`, `ADR-0007`).
* **Local-first multiplayer airlock (`srx-collab`):** Runs collaborative rooms over `iroh` and MLS with authenticated keypairs and `Srx::Peer` `Cedar` attenuation, airlocked away from `srx-sandbox` (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on proprietary binaries, closed cloud backends, or unverified future open-sourcing promises for provenance storage.
* Never include or link `AGPL-3.0` companions (`delta-claude`) inside Sharbh's `MIT` workspace.
* Never replicate unredacted prompts, tokens, or secrets across shared CRDT logs.

---

## Primary Sources

* [Zed Official Site](https://zed.dev)
* [Delta Official Site](https://delta.dev)
* [zed-industries/delta-claude Repository](https://github.com/zed-industries/delta-claude)
* [Zed Blog: Delta Launch Overview](https://zed.dev/blog)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
