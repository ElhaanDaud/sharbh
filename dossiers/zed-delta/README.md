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
| **CLI** | Partial | Companion bridge `delta-claude` (`AGPL-3.0`) routes `Claude Code` into `DeltaDB` and `ACP`. |
| **TUI** | None | Targets a thread-first graphical desktop shell rather than a terminal UI. |
| **Desktop GUI** | Full | Standalone Rust/`GPUI` multiplayer app for threads, virtual worktrees, and browser tabs. |
| **IDE** | Full | Agent-first IDE and forge; standard Git teammates remain interoperable without Delta. |
| **Web** | Partial | Shareable links enable multiplayer threads; standalone web parity remains `Undisclosed`. |
| **Mobile** | None | No native mobile client verified as of December 2026. |
| **Tablet** | None | No native tablet client verified as of December 2026. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`delta-claude` bridge (`AGPL-3.0`):** Routes `Claude Code` tool calls, edits, and chats into `DeltaDB` via `ACP` hooks.
* **`GPUI` WebAssembly path:** Embedded browser tabs drove WebAssembly compilation work inside standalone `gpui`.
* **Binary opacity:** Storage-engine layout and wire protocol of closed `delta.dev` remain `Undisclosed` as of December 2026.
* **Model routing:** Supports BYOK, subscription passthrough, and hosted Zed model routing.

---

## Core Concepts & Technical Mechanisms

* **Thread-first multiplayer workspace:** Replaces static file trees with live `CRDT`-backed conversation threads shared by humans and agents.
* **Virtual worktrees:** Isolates each agent session inside a lightweight repo `clone` to stop workspace collisions.
* **`DeltaDB` provenance store:** Logs micro-operations between `Git` commits to link modified spans to prompts (`Agent Blame`).
* **Continuous engineering model:** Preserves live causal history instead of manual context-handoff notes or static summaries.
* **`Git` interoperability layer:** Keeps standard `Git` repos readable outside `Delta` while storing richer provenance separately.
* **`ACP` companion bridge (`delta-claude`):** Connects external `Claude Code` sessions under `AGPL-3.0` copyleft terms.
* **Embedded `WASM` browser tabs:** Extends standalone `gpui` desktop chrome with WebAssembly-backed browser views.
* **Hosted multiplayer sharing:** Publishes shareable links tied to `Zed Industries` cloud `Terms of Service`.
* **Closed `DeltaDB` risk:** Remains `Proprietary` as of December `2026` despite public statements about future open-sourcing.
* **Conversation-first bias:** Favors chat threads over deterministic `debugging`, `diff` triage, or headless `CI` workflows.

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

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **August `2026` launch (`delta.dev`)** | Shipped proprietary Rust/`GPUI` multiplayer desktop app with `DeltaDB`. | Introduced `Agent Blame` edit-to-prompt provenance. |
| **`delta-claude` companion (`AGPL-3.0`)** | Routed `Claude Code` sessions into `DeltaDB` over `ACP`. | Created copyleft exclusion boundary for `MIT` projects. |
| **December `2026` status** | No OSI-licensed `DeltaDB` release verified as of December 2026. | Kept provenance format closed and vendor-coupled. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Mode | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| BYOK / subscription / hosted | Model routing | Selects API keys, subscriptions, or Zed-hosted routing. |
| `delta-claude` `ACP` hook | External CLI | Connects `Claude Code` tool events into `DeltaDB`. |
| Shareable thread links | Cloud collab | Exposes multiplayer rooms under Zed Early Access terms. |
| **Internal `DeltaDB` schema** | Closed binary | Storage layout and wire framing remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Open thread-first workspace:** Team launches a multiplayer `CRDT` thread backed by a virtual worktree.
2. **Connect agents via `ACP`:** Developer attaches `Claude Code` (`delta-claude`) or hosted models to the room.
3. **Log sub-commit provenance:** `DeltaDB` captures micro-operations and prompt links between standard Git commits.
4. **Review `Agent Blame`:** Reviewers trace every edited code span back to its originating prompt and thread.
5. **Interoperate via standard Git:** Teammates outside Delta read ordinary Git commits from the same repository.

---

## Empirical Metrics and Benchmarks

