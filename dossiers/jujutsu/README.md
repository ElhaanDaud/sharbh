# Jujutsu (`jj-vcs/jj`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [jj-vcs/jj](https://github.com/jj-vcs/jj) | [jj-vcs.dev](https://jj-vcs.dev)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`jj-lib` core library + `jj-cli` binary + pluggable Git/`gix` storage backend)
* **Sharbh Verdict:** **Interop** *(clean-room concepts + optional `jj-lib` / CLI compatibility alongside Sharbh `srx-vcs`)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jj-vcs/jj` | SPDX `Apache-2.0` | release `v0.48.0` | stars `33,005` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `jj` binary (`log`, `op log`, `evolog`, `undo`, `rebase`, `squash`, `git push`). |
| **TUI** | Partial | Interactive diff/split editors (`jj split`, `jj resolve`); ecosystem adds `lazyjj`/`jjui`. |
| **Desktop GUI** | Companion | Third-party GUIs build on `jj-lib` or CLI; no first-party desktop app inside `jj-vcs/jj`. |
| **IDE** | Companion | Colocated `.jj/` + `.git/` works directly with existing Git IDE extensions. |
| **Web** | None | CLI/library-first VCS engine. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default colocation:** Colocated repositories maintain `.jj/` and `.git/` in sync so standard Git hooks, CI tools, and IDEs interoperate cleanly (extended across multiple Git worktrees in recent releases).
* **Virtual filesystem experiments:** JJ Con 2026 (Lisbon) showcased `jj-vfs-poc` (FUSE-backed virtual checkouts) and commit clouds for multi-machine sync.
* **Safety guards (`v0.48.0`):** Tightened checks on immutable commits during `jj git push`, improved workspace creation, and added graph-line coloring across `jj log`, `jj op log`, and `jj evolog`.

---

## Core Concepts and Technical Mechanisms

* **Clean `jj-lib` vs. `jj-cli` split:** Isolates the entire VCS data model, graph engine, conflict algebra, and backend traits inside reusable `jj-lib` so GUIs, daemons, and cloud servers avoid shelling out to terminal I/O.
* **Working copy as a live commit:** Eliminates the Git staging area (`git add`). Every edit automatically snapshots into the active working-copy commit (`@`).
* **Stable `ChangeId` identity:** Separates mutable **ChangeId** (persists across amends, rebases, and squashes) from cryptographic **Commit SHA** (changes on every rewrite). Predecessor links form an auditable evolution log (`jj evolog`).
* **First-class conflicts:** Stores structured conflict trees *inside* commit objects rather than halting rebases with dirty conflict markers on disk. Agents and humans complete bulk rebases uninterrupted and resolve conflicts cleanly later.
* **Immutable operation log (`op-log`) & `jj undo`:** Versions every repository metadata transition (`view`). `jj op log` shows history-of-history; `jj undo` reverses *any* rebase, abandon, or botched edit safely.
* **Revset query language:** Selects arbitrary commit subgraphs concisely (for example `@`, `::`, `mutable()`, `mine()`) using composable functional expressions.
* **Storage-agnostic Git compatibility:** Uses standard Git object storage natively so teams adopt `jj` locally with zero remote forge migration.
* **Colocated `.jj/` and `.git/` sync:** Keeps `git.colocate = true` by default so Git hooks, CI tools, and IDEs keep reading `.git/` across multiple worktrees cleanly.
* **Snapshot size guard (`snapshot.max-new-file-size`):** Caps untracked file ingestion (for example `"10MiB"`) so large build artifacts do not bloat working-copy snapshots.
* **Immutable commit safety checks (`v0.48.0`):** Blocks accidental history rewrites of shared commits during `jj git push` while adding graph-line coloring across `jj log`, `jj op log`, and `jj evolog`.
* **Virtual filesystem experiments (`jj-vfs-poc`):** Explores FUSE-backed virtual checkouts and commit clouds (shown at JJ Con 2026) for multi-machine monorepo sync.

```mermaid
flowchart LR
    Work["Working Copy (@ Live Commit)"] --> Lib["jj-lib Core (ChangeId + Revsets)"]
    Lib --> Op["Immutable op-log (jj undo)"]
    Lib --> Conf["First-Class Conflict Trees"]
    Lib --> Git["Git Storage Backend (Colocated .git/)"]
    Cli["jj-cli / Sharbh srx-vcs"] --> Lib
