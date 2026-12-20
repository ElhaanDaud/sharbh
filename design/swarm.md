# Sharbh Swarm Command Lifecycle and Functional Role Architecture

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.1.0-alpha.2`
* **Date:** 2026-12-20
* **Status:** Proposed (Finalized via /egm-draft; Ready for /egm-review)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Canonical Agents](../.agents/README.md) | [Orchestration Spec](../features/orchestration.md) | [Plan Spec](../features/plan.md) | [Feature Freeze](../features/freeze.md) | [Agent Spec](../specs/agent.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Proto Spec](../specs/proto.md) | [OmO Dossier](./omo/README.md) | [Workflows](./workflows.md)

---

## Overview

This design defines the Sharbh swarm command lifecycle, six built-in functional role profiles, two optional roles, five zero-LLM Operations Research (OR) swarm intelligence primitives, and user-global model presets.
It covers both the development workflow plane (`v0.0.1`) and the pure-Rust product runtime plane (`v0.1.0` and `v0.2.0`).

* **Development Workflow Plane (`v0.0.1`):** Add three read-only doors (`.agents/doors/{hyperplan,brainstorm,map}.md`) over `crates/srx-flow` helpers. Total doors move from `9` to `12` (`72` projected files across the Core 6 harnesses). Existing `/ship` handles single-task delivery until native `/work` and `/loop` engines land in `v0.2.0`.
* **Product Runtime Plane (`v0.1.0`):** Protect the `v0.1.0` feature freeze inside the `44`-crate workspace, `54`-table `srx-kernel.db`, and `7`-table `srx-audit.db`. Ship read-only `AgentMode::Plan` proposals, Checkpoint `0F` `srx-index` `/map`, and spend/attempt enforcement through existing frozen tables.
* **Product Runtime Plane (`v0.2.0`):** Ship multi-task `/work` DAG fan-out, unified persistent `/loop` (merging `FF-023` `/goal`), `/brainstorm`, opt-in `--council` two-round Debate-to-Artifact Firewall, five zero-LLM Operations Research (OR) swarm intelligence primitives (`F1`), named `UserGlobal` `ModelIntent` presets, generic `UserGlobal` `[aliases]`, and live DAG UI panes.

---

## The Problem

Sharbh developers and end users hit five concrete gaps today:

1. **No read-only swarm planning door in the dev workflow:** Developers have nine doors (`start`, `fix`, `land`, `promote`, `triage`, `review`, `report`, `scout`, `ship`), yet lack dedicated read-only doors to run parallel research scouts, interactive ideation, and codebase mapping across the Core 6 harnesses.
2. **External orchestrators carry unacceptable license and runtime trade-offs:** `OmO` (`oh-my-openagent`) uses `SUL-1.0` (commercial redistribution barred), runs on TypeScript/Bun without OS sandboxing, and splits routing across 13 overlapping mythological personas (`Sisyphus`, `Atlas`, `Sisyphus-Junior`, `Prometheus`, `Metis`, `Momus`, `Hephaestus`, `Oracle`, `Explore`, `Librarian`, `Multimodal-Looker`, `Frontend-UI-UX-Engineer`, `Kibitzer`). `oh-my-opencode-slim` (`MIT`) compresses those roles cleanly, yet still inherits Bun/TypeScript overhead, zero `Landlock`/`Seatbelt`/`AppContainer` confinement, zero `Cedar` policies, and no persistent spend breakers or taint isolation.
3. **Uncontrolled multi-agent spend and prompt-injection exposure:** Uncached multi-scout planning can burn `$2.50` to `$9.00` per run, breaching the `$5.00` `TaskUsdCap` before code edits begin. External web research enters at `TrustRank::UntrustedExternal` (`0`) and risks taint escalation into `plan/**` (`RepoUnverified = 1`) without Lane-C quarantine and human declassification.
4. **Control-plane gaps in existing specifications:** `baseline.cedar` Invariant 9 blocks disk and plan writes in `Plan` and `Explore` mode, yet does not block write MCP tools, tool invocations, or egress. `PlanOp::CreateTask` lacks DAG metadata and body fields for atomic batch proposals. `GoalLoopGuard` and `LoopThrashGuard` live only in memory and reset across fresh contexts or daemon restarts.
5. **Skill budget overflow and documentation drift:** `.agents/skills/` already holds 12 skills, which exceeds `PromptAssembler`'s `MAX_INLINE_SKILL_STUBS = 8` cap. Existing docs also carry eight contradictions across `design/omo/README.md`, `design/sharbh.md`, `features/orchestration.md`, `features/matrix.md`, `.agents/README.md`, `design/workflows.md`, `features/freeze.md`, `design/roadmap.md`, and `specs/agent.md`.

This design fixes those gaps with a minimal, clean-room `MIT` lifecycle, six functional roles plus two opt-in roles, five zero-LLM OR swarm primitives, and zero changes to frozen workspace crate or database table counts.

---

## Goals

* Deliver three read-only dev workflow doors (`hyperplan`, `brainstorm`, `map`) projected across all Core 6 harnesses with `<= 3,500 B` per door and zero drift under `cargo xtask flow agents check`.
* Keep the frozen `44`-crate workspace, `54`-table `srx-kernel.db`, `7`-table / `14`-trigger `srx-audit.db`, `ProtoVersion {1, 0}`, four-value `AgentMode`, and four-value `dag_edges.kind` unchanged.
* Exclude manual slash commands (`disable-model-invocation: true`) from Zone 0 inline skill stubs so `PromptAssembler` stays within `<= 8` inline stubs and `< 1,000` hello-tax tokens.
* Default `/hyperplan` to a two-stage blind-only pipeline (parallel scouts followed by blind cold-context audit), matching `features/orchestration.md:39`. Gate the two-round Debate-to-Artifact Firewall behind opt-in `--council` in `v0.2.0` once evals prove net defect reduction per dollar.
* Compress `OmO`'s 13 mythological personas into six built-in functional runtime role profiles (`Session Root / Conductor`, `Planner`, `Scout` [Local and Lane-C External], `Auditor`, `Builder` [Quick and Deep], `Advisory Sidecar`) plus two disabled-by-default opt-ins (`Observer` and `v0.2.0` `Council` seats) consuming `0` Zone 0 tokens when off.
* Enforce fail-closed read-only planning (`Cedar` Invariant 9 tightened for write MCP/tool/egress), atomic `PlanProposalBatch` (`rpc_kind::PLAN_PROPOSE`, `0x0133`), single-hop Lane-C web extraction (`TrustRank::UntrustedExternal`), `K-INV-12` secret scrubbing, and `DeclassificationReceipt` before `plan/**` writes.
* Guarantee deterministic `Bucket D` verification for unified `/loop` (merging `FF-023` `/goal` in `v0.2.0`), non-rewindable spend/attempt/round caps in `srx-audit.db` and `srx-kernel.db`, and full offline `AirgapLocal` operation with `AvailabilityHold`.
* Support strictly generic `ConfigLayer::UserGlobal` `[aliases]` and named `ModelIntent` presets in `~/.config/srx/config.toml` with zero `SUL-1.0` rival mnemonics in repository code or documentation.
* Integrate five zero-LLM pure-Rust OR swarm intelligence primitives (`F1`: Bounded Stigmergy, RCPSP Critical-Path Scheduling, Quorum Sensing plus Contract-Net affinity, Tabu Search Anti-Cycle Memory, and ABC Abandonment plus UCB1 routing) in `v0.2.0` using existing frozen tables.
* Update `design/omo/README.md` with all 13 `OmO` agents and add `design/oh-my-opencode-slim/README.md` as an `MIT` clean-room dossier.

---

## Non-Goals

* Adding a `45th` workspace crate, a `10th` `specs/` file, a `21st` `features/` file, or `ADR-0009`.
* Running `ALTER TABLE` on `srx-audit.db`, adding new `breaker_events.kind` SQL enum values, or adding a fifth `AgentMode` or `dag_edges.kind`.
* Modeling `OmO`'s 13 mythological personas 1-to-1 as built-in prompts.
* Allowing `/hyperplan` or `/brainstorm` to edit `plan/**` or source files without explicit human confirmation.
* Allowing `/loop` to self-certify completion through LLM judgment without a deterministic `Bucket D` `--verify` gate.
* Scattering generated `AGENTS.md` files into repository subdirectories.
* Shipping repo-scoped alias overrides in `.srx/config.toml` or embedding `SUL-1.0` rival abbreviations in Sharbh docs or code.
* Polling SQLite from live DAG UI panes or raising `srxd` idle RSS above `50 MB`.
* Continuous-space metaheuristics (`PSO`, Firefly, Cuckoo), high-iteration stochastic LLM search (`10^3` to `10^5` evaluations), or unconstrained pheromone feedback that violates `TrustRank` or single-active leases.

---

## Open Questions

None. (All architectural and naming questions are resolved; in `v0.2.0`, the Dev Plane projects `/loop` under `.claude/commands/srx/loop.md` as `/srx:loop` on Claude Code to avoid shadowing Claude Code's built-in `/loop`, while native `srx-agent` keeps `/loop` canonical.)

---

## Critical User Journeys (CUJs)

### CUJ 1: Dev Workflow `/hyperplan` Across Core 6 Harnesses (`v0.0.1`)

* **Given:** A maintainer works inside a dedicated Sharbh worktree using any Core 6 harness (`Antigravity`, `Claude Code`, `Codex`, `Gemini CLI`, `OpenCode`, or `Cursor`) with rendered `12`-door templates.
* **When:** The maintainer runs `/hyperplan <goal>` to evaluate an architecture change.
* **Then:** The root harness dispatches parallel read-only scouts writing redacted YAML claims under `.srx/runs/<run_id>/stage1/`, compiles a candidate decision brief and proposed `plan/` diff, runs a blind cold-context audit excluding raw scout transcripts (recording `SingleSessionDegraded` plus `AvailabilityHold` if the host lacks isolated subagents), leaves tracked repo files unchanged, and prompts the maintainer before any file write.

### CUJ 2: Offline `AirgapLocal` `/map` and `/hyperplan` (`v0.1.0`)

* **Given:** A user starts Sharbh in default zero-config `AirgapLocal` mode with a local `LocalPrivate` model and no network access.
* **When:** The user runs `/map` and then `/hyperplan <goal>`.
* **Then:** `/map` completes offline with zero LLM tokens, returns a `<= 1,500`-token `CodeGraphResponse` stamped with `indexed_tree_oid` and `completeness` (`Partial` pre-`0F`, full post-`0F`), and writes zero `AGENTS.md` files. `/hyperplan` runs Required Local Scouts and blind local audit, skips Optional External Scouts without incrementing `SystemicFaultStreak`, records `compute_receipts.availability_hold = 1` (`SingleFamilyLocal`), and emits a read-only `PlanProposalBatch`.

### CUJ 3: Tainted External Scout to Human-Confirmed `PlanProposalBatch`

* **Given:** Online network egress is enabled through `srx-proxy`, and the user grants one upfront scoped `ApprovalReceipt` for single-hop `ActionRisk::NetworkRead`.
* **When:** `/hyperplan` invokes a Lane-C `External Scout` to inspect external specifications or RFCs and folds the findings into a proposed DAG of `plan/epics/*.md` and `plan/tasks/*.md`.
* **Then:** Raw fetched bytes remain in `CAS` Lane C tagged `TrustRank::UntrustedExternal` (`0`). A zero-tool extractor returns `<= 1,500`-token schema-bound facts scrubbed by `SecretMatcher` (`K-INV-12`). `PlanProposalBatch` (`0x0133`) attaches `tainted_sources: Vec<ContentDigest>`, passes `PlanEngine::validate_graph` (Tarjan SCC), and presents one unified human approval card that binds `DeclassificationReceipt` (`source_digest = bundle_blake3`) before `srxd` writes `plan/**`.

### CUJ 4: Multi-Task `/work` DAG Fan-Out and Unified `/loop` Convergence (`v0.2.0`)

* **Given:** A human has approved an epic DAG whose tasks declare disjoint file-ownership globs and deterministic `Bucket D` verification commands.
* **When:** The user approves one batch authorization manifest and starts `/work --epic <key>`, delegating individual tasks to `Builder` (`Quick` or `Deep`) workers running `/loop --verify "<cmd>"`.
* **Then:** `srx-kernel` enforces single-active leases (`UNIQUE WHERE released_at IS NULL`), caps concurrency via `ResourceLeaseBroker` (`min(3, free_ram_gb / 4)`), and keeps `plan/**` read-only inside worker sandboxes. Each `/loop` iteration runs in a fresh `SessionId` bound to the same parent `(campaign_id, task_id)` using only a bounded Failure-Digest Handoff, persists `GoalLoopGuard` and `LoopThrashGuard` across restarts, refuses LLM self-certification, and halts on exit code `0`, `3` identical error hashes, `4` edit-revert cycles, `MAX_STALLS = 3`, or `TaskUsdCap`.

### CUJ 5: `UserGlobal` Model Preset Switching and Opt-In `Observer` / `--council` (`v0.2.0`)

* **Given:** A user defines named presets (`local-airgap`, `balanced`, `deep-audit`) in `~/.config/srx/config.toml` and leaves `Observer` and `Council` disabled by default.
* **When:** The user switches presets and runs `/hyperplan --council` or inspects a UI screenshot with `Observer`.
* **Then:** Default sessions incur `0` Zone 0 prompt tokens for `Observer` and `Council`. Activating `--council` runs up to two bounded debate rounds (Round 2 disputed-only, serialized on local VRAM when running locally), strips speaker identities and debate transcripts at the Debate-to-Artifact Firewall, records `input_cas_digests` and `excluded_debate_digests` in `verify_receipts.ext_jcs`, and refuses any untrusted repo override from `.srx/config.toml` (`ConfigWeakenDenied`).

---

## Technical Plan (Architecture)

### 3.1 Dual-Plane Architecture and Graduation Flow

Sharbh executes one canonical contract across two planes. Thin `v0.0.1` developer doors delegate deterministic checks to `crates/srx-flow` today and graduate 1-to-1 into pure-Rust product crates in `v0.1.0` and `v0.2.0`.

```mermaid
flowchart LR
    Doors[".agents/doors/ (12 Doors: v0.0.1)"] --> Flow["crates/srx-flow (std-only)"]
    Flow --> Core6["Core 6 Harnesses (ux_hygiene)"]
    Flow --> Runs[".srx/runs/run_id (0700, redacted)"]
    Core6 --> Grad["1-to-1 Graduation (v0.1.0 / v0.2.0)"]
    Grad --> Agent["srx-agent (Slash Router + 6+2 Roles)"]
    Agent --> Kernel["srx-kernel (Task DAG + PlanEngine)"]
    Agent --> Index["srx-index (IPC 0x0800..=0x08FF)"]
    Agent --> Policy["srx-policy (Cedar Inv 3/3c/3e/4/8/9)"]
    Kernel --> Store["srx-store (54 Kernel + 7 Audit Tables)"]
    Kernel --> Relay["ProviderRelay (OSC 7501 / AdeSpanEvent)"]
    Relay --> Surfaces["srx-kit / srx-tui / srx-ui / srx CLI"]
```

* `srx-agent` never adds a direct Cargo dependency on `srx-index`; `/map` crosses IPC (`0x0800..=0x08FF`).
* `srx-kernel` remains pure in-memory control logic with zero filesystem, SQLite, or `tree-sitter` imports (`K-INV-15`).
* Dev Plane doors declare `enforcement_tier: ux_hygiene`; Product Plane enforces `Cedar` and OS sandboxes (`Landlock`, `Seatbelt`, `AppContainer`).

### 3.2 Five-Command Lifecycle and `/hyperplan` Pipeline (`A3`, `B2`, `C1`)

| Command | Plane & Release | `AgentMode` | Default Roles | Write Authority | Handoff Next |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `/brainstorm` | Dev `v0.0.1`, Product `v0.2.0` | `Plan` | `Planner` (interactive) | Read-only | `/hyperplan` or formal draft |
| `/hyperplan` | Dev `v0.0.1`, Product `v0.1.0` (`--council` `v0.2.0`) | `Plan` | `Scout` (Local + Lane-C) + `Auditor` (Cold) | Read-only (`PlanProposalBatch`) | Human confirm to `/ship` or `/work` |
| `/map` | Dev `v0.0.1`, Product `v0.1.0` (`0F` `srx-index`) | `Explore` | Zero-LLM `srx-index` (`Partial` pre-`0F`) | Read-only (`srx-index.db` cache only) | `/hyperplan` Round 0 digest |
| `/work` | Product `v0.2.0` (Dev keeps `/ship`) | `Build` | `Conductor` + `Builder` (`Quick`/`Deep`) | Isolated CoW worktree; `plan/**` read-only | `Refinery` to human `done` write |
| `/loop` | Product `v0.2.0` (merges `FF-023` `/goal`) | `Build` | `Builder` + deterministic `Bucket D` gate | Isolated worktree; fresh `SessionId` per iter | `Refinery` or `LoopThrashGuard` stop |
| `/ship` *(existing)* | Dev `v0.0.1` | `Build` | Single-task Wave 1/2 cold audit | Worktree + guarded release | `origin/main` + signed tag |
| `/scout` *(existing)* | Dev `v0.0.1` maintainer only | `Explore` | Competitive dossier discovery | `design/<slug>/` dossiers | `cargo xtask scout sync` |

`/hyperplan` runs a two-stage blind-only pipeline by default (`B2`). Optional `--council` (`v0.2.0`) inserts a bounded two-round Debate-to-Artifact Firewall that discards speaker identities, rhetoric, vote counts, and raw transcripts before the cold audit runs.

```mermaid
flowchart TD
    Goal["Operator Goal or Epic Key"] --> R0["Round 0: Zero-LLM /map Digest (CAS)"]
    R0 --> S1L["Stage 1: Required Local Scouts (Repo, Specs, Plan)"]
    R0 --> S1E["Stage 1: Optional External Scouts (Lane-C srx-proxy)"]
    S1L --> Synth["Synthesis Intermediary (Scrubs K-INV-12)"]
    S1E -->|"CAS Stub max 1500 tok (UntrustedExternal)"| Synth
    Synth -->|"Default (B2)"| Cold["Stage 2: Blind Cold Auditor (CacheRetention::None)"]
    Synth -->|"Opt-in --council (v0.2.0)"| C1["Round 1: Council Positions (max 3 Seats)"]
    C1 -->|"Disputed Claims Only"| C2["Round 2: Cross-Critique (Serialized on Local VRAM)"]
    C2 --> FW["Debate-to-Artifact Firewall (Strip Transcripts and IDs)"]
    FW --> Cold
    Cold --> Batch["PlanProposalBatch (0x0133, Tarjan SCC Validated)"]
    Batch --> Human["Single Human ApprovalCard + DeclassificationReceipt"]
```

* **Dev Plane artifacts (`v0.0.1`):** Gitignored `.srx/runs/<run_id>/` (`0700`, `K-INV-12` redacted) stores `stage1/scout-<lens>.yaml`, optional `stage2/round-<1|2>.yaml`, `decision-brief.md`, `proposed-plan-ops.yaml`, `stage3/egm-input.md` (mechanically excluding `stage1/` raw logs and `stage2/round-*.yaml`), `egm-<lens>.yaml`, `egm-synthesis.yaml`, and `map.yaml`.
* **Product Plane artifacts (`v0.1.0`/`v0.2.0`):** Store stage payloads in local `CAS` pinned via `cas_pins (owner_kind = 'hyperplan_run', owner_id = run_id)` and canonical RFC 8785 `JCS` summaries in `audit_events`.
* **Blindness proof:** Every cold audit records `input_cas_digests` and `excluded_debate_digests` inside `verify_receipts.ext_jcs` (`V-SWM-02`).

### 3.3 Six Built-In Functional Role Profiles and Two Opt-Ins (`E1`)

| Sharbh Role Profile | Default `AgentMode` | Default `ModelIntent` | `ActionRisk` / `CacheRetention` | Zone 0 Cost | Supersedes (`OmO` 13 / `slim`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Session Root / Conductor** | `Build` or `General` | `Standard` | Policy-gated / `StickyCache` | Built-in | `Sisyphus`, `Atlas` / `Orchestrator` |
| **Planner** | `Plan` | `Deep` | `ReadOnly` / `StickyCache` | Built-in (`0` stub) | `Prometheus` / `/interview` |
| **Scout (Local / Lane-C External)** | `Explore` or `Plan` | `Quick` or `Standard` | `ReadOnly` or single-hop `NetworkRead` / `None` | Built-in (`0` stub) | `Explore`, `Metis`, `Librarian` / `Explorer`, `Librarian` |
| **Auditor (Cold Verify / Advisor)** | `Explore` or `Plan` | `Verify` or `Deep` | `ReadOnly` / `None` | Built-in (`0` stub) | `Momus`, `Oracle` / `Oracle` |
| **Builder (Quick / Deep)** | `Build` | `Quick` or `Deep` | Worktree-confined / `StickyCache` | Built-in (`0` stub) | `Sisyphus-Junior`, `Hephaestus`, `Frontend-UI-UX-Engineer` / `Fixer`, `Designer` |
| **Advisory Sidecar** | `Explore` | `Quick` | `ReadOnly` (zero write/net) / `None` | Built-in (`0` stub) | `Kibitzer` / memory sidecar |
| **Observer** *(opt-in, off)* | `Explore` | `Standard` (vision) | `ReadOnly` (`BrowserSnapshotRef <= 1,500 tok`) / `None` | `0` when off | `Multimodal-Looker` / `Observer` |
| **Council Seat** *(opt-in `v0.2.0`, off)* | `Plan` | `Deep` or `Verify` | `ReadOnly` / `None` (serial local VRAM) | `0` when off | `hyperplan` seats / `Council`, `councillor-*` |

* Frontend and doc specialization uses `.srx/rules/*.md` path-glob rules plus `brand/tokens.toml`, not hardcoded persona prompts.

### 3.4 Wire, Schema, Policy, Prompt-Budget, and Config Contracts

* **`srx-proto` (frozen `ProtoVersion {1, 0}`):**
  * Add `PlanProposalBatch` under `rpc_kind::PLAN_PROPOSE` (`0x0133`) carrying `entries: Vec<PlanProposalEntry>` (each holding `expected_blake3: Option<ContentDigest>`, `PlanOp`, and optional initial `epic`, `priority`, `depends_on`, `labels`, `ext_toml`, and `body_markdown`), `tainted_sources: Vec<ContentDigest>`, and `bundle_blake3: ContentDigest`.
  * Allocate `CapFlags` bit `16` (`CAP_SWARM_V1`).
  * Propagate `(trace_id, parent_span_id, campaign_id, run_id)` via `RpcEnvelope::ext_bytes` TLV entries.
  * Mark `NodeKind` `#[non_exhaustive]` before `v0.1.0` freeze or map swarm nodes strictly onto `Plan | Review | Edit | Verify | RefineryMerge`. Keep `AgentMode` (`Build | Plan | General | Explore`) and `dag_edges.kind` (`DependsOn | BlocksMerge | ReworkOf | TriggeredBy`) frozen at four variants each.
* **`srx-policy` (`crates/srx-policy/policies/baseline.cedar`):**
  * Add `inv-9b-plan-explore-write-tools` forbidding `CallMcp`, `InvokeTool`, `CallA2a`, and `EgressHttp` in `Plan` and `Explore` mode whenever `context.actionRisk != "ReadOnly"`, except one upfront `ApprovalReceipt`-bound single-hop credential-free `NetworkRead` for Lane-C External Scouts through `srx-proxy` SSRF checks.
  * Retain Invariants `3`, `3c` (`plan/**` read-only), `3e` (hash-pinned `DispatchPlanTask` with `DeclassificationReceipt`), `4`, and `8`.
* **`srx-store` and `srx-kernel` (frozen `7` audit + `54` kernel tables):**
  * Zero `ALTER TABLE`, zero new `srx-audit.db` tables (`table_count() == 7`, `trigger_count() == 14`).
  * Map USD caps to `TaskUsdCap` (`$5.00`) and `CampaignUsdCap` (`$50.00`) with atomic pre-dispatch reservations in `spend_reservations`.
  * Map round and iteration caps to `AttemptCap` (`swarm:<run_id>:<phase>`), fan-out caps to `task_leases.nesting_depth CHECK (0..=4)` plus `resource_grants`, and extended trip metadata to `audit_events.ext_jcs`.
  * Persist `GoalLoopGuard` and `LoopThrashGuard` across fresh `/loop` `SessionId`s via `dag_nodes` (`generation`, `attempt`, `ReworkOf`) plus `audit_events.ext_jcs`. Pass only a bounded Failure-Digest Handoff (`plan/tasks/<key>.md` `blake3`, `git diff --stat` + `Oid`, last exit code, `<= 1,500`-token stderr + `CAS` digest, and thrash ring buffer).
  * Bind `/work` task proposals to disjoint file-ownership globs (serializing overlaps via `depends_on`) and require `file_edit_intents` (`v0.2.0`, `V-AGT-26`).
* **`srx-agent` and `srx-index`:**
  * Add `manual_only: bool` to `SkillStub` (`crates/srx-agent/src/prompt.rs`) so `PromptAssembler::assemble` skips `disable-model-invocation: true` slash commands and keeps Zone 0 within `<= 8` inline stubs (`<= 600` tokens, `< 1,000` hello-tax tokens).
  * Centralize slash-command registration and dispatch inside `srx-agent` across `srx` CLI, `srx-tui`, and `srx-ui`.
  * Keep `/map` strictly in `srx-index` over `0x0800..=0x08FF` IPC, standardize `Auto-Wiki` on `refs/sharbh/wiki/<branch-slug>`, emit zero `AGENTS.md` files, and expose a deterministic `Tree-sitter` + `WorkspaceSearch` `Partial` fallback before Checkpoint `0F`.
* **User-Global Config (`~/.config/srx/config.toml`, `0600`, `ConfigLayer::UserGlobal`, `D1`/`E1`):**

```toml
# Strictly UserGlobal. Rejected in .srx/config.toml with ConfigWeakenDenied (K-INV-13).
[aliases]
# Generic user-defined shortcuts only; depth <= 1, zero cycles, reserved names blocked.

[presets.balanced]
rotation = "sticky-cache" # sticky-cache | fill-first | weighted-tier | least-loaded
quick = ["local:fast"]
standard = ["provider:standard", "local:default"]
deep = ["provider:deep", "provider:standard"]
verify = ["provider:verify", "provider:deep"]
local_private = ["local:default"]

[roles]
observer_enabled = false
council_enabled = false
```

### 3.5 Core 6 Harness Matrix and `K-INV-13` Quota Baseline

| Harness | Rendered Target (`v0.0.1`, `12` Doors) | Hook Guard (`doors.rs`) | Blind Audit Mode |
| :--- | :--- | :--- | :--- |
| **Antigravity** | `.agents/skills/<door>/SKILL.md` | `.agents/hooks.yaml` (fix `.sh` to `cargo xtask flow hook-guard`) | Root flat fan-out (depth `1`) |
| **Claude Code** | `.claude/commands/<door>.md` | `.claude/settings.json` (`PreToolUse`, `15 s`) | Root flat fan-out (depth `1`) |
| **Codex** | `.agents/skills/<door>/` + `openai.yaml` | `.codex/hooks.json` (`PreToolUse`, `15 s`) | `SingleSessionDegraded` + `AvailabilityHold` if no subagents |
| **Gemini CLI** | `.gemini/commands/<door>.toml` | `.gemini/settings.json` (`BeforeTool`, `15 s`) | `SingleSessionDegraded` + `AvailabilityHold` if no subagents |
| **OpenCode** | `.opencode/commands/<door>.md` | None generated (`ux_hygiene` prompt-only) | Host-dependent; `ux_hygiene` only |
| **Cursor** | `.cursor/commands/<door>.md` | `.cursor/hooks.json` (`preToolUse` + `beforeShellExecution`) | `SingleSessionDegraded` + `AvailabilityHold` if no subagents |

| Parameter | `v0.1.0` Default | `v0.2.0` Default | Hard Ceiling (`BuiltIn`) | Enforcement Primitive |
| :--- | :--- | :--- | :--- | :--- |
| `/hyperplan` `scout_count` | `3` | `4` | `5` | `task_leases` + `audit_events.ext_jcs` |
| `/hyperplan` `debate_rounds` | `0` (2-stage default) | `0` default (`2` with `--council`) | `2` (`--council` only) | `srx-kernel` council FSM (`B2`) |
| `/hyperplan` `egm_lenses` | `4` (`--full`: `8`) | `4` (`--full`: `8`) | `8` | `verify_receipts.ext_jcs` |
| `/hyperplan` `wall_timeout_s` | `300 s` | `600 s` | `900 s` | `BreakerLedger` |
| `/hyperplan` `usd_cap` | `$1.50` | `$2.50` | `$5.00` (`TaskUsdCap`) | `spend_reservations` + `breaker_events` |
| `/hyperplan` soft-land watermark | `70%` | `70%` | `85%` | Partial cited brief + `AvailabilityHold` |
| `/work` `max_parallel_workers` | N/A (`v0.2.0`) | `min(3, free_ram_gb / 4)` | `6` | `ResourceLeaseBroker` + `task_leases` |
| `/loop` `max_iterations` / `max_stalls` | `10` (via `/goal`) / `3` | `10` (`50` max) / `3` | `50` / `3` | `GoalLoopGuard` + `LoopThrashGuard` |
| `/loop` `wall_timeout` / `usd_cap` | `45 min` / `$5.00` | `45 min` / `$5.00` | `45 min` / `$5.00` | Parent `(campaign_id, task_id)` + `AttemptCap = 3`/iter |
| `/map` inline / timeout | `<= 1,500 tok` / `60 s` | `<= 1,500 tok` / `60 s` | `1,500 tok` / `120 s` | `srx-index` (`0x0800..=0x08FF`) |

### 3.6 Operations Research Swarm Intelligence (`F1`, `v0.2.0` Zero-LLM Control Plane)

Five deterministic Operations Research (OR) primitives run strictly in pure Rust inside `srx-kernel` (`K-INV-15`) and `srx-agent` with zero LLM calls, zero `45th` crate, and zero `srx-audit.db` schema changes.

```mermaid
flowchart LR
    State["audit_events, rolling_clean_window, dag_nodes"] --> MMAS["StigmergyTrails (MMAS Clamped Decay)"]
    State --> RCPSP["RcpspScheduler (LFT Critical Path)"]
    State --> QCNP["QuorumGate + ContractNetScorer"]
    State --> Tabu["TabuMemory (Tenure + Aspiration)"]
    State --> UCB["Ucb1Router + ABC Abandonment"]
    MMAS --> Sidecar["Advisory Sidecar + /work Conflict Avoidance"]
    RCPSP --> Work["/work Lease Wave Dispatch"]
    QCNP --> Hyper["/hyperplan Early-Exit + /work Worker Affinity"]
    Tabu --> Loop["/loop Failure-Digest Handoff"]
    UCB --> Llm["srx-llm Intent Fallback + Budget Shift"]
```

1. **Bounded Stigmergy (MMAS Evaporating Trails):** Track failure and merge-conflict signals on `(file_glob, error_hash)` edges using `tau_e(t + 1) = (1 - rho) * tau_e(t) + delta_tau_e`, clamped to `[tau_min, tau_max]` (`Stützle & Hoos`). Replay trails deterministically from `audit_events` and `rolling_clean_window`. Keep signals strictly read-only advisory (`TrustRank` clamped) so stale failures evaporate after fixes land without blocking privileged policy rules.
2. **RCPSP Critical-Path Wave Scheduling:** Minimize makespan `C_max` for `/work` by sorting ready tasks using Latest-Finish-Time (LFT) slack under DAG precedence edges, disjoint file-ownership locks, and `ResourceLeaseBroker` RAM/VRAM vectors (`Interactive` ahead of `Foreground`, `Foreground` ahead of `Batch` with queue aging).
3. **Quorum Sensing and Zero-LLM Contract-Net (CNP):** Stop `/hyperplan` scouts or opt-in `--council` Round 2 early when independent zero-conflict agreement reaches threshold `Q` (`>= 2/3` independent citations). Score candidate `(worker, task)` assignments deterministically by warm Cargo cache hit, file-glob affinity, free RAM, and queue age with zero LLM bidding cost.
4. **Tabu Search Anti-Cycle Memory:** Maintain a bounded Tabu Tenure ring buffer of failed `(patch_fingerprint, error_hash)` states alongside `LoopThrashGuard`. Inject active tabu entries into `/loop`'s `<= 1,500`-token Failure-Digest Handoff so fresh `SessionId` iterations avoid repeating dead ends. Apply an Aspiration Criterion that permits revisiting a tabu neighborhood only when deterministic `Bucket D` test-pass count strictly increases.
5. **ABC Abandonment and UCB1 Explore-Exploit Routing:** Select among healthy `ModelIntent` arms and scout lenses via `UCB_a = mu_a + c * sqrt(ln(N) / n_a)`, where reward `mu_a` equals `Bucket D` clean-pass rate per USD computed from `rolling_clean_window` and `spend_reservations`. Respect `sticky-cache` hysteresis and abandon stalled branches at `limit = MAX_STALLS (3)` (`Artificial Bee Colony` abandonment rule).

---

## Alternatives Considered

### Alternative A1: Full Five-Command Dev Family and Expanded `v0.1.0` Scope

* **Pros:** Exposes all five lifecycle commands immediately across both the Dev Plane (`9 -> 14` doors) and product roadmap.
* **Cons:** Generates `30` extra projected files (`54 -> 84`), wraps unbuilt `/work` and `/loop` engines in weak prompt templates, triggers Claude Code built-in `/loop` collisions early, and adds scope to the frozen `30`-crate `v0.1.0` wedge.
* **Reason for Rejection:** Rejected by author: Hybrid phased scope (`A3`) adds only the three read-only doors (`/hyperplan`, `/brainstorm`, `/map`) now and protects the `v0.1.0` feature freeze until `/work` and `/loop` land in `v0.2.0`.

### Alternative A2: Minimalist Single `/plan` Door and Zero New `v0.1.0` Commands

* **Pros:** Limits projected files (`9 -> 10` doors) and keeps `v0.1.0` free of any new command surfaces.
* **Cons:** Delays dedicated `/hyperplan`, `/brainstorm`, and `/map` ergonomics across both Dev Plane and `v0.1.0`.
* **Reason for Rejection:** Rejected by author: `A3` delivers read-only planning and mapping doors immediately without disrupting frozen `v0.1.0` runtime invariants.

### Alternative B1: Three-Stage Debate-to-Artifact Firewall by Default

* **Pros:** Surfaces cross-lens architectural conflicts through bounded two-round cross-examination before the cold audit runs.
* **Cons:** Multiplies baseline token spend and latency 5x to 15x without eval proof, contradicts `features/orchestration.md:39`, and shifts `/hyperplan` semantics between `v0.1.0` and `v0.2.0`.
* **Reason for Rejection:** Rejected by author: `B2` keeps two-stage blind-only as the stable default and gates the Debate-to-Artifact Firewall behind opt-in `--council` in `v0.2.0` once evals prove net defect reduction per dollar.

### Alternative C2: Keep Separate `/goal --fresh` and `srx index codemap`

* **Pros:** Avoids renaming `FF-023` `/goal`, avoids updating `crates/srx-agent/src/runtime.rs`, and avoids Claude Code's built-in `/loop` collision.
* **Cons:** Breaks single-word command symmetry and splits autonomous convergence and codebase mapping across inconsistent CLI patterns.
* **Reason for Rejection:** Rejected by author: `C1` unifies `FF-023` `/goal` into one persistent `/loop` engine in `v0.2.0`, keeps `/map` over `srx-index`, and declares `hyperplan` as a Technical Name (`TN`).

### Alternative D2: Generic `UserGlobal` `[aliases]` Plus Rival-Mnemonic Migration Note

* **Pros:** Gives operators migrating from external tools copy-paste alias examples.
* **Cons:** Introduces indirect references to external `SUL-1.0` rival abbreviations inside Sharbh documentation.
* **Reason for Rejection:** Rejected by author: `D1` keeps `ConfigLayer::UserGlobal` `[aliases]` strictly generic with zero rival mnemonics in repository code or documentation to preserve the clean-room IP boundary.

### Alternative E2: Thirteen-Persona 1-to-1 Role Modeling (`OmO` Parity)

* **Pros:** Maps familiar `OmO` names one-to-one for users migrating from `oh-my-openagent`.
* **Cons:** Causes prompt bloat, overlaps routing across personas (`Sisyphus`/`Atlas`/`Sisyphus-Junior` and `Prometheus`/`Metis`/`Momus`), breaks ASD-STE100 single-term discipline, and turns compiled Rust subsystems (`srx-kernel` DAG, `srx-index` `/map`, `GoalLoopGuard`, cold `Verify` audit) into fragile prompt personas.
* **Reason for Rejection:** Rejected by author: `E1` compresses the roster into six built-in functional role profiles plus two disabled-by-default opt-ins (`Observer`, `v0.2.0` `Council` seats) paired with `UserGlobal` `ModelIntent` presets.

### Alternative F2: Continuous PSO, High-Iteration Stochastic LLM Search, and Unconstrained Pheromones

* **Pros:** Copies textbook continuous-space and decentralized metaheuristics verbatim.
* **Cons:** Continuous velocity updates fail on discrete AST patches and Cargo dependency DAGs. Classical `10^3` to `10^5` evaluation loops blow `TaskUsdCap` (`$5.00`) and `CampaignUsdCap` (`$50.00`). Unbounded positive feedback causes trail stagnation and lets untrusted signals steer privileged workers, breaking `TrustRank` non-amplification and single-active leases.
* **Reason for Rejection:** Rejected by author: `F1` restricts OR Swarm Intelligence to five bounded, zero-LLM pure-Rust control-plane primitives replayed from existing frozen tables.

---

## Non-Functional Requirements

* **Security and Privacy:** Lane-C external fetches stay single-hop and credential-free through `srx-proxy` SSRF guards. `SecretMatcher` (`K-INV-12`) scrubs every brief, run artifact, and `PlanProposalBatch` pre-write. Untrusted `.srx/config.toml` cannot widen budgets, disable `Cedar`, or define `[aliases]` or `[presets]` (`K-INV-13` `ConfigWeakenDenied`). `PUBLIC_DOCS` omit internal `EGM`/`Goldfish` terms and state *"cold-context independent audit"*.
* **Performance, VRAM, and Memory:** `/map` runs with zero LLM calls and returns `<= 1,500` inline tokens (`CAS` overflow). One-shot scouts and cold auditors use `cacheRetention: "none"` to preserve the operator's warm `sticky-cache` prefix. Under `LocalPrivate`, opt-in `--council` serializes turns on one resident local model to prevent 16 GB Apple Silicon VRAM thrash (`V-LLM-12`). Live DAG and council panes subscribe to push `ProviderRelay` streams with lossy backpressure (`K-INV-16`), avoiding SQLite polling and keeping `srxd < 50 MB` idle RSS.
* **Observability and SRE Debuggability:** Propagate `(trace_id, parent_span_id, campaign_id, run_id)` across all roles and emit redacted `AdeSpanEvent` tags (`command`, `phase`, `round_index`, `isolation_mode`, `airgap_degraded`). User-facing errors use plain ASD-STE100 text (internal codes behind `--verbose`/`--json`), preserve partial artifacts on cap trip, print one next command, and label `AvailabilityHold` explicitly as a non-blocking offline skip.
* **Rollout, `AirgapLocal`, and Rollback:** Under `AirgapLocal`, `/map` succeeds offline, Optional External Scouts skip without incrementing `SystemicFaultStreak`, and `/hyperplan` stamps `compute_receipts.availability_hold = 1`. Dev Plane rollback deletes the three new doors and runs `cargo xtask flow agents render`. Product rollback relies on `VACUUM INTO`, unchanged `srx-audit.db` hash-chain compatibility, and startup `run_orphan_gc` / `reclaim_expired`.

---

### Additional Resources

* [AGENTS.md](../AGENTS.md) — clean-room `MIT` license allowlist, ASD-STE100 Issue 9 standard, and Git workflow rules.
* [.agents/README.md](../.agents/README.md) — canonical agent instructions, doors, skills, and Core 6 runtime projections.
* [orchestration.md](../features/orchestration.md) — Task DAG orchestration, single-active leases, and cold-context audit posture.
* [plan.md](../features/plan.md) — Git-native `plan/` format, `<!-- srx:plan:meta -->`, and `Cedar` Invariants `3c`/`3e`/`4`/`8`/`9`.
* [freeze.md](../features/freeze.md) — reconciled `FF-001`–`FF-131` feature freeze ledger (including `FF-017` and `FF-023`).
* [agent.md](../specs/agent.md) — `srx-agent` prompt budget, `ModelIntent`, `RotationStrategy`, `GoalLoopGuard`, and `LoopThrashGuard`.
* [kernel.md](../specs/kernel.md) — frozen `54`-table `srx-kernel.db` and `7`-table `srx-audit.db` DDL, `spend_reservations`, and `K-INV-13`.
* [sandbox.md](../specs/sandbox.md) — `Cedar` invariants, Lane-C taint rules, `srx-proxy`, and `AirgapLocal` egress tiers.
* [proto.md](../specs/proto.md) — frozen `ProtoVersion {1, 0}`, `CapFlags`, and `RpcEnvelope::ext_bytes` TLV rules.
* [omo/README.md](./omo/README.md) — `OmO` (`SUL-1.0`) clean-room `Supersede` dossier.
* [workflows.md](./workflows.md) — parallel Refinery workflow and `srx-flow` 1-to-1 graduation map.
* [oh-my-opencode-slim](https://github.com/alvinunreal/oh-my-opencode-slim) — `MIT` reference for 6+2 functional role compression, dynamic `councillor-*` seats, `Observer`, `codemap.md`, `/interview`, and `/preset`.

### Future Improvements

* **Empirical `--council` evaluation harness:** Build a reproducible benchmark comparing two-stage blind-only `/hyperplan` against opt-in `--council` on defect recall per dollar before changing any default.
* **`OpenCode` pre-tool hook adapter:** Add native OpenCode hook generation in `crates/srx-flow/src/doors.rs` so Dev Plane read-only guards extend beyond prompt guidance on OpenCode.
* **Collaborative `/hyperplan` board (`v0.3.0`):** Layer multi-user sharded `loro` CRDT proposals over `plan/` once `v0.3.0` CRDT unification lands.

---

## Detailed Implementation Plan

### Target Files to Create/Modify

#### Phase 1 — `v0.0.1` Dev Workflow Doors, Tooling, Hygiene, Dossiers, and Spec Reconciliations

##### 1. `.agents/doors/hyperplan.md` (Create)
* **Type / Scope:** Canonical Dev Plane door template (`<= 3,500 B`, `description` and `manual: true` frontmatter only, ASD-STE100).
* **Proposed Changes:** Define the read-only two-stage `/hyperplan` workflow: Round 0 `/map` digest, Stage 1 parallel scouts writing redacted YAML claims to `.srx/runs/<run_id>/stage1/`, synthesis into `decision-brief.md` and `proposed-plan-ops.yaml`, Stage 2 blind cold audit excluding `stage1/` raw logs, `SingleSessionDegraded` plus `AvailabilityHold` fallback when subagents are unavailable, and explicit human confirmation before any `plan/` write.

##### 2. `.agents/doors/brainstorm.md` (Create)
* **Type / Scope:** Canonical Dev Plane door template (`<= 3,500 B`, `description` and `manual: true`).
* **Proposed Changes:** Define the read-only interactive ideation workflow that probes scope and hands off to `/hyperplan` or formal drafting without writing repository files.

##### 3. `.agents/doors/map.md` (Create)
* **Type / Scope:** Canonical Dev Plane door template (`<= 3,500 B`, `description` and `manual: true`).
* **Proposed Changes:** Define the read-only codebase and dependency mapping door writing `.srx/runs/<run_id>/map.yaml`. Forbid generating or modifying `AGENTS.md` files.

##### 4. `.agents/doors/scout.md` (Modify)
* **Type / Scope:** Existing Dev Plane door template.
* **Proposed Changes:** Replace stale `research/catalog.json` on line `16` with `research/catalog.yaml`.

##### 5. `.agents/hooks.yaml` (Modify)
* **Type / Scope:** Canonical Antigravity `PreToolUse` hook config.
* **Proposed Changes:** Replace legacy `./scripts/flow.sh hook-guard --runtime antigravity` on line `6` with `cargo xtask flow hook-guard --runtime antigravity` (`FLW-SWM-04`).

##### 6. `crates/srx-flow/src/guard.rs` (Modify)
* **Type / Scope:** Pure-Rust (`std`-only) Dev Plane guard module plus unit tests.
* **Proposed Changes:** Add an optional `SRX_FLOW_READONLY=1` check that denies write and edit tool invocations during read-only planning doors while permitting read-only paths and `.srx/runs/` writes (`FLW-SWM-04`).

##### 7. `crates/srx-flow/src/doors.rs` and `crates/srx-flow/src/main.rs` (Modify)
* **Type / Scope:** Pure-Rust (`std`-only) door renderer, CLI, and unit tests.
* **Proposed Changes:** Add opt-in `cargo xtask flow aliases install` writing strictly generic user-home alias files stamped `<!-- srx:alias:generated -->` without overwriting unmarked user files (`FLW-SWM-02`, `FLW-SWM-03`). Render and verify all `12` doors (`72` projected files across `.agents/skills/`, `.claude/commands/`, `.gemini/commands/`, `.opencode/commands/`, `.cursor/commands/`).

##### 8. `crates/srx-docgen/src/scan.rs`, `crates/srx-docgen/src/render.rs`, and `crates/srx-docgen/src/check.rs` (Modify)
* **Type / Scope:** Pure-Rust (`std`-only) doc sync generator and checker.
* **Proposed Changes:** Register a derived `agent_doors_summary` sync block scanning `.agents/doors/*.md` sorted by stem and reading `description:` frontmatter so `.agents/README.md` and `design/workflows.md` stay synced (`FLW-SWM-01`).

##### 9. `.srx/ste-glossary.toml` and `specs/README.md` (Modify)
* **Type / Scope:** Controlled vocabulary and unified configuration map.
* **Proposed Changes:** Declare Technical Names (`TN`) `hyperplan`, `AvailabilityHold`, `PlanOp`, and `AgentMode` in `.srx/ste-glossary.toml` and `specs/README.md` §5. Register `~/.config/srx/config.toml` `[aliases]`, `[presets.<name>]`, and `[roles]` under `ConfigLayer::UserGlobal` in `specs/README.md` §6.

##### 10. `.agents/README.md` and `design/workflows.md` (Modify)
* **Type / Scope:** Canonical Dev Plane documentation and graduation map.
* **Proposed Changes:** Replace hardcoded *"Nine front-door command templates"* and the 9-row door table with `<!-- srx:sync:start:agent_doors_summary -->` blocks reflecting `12` doors, and add `v0.0.1 -> v0.1.0/v0.2.0` graduation rows.

##### 11. `design/oh-my-opencode-slim/README.md` (Create)
* **Type / Scope:** 12-section clean-room `MIT` `Supersede` dossier.
* **Proposed Changes:** Document `alvinunreal/oh-my-opencode-slim`: 6+2 role compression, dynamic `councillor-*` seats, `Observer`, `codemap.md`, `/interview`, `/preset`, `_modelArray` fallback chains, and Rust `oh-my-opencode-companion` monitor, following Sharbh's `## How Sharbh Surpasses or Uses This` structure.

##### 12. `design/omo/README.md`, `design/sharbh.md`, `design/roadmap.md`, and `design/INDEX.md` (Modify)
* **Type / Scope:** Design dossiers, concept brief, release roadmap, and master index.
* **Proposed Changes:** Expand `design/omo/README.md` to document all 13 `OmO` agents (`Sisyphus`, `Hephaestus`, `Sisyphus-Junior`, `Atlas`, `Prometheus`, `Metis`, `Momus`, `Oracle`, `Explore`, `Librarian`, `Multimodal-Looker`, `Frontend-UI-UX-Engineer`, `Kibitzer`) and align stale `MIT OR Apache-2.0` strings to `MIT`. Reconcile `design/sharbh.md:92` with `A3`/`B2`, reconcile `design/roadmap.md:50, 73, 145-148, 195` (`0F` `srx-index` and frozen `7`-table `srx-audit.db`), and sync `FF-*` bounds in `design/INDEX.md`.

##### 13. `features/orchestration.md`, `features/plan.md`, `features/freeze.md`, `features/matrix.md`, and `features/README.md` (Modify)
* **Type / Scope:** Product capability specifications and freeze ledger.
* **Proposed Changes:** Document the five-command lifecycle, 6+2 functional roles, two-stage blind default plus opt-in `v0.2.0` `--council` firewall, and `PlanProposalBatch` (`0x0133`). Unify `FF-023` `/goal` into `/loop` (`v0.2.0`), reconcile `FF-017` `srx-index` (`0F` vs `v0.2.0`), append `FF-132+` rows in `features/freeze.md`, fix stale `./scripts/track.sh` and `MIT OR Apache-2.0` in `features/matrix.md`, and update `FF-*` bounds across `features/README.md`, `features/matrix.md`, and `features/freeze.md`.

##### 14. `specs/proto.md`, `specs/kernel.md`, `specs/agent.md`, `specs/sandbox.md`, and `specs/surfaces.md` (Modify)
* **Type / Scope:** Normative crate specifications (zero 10th spec file).
* **Proposed Changes:** Record `PlanProposalBatch` (`0x0133`), `CapFlags::SWARM_V1` (bit `16`), `#[non_exhaustive]` `NodeKind`, `inv-9b-plan-explore-write-tools`, `SkillStub.manual_only`, `UserGlobal` `[aliases]`/`[presets.<name>]`/`[roles]`, unified `refs/sharbh/wiki/<branch-slug>` across `specs/agent.md`, `srx-agent` to `srx-index` IPC-only boundary (`0x0800..=0x08FF`), and `v0.2.0` push `ProviderRelay` DAG/council panes.

##### 15. `adr/0006-transport.md` and `adr/0007-sandbox.md` (Modify)
* **Type / Scope:** Architecture decision addenda (zero `ADR-0009`).
* **Proposed Changes:** Append concise notes referencing `PlanProposalBatch` (`0x0133`), IPC-only `/map` (`0x0800..=0x08FF`), and tightened `inv-9b-plan-explore-write-tools`.

##### 15b. `research/catalog.yaml` and `research/orchestration.md` (Modify)
* **Type / Scope:** Verified literature catalog and domain brief.
* **Proposed Changes:** Add primary Operations Research Swarm Intelligence references (MMAS, RCPSP, Quorum Sensing, Contract-Net, Tabu Search, ABC, UCB1) and sync with `cargo xtask research sync` and `cargo xtask research check`.

#### Phase 2 — `v0.1.0` Freeze-Safe Product Runtime (Zero 45th Crate, Zero `srx-audit.db` `ALTER TABLE`)

##### 16. `crates/srx-proto/src/plan.rs`, `crates/srx-proto/src/version.rs`, and `crates/srx-proto/src/ipc.rs` (Modify)
* **Type / Scope:** Wire-protocol types (`no_std`-compatible).
* **Proposed Changes:** Add `PlanProposalEntry` (`expected_blake3: Option<ContentDigest>`, `op: PlanOp`, optional initial `epic`, `priority`, `depends_on`, `labels`, `ext_toml`, `body_markdown`) and `PlanProposalBatch` (`entries`, `tainted_sources: Vec<ContentDigest>`, `bundle_blake3: ContentDigest`) under `rpc_kind::PLAN_PROPOSE` (`0x0133`). Allocate `CapFlags::SWARM_V1 = 1 << 16`. Define `RpcEnvelope::ext_bytes` TLV tags for `(trace_id, parent_span_id, campaign_id, run_id)`.

##### 17. `crates/srx-policy/policies/baseline.cedar` (Modify)
* **Type / Scope:** Fail-closed `Cedar` policy baseline plus policy tests.
* **Proposed Changes:** Add `inv-9b-plan-explore-write-tools` forbidding `CallMcp`, `InvokeTool`, `CallA2a`, and `EgressHttp` in `Plan` and `Explore` mode when `context.actionRisk != "ReadOnly"`, keeping one upfront `ApprovalReceipt`-scoped single-hop credential-free `NetworkRead` exception for Lane-C External Scouts (`V-SWM-01`, `V-SWM-07`).

##### 18. `crates/srx-agent/src/prompt.rs`, `crates/srx-agent/src/types.rs`, and `crates/srx-agent/src/runtime.rs` (Modify)
* **Type / Scope:** Agent prompt assembler, role registry, and `v0.1.0` command execution.
* **Proposed Changes:** Add `manual_only: bool` on `SkillStub` so `PromptAssembler::assemble` excludes manual slash commands from Zone 0 `<= 8` inline stubs (`0` tokens). Register the central slash-command table and 6+2 functional role descriptors (`Observer` and `Council` disabled by default). Implement `v0.1.0` read-only `/hyperplan` (two-stage blind default, Lane-C `CAS` stubs, `SecretMatcher`), `/map` (`Partial` `Tree-sitter` + `WorkspaceSearch` fallback pre-`0F`, `0x0800..=0x08FF` IPC post-`0F`), and `AirgapLocal` `AvailabilityHold` tagging (`V-SWM-04`).

##### 19. `crates/srx-kernel/src/plan.rs`, `crates/srx-kernel/src/dag.rs`, and `crates/srx-kernel/src/breaker.rs` (Modify)
* **Type / Scope:** Pure in-memory control plane (`K-INV-15`).
* **Proposed Changes:** Validate `PlanProposalBatch` atomically with Tarjan SCC cycle detection and disjoint file-ownership glob checks. Mark `NodeKind` `#[non_exhaustive]`. Enforce atomic pre-call `spend_reservations` checks and `AttemptCap` scoped as `swarm:<run_id>:<phase>` on the frozen `7`-table `srx-audit.db` schema (`V-SWM-03`, `V-SWM-05`).

##### 20. `crates/srx/src/main.rs` and `crates/srx-tui/src/app.rs` (Modify)
* **Type / Scope:** CLI and TUI command dispatch plus `v0.1.0` batch approval UX.
* **Proposed Changes:** Wire canonical slash-command dispatch and CLI flags (`--dry-run`, `--json`, `--epic`, `--budget`, `--max-rounds`) plus an interactive `PlanProposalBatch` diff review flow (`apply all`, `select/edit`, `discard`) showing `tainted_sources` and `DeclassificationReceipt` confirmation.

#### Phase 3 — `v0.2.0` Full Swarm Lifecycle, Opt-In `--council`, Persistent `/loop`, `/work`, and Live UI

##### 21. `crates/srx-agent/src/runtime.rs` and `crates/srx-kernel/src/dag.rs` (Modify)
* **Type / Scope:** Autonomous swarm orchestration, opt-in `--council`, OR control primitives, and `UserGlobal` config loader.
* **Proposed Changes:** Implement `/work` multi-task DAG fan-out (`ResourceLeaseBroker` concurrency clamp `min(3, free_ram_gb / 4)`, `file_edit_intents`), unify `FF-023` `/goal` into persistent fresh-context `/loop` (Failure-Digest Handoff, mandatory `Bucket D` `--verify` gate, persisted `GoalLoopGuard`/`LoopThrashGuard`), implement opt-in `--council` two-round Debate-to-Artifact Firewall (`verify_receipts.ext_jcs` logging `input_cas_digests` and `excluded_debate_digests`, serialized local VRAM under `V-LLM-12`), opt-in `Observer`, five zero-LLM OR control primitives (`StigmergyTrails`, `RcpspScheduler`, `QuorumGate`, `ContractNetScorer`, `TabuMemory`, `Ucb1Router` plus ABC abandonment), and `ConfigLayer::UserGlobal` `[presets.<name>]` + `[aliases]` loader rejecting `.srx/config.toml` (`ConfigWeakenDenied`) (`V-SWM-02`, `V-SWM-05`, `V-SWM-06`, `V-SWM-07`, `V-SWM-08`).

##### 22. `crates/srx-kit/src/lib.rs`, `crates/srx-tui/src/app.rs`, and `crates/srx-ui` (Modify)
* **Type / Scope:** Shared UI models, TUI, and Desktop DAG/council panes.
* **Proposed Changes:** Drive live DAG and `--council` progress views strictly from push `ProviderRelay` (`OSC 7501` / `AdeSpanEvent`, `K-INV-16` lossy backpressure) with zero SQLite polling loops, keeping `srxd < 50 MB` idle RSS.

##### 23. `.agents/doors/work.md` and `.agents/doors/loop.md` (Create in `v0.2.0`)
* **Type / Scope:** Graduated Dev Plane doors (`<= 3,500 B`).
* **Proposed Changes:** Add thin `/work` and `/loop` bootstrap shims calling the native `v0.2.0` `srx` runtime commands. Project `/loop` under `.claude/commands/srx/loop.md` (`/srx:loop`) on Claude Code to avoid built-in shadowing.

---

### Verification Plan

* **Compilation / Build:** `cargo check --workspace`, `cargo check --no-default-features -p srx-proto`.
* **Static Analysis & Linting:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo xtask flow agents check`, `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask validate`.
* **Unit Tests:** `cargo test --workspace` covering `SkillStub.manual_only` Zone 0 caps, `SRX_FLOW_READONLY=1`, `UserGlobal` `[aliases]`/`[presets]` validation (depth `<= 1`, zero cycles, reserved command protection, `ConfigWeakenDenied`), `PlanProposalBatch` Tarjan SCC validation, and `agent_doors_summary` docgen sync.
* **E2E / Integration (`Bucket D`, two-halves negative detectors required):**
  * `FLW-SWM-01`: `12`-door render (`72` files) passes zero-drift, `<= 3,500 B`, zero forbidden tokens, and synced `agent_doors_summary`.
  * `FLW-SWM-02`: `find_orphans` and `guard.rs` reject repo-committed alias files and undeclared frontmatter keys.
  * `FLW-SWM-03`: `cargo xtask flow aliases install` writes only stamped user-home files and refuses to overwrite unmarked user files.
  * `FLW-SWM-04`: `SRX_FLOW_READONLY=1` denies write/edit hooks; `.agents/hooks.yaml` runs `cargo xtask flow hook-guard` with zero `.sh` script.
  * `V-SWM-01`: `/hyperplan` blocks disk, `plan/**`, and write MCP/tool actions via `Cedar` Invariants `9` and `9b`, emitting only `PlanProposalBatch`.
  * `V-SWM-02`: Blindness canary `CANARY-DEBATE-R2-XYZ` injected into `--council` transcript yields zero occurrences in cold audit prompt and `input_cas_digests`.
  * `V-SWM-03`: Spend, attempt, and iteration caps persist across daemon restart and worktree revert; `table_count() == 7` and `trigger_count() == 14` hold.
  * `V-SWM-04`: Under `AirgapLocal`, `/map` succeeds offline (`Partial` pre-`0F`, full post-`0F`) and `/hyperplan` sets `availability_hold = 1` without tripping `SystemicFaultStreak`.
  * `V-SWM-05`: `/work` rejects cyclic DAGs, enforces single-active leases, and serializes overlapping file-ownership globs.
  * `V-SWM-06`: `/loop` spawns fresh `SessionId` per iteration with bounded Failure-Digest Handoff, rejects missing `--verify` gate, and halts on `LoopThrashGuard` (`3` identical error hashes or `4` edit-revert cycles) or `MAX_STALLS = 3`.
  * `V-SWM-07`: Tainted web scout output stays `UntrustedExternal`, passes `SecretMatcher` (`K-INV-12`), requires `DeclassificationReceipt`, and rejects repo-scoped `[aliases]` / `[presets]` (`ConfigWeakenDenied`).
  * `V-SWM-08`: Deterministic OR swarm tests confirm MMAS trail decay and `[tau_min, tau_max]` clamping, RCPSP LFT critical-path dominance over FIFO under RAM caps, Quorum Sensing early-exit at `>= 2/3` agreement, Tabu Tenure blocking repeated failed neighborhoods with Aspiration override on strictly higher `Bucket D` pass count, and UCB1 plus ABC abandonment at `MAX_STALLS = 3` with `srx-audit.db` `table_count() == 7`.
* **Test Coverage Requirement:** Every security, policy, redaction, blindness, and cap detector must pass two-halves testing (fail on a planted fault fixture, pass on a clean fixture).

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
