# Gas Town and Beads (`gastownhall/gastown`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [gastownhall/gastown](https://github.com/gastownhall/gastown) | [gastownhall/beads](https://github.com/gastownhall/beads)
* **Access & License:** Open-source, **MIT** (embedded `Dolt` database is **Apache-2.0**)
* **Language / Stack:** **Go** orchestrator (`tmux`/subprocess/K8s worker drivers) + **Beads** graph tracker backed by **Dolt** versioned SQL
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gastownhall/gastown` | SPDX `MIT` | release `v1.2.1` | stars `19,156` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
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
