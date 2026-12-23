# Gas Town and Beads (`gastownhall/gastown`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [gastownhall/gastown](https://github.com/gastownhall/gastown) | [gastownhall/beads](https://github.com/gastownhall/beads)
* **Access & License:** Open-source, **MIT** (embedded `Dolt` database is **Apache-2.0**)
* **Language / Stack:** **Go** orchestrator (`tmux`/subprocess/K8s worker drivers) + **Beads** graph tracker backed by **Dolt** versioned SQL
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gastownhall/gastown` | SPDX `MIT` | release `v1.2.1` | stars `19,190` | pushed `2026-12-18` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary control plane (`gt` / `bd` commands for rigs, hooks, convoys, and beads). |
| **TUI** | Partial | Multiplexed `tmux` panes and status output monitor 20–30 concurrent agents. |
| **Desktop GUI** | None | No native first-party desktop GUI. |
| **IDE** | None | No built-in editor or IDE plugin. |
| **Web** | None | CLI/tmux-first workflow; community dashboards sit outside core. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet interface. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Operational role vocabulary:** Uses *Mayor* (coordinator), *Polecats* (ephemeral worktree workers), *Rigs* (project containers), *Witnesses* (health watchers), *Deacons* (housekeeping daemons), *Convoys* (grouped work batches), and *Refinery* (merge queue).
* **Gas City evolution (`gastownhall/gascity-packs`):** Extracts reusable agent packs and execution targets (`tmux`, subprocess, Kubernetes) into a broader configuration engine.
* **GUPP rule:** Enforces the *Gas Town Universal Propulsion Principle*: "If there is work on your hook, you must run it" — enabling stateless session respawn after context exhaustion.
* **Dolt storage flags:** Beads delegates multi-agent task storage to Dolt branching/merging SQL semantics rather than flat JSONL files.

---

## Core Concepts and Technical Mechanisms

* **Externalized work graph (`Beads`):** Stores task specs, agent identities, dependencies, and status edges outside ephemeral LLM context windows inside a versioned **Dolt** SQL graph. When a worker hits its token limit, a fresh process reads its hook and resumes immediately.
* **Operational factory roles vs. org-chart roleplay:** Models software factories as operational machinery (*Mayor*, *Polecats*, *Witness*, *Refinery*) rather than simulating human corporate hierarchies (PM, Analyst, Dev).
* **Sequential merge discipline (`Refinery`):** Separates parallel coding inside isolated Git worktrees from sequential rebase/verify/merge integration into the target branch.
* **Concurrent multi-agent coordination:** Uses Dolt's Git-style branching, diffing, and merging over SQL rows so 20–30 parallel coding agents (`Claude Code`, `Copilot`, `Gemini`) update task graphs with structured merge semantics.
* **Transport-agnostic execution:** Gas City packs target local `tmux` sessions, raw subprocesses, or Kubernetes pods using the same task schema.
* **Crash-resumable hooks:** Pins active tasks directly onto named worker hooks so agent crashes or context compactions lose zero task ownership state.
* **Rig registry and town bootstrap:** Initializes the root workspace with `gt install <path>` and wraps each repository in a rig (`gt rig add`) with `settings/config.json`.
* **Convoy batching and sling dispatch:** Groups related beads via `gt convoy create` and launches workers against rigs using `gt sling <bead-id> <rig>`.
* **Single-claim Beads workflow:** Exposes `bd create`, `bd ready`, `bd update --claim <id>`, and `bd close <id>` so parallel workers never claim duplicate items.
* **Problem-filtered fleet monitor:** Surfaces stuck loops and context recovery via `gt agents`, `gt feed --problems`, and `gt prime` across `tmux`-hosted workers.

```mermaid
flowchart LR
    Human["Operator"] --> Mayor["Mayor Coordinator"]
    Mayor --> Beads["Beads Graph (Dolt SQL)"]
    Beads --> P1["Polecat 1 (Worktree)"]
    Beads --> P2["Polecat 2 (Worktree)"]
    Witness["Witness / Deacon Watchers"] --> P1
    Witness --> P2
    P1 --> Refinery["Refinery Merge Queue"]
    P2 --> Refinery
    Refinery --> Main["Target Branch"]