* **Adoption & sync latency:** Active user counts, `DeltaDB` write amplification, and CRDT sync latency remain `Undisclosed`.
* **Storage overhead vs. `srx-audit.db`:** Disk footprint per 10,000 agent ops vs. `ChangeId`-keyed SQLite WAL remains `Unmeasured`.
* **Rebase survival:** Automated `Agent Blame` retention across complex Git rebases remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed binary opacity:** No public CVE list exists for `delta.dev` as of December 2026; audit visibility is restricted.
* **`AGPL-3.0` copyleft hazard:** `zed-industries/delta-claude` carries network copyleft and cannot enter `MIT` Sharbh core.
* **Closed `DeltaDB` status:** No OSI-licensed release existed by December 2026 despite open-sourcing plans.
* **Shared-log secret exposure:** Replicating unredacted prompts and transcripts across CRDT rooms risks secret/PII leakage.
* **Cloud service tie-in:** Hosted rooms bind teams to Zed Terms of Service and Early Access terms.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Fast Rust/`GPUI` UX; `Agent Blame` edit-to-prompt provenance; live multiplayer human+agent threads; Git interoperability. |
| **Weaknesses** | Proprietary closed binary and `DeltaDB`; `AGPL-3.0` `delta-claude` bridge; unredacted shared-log risk; no blind `srx-oracle` or `Refinery`. |
| **Opportunities** | Edit-to-prompt provenance keyed on rebase-stable `ChangeId` fills a huge review gap for agentic teams. |
| **Threats** | Pure-Rust `MIT` Sharbh (`srx-vcs` + `srx-audit.db` + `srx-collab`) delivers open `ChangeId` provenance, `iroh`/MLS airlock, and zero copyleft. |

### Strategic Takeaways

* Key edit-to-prompt provenance on immutable `ChangeId` + `(oid_algo, oid_bytes)` so `Git 3.0` (`SHA-256`) and `jj` rebases never orphan attribution.
* Separate rewindable checkpoints from immutable `srx-audit.db` logs and disable raw prompt telemetry by default.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Zed Delta + `DeltaDB`** | Proprietary (`delta-claude` `AGPL-3.0`) | Rust/`GPUI` + `WASM` (`Unmeasured` RSS); cloud-linked collab | Early Access / Zed ToS lock-in; closed provenance DB |
| **Standard `Git` + external chat** | OSS Git + mixed chat | Low disk overhead; zero sub-commit provenance | Manual handoff notes & lost prompt context |
| **Sharbh (`srx-vcs` + `srx-audit.db`)** | Pure-Rust **`MIT`** open ADE | `ChangeId` SQLite WAL + `iroh`/MLS; full `Airgap-Local` | Zero license cost; open rebase-stable provenance |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Code reviewer** | Trace why an agent changed a span back to its originating prompt. | Low switching cost: adopt open `ChangeId` provenance inside `srx-vcs`. |
| **Multiplayer engineering team** | Co-edit threads with agents without leaking secrets into shared logs. | Strong pull off proprietary Delta rooms to `iroh`/MLS airlocked `srx-collab`. |
| **Open-source / compliance lead** | Keep provenance logs free of closed binaries and `AGPL-3.0` hooks. | Hard blocker in Delta/`delta-claude`; satisfied by `MIT` Sharbh core. |

---

## STRIDE Threat Model

