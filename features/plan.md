# Sharbh Git-Native Project Management (Markdown and Mermaid)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Features Index](./README.md) | [Feature Freeze](./freeze.md) | [Collaboration Spec](./collaboration.md) | [Normative Specs](../specs/README.md) | [Iconography](../design/ICONOGRAPHY.md) | [Release Roadmap](../design/roadmap.md)

This specification defines Sharbh's Git-native project management system inside the frozen `44`-crate architecture (zero `45`th crate).
Teams and agents manage work items as plain-text Markdown files under `plan/`.
Deterministic, guarded Mermaid `flowchart` diagrams and Kanban tables render cleanly on GitHub, GitLab, and Sharbh surfaces.
Live agent execution state overlays from `srx-kernel.db` without dirtying Git worktrees.

```mermaid
flowchart LR
    Files["Git Plane: plan/tasks/*.md and plan/epics/*.md"] --> Sys["srx-sys (O_NOFOLLOW, 8 KiB Slice, Atomic Write)"]
    Sys --> Kernel["srx-kernel (Pure PlanGraph IR, Tarjan SCC, Mermaid Emit)"]
    Db["Runtime Plane: srx-kernel.db (dag_nodes, task_leases)"] --> Join["Overlay Join (plan_exec_links)"]
    Kernel --> Join
    Join --> Policy["srx-policy (Cedar Invariant 3c + DeclassificationReceipt)"]
    Join --> Kit["srx-kit (PlanBoardModel + Sugiyama Layout)"]
    Kit --> Surfaces["srx-ui / srx-tui / srx-mobile / srx CLI"]
    Kernel -->|"Merge Boundary Only (Refinery / srx plan sync)"| Index["plan/README.md (max 40 Nodes, Guarded Markers)"]
```

---

## 1. On-Disk Layout and Metadata Contract

### 1.1 Directory Structure

* `plan/tasks/<key>.md`: One Markdown file per task, bug, or chore.
* `plan/epics/<key>.md`: One Markdown file per epic, holding its L1 scoped Mermaid DAG and task table.
* `plan/README.md`: Generated L0 dashboard holding milestone summary, epic rollup DAG, active-frontier DAG, and Kanban tables.

Item keys are lowercase, immutable, collision-free slugs matching `^[a-z][a-z0-9-]{1,31}$` (for example `t-7k3m9p`, `e-4c8x2q`).
Do not use sequential integer filenames (`PLAN-001.md`) or title slugs in paths.

### 1.2 Canonical Metadata Block (`<!-- srx:plan:meta -->`)

Use a leading syntax-highlighted fenced ```` ```toml ```` block tagged with `<!-- srx:plan:meta -->`.
This format renders cleanly on both GitHub and GitLab and requires zero YAML parser inside `srx-kernel`.

````markdown
<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a7b"
key = "t-7k3m9p"
kind = "task"
title = "Implement pure-Rust Sugiyama DAG layout"
status = "todo"
priority = "p1"
epic = "e-4c8x2q"
depends_on = ["t-2m9k4a"]
labels = ["ui", "dag"]

[ext]
# Reserved forward-compat table preserved verbatim across versions.
```

# Implement pure-Rust Sugiyama DAG layout

Human- or agent-authored specification body (tagged `TrustRank::RepoUnverified`).
````

Rules for the metadata block:

* Reject duplicate keys and unknown top-level keys (`#[serde(deny_unknown_fields)]`).
* Preserve `[ext]` (`BTreeMap<String, toml::Value>`) verbatim across rewrites for `v0.2.0` and `v0.3.0` compatibility.
* Preserve raw Markdown body bytes and original `CRLF` or `LF` line endings verbatim (`FF-124`).
* Forbid security-axis, URL, hook, or command keys inside metadata (`K-INV-13`).
* Cap frontmatter slices at `8 KiB` and total item files at `256 KiB` (`OsFs::read_capped`).
* Reject `schema_version > BINARY_MAX` for writes (read-only degraded view plus upgrade notice).

---

## 2. Guarded Sync Markers and Bounded Mermaid Export

### 2.1 Disjoint `srx-docgen` Marker Namespace