```

---

## Release Notes and Feature Evolution

* **JJ Con 2026 (Lisbon):** Google reported internal general availability of `jj`; presenters also showed `jj-vfs-poc` FUSE checkouts and commit clouds.
* **`v0.48.0` (`pushed 2026-12-20`, `32,960` stars, `Apache-2.0`):** Tightened immutable-commit safety checks on `jj git push`, improved multi-worktree colocation, and added graph-line coloring across `jj log`, `jj op log`, and `jj evolog`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Config file** | `~/.config/jj/config.toml` (`%APPDATA%\jj\config.toml`) | User TOML configuration | `srx-vcs` TOML settings |
| **Default command** | `ui.default-command` | `"log"` or command argument array | `srx` status/log default |
| **Git colocation** | `git.colocate` | `true` default (syncs `.jj/` and `.git/`) | Colocated Git 3.0 interop |
| **Snapshot size guard** | `snapshot.max-new-file-size` | Byte integer or unit string (for example `"10MiB"`) | Untracked artifact snapshot cap |
| **Revset aliases** | `[revset-aliases]` | Custom queries over `trunk()`, `visible_heads()`, `mutable()`, `mine()` | `srx-vcs` `ChangeId` graph queries |
| **Core CLI** | `jj log`, `jj op log`, `jj evolog`, `jj undo`, `jj split`, `jj resolve`, `jj rebase`, `jj squash`, `jj git push` | Inspects DAG, splits commits, rewrites stacks, reverses any op | `srx-vcs` + `HolisticCheckpoint` |

---

## Developer Workflow Analysis

1. **Colocated repo setup:** Developer enables `git.colocate = true` and sets `snapshot.max-new-file-size = "10MiB"` so IDEs keep reading `.git/` while huge build outputs stay out of snapshots.
2. **Zero-index editing:** Developer edits files directly inside the live `@` commit without `git add`, then splits unrelated hunks cleanly using `jj split`.
3. **Conflict-tolerant rebasing:** Developer runs `jj rebase` across stacked changes; conflicts save inside commit trees so bulk rebases finish uninterrupted before `jj resolve`.
4. **Evolution audit and recovery:** Developer checks `jj evolog` and `jj op log` using custom `[revset-aliases]` and runs `jj undo` to reverse bad operations safely.
5. **Safe forge push:** Developer runs `jj git push`, where immutable-commit checks block accidental rewrites of shared history.

---

## Empirical Metrics and Benchmarks

* **Enterprise validation:** Google reported **general availability** of `jj` internally at **JJ Con 2026** (Lisbon, alongside Git Merge).
* **Adoption and cadence:** `32,960` GitHub stars (`jj-vcs/jj`, `v0.48.0`, pushed `2026-12-20`).
* **Monorepo snapshot latency:** Exact snapshot/rebase latencies vs. plain `git` and CoW `APFS clonefile` / `FICLONE` inside Sharbh remain `Unmeasured` until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local pure-Rust VCS engine; delegates remote transport authentication to Git/SSH backends. Protects against accidental destructive history rewrites via immutable commit sets and `op-log` undo.
* **CVEs and advisories:** No critical memory-corruption CVEs disclosed in NVD search as of `2026-12-20`.
* **Git-interop friction (pain point):** Teams mixing raw `git` commands with colocated `jj` repos still hit occasional detached-HEAD mental-model surprises or hook assumptions expecting a Git index.
* **Auto-snapshot overhead (pain point):** Unignored large build outputs or binary assets slow working-copy auto-snapshotting if `.gitignore` is misconfigured.
* **Ecosystem maturity (pain point):** Forge PR automation (stacked GitHub PRs) still relies on companion tools or wrappers rather than built-in core commands.

---

## Architectural Trade-offs and Limitations

* **No built-in agent sandbox or policy gate:** Manages version history only; cannot isolate shell execution or enforce `Cedar` rules.
* **Pre-1.0 crate churn:** At `v0.48.0`, `jj-lib` public Rust APIs continue evolving between minor releases, requiring version pinning or clean trait isolation.
* **Auto-snapshot sensitivity:** Needs explicit untracked-size limits and ignore guards on agent-generated build artifacts.
* **External PR stack tooling:** Leaves sequential merge queues and forge PR creation to host orchestrators.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Stable `ChangeId`, first-class conflicts, and immutable `op-log` (`jj undo`) solve parallel-agent VCS friction cleanly. | Pre-1.0 `jj-lib` Rust APIs (`v0.48.0`) change between minor releases and need strict version pinning or trait walls. |
| Permissive `Apache-2.0` Rust (`32,960` stars) validated at Google internal GA (JJ Con 2026, Lisbon). | Auto-snapshotting can ingest huge untracked build outputs unless `snapshot.max-new-file-size` and ignores stay tuned. |
| Colocated `.jj/` + `.git/` keeps existing Git hooks, IDEs, and CI tools working without forge migration. | Teams mixing raw `git` and `jj` commands hit detached-HEAD surprises and index-assumption edge cases. |
| Expressive revsets (`[revset-aliases]`), `jj evolog`, and `v0.48.0` immutable push guards protect shared history. | No built-in agent sandbox, `Cedar` policy gate, stacked forge PR automation, or blind oracle. |

| Opportunities | Threats |
| :--- | :--- |
| Model Sharbh's `srx-vcs` stacked diffs, provenance, and `HolisticCheckpoint` directly around `ChangeId` and op-logs. | Upstream `jj-lib` breaking changes could stall upgrades if callers leak internal structs outside a trait boundary. |
| Pair `ChangeId` semantics with instant `APFS clonefile` / `FICLONE` CoW worktrees and `Refinery` merge queues. | Companion PR tools stay fragmented compared to unified GitHub/GitLab stacked-PR desktop apps. |
| Enforce strict untracked snapshot caps automatically so agent build directories never bloat VCS metadata. | Competing GUIs (`gitbutler`) offer polished visual hunk dragging even under `FSL-1.1-MIT`. |
| Adopt future virtual checkout and commit-cloud ideas (`jj-vfs-poc`) inside large-monorepo `srx-vcs`. | Raw Git CLI dominance slows onboarding where CI hooks assume a classic staging index. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Build `srx-vcs` around `jj`'s `ChangeId`, first-class conflict, and `op-log` invariants with optional colocated `jj` `Interop`.
* **WO (Weaknesses + Opportunities):** Isolate any `jj-lib` usage behind a strict first-party trait wall and enforce automatic untracked snapshot size caps.
* **ST (Strengths + Threats):** Keep `Apache-2.0` / `MIT` permissive VCS foundations while adding native `gpui` stacked-diff UX and `Refinery` merge queues.
* **WT (Weaknesses + Threats):** Never couple core ADE stability to pre-1.0 internal structs or run unsandboxed agents without lease claiming and `srx-oracle`.

## Competitive Positioning and TCO

| Dimension | Jujutsu (`v0.48.0`) | Direct Rivals (`gitbutler` / `git-3-0`) | Sharbh (`srx-vcs` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` open-source CLI and library; \$0 license with zero forge migration cost. | `gitbutler`: `FSL-1.1-MIT` desktop. `git-3-0`: open Git protocol evolution. | `MIT` pure-Rust core; \$0 license with zero non-compete clauses. |
| **Idle Footprint** | Native Rust CLI; monorepo snapshot/rebase latency vs. CoW remains `Unmeasured` until Checkpoint `0B`. | `gitbutler`: `Tauri` + WebView (`Unmeasured`). | `<50 MB` idle `srxd` + instant `APFS clonefile` / `FICLONE` CoW worktrees. |
| **Offline / Air-Gap** | 100% offline local VCS (`jj-lib` + colocated `.git/`). | Both work offline locally. | Full air-gapped local VCS + `srx-oracle` + `iroh` P2P collaboration. |
| **Extensibility** | `jj-lib` Rust API, `[revset-aliases]`, templates, `git.colocate`, and CLI scripts. | `gitbutler`: `but` CLI + `but mcp serve`. | `ChangeId` stacks, `HolisticCheckpoint`, `MCP`, and Task DAG IR. |
| **Governance / License** | `Apache-2.0` (`jj-vcs/jj`, `32,960` stars; Google GA at JJ Con 2026). | `gitbutler`: `FSL-1.1-MIT` (`NOASSERTION`). | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel Agent Orchestrator** | Rebase and rewrite stacked agent branches without stalling on dirty conflict markers. | Must add external lease claiming, CoW worktrees, and blind verification gates separately. | Low: colocated `.git/` preserves standard Git repos with zero forge lock-in. | Native `ChangeId` + first-class conflicts inside `srx-vcs`, `Refinery`, and `srx-oracle`. |
| **Monorepo Staff Engineer** | Track change evolution (`jj evolog`), undo bad rebases (`jj undo`), and block rewrites of shared history. | Unignored build outputs slow auto-snapshots and pre-1.0 `jj-lib` APIs churn. | Low: `~/.config/jj/config.toml` and revsets translate cleanly to TOML. | Automatic snapshot caps plus native `gpui` stacked-diff graph views. |
| **Git-Team Individual** | Keep standard GitHub/GitLab CI and IDE Git extensions while gaining staging-free workflows. | Mixed `git` + `jj` CLI habits cause occasional detached-HEAD surprises. | Low: `git.colocate = true` lets teams revert to raw `git` anytime. | Unified `srx-vcs` UI hiding detached-HEAD quirks behind clean lane semantics. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Jujutsu | Current Mitigation (`v0.48.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged commit author or unsigned rewrite pushed to shared remote branch. | Delegates remote auth and signing to Git/SSH backends. | Enforce repo-local SSH signing (`commit.gpgsign=true`) and verified lease IDs. |
| **Tampering** | Accidental or hostile rewrite of immutable shared history during push. | Immutable commit sets and `v0.48.0` `jj git push` safety checks. | Combine immutable checks with sequential `Refinery` verification and `srx-oracle`. |
| **Repudiation** | Force-rewritten commits obscure which operation produced a regression. | Immutable `op-log` (`jj op log`) and predecessor evolution log (`jj evolog`). | Bind `ChangeId` + `op-log` entries into hash-chained `srx-audit` WAL with `OTLP`. |
| **Information Disclosure** | Auto-snapshot accidentally commits untracked `.env` or secret build files. | `snapshot.max-new-file-size` cap and `.gitignore` rules. | Pre-snapshot secret scanner + `.env` quarantine + strict size caps in `srx-vcs`. |
| **Denial of Service** | Unignored multi-GB build directory stalls working-copy auto-snapshotting. | Configurable `snapshot.max-new-file-size` (for example `"10MiB"`). | Hard automatic ignore rules + byte caps + CoW snapshot isolation. |
| **Elevation of Privilege** | Git hooks invoked via colocated repo or external tools execute host commands. | Local VCS only; zero built-in execution sandbox. | Fail-closed repo trust gate before hooks run; isolate workers in `srx-sandbox`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Huge build dir stalls working-copy snapshot** | Medium | High | High disk I/O, bloated metadata, and stalled agent turns. | Slow command latency or `snapshot.max-new-file-size` error. | Enforce automatic artifact ignores and untracked byte caps inside `srx-vcs`. |
| **Secret `.env` captured by auto-snapshot** | Critical | Medium | Credentials enter local commit objects and risk remote push. | Pre-commit secret scanner or diff review warning. | Quarantine `.env` paths outside snapshots, purge commit, and rotate keys. |
| **Mixed `git` + `jj` commands confuse repo state** | Medium | High | Detached-HEAD surprises or broken IDE index expectations. | Colocated sync notice or unexpected `git status`. | Route IDE and agent VCS operations consistently through `srx-vcs` trait. |
| **Pre-1.0 `jj-lib` API break blocks upgrade** | Medium | High | Compile failures across downstream crates after bump. | Cargo build errors during dependency update. | Isolate `jj-lib` behind a narrow `Interop` trait wall in `srx-vcs`. |
| **Shared immutable commit rewritten accidentally** | High | Low | Broken remote branch history for downstream teammates. | `v0.48.0` immutable check blocks `jj git push`. | Inspect `jj op log`, run `jj undo`, and protect `main` via `Refinery`. |
| **Unresolved first-class conflict reaches target branch** | High | Low | Conflict markers or broken logic land in production code. | `Refinery` build/test failure and `srx-oracle` check. | Halt merge queue cleanly until conflict resolves and oracle passes. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Monorepo staff engineers, parallel agent orchestrators, and Git-team developers who want staging-free workflows, safe history rewrites, and stable `ChangeId` tracking without forge migration. |
| **Positioning & Messaging** | Git-compatible pure-Rust VCS with live `@` working-copy commits, first-class conflict trees, immutable `op-log` (`jj undo`), revsets, and colocated `.jj/` plus `.git/` sync. |
| **Distribution & Acquisition Channels** | GitHub repo (`jj-vcs/jj`, `32,976` stars, `v0.48.0`), `jj-vcs.dev` docs, Rust crates (`jj-lib`, `jj-cli`), community TUIs (`lazyjj`, `jjui`), and JJ Con 2026 conference visibility. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` open-source CLI and library at zero license cost. No commercial SaaS tier, paid plugin, or forge migration fee (`Undisclosed` external support spend). |
| **Sales Motion & Adoption Loop** | Zero-risk local trial through `git.colocate = true` lets individuals keep team GitHub/GitLab CI unchanged. Google internal GA at JJ Con 2026 drives organic enterprise evaluation. |
| **Ecosystem, Partnerships & Moats** | Reusable `jj-lib` crate backing third-party GUIs and servers, expressive `[revset-aliases]`, `v0.48.0` immutable push guards, and Google-scale production proof. |
| **Retention, Expansion & Risks** | Developers retain `jj` for conflict-free rebases and `jj op log` safety. Risks include pre-1.0 `jj-lib` API churn, raw `git` mental-model friction, large untracked snapshots, and fragmented PR-stack tools. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support colocated `jj` repositories as an optional `Interop` target beside `srx-vcs` (`ADR-0002`, `FF-001` through `FF-008`). Developers keep existing `~/.config/jj/config.toml` and revset habits intact.
* **Zero-lock-in land-and-expand path:** Layer Sharbh `APFS clonefile` / `FICLONE` CoW worktrees, single-active-lease claiming, `Refinery` merge queues, and blind `srx-oracle` gates atop `ChangeId` and `op-log` semantics.
* **Boundary messaging:** Keep `jj-lib` optional behind a narrow `srx-vcs` trait wall so pre-1.0 upstream API churn cannot destabilize Sharbh's `Apache-2.0` core. Enforce automatic snapshot byte caps by default.

---

## How Sharbh Surpasses or Uses This

### What Makes Jujutsu Effective Today

* Solves the exact VCS pain points of parallel AI agents: stable `ChangeId` tracking across rewrites, first-class conflicts that never stall rebases, and universal `op-log` undo.
* Proven at Google scale (GA at JJ Con 2026) under permissive `Apache-2.0` Rust (`jj-lib`).

### How Sharbh Outperforms or Uses It

* **Core `ChangeId` model & `Interop` (`srx-vcs`):** Sharbh models stacked diffs, provenance, and `HolisticCheckpoint` rewind directly around `ChangeId` identity, immutable op-logs, and optional colocated `jj` interoperability (`ADR-0002`, `FF-001`..`FF-008`).
* **Adds CoW worktrees & `Refinery` queue:** Combines `ChangeId` semantics with instant `APFS clonefile` / Linux `FICLONE` worktrees, single-active-lease claiming, and blind `srx-oracle` gating before sequential merge.
* **Strict untracked snapshot guard:** Caps auto-snapshot ingestion to prevent agent-generated build directories from bloating local VCS metadata. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded working-copy auto-snapshotting of huge untracked build artifacts.
* Coupling core ADE stability directly to pre-1.0 `jj-lib` internal structs without a trait wall.
* Missing agent lease claiming, OS sandboxing, and blind holdout verification.

---

## Primary Sources

* [Jujutsu GitHub Repository](https://github.com/jj-vcs/jj)
* [Jujutsu Official Documentation](https://jj-vcs.dev/latest/)
* [Jujutsu Releases (`v0.48.0`)](https://github.com/jj-vcs/jj/releases)
* [GitButler — JJ Con 2026 Recap](https://blog.gitbutler.com)

---

## Cross-References

* [GitButler Dossier](../gitbutler/README.md)
* [Git 3.0 Dossier](../git-3-0/README.md)
* [Orca Dossier](../orca/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
