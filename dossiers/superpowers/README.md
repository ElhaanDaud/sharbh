# Superpowers (`obra/superpowers`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [obra/superpowers](https://github.com/obra/superpowers)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Agent-agnostic **Markdown procedural skills** (`SKILL.md`) + lightweight shell hook scripts
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Superpowers (`obra/superpowers`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `obra/superpowers` | SPDX `MIT` | release `v7.1.0` | stars `341,549` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Superpowers (`obra/superpowers`, `v7.1.0`, created by Jesse Vincent) codifies senior engineering habits into composable Markdown playbooks constraining agents through **`Brainstorming -> Planning -> TDD -> Subagent-Driven Execution -> Two-Stage Review`**.

* **v7 revamped Socratic brainstorming:** Blocks immediate coding on ambiguous requests—forces codebase reads, focused single-choice questions, trade-off analysis, and approved design docs first.
* **Strict `RED-GREEN-REFACTOR` TDD:** Discards or flags any production code written before its corresponding failing test captures the expected failure (`Red`).
* **`subagent-driven-development` skill:** Spins up fresh, isolated subagents per plan task so one bloated main context window never suffers attention rot.
* **Isolated Git worktrees:** Moves feature implementation out of the primary checkout into dedicated per-task Git worktrees.
* **Two-stage review gate:** Separates **Spec Compliance Review** (matches requirements exactly) from **Code Quality Review** (patterns, safety, maintainability, tests) before merge.
* **Agent-agnostic Markdown playbooks:** Installs cleanly into `Claude Code`, `Cursor`, `Codex CLI`, and `Gemini CLI` using pure structured prompts and lightweight hooks.
* **Explicit failure-first evidence:** Demands visible failing test output before accepting a minimal `Green` implementation and refactoring pass.
* **Anti-big-bang decomposition:** Breaks plans into bite-sized atomic tasks suitable for single fresh subagent turns.
* **Zero runtime lock-in:** Requires no proprietary cloud daemon or SaaS subscription (`MIT`).
* **Massive community adoption:** One of the highest-starred open-source agent-methodology repositories (`341,021` GitHub stars at `v7.1.0`).

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Indirect (plugin) | Loaded as slash commands/skills inside host CLI agents (`Claude Code`, `Codex`, `Gemini`). |
| TUI | Not shipped | Runs inside host agent terminals. |
| Desktop GUI | Not shipped | No standalone desktop app. |
| IDE | Skill / plugin | Compatible with `Cursor`, `Claude Code` IDE integrations, and Markdown skill loaders. |
| Web | Not shipped | Docs/repo only; no hosted workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core skill names:** `brainstorming`, `writing-plans`, `using-git-worktrees`, `test-driven-development`, `subagent-driven-development`, `requesting-code-review`.
* **Hook mechanism:** Lightweight shell hooks trigger session-start skill reminders across macOS/Linux agent runtimes.
* **Community ports:** Widely adapted into `Claude Code` plugins, `Cursor` rules, `AGENTS.md` templates, and multi-agent orchestrators.

---

## Architecture

```mermaid
flowchart LR
    Idea["User Feature Request"] --> Brain["v7 Socratic Brainstorming (Design Approval)"]
    Brain --> Plan["Atomic Task Plan + Git Worktrees"]
    Plan --> Sub["subagent-driven-development (Fresh Context)"]
    Sub --> TDD["Strict RED to GREEN to REFACTOR TDD"]
    TDD --> Rev1["Stage 1: Spec Compliance Review"]
    Rev1 --> Rev2["Stage 2: Code Quality Review"]
    Rev2 --> Merge["Merge Complete"]
```

---

## Release Notes and Feature Evolution

* **`v7.1.0` (`pushed 2026-12-18`, `341,021` stars, `MIT`):** Shipped revamped v7 Socratic brainstorming, strict `RED-GREEN-REFACTOR` TDD skills, `subagent-driven-development` fresh-context dispatch, isolated Git worktree playbooks, and two-stage Spec Compliance plus Code Quality review gates.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Skill / Hook / Root | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Core workflow skills** | `brainstorming`, `writing-plans`, `using-git-worktrees` | Enforces design approval and worktree isolation | `srx-flow` `.agents/skills/` + `srx-vcs` |
| **TDD and execution skills** | `test-driven-development`, `subagent-driven-development` | Requires failing `Red` output and fresh subagents | `srx-oracle` blind `Red -> Green` gate |
| **Review skill** | `requesting-code-review` | Splits Spec Compliance from Code Quality review | EGM two-stage cold review |
| **Host plugin roots** | `Claude Code`, `Cursor`, `Codex CLI`, `Gemini CLI` | Installs Markdown playbooks and slash commands | Canonical `.agents/` 6-runtime sync |
| **Session hooks** | Shell startup hook scripts | Reminds host agents to load skill rules | Typed `srx-kernel` + `Cedar` policy |

---

## Developer Workflow Analysis

1. **Socratic brainstorm:** Developer submits a feature request; the agent reads code, asks focused questions, and requests design approval first.
2. **Plan and isolate:** Developer approves an atomic task plan; the `using-git-worktrees` skill moves work into a dedicated Git worktree.
3. **Fresh TDD loop:** `subagent-driven-development` spawns one fresh subagent per task to execute strict `RED-GREEN-REFACTOR` checks.
4. **Two-stage review:** Separate Spec Compliance and Code Quality passes inspect the diff before merge.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v7.1.0` holds **`341,021` GitHub stars** with active commits pushed `2026-12-18`.
* **Stage structure:** Enforces `5` sequential lifecycle phases culminating in a `2`-stage review gate (`spec-compliance` then `code-quality`).
* **Measured compliance ceiling:** Upstream publishes no quantitative adherence rate proving stressed or smaller LLMs never skip `Red` tests (`unmeasured` prompt-only bypass rate vs. cryptographic oracle gating).

---

## Architectural Trade-offs, Security & User Pain Points

* **Prompt-compliance ceiling:** Markdown skills and advisory hooks cannot stop smaller or context-pressured models from skipping failing tests, writing vacuous assertions, or touching `main` directly.
* **Zero cryptographic `Red -> Green` attestation:** Cannot prove a test genuinely failed for the intended reason before implementation, or that the coding agent avoided weakening assertions to pass.
* **Shell hook portability & privilege risk:** Shell scripts behave unevenly across macOS/Linux shells and run with full host user privileges outside sandboxes.
* **Subagent token multiplication:** Spawning fresh subagents plus two review passes per tiny task increases total token spend without hard SQLite circuit breakers.
* **No merge-queue atomicity:** Lacks a verify-before-merge queue (`Refinery`) preventing concurrent subagent branches from breaking `main`.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` playbooks enforcing `Brainstorming -> Planning -> TDD -> Subagent-Driven Execution -> Two-Stage Review`, zero cloud daemon lock-in, and `341,021` GitHub stars (`v7.1.0`).
* **Weaknesses:** Prompt-only enforcement allows stressed models to skip `Red` tests; shell hooks run unsandboxed; zero cryptographic `Red -> Green` attestation or merge-queue atomicity.
* **Opportunities:** Upgrades cleanly into kernel-enforced CoW worktrees, attested `Red -> Green` `srx-oracle` receipts, and sequential Refinery gates ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Unbounded subagent spawning plus two review passes per tiny task can multiply token spend without persistent SQLite circuit breakers.

---

## Competitive Positioning and TCO

| Dimension | Superpowers (`v7.1.0`) | Sharbh `srx-kernel` + `srx-oracle` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | Markdown skills + shell hooks | Pure Rust `srxd` (`<50 MB` target) |
| Enforcement layer | Prompt prose + shell reminders | Kernel worktrees + `Cedar` (`ADR-0007`) |
| TDD attestation | Advisory visible output | Signed `srx-oracle` `Red -> Green` receipt |
| Review & landing | Two-stage prompt review | Automated Refinery merge queue |
| Token budget guard | None built-in | 5 persistent SQLite circuit breakers |

* **Operational TCO:** At `srx-kernel` scale, enforcing attested test gates and bounded retries cuts rework loops and prevents broken `main` branches.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Senior engineer:** Wants coding agents to read code, ask focused questions, isolate worktrees, and run `RED-GREEN-REFACTOR` before merge.
* **Release team:** Wants separate Spec Compliance and Code Quality gates that stressed models cannot skip silently.
* **Security engineer:** Wants session hooks confined inside OS sandboxes instead of raw host shell scripts.
* **Switching costs:** Low; `MIT` `SKILL.md` playbooks import directly via Sharbh's CAS-pinned loader with zero lock-in while gaining hard kernel invariants.

---

## STRIDE Threat Model

| Category | Risk in Superpowers (`v7.1.0`) | Mitigation in Sharbh (`srx-oracle` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Prompt-injected input pretends design is approved | Require signed `ApprovalReceipt` on plan digest |
| **Tampering** | Coding agent weakens test assertions to hit `Green` | Lock test hashes in blinded `srx-oracle` airlock |
| **Repudiation** | Missing proof that `Red` failed before patch | Record attested `Red -> Green` receipt in `srx-audit.db` |
| **Information Disclosure** | Unsandboxed shell hook reads host secrets | Execute hooks inside `srx-sandbox` (`ADR-0007`) |
| **Denial of Service** | Fresh subagents per tiny task burn token budget | Enforce persistent fault and spend circuit breakers |
| **Elevation of Privilege** | Shell startup hook runs with full host privileges | Replace raw shell hooks with `Cedar`-gated events |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Model skips failing `Red` test | Broken or vacuous patch ships | High | Missing `Red` receipt hash | Block transition until `srx-oracle` attests `Red` |
| Subagent writes primary checkout | Corrupts concurrent work | High | Worktree lease violation | Enforce CoW worktree lease in `srx-kernel.db` |
| Shell hook diverges on OS | Startup reminder silently fails | Low | Cross-platform CI error | Use typed pure-Rust `srx-kernel` events |
| Concurrent subagents break `main` | Unverified merge race | High | Post-merge CI failure | Route through sequential Refinery queue |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Senior software engineers, AI-first team leads, and power users of `Claude Code`, `Cursor`, `Codex CLI`, and `Gemini CLI` who want disciplined agent workflows. |
| **Positioning & Messaging** | Codifies senior engineering habits (`Brainstorming -> Planning -> TDD -> Subagent-Driven Execution -> Two-Stage Review`) into portable `MIT` `SKILL.md` playbooks (`v7.1.0`). |
| **Distribution & Acquisition Channels** | Viral open-source `obra/superpowers` (`341,549` stars), slash commands, `Claude Code` plugins, `Cursor` rules, `AGENTS.md` templates, and shell session hooks. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source skill repository with zero cloud daemon or paid SaaS tier; users pay host model token spend (`subagent-driven-development` + two-stage review). |
| **Sales Motion & Adoption Loop** | Instant bottom-up developer install via Markdown `SKILL.md` files and lightweight startup hooks across coding-agent harnesses. |
| **Ecosystem, Partnerships & Moats** | Massive `341,549`-star community standard across major CLI/IDE agents, zero runtime lock-in, and clear `RED-GREEN-REFACTOR` + `using-git-worktrees` habits. |
| **Retention, Expansion & Risks** | Prompt-only rules fail when stressed models skip `Red` tests (`Unmeasured` bypass rate), shell hooks run unsandboxed, token spend multiplies, and concurrent branches lack a merge queue. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Convert `Superpowers` teams when prompt-only `RED-GREEN-REFACTOR` discipline breaks under context pressure, unsandboxed shell hooks diverge across OSes, or concurrent subagents collide on `main`.
* **Concrete migration and proof-of-value:** Import `MIT` `obra/superpowers` `SKILL.md` presets via Sharbh's CAS-pinned `.agents/skills/` loader in `srx-flow`. Upgrade prose into `srx-kernel.db` CoW worktree leases (`ADR-0006`), `srx-oracle` `Red -> Green` receipts (`ADR-0007`), `srx-sandbox` hooks, `5` SQLite circuit breakers, and sequential `Refinery` + `ast-grep-core` + `srx-verify` merges.
* **Counter-messaging:** Turn `"please follow TDD"` Markdown advice into kernel-enforced `MIT` Rust invariants inside `<50 MB` `srxd` with zero prompt bypasses.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Distills practical senior engineering habits (`clarify -> worktree -> Red-Green-Refactor -> fresh subagents -> 2-stage review`) into clean `MIT` Markdown playbooks.

### How Sharbh Outperforms or Uses It

* **Kernel-enforced TDD & worktrees (`Supersede`):** `srx-kernel` forbids direct primary-checkout mutations under `MIT`—every task gets an APFS `clonefile` / Linux `FICLONE` CoW worktree leased in `srx-kernel.db` ([ADR-0006](../../adr/0006-transport.md)).
* **Cryptographically attested `Red -> Green`:** Task transitions require an `srx-oracle` receipt proving the locked test hash failed with the expected fault class *before* patch application, then passed unchanged ([ADR-0007](../../adr/0007-sandbox.md)).
* **Automated two-stage Refinery queue:** Executes `spec-compliance` (cold-context Goldfish / `srx-oracle` holdouts) and `code-quality` (`ast-grep-core` + `srx-verify`) sequentially before fast-forward merge.
* **Native preset compatibility:** Loads `MIT` `obra/superpowers` skill packs via CAS-pinned `SKILL.md` loaders, upgrading advisory prose into hard Rust invariants.

### Structural Weaknesses Sharbh Refuses to Inherit

* Treating `"please follow TDD"` Markdown instructions as an enforceable security or verification gate.
* Running unverified shell hooks outside `srx-sandbox`.
* Letting implementation agents modify the exact test assertions grading their `Green` pass.

---

## Primary Sources

* [obra/superpowers GitHub repository](https://github.com/obra/superpowers)
* [Superpowers v7.1.0 releases](https://github.com/obra/superpowers/releases)
* [Superpowers brainstorming and TDD skill docs](https://github.com/obra/superpowers/tree/main/skills)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [OpenSpec Dossier](../openspec/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
