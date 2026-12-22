# Plandex (`plandex-ai/plandex`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [plandex-ai/plandex](https://github.com/plandex-ai/plandex)
* **Access & License:** Open-source, **MIT** *(not `AGPL`; Plandex Cloud wound down starting October 3, 2025; repo remains open for local/self-hosted BYOK)*
* **Language / Stack:** Go CLI + local Go REST server (60+ endpoints), `Docker Compose` + `PostgreSQL`, `Tree-sitter` project maps (30+ languages)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Plandex** (`plandex-ai/plandex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `plandex-ai/plandex` | SPDX `MIT` | release `cli/v2.2.1` | stars `15,937` | pushed `2025-10-03` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Plandex (`cli/v2.2.1`) is an `MIT`-licensed Go terminal coding engine designed for large multi-file software engineering tasks. Its signature innovation—a cumulative diff review sandbox—isolates AI edits until developers inspect, branch, rewind, or selectively apply them.

* **Cumulative diff review sandbox:** Quarantines multi-file LLM edits inside a staging sandbox separate from working files until explicitly reviewed and applied.
* **Selective apply, rewind, and branching:** Lets developers inspect cumulative diffs, cherry-pick hunks/files, branch alternative plans, or rewind execution states cleanly.
* **`Tree-sitter` project maps (30+ languages):** Extracts classes, signatures, and imports to index large repositories (upstream cites 20M+ token repos) and load targeted slices into an effective context window up to 2M tokens.
* **Configurable model packs:** Pairs different models per role (for example `Claude` for planning and another provider or local `Ollama` for coding/summarization) via JSON model packs.
* **Multi-provider `BYOK` support:** Connects to `Anthropic`, `OpenAI`, `Google AI Studio`/`Vertex`, `Azure`, `AWS Bedrock`, `DeepSeek`, `Perplexity`, and local `Ollama`.
* **Graduated autonomy levels:** Runs from step-by-step confirmation through full-auto command execution and automated build/test debugging loops.
* **Interactive REPL:** Provides fuzzy auto-complete, plan versioning, command shortcuts, and streaming status inside the terminal.
* **Client-server Go architecture:** Splits the terminal CLI from a local Go REST server exposing 60+ HTTP endpoints backed by `PostgreSQL` inside `Docker Compose`.
* **License clarification (`MIT`, not `AGPL`):** Official repository license is permissive `MIT`; Plandex Cloud wound down in October 2025 while local/self-hosted mode stays open.
* **Low post-cloud momentum:** Last pushed commit matches the October 3, 2025 cloud wind-down (`cli/v2.2.1`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary Go `plandex` CLI (`tell`, `diff`, `apply`, `rewind`, `branch`, `repl`) talking to local server. |
| TUI | Partial | Interactive REPL with fuzzy completion and streaming status; no full-screen IDE TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | Terminal-only workflow with no native IDE extension. |
| Web | None | Hosted Plandex Cloud wound down in October 2025; no active SaaS web app. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Self-host stack:** Local deployments run `Docker Compose` bringing up the Go API server plus `PostgreSQL` storage before the CLI connects.
* **Autonomy settings:** Built-in config modes toggle granular human confirmation versus full-auto execution and automatic debug retries on failing shell commands.
* **Model pack selection:** Built-in and custom JSON model packs assign distinct models to planner, coder, builder, and summarizer stages.
* **External protocol gap:** Lacks verified upstream native `MCP` or `ACP` servers (mostly community patches/forks).

---

## Architecture

```mermaid
flowchart LR
  Dev["Developer CLI / REPL (Go)"] --> API["Local Go REST Server (60+ Endpoints)"]
  API --> PG["PostgreSQL (via Docker Compose)"]
  API --> TS["Tree-sitter Project Maps (30+ Languages)"]
  API --> Pack["Model Packs (Claude / OpenAI / DeepSeek / Ollama)"]
  API --> Stage["Cumulative Diff Review Sandbox"]
  Stage --> Apply["Selective Apply / Rewind / Branch"]
```

* Requiring `Docker Compose`, `PostgreSQL`, and a 60-endpoint Go REST server just to stage multi-file edits creates heavy operational friction for solo local developers.

---

## Release Notes and Evolution

* **Release snapshot (`cli/v2.2.1`, pushed `2025-10-03`):** `plandex-ai/plandex` (`15,938` stars, permissive `MIT` license) delivers a Go CLI, 60+ endpoint REST server, `Docker Compose` + `PostgreSQL`, and `Tree-sitter` project maps (30+ languages).
* **Cloud wind-down (October 3, 2025):** Hosted Plandex Cloud wound down starting October 3, 2025; the `MIT` repository stays open for local/self-hosted BYOK usage with no subsequent pushes after `2025-10-03`.
* **Multi-provider and sandbox focus:** Supports cumulative diff review staging, selective apply, plan branching, rewinding, and role-based JSON model packs.
* **Release-history note:** Detailed per-tag changelog diffs before `cli/v2.2.1` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Command / Layer | Scope | Behavior | Sharbh Mapping (`srx-vcs` / `srx-agent`) |
| --- | --- | --- | --- |
| `plandex tell` / `repl` | CLI / REPL | Interactive multi-file task loop | `srx` CLI + `srx-tui` |
| `plandex diff` / `apply` | Diff sandbox | Inspects & cherry-picks staged edits | `srx-vcs` CoW worktree + Refinery |
| `plandex rewind` / `branch` | History | Rewinds or forks plan states | `ChangeId` + `HolisticCheckpoint` (`ADR-0002`) |
| JSON model packs | Role routing | Assigns planner/coder/builder models | `srx-llm` role routing (`ADR-0006`) |
| Autonomy modes | Execution | Step confirm vs. full-auto debug | `Cedar` + OS sandbox gates |
| `Tree-sitter` maps | Indexing | 30+ language structural signatures | `srx-index` (`Tree-sitter` + `SCIP`) |
| `Docker Compose` + `PostgreSQL` | State backend | Stores plans & staging buffers | Single-writer `srx-kernel.db` (`specs/kernel.md`) |

* **Protocol gap:** Upstream lacks verified native `MCP` or `ACP` server parity.

---

## Developer Workflow Analysis

1. **Boot local stack:** A developer starts `Docker Compose` to run the Go REST server (60+ endpoints) and `PostgreSQL`.
2. **Load project map:** `Tree-sitter` indexes classes, signatures, and imports across 30+ languages into targeted context slices.
3. **Select model pack and autonomy:** Operators pick role-based JSON model packs (`Anthropic`, `OpenAI`, `DeepSeek`, `Ollama`, and peers) and confirmation vs. full-auto mode.
4. **Stage multi-file edits:** `plandex tell` or `repl` writes proposed changes into the cumulative diff review sandbox without mutating the working tree.
5. **Review, branch, or apply:** Developers run `diff`, cherry-pick files/hunks via `apply`, `branch` alternatives, or `rewind` failed states.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `15,938` GitHub stars, release `cli/v2.2.1`, pushed `2025-10-03`, license `MIT`.
* **Context claims:** Upstream advertises indexing 20M+ token repos via `Tree-sitter` maps with effective ~2M token working contexts; Sharbh has not independently reproduced those limits.
* **Daemon weight:** `Go` server + `Docker Compose` + `PostgreSQL` exceeds Sharbh's `<50 MB` idle pure-Rust `srxd` budget substantially.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy local infrastructure:** Demands `Docker Compose` and `PostgreSQL` just to maintain plan state and diff staging on one developer laptop.
* **Stalled post-cloud maintenance:** No upstream pushes recorded after `2025-10-03`, leaving provider adapters, security updates, and protocol standards aging.
* **Missing native `MCP`/`ACP`:** Lacks first-class `MCP` tool server/client parity and `ACP v2` IDE interoperability.
* **Zero OS kernel sandboxing:** Automated debugging executes shell commands without `Landlock`, `seccomp`, Seatbelt, or microVM containment.
* **Disconnected staging state:** Staging buffers sit inside `PostgreSQL` outside Git object storage, audit ledgers, and DB-branch checkpoint manifests.

---

## SWOT Analysis

* **Strengths:** Signature cumulative diff review sandbox, selective apply/rewind/branch, `Tree-sitter` maps (30+ languages), role-based model packs, and `MIT` license (`15,938` stars).
* **Weaknesses:** Heavy `Docker Compose` + `PostgreSQL` + Go server requirement, stalled maintenance after `2025-10-03`, missing native `MCP`/`ACP`, and zero OS kernel sandbox.
* **Opportunities:** Cumulative diff staging maps naturally onto Sharbh's CoW worktrees, `ChangeId` stacks, and single-writer SQLite WAL (`ADR-0002`, `specs/kernel.md`).
* **Threats:** Aging unmaintained provider adapters and post-cloud abandonment increase drift and security risk for self-hosted teams.

---

## Competitive Positioning and TCO

| Dimension | Plandex (`cli/v2.2.1`) | Sharbh `srx-vcs` / `srx-kernel` Target |
| --- | --- | --- |
| Primary runtime | Go CLI + 60-endpoint server + `PostgreSQL` | Pure Rust `srxd` + SQLite WAL (`specs/kernel.md`) |
| Local setup cost | Requires `Docker Compose` + Postgres | Single native binary (`<50 MB` target) |
| Diff staging | Postgres staging sandbox | CoW `clonefile`/`FICLONE` worktrees |
| Maintenance health | No pushes after `2025-10-03` | Active `MIT` development |
| Protocols | No native `MCP` or `ACP` | Native `MCP` (`rmcp`) + `ACP` (`ADR-0006`) |
| Execution sandbox | None (host shell debug loop) | OS sandbox + `Cedar` + `srx-oracle` |

* **Operational TCO:** Dropping `Docker Compose` and `PostgreSQL` cuts laptop setup time, idle memory, and stale-adapter upkeep.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Refactoring engineer:** Wants multi-file LLM edits quarantined in a cumulative diff sandbox before touching working files.
* **Cost-conscious team:** Wants role-based model packs mixing planning and local coding models (`Ollama`) to control spend.
* **Platform engineer:** Wants maintained `MCP`/`ACP` support and single-binary local state instead of `Docker Compose` + `PostgreSQL`.
* **Switching costs:** Low; migrating off Plandex's stalled `cli/v2.2.1` release requires no SaaS export because local repositories remain standard Git.

---

## STRIDE Threat Model

| Category | Risk in Plandex (`cli/v2.2.1`) | Mitigation in Sharbh (`srx-vcs`) |
| --- | --- | --- |
| **Spoofing** | Local REST server lacks capability-token auth | Partitioned UDS + OS peer creds + cap token |
| **Tampering** | Full-auto debug edits working tree unchecked | CoW worktree staging + Refinery apply |
| **Repudiation** | Staging buffers live outside Git/audit logs | `ChangeId` history + `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | Multi-provider BYOK keys exposed to host shell | Scoped `srx-llm` transport + secret redactor |
| **Denial of Service** | Stuck auto-debug loop burns API budget | Persistent fault and spend circuit breakers |
| **Elevation of Privilege** | Zero OS sandbox on automated shell commands | Seatbelt / Landlock / `Cedar` isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Postgres / Docker unavailable | CLI cannot stage edits | Medium | Server connection error | Embedded SQLite WAL (`srx-kernel.db`) |
| Unmaintained provider adapter | API call fails post-`2025-10-03` | Medium | HTTP schema error | Active `srx-llm` router (`ADR-0006`) |
| Unsandboxed auto-debug shell | Unintended host file damage | High | Missing sandbox policy | Enforce kernel isolation + `Cedar` |
| Disconnected staging buffer | Lost undo state on crash | Medium | DB/Git mismatch | Two-phase `HolisticCheckpoint` (`ADR-0002`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers on large multi-file refactors who want AI edits quarantined before files change. Platform and security teams avoid it post-`2025-10-03` over stalled upkeep and heavy `Docker Compose` plus `PostgreSQL` setup. |
| **Positioning & Messaging** | Positions as an `MIT` Go engine for large multi-file plans with `Tree-sitter` maps (`30+` languages) and a cumulative diff review sandbox. Messages cost control via role-based JSON model packs that mix frontier APIs with `Ollama`. |
| **Distribution & Acquisition Channels** | Built wide top-of-funnel reach on GitHub (`15,937` stars at `cli/v2.2.1`) before Plandex Cloud wound down on October 3, 2025. Self-hosted engineers still discover the `MIT` repository for local `BYOK` usage. |
| **Pricing, Packaging & Monetization** | Hosted Plandex Cloud SaaS wound down starting October 3, 2025, leaving the `MIT` Go CLI and `Docker Compose` stack free (`$0`) with `BYOK`. Historical cloud tier prices and revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve local setup: boot `Docker Compose` with `PostgreSQL` and the `60+`-endpoint Go server, pick JSON model packs, and run `plandex tell`, `diff`, `apply`, and `rewind`. Adoption stalls without active upstream releases. |
| **Ecosystem, Partnerships & Moats** | Connects across `Anthropic`, `OpenAI`, `Vertex`, `Bedrock`, `DeepSeek`, `Perplexity`, and `Ollama` without provider lock-in. Absent native `MCP` or `ACP` support limits ecosystem integration after the cloud wind-down. |
| **Retention, Expansion & Risks** | Standard Git repos keep switch friction low. Key risks include stale post-`2025-10-03` model adapters, heavy Postgres laptop footprint, unsandboxed auto-debug shells, and staging buffers disconnected from Git audit logs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target stalled `plandex` (`cli/v2.2.1`) users tired of local `Docker Compose` + `PostgreSQL` upkeep, unmaintained adapters since `2025-10-03`, or absent `MCP` and `ACP` support.
* **Migration & proof-of-value motion:** Keep cumulative diff review and role routing inside one `<50 MB` pure-Rust `srxd` binary via `srx-vcs` CoW worktrees (`clonefile`/`FICLONE`) and `ChangeId` stacks. Unify `HolisticCheckpoint` on SQLite WAL `srx-kernel.db` (`ADR-0002`, `specs/kernel.md`) with `srx-index`, `srx-llm` (`ADR-0006`), `rmcp`, and `ACP`.
* **Counter-messaging:** Keep multi-file diff review, branch, and rewind without `Go`, `Docker`, or `PostgreSQL`, backed by active `MIT` code, `Cedar` OS sandboxing, and `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Cumulative diff review sandbox** protects working trees during large multi-file refactors with selective apply, plan branching, and rewinding.
* `Tree-sitter` structural maps and role-based model packs curb token waste across large codebases.
* Permissive `MIT` license makes the workflow design cleanly inspectable.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust staging sandbox (`srx-vcs`):** Reimplements cumulative diff staging with APFS `clonefile` / Linux `FICLONE` CoW worktrees, shadow-Git pre-turn trees, `ChangeId`-keyed history, and two-phase `HolisticCheckpoint` manifests on single-writer `SQLite` WAL (`srx-kernel.db`)—zero `Go`, `Docker`, or `PostgreSQL` ([ADR-0002](../../adr/0002-crdt.md), [specs/kernel.md](../../specs/kernel.md)).
* **In-process diff and Refinery apply:** Surfaces staged worktree diffs directly inside Sharbh's `ropey` + `Tree-sitter` editor for selective hunk/file apply and sequential Refinery verify-before-merge gating.
* **Complete isolation and protocol stack:** Pairs `srx-index` (`Tree-sitter` + `SCIP`/`PageRank`) and `srx-llm` routing with native `MCP` (`rmcp`), `ACP`, OS-level `srx-sandbox`, and `srx-oracle` blind holdouts ([ADR-0006](../../adr/0006-transport.md)).

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Docker Compose` or `PostgreSQL` requirement just to stage local edits.
* No stalled post-cloud Go codebase lacking `MCP`, `ACP`, and kernel sandboxing.
* No disconnected staging buffers outside SQLite session history, audit logs, and DB branch checkpoints.

---

## Primary Sources

* [plandex-ai/plandex GitHub repository](https://github.com/plandex-ai/plandex)
* [plandex-ai/plandex releases (cli/v2.2.1)](https://github.com/plandex-ai/plandex/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
