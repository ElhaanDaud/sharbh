# Worktrunk

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** [max-sixty/worktrunk](https://github.com/max-sixty/worktrunk)
* **Access & License:** Open-source, **MIT OR Apache-2.0** (verified GitHub SPDX `Apache-2.0`)
* **Language / Stack:** **Rust** `wt` CLI binary, shell integration, filesystem **CoW** helpers (`APFS`, `btrfs`, `XFS`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`worktrunk`** (`max-sixty/worktrunk`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `max-sixty/worktrunk` | SPDX `Apache-2.0` | release `v0.85.1` | stars `13,091` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `wt switch`, `wt switch -c -x claude <branch>`, `wt list`, `wt merge`, and `wt remove`. |
| **TUI** | Partial | Formats rich status tables and diff summaries inside terminal output. |
| **Desktop GUI** | None | No native desktop control plane ships upstream. |
| **IDE** | None | No embedded code editor or stacked-diff pane exists. |
| **Web** | None | No standalone browser client exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **One-step agent spawn (`-x`):** `wt switch -c -x claude <branch>` creates a worktree and launches an AI CLI immediately.
* **Install channels:** Distributed via Homebrew and `cargo install worktrunk`.
* **CoW cache cloning:** Clones `node_modules/` and `target/` directories on `APFS`, `btrfs`, and `XFS` to cut cold rebuild time.
* **Lifecycle hooks:** Automates setup, dev servers, and checks across `create`, `switch`, and `merge` events.

---

## Core Concepts & Technical Mechanisms

Worktrunk (`max-sixty/worktrunk`) is a widely adopted (`13,085` stars) permissive Rust CLI (`wt`) that makes parallel Git worktrees feel like branch switches while accelerating parallel coding agents via CoW build-cache cloning and `-x` launch hooks.

* **Branch-to-path resolution:** Replaces verbose `git worktree` filesystem paths with concise branch names such as `wt switch feat`.
* **One-step lifecycle verbs:** Covers `wt switch`, `wt list`, `wt merge`, and `wt remove` for fast parallel agent rotation.
* **Direct agent launch (`-x`):** `wt switch -c -x claude <branch>` isolates a fresh directory and starts the agent CLI immediately.
* **CoW build-cache reuse:** Uses `APFS`, `btrfs`, and `XFS` reflinks to clone `node_modules/` and `target/` without cold rebuilds.
* **Lifecycle hooks:** Runs project hooks on `create`, `switch`, and `merge` to install deps, start services, or run checks.
* **Optional LLM commit summaries:** Drafts commit messages from worktree diffs inside the CLI flow.
* **Live status table (`wt list`):** Displays active worktrees alongside dirty markers and diff summaries in one terminal view.
* **CLI-only orchestration:** Manages directories without a crash-isolated PTY daemon, visual merge queue, or Task DAG scheduler.
* **No pre-write semantic guard:** Prevents disk overwrites but misses logical or symbol conflicts until merge time.
* **Repo hook trust risk:** Automated project setup hooks execute host code unless strictly trust-gated and sandboxed.

```mermaid
flowchart LR
    Dev["Developer / Agent"] --> WT["wt CLI (Rust / MIT OR Apache-2.0)"]
    WT --> Git["git CLI Subprocess (worktree add/merge/remove)"]
    WT --> CoW["CoW Cache Clone (APFS / btrfs / XFS: target/, node_modules/)"]
    WT --> Hook["Lifecycle Hooks (create / switch / merge) + -x claude"]
    Sharbh["Sharbh srx-vcs (Native CoW + ChangeId + srx-pty + Cedar + Intent Guard)"] -.supersedes.-> WT
```

---

## Release Notes and Feature Evolution

* **`v0.85.1` (verified `2026-12-20`, `13,085` stars):** Fast-moving Rust release pushed `2026-12-20` with CoW helpers, `-x` launch, hooks, and LLM commit summaries.
* **Community traction:** `13,085` GitHub stars highlight strong developer demand for frictionless parallel worktrees.
* **License note:** Repository dual-licensed `MIT OR Apache-2.0` (GitHub SPDX API reports `Apache-2.0`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `wt switch <branch>` | CLI | Branch-to-path worktree switch | `srx-vcs` `ChangeId` workspace switch |
| `wt switch -c -x claude` | CLI | Creates worktree + starts agent | `srxd` CoW worktree + `srx-pty` + sandbox |
| `wt list` | CLI / TUI | Lists worktrees, dirty flags, diffs | Six-surface live worktree DAG panel |
| `wt merge` / `wt remove` | CLI | Merges and cleans up worktree | `srx-oracle`-gated Refinery merge queue |
| CoW helpers | Filesystem | Clones `target/` and `node_modules/` | Native `srx-vcs` CoW engine |
| Lifecycle hooks | Automation | `create` / `switch` / `merge` commands | Trust-gated sandboxed hooks (`Cedar`) |

---

## Developer Workflow Analysis

1. **Create and launch:** Developer runs `wt switch -c -x claude feat` to clone a worktree, reflink caches, and launch an agent in one step.
2. **Parallel tracking:** `wt list` monitors active branches, dirty flags, and diff sizes across concurrent runs.
3. **Merge and prune:** `wt merge` and `wt remove` integrate work back and clean directories after hooks pass.
4. **Sharbh upgrade:** `srx-vcs` owns CoW worktrees natively atop `ChangeId` stacked diffs, adds pre-write symbol intent guards, sandboxes repo hooks, and couples every worktree to `srx-pty`, `Cedar`, and blind `srx-oracle` verification across six surfaces (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `13,085` GitHub stars on `max-sixty/worktrunk`, release `v0.85.1`, pushed `2026-12-20`, SPDX `Apache-2.0` (`MIT OR Apache-2.0` upstream).
* **Supported CoW filesystems:** `APFS` (macOS), `btrfs`, and `XFS` (Linux).
* **Reflink spawn latency:** Exact worktree creation plus `target/` clone time on large Rust monorepos remains `Unmeasured`.
* **Hook execution overhead:** Per-switch lifecycle hook wall time remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted hook execution risk (pain point):** Automated `create`/`switch` hooks inside cloned repos execute arbitrary host commands unless explicitly gated.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `max-sixty/worktrunk` `v0.85.1` as of `2026-12-20`.
* **Late semantic conflicts (pain point):** Disk isolation stops overwrites, yet two agents still rewrite the same API signature differently until merge fails.
* **External `git` coupling (pain point):** Heavy operations still invoke `git` CLI (`GPL-2.0`) subprocesses with text-based merge conflicts.
* **No daemon or multi-surface UI (pain point):** Detached from PTY persistence, visual merge queues, Mobile approvals, and TV status displays.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Huge adoption (`13,085` stars, `v0.85.1`); permissive Rust ergonomics; branch-to-path simplicity; `-x` one-step agent spawn; `APFS`/`btrfs`/`XFS` CoW cloning for `target/` and `node_modules/`. |
| **Weaknesses** | CLI-only (no daemon/GUI/Web/Mobile/TV); lacks pre-write semantic collision guards; depends on `git` CLI subprocesses; repo hooks risk untrusted host execution; no sandboxes or proofs. |
| **Opportunities** | Combining `wt`-grade CoW ergonomics with `ChangeId` stacked diffs, pre-write symbol intent locks, sandboxed hooks, and six-surface fleet monitoring. |
| **Threats** | Native ADE orchestrators absorbing worktree lifecycle directly into daemon kernels and retiring standalone CLIs. |

### Strategic Takeaways

* **SO:** Make CoW worktree creation (reflinking `target/` and `node_modules/`) feel instant and branch-named inside `srx-vcs`.
* **WO:** Add pre-write declared symbol intent guards so parallel workers avoid semantic merge conflicts before editing.
* **ST:** Require explicit human trust approval and sandboxed execution for every repository lifecycle hook.
* **WT:** Never couple core parallel orchestration to unguarded `git` CLI subprocesses detached from PTYs and proofs.

---

## Competitive Positioning and TCO

| Dimension | `Worktrunk` (`v0.85.1`) | Raw `git worktree` | `Sharbh` (`srx-vcs` + `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT OR Apache-2.0` (`$0`) | `GPL-2.0` CLI | `MIT` core (`$0`) | Pure permissive stack |
| **Build Cache Reuse** | `APFS`/`btrfs`/`XFS` CoW | Cold rebuilds | Native CoW worktrees | Zero cold rebuilds |
| **Semantic Conflicts** | Merge-time only | Merge-time only | Pre-write symbol intent guards | Early conflict block |
| **Hook Safety** | Repo config hooks | Manual scripts | Trust-gated + `srx-sandbox` | Fail-closed default |
| **Surfaces** | CLI + formatted tables | CLI only | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Dev** | Spin up clean worktrees without cold rebuilds. | Semantic merge clashes and no PTY daemon. | Low; standard Git branches. | CoW + intent guards + `srx-pty`. |
| **Monorepo Engineer** | Share `target/` and `node_modules/` safely. | No visual merge queue or proof gate. | Low; zero proprietary format. | `ChangeId` stacks + Refinery queue. |
| **Security Engineer** | Block untrusted repo hooks on checkout. | Automatic setup hooks risk code exec. | Zero; fail-closed by default. | Human trust gate + `srx-sandbox`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo hook imitates trusted build step. | User inspects repo config. | Load hooks from committed `HEAD` + explicit trust. |
| **Tampering** | Parallel agent alters sibling worktree via relative path. | Separate worktree directories. | Enforce `srx-sandbox` filesystem boundaries. |
| **Repudiation** | Disputed merge or LLM-drafted commit message. | Standard Git commit metadata. | Signed `DSSE` receipts + `srx-oracle` proof link. |
| **Information Disclosure** | Setup hook exfiltrates host credentials. | Host user shell permissions. | Zero ambient secrets + `srx-proxy --broker`. |
| **Denial of Service** | Unbounded worktrees fill local SSD despite CoW. | Manual `wt remove`. | `srxd` Broker lease TTL + disk quota pruning. |
| **Elevation of Privilege** | Crafted repo hook executes arbitrary command. | User opt-in config. | Sandbox hooks + deny untrusted auto-exec. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted repo hook executes malware** | Critical | Low | Host compromise on `wt switch` | Hook trust diff | Fail-closed trust prompt + `srx-sandbox`. |
| **Two agents break shared symbol contract** | Medium | High | Expensive merge conflict | Pre-write guard miss | Declared symbol intent lock inside `srxd`. |
| **Disk fills from forgotten worktrees** | Medium | Medium | Build failures across host | Disk quota alert | Auto-prune idle clean worktrees via Broker. |
| **Non-CoW filesystem falls back to copy** | Low | Medium | Slow worktree spawn | FS probe warning | Detect FS capabilities and warn clearly. |
| **LLM commit summary hallucinates scope** | Low | Medium | Misleading git history | Human review | Bind summary strictly to verified diff + proof. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-native engineers and AI coding power users rotating parallel Claude Code or CLI agent branches on macOS and Linux. |
| **Positioning & Messaging** | Positions `Worktrunk` (`v0.85.1`, `13,091` stars) as branch-named Git worktree ergonomics (`wt switch -c -x claude`) with instant `APFS`, `btrfs`, and `XFS` CoW build-cache cloning. |
| **Distribution & Acquisition Channels** | Distributes via Homebrew and `cargo install worktrunk` (`crates.io` and `max-sixty/worktrunk` GitHub releases) with native shell integration. |
| **Pricing, Packaging & Monetization** | Ships free open-source Rust binaries under `MIT OR Apache-2.0` (`Apache-2.0` GitHub SPDX) with optional user-funded LLM commit summaries (`$0` tool fee). |
| **Sales Motion & Adoption Loop** | Lands via zero-config `wt switch` speed and CoW `target/`/`node_modules/` reuse, then embeds into daily habits through `wt list` tables and `create`/`switch`/`merge` lifecycle hooks. |
| **Ecosystem, Partnerships & Moats** | Built on permissive Rust ergonomics, `-x` direct agent launch flags, cross-filesystem CoW reflink helpers, and massive community momentum (`13,091` stars). |
| **Retention, Expansion & Risks** | Risks include CLI-only isolation (no PTY daemon or six-surface UI), late merge-time semantic conflicts, untrusted repo hook code execution, and `git` CLI (`GPL-2.0`) subprocess coupling. |

### Sharbh Counter-GTM Playbook

* Target `wt` power users hitting late semantic merge collisions, untrusted repository hook risks, or missing PTY persistence and merge queues.
* Keep branch-named `APFS`/`btrfs`/`XFS` CoW speed while migrating `wt switch -c -x` onto `srx-vcs` `ChangeId` stacks and persistent `srx-pty` sessions. Add pre-write symbol intent guards in `srxd`, `srx-oracle` + `Refinery` queues, and six-surface fleet views (`ADR-0001`).
* Eliminate `GPL-2.0` `git` CLI bottlenecks inside an `MIT` Rust core enforcing human hook trust gates, `srx-sandbox` boundaries, `srx-proxy --broker`, and `Cedar` policies by default.

---

## How Sharbh Surpasses or Uses This

### What Makes Worktrunk Effective Today

* Makes parallel Git worktrees as simple as branch switching with `wt switch -c -x claude` (`13,085` stars).
* Clones `target/` and `node_modules/` via `APFS`, `btrfs`, and `XFS` CoW to avoid cold rebuilds.
* Delivers clean permissive Rust ergonomics (`MIT OR Apache-2.0`, `v0.85.1`).

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native CoW engine (`srx-vcs`):** Builds zero-copy worktrees directly on `ChangeId` stacked diffs with daemon-backed `srx-pty` sessions, `Cedar` sandboxes, and `srx-oracle` gates (`ADR-0001`).
* **Pre-write intent guards:** Tracks declared symbol scopes before edits so parallel workers avoid semantic merge collisions.
* **Trust-gated hooks and six surfaces:** Runs approved hooks inside disposable sandboxes and displays live worktree DAGs across CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Worktree managers detached from PTY persistence, sandboxes, and verification gates.
* Blind parallel edits lacking pre-write semantic collision detection.
* CLI-only tools missing unified diff review and multi-surface fleet control.

---

## Primary Sources

* [max-sixty/worktrunk GitHub repository](https://github.com/max-sixty/worktrunk)
* [Worktrunk Releases (`v0.85.1`)](https://github.com/max-sixty/worktrunk/releases)
* [worktrunk on crates.io](https://crates.io/crates/worktrunk)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