| Threat | Mechanism in Delta / DeltaDB | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Hosted thread links rely on cloud account authentication. | Authenticate `srx-collab` rooms via `iroh` + MLS keypairs. |
| **Tampering** | Naively keyed OID provenance breaks across rebases/amends. | Anchor attribution to immutable `ChangeId` + patch/AST hashes. |
| **Repudiation** | Rewindable history risks hiding prior agent actions. | Keep `srx-audit.db`, circuit breakers, and oracle probes non-rewindable. |
| **Information Disclosure** | Unredacted prompts/transcripts replicate across CRDT logs. | Disable raw prompt telemetry by default; encrypt optional stores. |
| **Denial of Service** | Unbounded CRDT micro-op logs bloat storage/sync traffic. | Compact bounded WAL stores inside `srx-audit.db`. |
| **Elevation of Privilege** | Collaborators inside shared rooms influence sandboxed agents. | Airlock `srx-collab` via `Srx::Peer` `Cedar` attenuation. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Rebase orphans `Agent Blame` links** | Medium | High | Attribution miss | Key provenance on `ChangeId` + `(oid_algo, oid_bytes)`. |
| **Secret leaks inside replicated CRDT log** | Critical | Medium | Redaction scanner | Scrub secrets at ingestion; exclude raw prompts by default. |
| **`AGPL-3.0` `delta-claude` taints core** | Critical | Low | `cargo-deny` / audit | Implement clean-room `MIT` `ACP v2` hooks directly. |
| **Rollback erases security audit trail** | High | Medium | Immutable log check | Keep `srx-audit.db` outside `HolisticCheckpoint` rewind scope. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Collaborative engineering teams and `Claude Code` users seeking multiplayer human-plus-agent threads with sub-commit `Agent Blame` provenance. |
| **Positioning & Messaging** | Frames `Zed Delta & DeltaDB` (`delta.dev`, launched August 2026) as a continuous multiplayer forge where live `CRDT` threads replace manual handoff notes. |
| **Distribution & Acquisition Channels** | Direct desktop downloads via `delta.dev` and `zed.dev`, shareable multiplayer thread links, and the `zed-industries/delta-claude` `ACP` companion bridge. |
| **Pricing, Packaging & Monetization** | Proprietary closed desktop/CLI (`DeltaDB` closed with zero OSI release as of December 2026), `AGPL-3.0` `delta-claude`, BYOK, subscriptions, and hosted Zed routing (`Pricing Undisclosed`). |
| **Sales Motion & Adoption Loop** | Teams open a `GPUI` virtual worktree thread, attach `Claude Code` via `delta-claude`, inspect `Agent Blame` spans, and collaborate through hosted Early Access links while teammates keep `Git`. |
| **Ecosystem, Partnerships & Moats** | Combines Rust/`GPUI` responsiveness, `WASM` browser tabs, `CRDT` multiplayer rooms, `ACP` hooks, and standard `Git` backward compatibility. |
| **Retention, Expansion & Risks** | Sub-commit `Agent Blame` builds team habit, while closed `DeltaDB` binaries, `AGPL-3.0` `delta-claude` copyleft, unredacted CRDT secret risk, and Zed ToS lock-in block compliance buyers. |

### Sharbh Counter-GTM Playbook

* **Open-provenance displacement wedge:** Target compliance-sensitive teams blocked by closed `DeltaDB` storage, `AGPL-3.0` `delta-claude` licensing, unredacted `CRDT` prompt logs, and Zed cloud Early Access lock-in.
* **Concrete `MIT` migration motion:** Deliver rebase-stable `ChangeId` plus `(oid_algo, oid_bytes)` provenance in `srx-vcs` (`FF-VCS-002`, `Git 3.0`, `jj`) and immutable `srx-audit.db` logs (`ADR-0004`, `ADR-0007`). Add `srx-oracle`, `Refinery`, and `iroh`/MLS airlocked `srx-collab` (`ADR-0002`, `ADR-0005`, `ADR-0008`).
* **Crisp counter-messaging:** Edit-to-prompt provenance belongs in an open, `MIT`, `ChangeId`-keyed local SQLite WAL and encrypted P2P airlock. Never trap team attribution inside a proprietary binary or `AGPL-3.0` bridge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Elevates review from raw unattributed diffs to edit-to-prompt provenance (`Agent Blame`) inside live threads.
* Captures sub-commit edit history between Git snapshots while keeping standard Git repos readable.
* Shows multiplayer humans and `ACP` agents can co-edit over isolated virtual worktrees.

### How Sharbh Outperforms or Uses It

* **Clean-room `ChangeId` provenance (`srx-vcs` + `srx-audit.db`):** Keys edit-to-prompt provenance on immutable `ChangeId` plus patch/AST hashes and `(oid_algo, oid_bytes)` so `Git 3.0` (`SHA-256` + `reftable`) and `jj` rebases never orphan attribution (`ADR-0001`, `ADR-0003`, `FF-VCS-002`).
* **Rewindable vs. immutable split:** Disables raw prompt telemetry by default, encrypts optional stores, and blocks `HolisticCheckpoint` from rewinding `srx-audit.db`, circuit breakers, or `srx-oracle` probes (`ADR-0004`, `ADR-0007`).
* **Local-first multiplayer airlock (`srx-collab`):** Runs collaborative rooms over `iroh` + MLS with `Srx::Peer` `Cedar` attenuation airlocked away from `srx-sandbox` (`ADR-0002`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on proprietary binaries, closed cloud backends, or unverified open-sourcing promises for provenance storage.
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