```

---

## Release Notes and Feature Evolution

* **`v1.2.1` (`pushed 2026-12-18`, `19,156` stars):** Maintains the `MIT` Go orchestrator alongside Apache-2.0 Dolt versioned SQL for Beads (`bd`) task graphs.
* **Gas City packs (`gastownhall/gascity-packs`):** Extracts reusable agent packs that target `tmux`, raw subprocesses, or Kubernetes pods through one task schema.
* **Beads Dolt transition:** Shifts multi-agent task storage from flat JSONL files to Dolt branching and merging SQL tables so `20`–`30` concurrent workers avoid merge clashes.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / File | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Town init** | `gt install <path>` | Initializes workspace root and state layout | `srx init` + `srx-kernel.db` |
| **Rigs** | `gt rig add <name> <repo_url>`, `gt rig list` | Per-rig `settings/config.json` wrapping a Git repo | `srxd` project registry |
| **Crew & Mayor** | `gt crew add <name> --rig <rig>`, `gt mayor start --agent <alias>`, `gt mayor attach` | Launches coordinator on `claude`, `codex`, `copilot`, or `gemini` | `srx-orchestrator` coordinator role |
| **Convoys & Sling** | `gt convoy create <name> [issues...]`, `gt sling <bead-id> <rig>` | Groups beads and dispatches workers | `srx-flow` Task DAG IR + batch leases |
| **Fleet monitor** | `gt agents`, `gt prime`, `gt feed --problems` | Lists workers, recovers context, and filters stuck agents | `srx-tui` / `srx-ui` status board |
| **Beads CLI** | `bd init`, `bd create`, `bd ready`, `bd update --claim <id>`, `bd close <id>`, `bd show <id>`, `-C <path>` | Queries claimable graph items and closes blockers | `srx-kernel` SQLite single-active-lease claims |
| **Lifecycle hooks** | `.claude/settings.json`, `.github/hooks/gastown.json` | Injects standing orders and GUPP hook propulsion | Canonical `.agents/hooks.json` |

---

## Developer Workflow Analysis

1. **Town and rig bootstrap:** Developer runs `gt install` to create the workspace, then registers each Git repository with `gt rig add` and per-rig `settings/config.json`.
2. **Graph population:** Developer or Mayor initializes Beads (`bd init`), files task specs with `bd create`, and checks unblocked items using `bd ready`.
3. **Convoy dispatch:** Operator bundles related tasks via `gt convoy create` and sends work to rigs with `gt sling <bead-id> <rig>`.
4. **Watch and recover:** Operator monitors stuck loops via `gt feed --problems`; exhausted sessions respawn and run `gt prime` under GUPP hook propulsion.
5. **Sequential landing:** Workers push completed worktrees into the `Refinery` queue for sequential rebase, verification, and merge onto the target branch.

---

## Empirical Metrics and Benchmarks

* **Concurrency target:** Designed to coordinate `20` to `30` concurrent coding agent CLI instances per workspace.
* **Token cost warning:** Community reports cite thousands of dollars per month in API/subscription token burn when running 20–30 parallel frontier agents unattended.
* **Local resource load:** Exact idle RSS and Dolt latency benchmarks inside Sharbh remain `Unmeasured`; users report sustained laptop CPU/fan saturation ("space heater" effect) during full-fleet `tmux` runs.
* **Adoption:** `19,156` GitHub stars (`gastownhall/gastown`, `v1.2.1`, `2026-12-18`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Spawns external agent CLIs (`Claude Code`, `Gemini CLI`, `Copilot`) directly inside host Git worktrees and `tmux` panes with inherited user privileges. Omits `Cedar` capability policies, credential-injecting egress proxies, or microVM walls.
* **CVEs and advisories:** No major NVD CVE entries found for `gastownhall/gastown` as of `2026-12-20`; primary operational risk stems from running 20–30 unsandboxed agents concurrently.
* **Daemon leakage (pain point):** Early issues documented orphaned background processes, lingering dead-session daemons, and cleanup race conditions requiring manual kills.
* **Mayor waiting bottleneck (pain point):** Operators still must manually "poke" or unblock the Mayor coordinator when ambiguous decisions stall the fleet.
* **High cognitive overhead (pain point):** Steep terminology (*rigs*, *polecats*, *witnesses*, *deacons*, *convoys*, *beads*) slows onboarding before teams ship their first batch.

---

## Architectural Trade-offs and Limitations

* **Heavy Dolt + Go + tmux runtime stack:** Adds Go binaries, external Dolt database state, and `tmux` coupling instead of one embedded pure-Rust kernel with SQLite WAL.
* **Cost explosion without budget circuit breakers:** Running 20–30 parallel frontier CLIs lacks built-in hard dollar/token kill-switches and local small-model routing.
* **No unified IDE, diff reviewer, or blind oracle:** Delegates diff inspection and acceptance back to manual Git commands or external agent exits.
* **High mental-model complexity:** Metaphor-heavy naming obscures standard engineering primitives (`Run`, `Task`, `Lease`, `Watcher`, `MergeQueue`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Externalized **Beads** graph (`Dolt` SQL) and **GUPP** hook propulsion eliminate context-window amnesia across worker respawns. | Heavy runtime stack combines Go binaries, external Dolt database state, and `tmux` coupling instead of one embedded kernel. |
| Invented durable factory primitives: **Refinery** sequential merge queue and **Witness** / **Deacon** health watchers. | Community reports cite thousands of dollars per month in unattended token burn across `20–30` parallel frontier agents. |
| Permissive `MIT` license (`19,156` stars, `v1.2.1`) with Apache-2.0 Dolt and transport-agnostic Gas City packs (`tmux`, subprocess, K8s). | Steep metaphor-heavy jargon (*rigs*, *polecats*, *convoys*, *beads*, *deacons*) slows onboarding and obscures simple DAG concepts. |
| Coordinates `20–30` concurrent coding CLIs (`Claude Code`, `Copilot`, `Gemini`) with structured SQL merge semantics. | Early issues report orphaned daemon leaks, dead-session cleanup races, and manual Mayor unblocking bottlenecks. |

| Opportunities | Threats |
| :--- | :--- |
| Adopt **Refinery**, **Witness**, and externalized work graphs cleanly inside Sharbh's `<50 MB` pure-Rust `srxd` + SQLite WAL kernel. | Unbounded parallel frontier CLI runs create severe API bill shocks and laptop CPU/thermal saturation. |
| Add hard per-task dollar/token circuit breakers and local small-model routing (`srx-llm`) to cut fleet TCO sharply. | Unsandboxed `20–30` worker fleets amplify blast radius from any single prompt injection or runaway command. |
| Replace metaphor jargon with plain-English Task DAG IR nouns (`Run`, `Task`, `Lease`, `Watcher`, `MergeQueue`). | External Dolt versioning adds operational friction compared to embedded SQLite WAL for single-machine fleets. |
| Pair **Refinery** merge queues with blind `srx-oracle` holdout tests before any worker branch lands on `main`. | Competing lightweight orchestrators (`paradev`, `orca`) capture solo developers who do not need `20–30` agents. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Build Sharbh's `srx-flow` + `srx-kernel` around Gas Town's **Refinery**, **Witness**, and hook-resumption invariants over embedded SQLite WAL.
* **WO (Weaknesses + Opportunities):** Drop Go, `tmux`, and Dolt runtime overhead plus jargon; ship one pure-Rust daemon with hard cost circuit breakers and plain terminology.
* **ST (Strengths + Threats):** Keep multi-agent fleets vendor-neutral while enforcing `srx-llm` local model routing for low-risk tasks to prevent runaway cloud bills.
* **WT (Weaknesses + Threats):** Never spawn `20–30` unsandboxed host workers; enforce `Tier2OsSandbox` / `Tier1MicroVm`, `Cedar` bounds, and automatic reaper cleanup.

## Competitive Positioning and TCO

| Dimension | Gas Town + Beads (`v1.2.1`) | Direct Rivals (`vibe-kanban` / `superset-paradev`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` Go + `Apache-2.0` Dolt; \$0 license, but `20–30` parallel frontier CLIs report thousands/month in API spend. | `vibe-kanban`: `Apache-2.0` OSS. `superset-paradev`: `MIT` core + paid team cloud. | `MIT` pure-Rust core; hard per-task budget circuit breakers + local `srx-llm` routing cut cloud burn. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness; Go + Dolt + `tmux` fleets trigger laptop CPU/fan saturation ("space heater" effect). | `vibe-kanban`: Rust `Axum` + browser. `superset-paradev`: Electron + Chromium. | `<50 MB` idle `srxd` daemon + SQLite WAL (`srx-kernel.db`) + `ResourceLeaseBroker` concurrency caps. |
| **Offline / Air-Gap** | Dolt/Beads run locally; wrapped cloud CLIs (`Claude Code`, `Copilot`, `Gemini`) need internet access. | Local boards work offline; wrapped CLIs remain cloud-bound. | Air-gapped fleet execution via `mistral.rs`, `llama-server`, and `mlx-lm` with zero cloud calls. |
| **Extensibility** | Gas City packs (`gastownhall/gascity-packs`), `.claude/settings.json`, `.github/hooks/gastown.json`, `bd` CLI. | `MCP`, TypeScript SDK, repo lifecycle scripts. | Task DAG IR, `.agents/hooks.yaml`, `MCP`, `ACP` v2, and `WASI 0.3` plugins. |
| **Governance / License** | `MIT` (`gastown`, `beads`) with embedded `Apache-2.0` Dolt SQL. | `vibe-kanban`: `Apache-2.0`. `superset-paradev`: `MIT`. | `MIT` pure-Rust core with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Agent Fleet Operator** | Keep `10–30` parallel workers progressing across crashes and context compactions without losing task state. | Orphaned `tmux` daemons, Mayor stall bottlenecks, and runaway API token spend. | Medium: existing Beads Dolt graphs and Gas City pack configs require export mapping. | Native `srx-kernel` single-active-lease SQLite WAL, automatic orphan reaping, and 5 circuit breakers. |
| **Backend Platform Lead** | Separate parallel agent coding from sequential rebase, test, and merge onto `main`. | No built-in blind holdout test gate (`srx-oracle`) or OS sandbox around fleet workers. | Low: Git branches and task specs convert cleanly to Task DAG YAML/SQLite. | **Refinery** queue paired with blind `srx-oracle` verification and instant CoW worktrees. |
| **New Team Contributor** | Onboard quickly to a repo's multi-agent orchestration rules and debug a stuck run. | Jargon (*Mayor*, *Polecats*, *Witnesses*, *Deacons*, *Convoys*, *Beads*) hides simple queue/lease logic. | Low: no proprietary desktop app lock-in. | Plain-English concepts (`Run`, `Task`, `Lease`, `Watcher`, `MergeQueue`) and native `srx-tui`/`srx-ui`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Gas Town + Beads | Current Mitigation (`v1.2.1`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue worker process claims another worker's bead or impersonates the Mayor hook. | `bd update --claim <id>` coordinates claims in Dolt SQL; no cryptographic worker identity. | Signed per-worker lease tokens in `srx-kernel.db` with single-active-lease CAS checks. |
| **Tampering** | Compromised worker alters hook instructions (`.claude/settings.json` / `gastown.json`) or mutates target branch. | Sequential `Refinery` separates worker branches from target branch merges. | Read-only mounted `.agents/` rules, `Refinery` rebase checks, and blind `srx-oracle` custody. |
| **Repudiation** | Unattended `20–30` agent fleet commits buggy changes with unclear task-to-diff lineage. | Dolt SQL history tracks row-level Beads transitions and diffs. | Hash-chained `srx-audit` WAL binding lease IDs, tool spans, oracle receipts, and signed JJ/Git IDs. |
| **Information Disclosure** | `20–30` unsandboxed CLI workers share host SSH keys, cloud credentials, and dotfiles. | None; workers inherit host user context inside `tmux` panes. | Zero ambient secrets in worker jails; host `ByoProxyInjected` egress proxy scopes tokens per task. |
| **Denial of Service** | Orphaned worker daemons, infinite GUPP respawn loops, or runaway parallel API spend saturate host/budget. | `Witness` / `Deacon` watchers and `gt feed --problems` alert operators manually. | Hard `ResourceLeaseBroker` caps, automatic process-group reaping, and 5 `srx-flow` circuit breakers. |
| **Elevation of Privilege** | Any single prompt-injected Polecat runs arbitrary host commands outside its assigned rig. | Relies on wrapped external CLI permission prompts only. | Mandatory `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` jail with `Cedar` capability limits. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Runaway token burn across `20–30` frontier agents** | Critical | High | Thousands of dollars in API charges within days. | External billing dashboard spikes (no built-in hard kill-switch). | Enforce hard per-task/per-batch dollar circuit breakers and local `srx-llm` triage in Sharbh. |
| **Orphaned worker daemons leak RAM/CPU after crash** | High | High | Laptop CPU/thermal saturation and stale file locks. | `gt agents`, `gt feed --problems`, or OS process monitor. | Supervise workers inside `srxd` cgroups/Job Objects with automatic reaper on lease expiry. |
| **Mayor coordinator stalls on ambiguous spec** | Medium | High | Entire downstream convoy idles awaiting human poke. | Idle watcher alert in `gt feed --problems`. | Emit structured `ask_question` escalation alerts with timeout fallback instead of silent stall. |
| **GUPP loop respawns endlessly on deterministic bug** | High | Medium | Repeated failed edits waste quota and pollute logs. | Repeated failure count on the same bead ID. | Trip retry circuit breaker after N failures and quarantine task for human review. |
| **Dolt database lock or corruption halts fleet** | High | Low | Workers lose claim state and stall across all rigs. | `bd` SQL error or failed Dolt merge command. | Use embedded SQLite WAL (`srx-kernel.db`) with atomic CAS claims and automated snapshots. |
| **Unsandboxed worker escapes rig onto host dotfiles** | Critical | Medium | Host credentials and unrelated repos exposed. | Out-of-tree file modifications or unexpected egress. | Enforce OS-level writable-path jails plus `Cedar` deny-by-default egress rules. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power users and backend platform leads coordinate `20` to `30` concurrent coding CLI instances per workspace. Buyers are technical operators who tolerate CLI/`tmux` workflows and steep factory jargon. |
| **Positioning & Messaging** | Gas Town and Beads position as a software-factory orchestrator with *Mayor*, *Polecats*, *Witnesses*, and *Refinery* roles. Messaging emphasizes GUPP hook propulsion and Dolt versioned SQL to cure context-window amnesia. |
| **Distribution & Acquisition Channels** | Primary channels are GitHub repositories (`gastownhall/gastown`, `19,165` stars, `v1.2.1`; `gastownhall/beads`; `gastownhall/gascity-packs`) and DoltHub blog case studies. Installation uses `gt install` and `bd init` from CLI docs. |
| **Pricing, Packaging & Monetization** | License cost is \$0 under `Apache-2.0` (Dolt) and `MIT` (Gas Town/Beads). Community reports cite thousands monthly across `20` to `30` frontier agents; commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure bottom-up OSS adoption starts with `gt install`, `gt rig add`, and `bd create` single-claim graphs. Operators scale from single rigs to `gt convoy create` batches and `tmux`, subprocess, or Kubernetes Gas City packs. |
| **Ecosystem, Partnerships & Moats** | Moats center on the **Beads** Dolt graph, **Refinery** sequential merge queue, and transport-agnostic Gas City packs. Multi-vendor CLI hooks (`.claude/settings.json`, `.github/hooks/gastown.json`) wrap `Claude Code`, `Copilot`, and `Gemini`. |
| **Retention, Expansion & Risks** | Crash-resumable hooks drive deep operational stickiness once rigs are configured. Risks include runaway token spend without budget kill-switches, orphaned `tmux` daemon leaks, laptop thermal saturation, and steep jargon slowing onboarding. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target fleet operators hit by runaway API bills, orphaned `tmux` daemons, or Mayor stalls. Address onboarding friction caused by *Mad Max* jargon.
* **Migration and proof-of-value:** Map Beads graphs and Gas City rigs into `srxd` with SQLite WAL (`srx-kernel.db`) and `srx-flow` DAGs. Pair `Refinery` with `srx-oracle`, `srx-sandbox`, `srx-vcs`, and five budget breakers (`ADR-0002`, `ADR-0007`).
* **Counter-messaging:** Keep **Refinery**, **Witness**, and resumable lease invariants in plain English (`Run`, `Task`, `Lease`, `Watcher`, `MergeQueue`). Ship them inside `<50 MB` `MIT` Rust with `srx-llm` routing.

