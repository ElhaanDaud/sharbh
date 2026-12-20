# Kiro (AWS)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [kiro.dev](https://kiro.dev) | [kiro.dev/cli](https://kiro.dev/cli/) (AWS; succeeds Amazon Q Developer CLI flows)
* **Access & License:** **Proprietary / Closed-Source** (credit plans: Free `$0/50`, Pro `$20/1,000`, Pro+ `$40`, Pro Max `$100`, Power `$200/10,000`; overage `~$0.04/credit`)
* **Language / Stack:** **Electron** (`Code - OSS`-derived IDE) + `kiro` CLI V3+ (`--cloud`) + AWS cloud backend; `.kiro/{specs,steering,hooks}` schemas
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active (CLI V3+)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kiro` CLI V3+ runs identical specs, steering, and hooks in terminals and CI/CD pipelines. |
| **TUI** | Partial | Interactive terminal agent loop inside `kiro` CLI. |
| **Desktop GUI** | Native (Electron) | macOS, Linux, and Windows `Code - OSS`-based IDE focused on spec-driven development. |
| **IDE** | Full | Primary surface with spec panels, diff review, hook automation, and VS Code extension compatibility. |
| **Web** | Companion | Cloud-connected sessions (`--cloud`) sync via `app.kiro.dev/settings/cloud-config`. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Spec file triplet (`.kiro/specs/<feature>/`):** Automatically generates `requirements.md` (or `bugfix.md`), `design.md`, and `tasks.md` before writing implementation code.
* **Two-tier steering (`.kiro/steering/` vs. `~/.kiro/steering/`):** Workspace rules override global personal rules deterministically on conflict.
* **JSON event hooks (`.kiro/hooks/` and `~/.kiro/hooks/`):** Triggers automated checks or gates on `PostFileSave` (linters/formatters), `PreToolUse` (policy gates), and task completion.
* **Cloud sync flag (`--cloud`):** Syncs cloud sessions against `app.kiro.dev/settings/cloud-config`; local `~/.kiro/` configs do not transfer automatically without explicit sync.

---

## Core Concepts and Technical Mechanisms

* **Mandatory spec-driven workflow:** Replaces jump-straight-to-code chat turns with a three-phase artifact pipeline (`requirements.md` -> `design.md` -> `tasks.md`) with acceptance criteria, sequence diagrams, and discrete trackable implementation tasks.
* **Persistent steering context:** Injects workspace- and user-scoped Markdown rules across sessions so framework choices, coding conventions, and architectural boundaries persist without repeating prompts.
* **Deterministic JSON lifecycle hooks:** Automates repeatable guardrails (`PostFileSave`, `PreToolUse`, test/doc generation) outside fragile LLM prompt reminders.
* **IDE + CLI parity (`V3+`):** Shares identical spec, steering, and hook schemas between the desktop IDE and headless CI/terminal CLI executions.
* **Credit-metered AWS pricing:** Charges per credit (`$0.04` overage) rather than flat unlimited seats, aligning billing directly to multi-step reasoning effort.

```mermaid
flowchart LR
    Prompt["Feature / Bug Prompt"] --> Req["requirements.md / bugfix.md"]
    Req --> Design["design.md (Architecture)"]
    Design --> Tasks["tasks.md (Step Queue)"]
    Steer[".kiro/steering + ~/.kiro/steering"] --> Tasks
    Tasks --> Exec["IDE / kiro CLI V3+ Execution"]
    Exec --> Hooks[".kiro/hooks (PreToolUse / PostFileSave)"]
