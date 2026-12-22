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
* **EARS notation specs:** Formats `requirements.md` (or `bugfix.md`) acceptance criteria using EARS notation before drafting `design.md` and `tasks.md`.
* **YAML steering inclusion modes:** Controls `.kiro/steering/` injection via `inclusion: always | fileMatch | manual | auto` alongside subdirectory `AGENTS.md` discovery.
* **Wave execution over task graphs:** Schedules independent `tasks.md` items concurrently across `Autopilot` or `Supervised` execution modes.
* **Capability allow and deny rules:** Gates `file`, `shell`, `web`, and `MCP` tool invocations across `PreToolUse`, `PostToolUse`, `PostFileSave`, and `Stop` hooks.
* **Explicit cloud config sync:** Stores remote session config at `app.kiro.dev/settings/cloud-config`, separating local `~/.kiro/` state from `--cloud` sandboxes.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Structured `requirements.md` -> `design.md` -> `tasks.md` pipeline improves large-feature discipline over ad-hoc chat. | Closed-source proprietary IDE and AWS backend block security auditing and offline `AirgapLocal` self-hosting. |
| Identical `.kiro/{specs,steering,hooks}` schemas run across the `Code - OSS` IDE and headless `kiro` CLI `V3+`. | Credit-metered billing (`$0.04` overage) depletes quickly on multi-phase spec generation for large features. |
| Deterministic `PreToolUse`, `PostToolUse`, `PostFileSave`, and `Stop` hooks automate checks outside LLM prompts. | Mandatory 3-phase spec scaffolding adds slow ceremony for trivial one-line fixes and quick scripts. |
| Ordered wave execution runs independent `tasks.md` items concurrently in `Autopilot` or `Supervised` mode. | Local `~/.kiro/` steering and hooks drift from `--cloud` runs unless explicitly synced via `app.kiro.dev`. |

| Opportunities | Threats |
| :--- | :--- |
| Adopt progressive spec-driven planning inside open Git-native `AGENTS.md` and Markdown/Mermaid plans. | Proprietary `.kiro/` directory schemas create deep repository lock-in to AWS tooling and billing. |
| Pair local small-model planning drafts (`srx-llm`) with cloud execution only where frontier reasoning pays off. | Open-source spec toolkits (`github-spec-kit`, `opencode`, Sharbh) replicate spec workflows without credit burn. |
| Enforce identical `Cedar` policies and hooks across local, SSH, and remote workers to end config drift. | Heavy Electron / `Code - OSS` memory baseline loses ground to native pure-Rust ADEs. |
| Add blind `srx-oracle` holdout tests so `tasks.md` checklists cannot pass on self-written assertions alone. | Closed-source internals limit regulated teams requiring auditable policy boundaries. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Keep Kiro's clean spec-and-hook separation using open `AGENTS.md`, `SKILL.md`, and `features/plan.md` files inside Sharbh.
* **WO (Weaknesses + Opportunities):** Add progressive disclosure (skip ceremony on tiny fixes, require full plans on big features) plus unified local/remote `Cedar` enforcement.
* **ST (Strengths + Threats):** Replace AWS credit burn during planning waves with transparent `srx-llm` local model routing and hard cost circuit breakers.
* **WT (Weaknesses + Threats):** Avoid proprietary `.kiro/` lock-in and Electron overhead; run verified specs inside pure-Rust `srxd` with `srx-oracle` holdouts.

## Competitive Positioning and TCO