Use `<!-- srx:plan:start:<block_id> -->` and `<!-- srx:plan:end:<block_id> -->` in `plan/README.md` and `plan/epics/<key>.md`.
Canonical block IDs are `summary`, `dag`, `kanban`, and `epics`.
Ignore markers inside fenced code blocks (```` ``` ```` or `~~~`).
Do not reuse `<!-- srx:sync:start:* -->` so `srx-docgen` never emits `SYNC_UNKNOWN_ID`.

### 2.2 Merge-Boundary Projection Only

* Feature branches and agent worktrees edit only their isolated `plan/tasks/<key>.md` or `plan/epics/<key>.md` file.
* Worker branches never rewrite `plan/README.md`.
* Materialize `plan/README.md` strictly at the merge boundary (`Refinery` land step, `srx plan sync` on `main`, or CI check).
* Provide an opt-in user-global Git merge driver (`srx plan resolve`, configured via `merge=srx-plan`) that recomputes guarded blocks from merged item files.

### 2.3 Bounded Mermaid Rules

* Emit `flowchart TD` (or `flowchart LR`) on line 1 with zero `%%{init}%%`, zero `click` directives, and zero HTML tags or `<`/`>`.
* Namespace every node ID deterministically as `n_<sanitized_id>` to avoid reserved-keyword collisions (`end`, `subgraph`, `style`).
* Wrap every label in double quotes, escape control characters and quotes, truncate at `64` graphemes, and prefix non-color status tags (`[BKLG]`, `[TODO]`, `[WIP]`, `[REV]`, `[BLK]`, `[DONE]`, `[CANC]`).
* Sort all subgraphs, nodes, edges, and table rows with `BTreeMap`/`BTreeSet` for byte-deterministic diffs.
* Cap each Mermaid block at `40` nodes and `32 KB` (`plan/README.md` total `<= 256 KB`). Print a plain truncation line and CLI drilldown command when capped.
* Never parse hand-edited Mermaid syntax back into structured task state.

---

## 3. Two-Plane State Split and Security Rules

| Plane | Owner | Stored State | Write Rule |
| :--- | :--- | :--- | :--- |
| **Durable Git Plane** | `plan/tasks/*.md`, `plan/epics/*.md` | `title`, `epic`, `depends_on`, `priority`, coarse `status` (`backlog`, `todo`, `in_progress`, `in_review`, `blocked`, `done`, `cancelled`) | Surgical `toml_edit` patch with `expected_blake3` check and atomic temp-`fsync`-`rename` via `srx-sys`. |
| **Ephemeral Runtime Plane** | `srx-kernel.db` (`plan_exec_links`) | `task_id`, `run_id`, `task_leases`, `decision_gates`, `VerificationEnvelope`, `frontmatter_sha256` | Updated by `srxd`; zero agent heartbeats or raw logs written into Git files. |

* **Derived badge:** Surfaces display `git_status` and `live_overlay_state` separately. Emit `PlanOverlayMismatch` if disk frontmatter drifts while a lease stays active.
* **No silent done-writes:** Agent completion shows `[Review & Mark Done]` on the card instead of silently mutating the host worktree.
* **`Cedar` Invariant 3c:** Add `plan/**` (canonical realpath, case-folded) to `protectedPath` so tainted agents cannot plant stored prompt injections.
* **Hash-pinned dispatch:** Human dispatch (`Action::DispatchPlanTask`) previews `(task_id, body, content_blake3)` and mints a task-scoped `DeclassificationReceipt`. Automated or bot dispatch stays tainted.
* **`AgentMode::Plan` proposal rule:** Because Invariant 9 blocks `WriteFile` in `Plan` and `Explore` modes, planning agents emit structured `PlanOp` proposals that `srxd` writes after human confirmation.
* **External tracker taint:** Imported `v0.2.0` GitHub, Linear, and Jira items stay `TrustRank::UntrustedExternal` (`0`) and pass through `SecretMatcher` (`K-INV-12`).
* **Fault isolation:** Malformed files, duplicate keys, dangling edges, and dependency cycles render as `PlanDiagnostic` quarantine cards with `file:line:col` links. They never crash the board.
* **`srxd` RSS ceiling:** Read only `<= 8 KiB` metadata slices lazily on demand (zero boot-time workspace scan, zero task bodies in `srxd` RAM, `< 2 MB` impact at `5,000` tasks).

---

## 4. `srx plan` CLI Surface

All file-backed commands run cleanly when `srxd` is offline (`INV-SURF-16`) and support `--json`, `--ascii-icons`, `NO_COLOR`, and `TERM=dumb`.

| Command | Daemon Required? | Behavior |
| :--- | :--- | :--- |
| `srx plan new "<title>" [--epic <key>] [--depends-on <key>...]` | No | Creates `plan/tasks/<key>.md` with UUIDv7 `id` and collision-free `key`. |
| `srx plan list [--ready] [--blocked] [--epic <key>] [--json]` | No (overlay if live) | Lists tasks; `--ready` prints the unblocked frontier. |
| `srx plan show <key> [--json]` | No (overlay if live) | Prints Git metadata and live `srx-kernel.db` overlay separately. |
| `srx plan move <key> <status>` | No | Patches `status` atomically with `expected_blake3` guard. |
| `srx plan dep add\|rm <key> <blocker-key>` | No | Edits `depends_on`; rejects cycles before write. |
| `srx plan dag [--epic <key>] [--format mermaid\|tree\|json]` | No | Prints bounded Mermaid, topological tree, or JSON graph. |
| `srx plan sync [--check]` / `srx plan resolve` | No | Regenerates guarded blocks in `plan/README.md` and `plan/epics/*.md`. |
| `srx plan check [--sarif\|--json]` | No | Checks schema, duplicate IDs, dangling edges, cycles, and README drift. |
| `srx plan inspect <key> --json` | Optional | Dumps metadata, `plan_exec_links`, active lease, verdict, and breaker state. |
| `srx plan dispatch <key> [--plan-only]` | Yes (`srxd`) | Evaluates `Cedar` `DispatchPlanTask` and submits `TaskSubmission`. |

---

## 5. Release Staging and Zero-45th-Crate Ownership

* **`v0.1.0` (Lean Wedge):** `plan/` file format, `<!-- srx:plan:meta -->` parser, `srx plan` CLI, `Refinery` merge-boundary `plan/README.md` sync, `plan_exec_links` (`user_version = 1`), `Cedar` Invariant 3c `plan/**`, `ICONOGRAPHY.md` task glyphs, and existing `FF-051` Markdown + Mermaid viewer in `srx-ui`. Keep `srx-mobile` view and biometric-approval only.
* **`v0.2.0` (Interactive UI and One-Way Trackers):** Interactive Desktop/TUI Kanban and off-thread Sugiyama + Manhattan DAG canvas in `srx-kit` (`< 4 ms` frustum-culled `PartView`, `80x24` tree/tabbed TUI fallback, `F6`/`SPC p` keyboard parity), `srx-index.db` header/FTS5 cache, and one-way GitHub/Linear/Jira import plus clickable `external_ref` links (zero bidirectional mirroring; zero WebView Gantt).
* **`v0.3.0` (CRDT Unification):** Sharded `loro` CRDT over `plan/` (`1` `plan-index` doc + `<= 8` hot `LoroText` prose docs, `PeerID(0)` deterministic genesis, convergent Tarjan SCC cycle flags, `srx plan export --materialize` rollback). Subsumes `refs/sharbh/issues/*` and `refs/sharbh/boards/*` COBs into one canonical authority.

Cross-crate ownership (zero `45`th crate): `srx-proto` (`PlanItemId`, `PlanOp`, `0x0130..=0x013F`, `CAP_PLAN_V1` bit `15`), `srx-kernel` (pure `PlanEngine`, zero `PathBuf`/HTTP/YAML), `srx-sys` (`O_NOFOLLOW`, `FileLock`, atomic writes, `75 ms` `EventCoalescer`), `srx-vcs` (`HEAD` reads + `Refinery` sync), `srx-store` (`plan_exec_links`), `srx-policy` (Invariant 3c + `DispatchPlanTask`), `srx-kit` + `srx-icons` (view-model, Sugiyama layout, glyphs), `srx-agent`/`srx-bots` + `srx-proxy` (`v0.2.0` one-way import), and `srx-collab` (`v0.3.0` sharded `loro`).