```

---

## Release Notes and Feature Evolution

* **`kiro` CLI V3+ & 2026 Spec Releases:** Unified `.kiro/specs/`, `.kiro/steering/`, and `.kiro/hooks/` across desktop IDE and headless CLI runs; added `AGENTS.md` subdirectory discovery, ordered wave execution over `tasks.md` dependency graphs (running independent tasks concurrently), `PreToolUse` / `PostToolUse` / `Stop` hook triggers, and `--cloud` config syncing via `app.kiro.dev/settings/cloud-config`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Spec triplet (`.kiro/specs/<feature>/`):** Stores `requirements.md` (or `bugfix.md` using EARS notation), `design.md`, and `tasks.md` checklist.
* **Steering files (`.kiro/steering/` and `~/.kiro/steering/`):** Uses YAML frontmatter `inclusion: always | fileMatch | manual | auto` to control context injection; also reads root and subdirectory `AGENTS.md`.
* **Hook JSON files (`.kiro/hooks/` and `~/.kiro/hooks/`):** Fires shell commands or agent prompts on `PostFileSave`, `PreToolUse`, `PostToolUse`, and `Stop`.
* **Execution mode:** Switches between `Autopilot` (end-to-end execution over `tasks.md`) and `Supervised` (stepwise human approval of tool calls and diffs), backed by explicit capability allow/deny rules for `file`, `shell`, `web`, and `MCP`.

---

## Developer Workflow Analysis

1. **Spec drafting:** Developer prompts a feature; Kiro creates `requirements.md`, `design.md`, and a numbered `tasks.md` dependency graph before editing source files.
2. **Steering context injection:** `always` and `fileMatch` steering rules plus local `AGENTS.md` enter every task context automatically.
3. **Wave execution (`Autopilot` or `Supervised`):** Kiro runs independent `tasks.md` items concurrently under user-selected autonomy.
4. **Hook flywheel:** `PostFileSave`, `PreToolUse`, and `Stop` hooks run linters, formatters, and test suites automatically on completion.
5. **CLI and cloud hand-off:** CI runs the same specs via `kiro` CLI V3+; `--cloud` connects remote workspaces (requiring explicit config sync).

---

## Empirical Metrics and Benchmarks

* **Published credit tiers:** Free (`50 credits/mo`), Pro (`$20/mo`, `1,000 credits`), Pro+ (`$40/mo`), Pro Max (`$100/mo`), Power (`$200/mo`, `10,000 credits`), extra `~$0.04/credit`.
* **Runtime footprint and speed:** Exact idle RSS, startup latency, and spec-generation token multipliers are `Unmeasured` inside Sharbh's harness (closed Electron binary).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Closed proprietary desktop IDE and AWS-hosted backend; local JSON hooks execute commands with host user privileges unless gated by `PreToolUse` policies.
* **CVEs and advisories:** No standalone critical NVD CVE disclosed specifically for Kiro core as of `2026-12-20`; closed source limits third-party auditing.
* **High credit burn (pain point):** Generating full `requirements.md`, `design.md`, and `tasks.md` triplets multiplies multi-step reasoning cost and depletes monthly credits faster than simple chat turns.
* **Workflow rigidity (pain point):** Mandatory 3-phase spec scaffolding feels heavy and slow for trivial one-line bug fixes or quick scripts.
* **Cloud sync drift (pain point):** Local `~/.kiro/` steering and hooks do not transfer automatically into cloud sandboxes (`--cloud`), causing inconsistent behavior between local and remote runs.
* **Proprietary schema lock-in (pain point):** Deep adoption of `.kiro/` hooks and steering tightly couples repositories to AWS tooling.

---

## Architectural Trade-offs and Limitations

* **Closed-source AWS ecosystem coupling:** Cannot self-host offline under `AirgapLocal` or audit proprietary agent internals.
* **Heavy Electron IDE baseline:** Carries Chromium + Node memory overhead instead of a compact native Rust core.
* **One-size-fits-all spec ceremony:** Lacks lightweight zero-ceremony paths for small fixes while lacking formal blind `srx-oracle` verification for large specs.
* **Credit unpredictability:** Multi-phase planning burns credits steeply on large features.

---

## How Sharbh Surpasses or Uses This

### What Makes Kiro Effective Today

* Proves structured Markdown specs (`requirements`, `design`, `tasks`) checked into Git dramatically improve complex feature quality over ad-hoc chat prompts.
* Shows practical separation between persistent workspace steering rules and deterministic event hooks (`PreToolUse`, `PostFileSave`).

### How Sharbh Outperforms or Uses It

* **Git-native Markdown + Mermaid planning (`features/plan.md`):** Adopts clean spec-driven workflows using open `AGENTS.md`, `SKILL.md`, and Git-tracked Markdown/Mermaid plans — zero proprietary `.kiro/` lock-in, with progressive disclosure (skip ceremony for trivial fixes, enforce full plan gates on large features).
* **Open `MIT` pure-Rust core + `Cedar` hooks:** Replaces JS/JSON host hooks with kernel-confined `srx-sandbox` and Z3-analyzable `Cedar` policies (`ADR-0003`, `ADR-0006`) enforced identically on local, SSH, and remote workers (zero local/cloud sync drift).
* **Transparent local routing & blind verification:** Lets developers run planning drafts on cheap local models (`srx-llm`) before executing verified tasks with `srx-oracle` blind holdouts. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary `.kiro/` config lock-in coupled to AWS credit billing.
* Mandatory heavy spec generation for trivial edits.
* Local-vs-cloud hook drift that silently drops guardrails on remote runs.

---

## Primary Sources

* [Kiro Official Site](https://kiro.dev)
* [Kiro Documentation — Specs](https://kiro.dev/docs/specs/)
* [Kiro Documentation — Steering & Hooks](https://kiro.dev/docs/hooks/)
* [Kiro CLI Overview](https://kiro.dev/cli/)

---

## Cross-References

* [Kiro CLI Dossier](../kiro-cli/README.md)
* [Google Antigravity Dossier](../google-antigravity/README.md)
* [Cursor Dossier](../cursor/README.md)
* [GitHub Spec Kit Dossier](../github-spec-kit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
