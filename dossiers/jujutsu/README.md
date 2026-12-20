# Jujutsu (`jj-vcs/jj`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [jj-vcs/jj](https://github.com/jj-vcs/jj) | [jj-vcs.dev](https://jj-vcs.dev)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`jj-lib` core library + `jj-cli` binary + pluggable Git/`gix` storage backend)
* **Sharbh Verdict:** **Interop** *(clean-room concepts + optional `jj-lib` / CLI compatibility alongside Sharbh `srx-vcs`)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jj-vcs/jj` | SPDX `Apache-2.0` | release `v0.48.0` | stars `32,960` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

* **Default colocation:** Colocated repositories maintain `.jj/` and `.git/` in sync so standard Git hooks, CI tools, and IDEs interoperate seamlessly (extended across multiple Git worktrees in recent releases).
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