---

## How Sharbh Surpasses or Uses This

### What Makes Gas Town and Beads Effective Today

* Proves persistent external task graphs (`Beads`) paired with hook-driven session respawn (`GUPP`) solve context-window amnesia cleanly.
* Establishes the **Refinery** sequential merge-queue pattern and dedicated **Witness** health watchers as durable multi-agent factory primitives.

### How Sharbh Outperforms or Uses It

* **Pure-Rust kernel (`srxd` + `srx-kernel` + `srx-flow`):** Replaces Go + `tmux` + external Dolt with one `<50 MB` idle RSS Rust daemon backed by embedded SQLite WAL (`srx-kernel.db`, single-active-lease claiming) and Task DAG IR (`ADR-0002`, `ADR-0007`).
* **Plain-English vocabulary & Refinery queue:** Adopts the `Refinery` and `Witness` patterns cleanly while dropping *Mad Max* jargon and adding `srx-oracle` blind-holdout verification gates before any branch merges.
* **Five circuit breakers & cost governance:** Enforces hard per-task token/cost budgets, stall detection, and lazy local-model routing (`srx-llm`) so parallel fleets never burn runaway cloud bills.
* **Hard OS sandboxing & CoW worktrees:** Confines every disposable worker inside `srx-sandbox` (`Tier1MicroVm` / `Tier2OsSandbox` + `Cedar`) over instant `APFS clonefile` / `FICLONE` worktrees (`srx-vcs`). Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `tmux`-dependent fleet coordination prone to orphaned daemon leaks.
* Unbounded 20–30 agent token spend without hard budget circuit breakers.
* Unsandboxed worker processes sharing host credentials and dotfiles.
* Opaque metaphor-heavy terminology that hides simple DAG and lease invariants.

---

## Primary Sources

* [Gas Town GitHub Repository](https://github.com/gastownhall/gastown)
* [Beads GitHub Repository](https://github.com/gastownhall/beads)
* [DoltHub — Gas Town and Dolt Case Study](https://www.dolthub.com/blog/)
* [Gas City Packs](https://github.com/gastownhall/gascity-packs)

---

## Cross-References

* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Orca Dossier](../orca/README.md)
* [Dolt / DoltgreSQL Dossier](../dolt-doltgresql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