| Dimension | Kiro (AWS, CLI `V3+`) | Direct Rivals (`cursor` / `google-antigravity`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `50` credits/mo, Pro `$20` (`1,000`), Pro+ `$40`, Pro Max `$100`, Power `$200` (`10,000`); `~$0.04`/credit overage. | `cursor`: seat + usage tiers. `google-antigravity`: `$0`–`$199.99/mo` dynamic 5-hr pools. | `MIT` pure-Rust core; \$0 license with local `srx-llm` routing and optional BYO cloud keys. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness (closed `Code - OSS` Electron IDE). | Both use Electron / VS Code-derived desktop shells. | `<50 MB` idle `srxd` daemon + native `gpui` desktop and `Ratatui` TUI. |
| **Offline / Air-Gap** | None for core AWS cloud backend; proprietary closed runtime. | Cloud-bound primary loops. | Full air-gapped runtime via `mistral.rs`, `llama-server`, and `mlx-lm`. |
| **Extensibility** | `.kiro/{specs,steering,hooks}`, `AGENTS.md`, `MCP`, VS Code extensions, `--cloud` config. | `.cursor/` rules or `.agents/` skills, `MCP`, extensions. | Open `.agents/` rules, `SKILL.md`, `MCP`, `ACP` v2, and `WASI 0.3` plugins. |
| **Governance / License** | Proprietary closed-source AWS product; undisclosed repo. | Both proprietary closed-source products. | `MIT` pure-Rust core with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Staff Feature Architect** | Turn vague feature prompts into reviewable `requirements`, `design`, and `tasks` specs checked into Git. | Credit burn accelerates on multi-phase spec triplets and lacks blind oracle verification. | Medium: `.kiro/specs/` Markdown is portable, but `.kiro/hooks/` JSON is AWS-specific. | Git-native Markdown + Mermaid plans with progressive ceremony and `srx-oracle` gates. |
| **CI/CD Automation Lead** | Execute identical steering rules and lifecycle hooks across local laptops and headless CI pipelines. | `~/.kiro/` does not transfer automatically to `--cloud` runs, causing silent guardrail drift. | Medium: hook scripts and `app.kiro.dev` settings require manual parity checks. | Single `.agents/` + `Cedar` policy source enforced identically on local, SSH, and remote workers. |
| **Pragmatic Bug-Fix Engineer** | Patch small regressions fast without generating three-file spec scaffolding every turn. | Mandatory spec workflow feels heavy for one-line edits and quick scripts. | Low: standard VS Code keybindings and `AGENTS.md` transfer cleanly. | Zero-ceremony fast path for small edits inside native `<50 MB` `srx-editor` + `srx-tui`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Kiro | Current Mitigation (CLI `V3+`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local file or remote session impersonates trusted steering/hook configs. | Two-tier `.kiro/steering/` overrides `~/.kiro/steering/`; explicit `--cloud` sync. | Fail-closed repo trust gate; `UserGlobal` `Cedar` rules cannot be weakened by untrusted repos. |
| **Tampering** | Malicious repo ships `.kiro/hooks/` JSON executing commands on `PostFileSave` or `Stop`. | `PreToolUse` capability allow/deny rules for `file`, `shell`, `web`, and `MCP`. | Quarantine untrusted repo hooks until human consent; execute inside `Tier2OsSandbox` jail. |
| **Repudiation** | `Autopilot` executes wave tasks across `tasks.md` with opaque cloud audit logs. | Closed AWS backend logs (`Undisclosed` retention/schema). | Local hash-chained `srx-audit` WAL binding DAG tasks, diffs, and `OTLP` spans. |
| **Information Disclosure** | Spec/steering context or local files upload to AWS cloud during `--cloud` sessions. | Explicit `--cloud` opt-in; closed backend handling. | Default `AirgapLocal` / redact-before-egress host proxy (`ByoProxyInjected`) with `Cedar` rules. |
| **Denial of Service** | Unbounded `Autopilot` wave retries or spec loops exhaust monthly credit pools. | Credit tier caps (`50`–`10,000`/mo) plus paid overage (`~$0.04`/credit). | Five hard `srx-flow` circuit breakers cap retries, tokens, spend, time, and stalls locally. |
| **Elevation of Privilege** | Local JSON hook runs shell commands with host user privileges outside sandbox. | `Supervised` mode prompts and `PreToolUse` rules; no OS microVM boundary. | Mandatory `Landlock`/`Seatbelt` or `Tier1MicroVm` isolation on all tool and hook processes. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Local-vs-cloud hook drift drops guardrail (`--cloud`)** | High | High | Remote run skips `PreToolUse` checks or steering rules. | Diff mismatch between local `~/.kiro/` and cloud-config UI. | Bundle immutable `.agents/` + `Cedar` policy hashes into every remote worker lease. |
| **Monthly credit pool exhausted mid-feature** | Medium | High | `Autopilot` halts with partial edits across `tasks.md` waves. | Credit balance warning or `$0.04`/credit overage bill. | Route drafting/review to local `srx-llm` and enforce hard per-batch dollar breakers. |
| **Untrusted repo hook executes host shell command** | Critical | Medium | Host dotfiles and credentials exposed on `PostFileSave`. | Unexpected shell execution or file write outside repo. | Fail-closed workspace trust gate plus OS sandbox jail around every hook. |
| **Spec drift passes self-written task checks** | High | Medium | Feature marks `tasks.md` done while violating edge cases. | Post-merge regression or human PR rejection. | Gate task completion on isolated blind `srx-oracle` holdout tests. |
| **Over-engineered spec slows trivial one-line fix** | Low | High | Wasted tokens and developer friction on routine maintenance. | High token/time ratio on small diffs. | Skip full plan artifacts automatically for small edits under progressive disclosure. |
| **Electron IDE bloat slows multi-repo sessions** | Medium | Medium | Elevated RAM usage and sluggish responsiveness on laptops. | High OS memory pressure across IDE renderer processes. | Replace Electron with pure-Rust `gpui` desktop and `Ratatui` TUI surfaces. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Staff feature architects and CI/CD automation leads seek repeatable spec-driven development across desktop IDEs and pipelines. Enterprise buyers are AWS-aligned engineering orgs moving forward from Amazon Q Developer CLI flows. |
| **Positioning & Messaging** | Kiro positions as a spec-driven `Code - OSS` IDE and `kiro` CLI `V3+` that turns prompts into `requirements.md`, `design.md`, and `tasks.md`. Messaging focuses on EARS acceptance criteria, persistent steering rules, and deterministic lifecycle hooks. |
| **Distribution & Acquisition Channels** | Distribution operates through `kiro.dev`, `kiro.dev/cli`, VS Code extension parity, and AWS ecosystem positioning succeeding Amazon Q Developer CLI. Remote workflows link directly to `app.kiro.dev/settings/cloud-config` via `--cloud`. |
| **Pricing, Packaging & Monetization** | Credit-metered plans include Free `\$0` (`50` credits/mo), Pro `\$20` (`1,000` credits), Pro+ `\$40`, Pro Max `\$100`, and Power `\$200` (`10,000` credits). Overage bills at `~\$0.04/credit` to align charges with multi-step reasoning effort. |
| **Sales Motion & Adoption Loop** | Self-serve adoption starts on the `50`-credit free tier with guided spec triplets and `Autopilot` or `Supervised` wave execution. Heavy spec generation converts teams into higher monthly credit plans and `--cloud` CI automation. |
| **Ecosystem, Partnerships & Moats** | Moats stem from AWS cloud integration, shared `.kiro/{specs,steering,hooks}` parity across IDE and CLI `V3+`, and `AGENTS.md` subdirectory discovery. Deep adoption of proprietary `.kiro/hooks/` JSON schemas raises switching friction toward AWS tooling. |
| **Retention, Expansion & Risks** | Git-committed specs anchor multi-developer workflows. Risks include steep spec-triplet credit burn, heavy ceremony on tiny fixes, `~/.kiro/` versus `--cloud` drift, and closed-source audit limits. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target teams shocked by `~\$0.04/credit` overage bills on spec triplets or heavy ceremony on small fixes. Address `~/.kiro/` versus `--cloud` guardrail drift.
* **Migration and proof-of-value:** Convert `.kiro/specs/` Markdown into Git-native `AGENTS.md` and `features/plan.md` inside `srxd`, `srx-editor`, and `srx-tui`. Pair `srx-llm` drafting with `srx-sandbox`, `Cedar`, and `srx-oracle` (`ADR-0003`, `ADR-0006`).
* **Counter-messaging:** Deliver progressive disclosure: skip ceremony on tiny fixes and gate large features with blind oracles. Enforce single-source `Cedar` rules everywhere without `.kiro/` lock-in.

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
