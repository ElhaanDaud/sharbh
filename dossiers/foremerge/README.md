# Foremerge

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** [naw103/foremerge](https://github.com/naw103/foremerge)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** single binary (`tokio`, `clap`, bundled `rusqlite`), **SQLite** in `.git/common-dir`, **`MCP`** over `stdio`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`foremerge`** (`naw103/foremerge`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `naw103/foremerge` | SPDX `Apache-2.0` | release `v1.0.0` | stars `412` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `foremerge setup all`, intent query, lease inspection, and verification gate commands. |
| **TUI** | None | No live terminal dashboard of active intent claims exists. |
| **Desktop GUI** | None | No native desktop conflict graph ships upstream. |
| **IDE** | Partial | Connects to `Cursor`, `Claude Code`, and `Codex` through `MCP` `stdio` tools. |
| **Web** | None | No standalone browser interface exists. |
| **Mobile** | None | No iOS or Android client exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **One-command setup:** `foremerge setup all` configures the `stdio` `MCP` server across supported coding agent CLIs.
* **Shared Git metadata store:** Stores state in SQLite inside `.git/common-dir` so parallel worktrees share claims without a network daemon.
* **Advisory expiring leases:** Leases expire automatically with zero hard locks so crashed workers never stall sibling agents.
* **Fingerprint verification gate:** Runs trusted checks such as `cargo test` bound to the exact candidate code fingerprint before acceptance.

---

## Core Concepts & Technical Mechanisms

Foremerge (`naw103/foremerge`) is an `Apache-2.0` single-binary Rust coordination protocol (`411` stars) sitting above Git worktrees. It detects logical intent collisions (such as `replace` vs `extend` on the same symbol across separate files) before code writes or merges occur.

* **Pre-write intent collision protocol:** Flags logical contradictions like `symbol:PaymentService=replace` versus `symbol:PaymentService=extend` before edits begin.
* **Shared `.git/common-dir` SQLite ledger:** Coordinates parallel local worktrees through one bundled `rusqlite` file with zero external daemon.
* **Deterministic model-free rules:** Classifies conflicts such as `destructive_vs_additive` instantaneously with zero LLM calls and reproducible explanations.
* **Non-blocking advisory leases:** Claims auto-expire so crashed workers never deadlock active sibling agents.
* **`stdio` `MCP` server (`~17–18` tools):** Exposes intent registration, overlap checks, lease queries, and completion hooks to `Cursor`, `Claude Code`, and `Codex`.
* **Fingerprint-bound verification gate:** Executes trusted tests (`cargo test`) against the exact candidate patch fingerprint prior to acceptance.
* **Single-host SQLite boundary:** `.git/common-dir` coordinates one machine only and cannot sync across distributed peers or remote workers.
* **Honor-system declarations:** Relies on agents declaring symbol intents accurately; omitted or misnamed declarations slip past checks.
* **No AST ground-truth check:** Compares declared scope strings rather than actual `tree-sitter` or `SCIP` symbol mutations during edits.
* **Burst contention and zero visuals:** Single-writer SQLite transactions contend under heavy fleets, with no visual conflict graph UI.

```mermaid
flowchart LR
    A1["Agent 1 (Worktree A)"] -->|symbol:PaymentService=replace| MCP["Foremerge MCP (stdio / ~17-18 tools)"]
    A2["Agent 2 (Worktree B)"] -->|symbol:PaymentService=extend| MCP
    MCP --> DB["SQLite (.git/common-dir)"]
    DB --> Rule["Deterministic Rule (destructive_vs_additive)"]
    Rule -->|advisory warning| A2
    Sharbh["Sharbh srx-orchestrator (In-Memory DAG + SCIP AST Check + iroh CRDT)"] -.supersedes.-> DB
```

---

## Release Notes and Feature Evolution

* **`v1.0.0` (verified `2026-12-20`, `411` stars):** Stable `Apache-2.0` Rust release pushed `2026-12-14` with `foremerge setup all`, deterministic collision rules, and fingerprint gates.
* **Lean dependency set:** Built on `tokio`, `clap`, and bundled `rusqlite` in one static binary.
* **Ecosystem fit:** Designed specifically to complement worktree-based parallel coding agents.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `foremerge setup all` | CLI | Registers `MCP` server across CLIs | Built into `srxd` with zero setup |
| `.git/common-dir` SQLite | Storage | Shared single-host intent ledger | In-memory `srxd` DAG + `loro` CRDT |
| Intent claim syntax | Protocol | `symbol:<name>=replace/extend` | Declared + AST-verified `SCIP` leases |
| Advisory TTL lease | Concurrency | Auto-expires on worker crash | Broker TTL lease inside `srxd` |
| `~17–18` `MCP` tools | Interface | Register, check, release, verify | Typed `srx-proto` + lazy `MCP` tools |
| Fingerprint gate | Verification | Runs `cargo test` on candidate hash | Blind `srx-oracle` inside `srx-sandbox` |

---

## Developer Workflow Analysis

1. **Setup:** Developer installs the single Rust binary and runs `foremerge setup all` to attach `MCP` tools to `Cursor`, `Claude Code`, or `Codex`.
2. **Pre-write claim:** Each parallel agent registers its planned symbol operation before modifying files inside its worktree.
3. **Deterministic check:** Foremerge flags `destructive_vs_additive` overlaps immediately; accepted patches pass a fingerprint-bound test gate.
4. **Sharbh upgrade:** `srx-orchestrator` tracks claims in memory without SQLite contention, `srx-index` (`SCIP`/`tree-sitter`) verifies real edited symbols against declarations, `iroh`/`loro` sync claims across remote machines, and `srx-ui` graphs overlaps across all six surfaces (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `411` GitHub stars on `naw103/foremerge`, release `v1.0.0`, pushed `2026-12-14`, SPDX `Apache-2.0`.
* **Tool surface:** Roughly `17–18` `MCP` tools over `stdio`.
* **False-negative drift rate:** Real-world rate of undeclared symbol mutations bypassing checks remains `Unmeasured`.
* **SQLite contention ceiling:** Max concurrent worktrees before busy-timeout delays remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Deterministic explainability:** Model-free collision rules avoid opaque LLM-on-LLM arbitration failures and token waste.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `naw103/foremerge` `v1.0.0` as of `2026-12-20`.
* **Honor-system bypass (pain point):** Agents that skip registration or misdeclare symbols evade collision checks completely.
* **Single-machine limit (pain point):** `.git/common-dir` storage cannot coordinate distributed peers or remote CI workers.
* **Missing visual graph (pain point):** Operators diagnose overlapping claims only from text payloads instead of live UI graphs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` Rust `v1.0.0` binary (`411` stars); catches semantic `replace`-vs-`extend` collisions pre-write; model-free deterministic rules; expiring advisory leases; fingerprint-bound verification gates. |
| **Weaknesses** | Single-host SQLite limits and write contention; honor-system declarations with zero `SCIP`/`tree-sitter` verification; no visual conflict graph; no TUI/Desktop/Web/Mobile/TV surfaces. |
| **Opportunities** | Enforcing AST-verified symbol leases inside `srxd` with `iroh`/`loro` multi-machine replication and live six-surface conflict graphs. |
| **Threats** | Agents bypassing advisory `MCP` tools during hurried edits, turning honor-system protocols stale. |

### Strategic Takeaways

* **SO:** Keep deterministic, model-free collision rules (`destructive_vs_additive`) directly inside `srx-orchestrator`.
* **WO:** Pair declared intent claims with actual `SCIP` and `tree-sitter` edit diff checks inside `srx-index` to stop silent drift.
* **ST:** Replicate intent leases peer-to-peer via `iroh` and `loro` CRDTs (`ADR-0006`) so distributed teams share collision visibility.
* **WT:** Never rely on honor-system advisory strings inside `.git/common-dir` SQLite as the only merge gate.

---

## Competitive Positioning and TCO

| Dimension | `Foremerge` (`v1.0.0`) | `Worktrunk` (`v0.85.1`) | `Sharbh` (`srx-orchestrator` + `srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT OR Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | On-demand Rust `stdio` | On-demand Rust CLI | Built into `<15 MB` `srxd` | Zero SQLite lock wait |
| **Offline / Air-Gap** | Fully offline local | Fully offline local | Full `AirgapLocal` + P2P sync | Local + distributed |
| **Drift Verification** | Honor-system strings | None (merge-time) | Actual `SCIP`/`tree-sitter` AST | Ground-truth enforced |
| **Visual Surfaces** | CLI + `MCP` only | CLI tables | CLI, TUI, Desktop, Web, Mobile, TV | Live overlap graph |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Dev** | Catch semantic clashes before wasting a build. | Agents forget to declare intents accurately. | Low; simple rule vocabulary. | AST-checked `srx-index` claims. |
| **Distributed Team Lead** | Coordinate parallel worktrees across remote hosts. | `.git/common-dir` stays single-machine only. | Low; open rule semantics. | `iroh` + `loro` CRDT sync. |
| **Release Engineer** | Verify test passes match exact candidate patches. | Needs sandboxed blind verification. | Zero; native `ChangeId` hash. | Blind `srx-oracle` gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Worker claims lease under sibling agent identity. | `stdio` session mapping. | Authenticated `SO_PEERCRED` lease ownership. |
| **Tampering** | Agent edits symbol outside declared scope silently. | Advisory intent check only. | Post-edit `SCIP`/`tree-sitter` diff gate. |
| **Repudiation** | Disputed overwrite after advisory warning ignored. | SQLite history log. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | `.git/common-dir` DB leaks symbol plans on share. | Local repo file only. | Encrypted P2P sync scoped by `Cedar`. |
| **Denial of Service** | Burst of concurrent claims hits SQLite lock. | Advisory non-blocking leases. | Lock-free in-memory `srxd` DAG store. |
| **Elevation of Privilege** | Candidate test run modifies verification harness. | Trusted check command. | Blind `srx-oracle` in separate `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent skips intent declaration** | Medium | High | Silent semantic merge clash | `SCIP` edit diff mismatch | Reject undeclared write or flag at merge gate. |
| **SQLite `SQLITE_BUSY` under burst fleet** | Low | Medium | Delayed lease check | Lock timeout | In-memory `srxd` DAG eliminates lock waits. |
| **Worker crashes holding stale lease** | Low | Medium | False overlap warning | Lease TTL expiry | Auto-expire advisory claim immediately. |
| **Patch changes after fingerprint test** | High | Low | Untested code lands | Hash mismatch | Bind `srx-oracle` proof strictly to `ChangeId`. |
| **Cross-machine team diverges unnoticed** | Medium | High | Late PR conflict | Local-only DB | `iroh`/`loro` CRDT lease replication. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and small local teams who run concurrent `Cursor`, `Claude Code`, or `Codex` worktrees on one workstation and hit merge conflicts. |
| **Positioning & Messaging** | Markets `Foremerge` (`naw103/foremerge`, `Apache-2.0`, `v1.0.0`, `412` stars) as deterministic pre-write semantic collision detection (`replace` vs `extend`) over `MCP`. |
| **Distribution & Acquisition Channels** | Acquires developers via GitHub releases (`v1.0.0`), `foremerge.com`, and a single static Rust binary installed with one-command `foremerge setup all`. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `Apache-2.0` open-source software; commercial support, enterprise dashboard, or cloud sync pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction bottom-up CLI loop: install single Rust binary, run `foremerge setup all` to register `~17–18` `stdio` `MCP` tools, and gate merges with `cargo test`. |
| **Ecosystem, Partnerships & Moats** | Integrates with `Cursor`, `Claude Code`, and `Codex` via `MCP` `stdio` and stores shared state in `.git/common-dir` `rusqlite` without an external daemon. |
| **Retention, Expansion & Risks** | Honor-system symbol strings allow silent bypass, single-host SQLite blocks distributed teams and hits burst contention, and zero visual graph UI limits operator scale. |

### Sharbh Counter-GTM Playbook

* **Ground-truth and distributed scale wedge:** Target teams outgrowing honor-system intent strings, `.git/common-dir` SQLite single-host limits, `SQLITE_BUSY` contention, and text-only diagnostics.
* **AST-verified and P2P migration:** Replace `stdio` SQLite intent tracking with `srx-orchestrator` in-memory DAG claims and `srx-index` (`SCIP`/`tree-sitter`) AST verification. Sync claims via `iroh` and `loro` CRDTs and verify patches in blind `srx-oracle` inside `srx-sandbox` (`ADR-0001`, `ADR-0006`).
* **Full-ADE counter-messaging:** Turn pre-write collision rules into live visual overlap graphs across CLI, TUI, Desktop, Web, Mobile, and TV under `MIT` with signed `DSSE` receipts in `srx-audit.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes Foremerge Effective Today

* Catches logical multi-agent collisions (`replace` vs `extend`) before expensive merge failures occur (`411` stars, `v1.0.0`).
* Uses fast, deterministic, model-free rules plus expiring non-blocking advisory leases.
* Bundles a single `Apache-2.0` Rust binary with `MCP` tools and fingerprint-bound verification gates.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Daemon-native intent DAG (`srx-orchestrator`):** Tracks live intent claims in memory with durable event logs inside `srxd` and zero SQLite lock contention (`ADR-0001`).
* **AST-verified scope enforcement (`srx-index`):** Compares actual edited `SCIP` and `tree-sitter` symbols against declared leases to catch undeclared drift.
* **P2P sync, blind proofs, and visual graph:** Replicates claims across machines with `iroh` and `loro` CRDTs (`ADR-0006`), executes blind `srx-oracle` checks in `srx-sandbox`, and graphs overlaps across CLI, TUI, Desktop, Web, Mobile, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-machine `.git/common-dir` SQLite files unable to coordinate remote or P2P teams.
* Honor-system intent strings lacking AST or `SCIP` checks against real file edits.
* Headless advisory checks missing visual overlap graphs and sandboxed oracle gates.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Foremerge.

---

## Primary Sources

* [naw103/foremerge GitHub repository](https://github.com/naw103/foremerge)
* [Foremerge Releases (`v1.0.0`)](https://github.com/naw103/foremerge/releases)
* [Foremerge Website](https://foremerge.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
