# CI Agent Runners and Event-Driven Cloud Actions

* **Category:** Section 12. CI/CD, Build, Monorepo, and Release Automation (Domain D)
* **Access & License:** Mixed — `anthropics/claude-code-action` **MIT** (verified), community runners **MIT** / **Apache-2.0**, other official vendor Action licenses unverified in harvest metadata
* **Language / Stack:** GitHub Actions YAML, TypeScript, Node.js, AWS Lambda, and EC2 worker orchestration
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [anthropics/claude-code-action](https://github.com/anthropics/claude-code-action) | [openai/codex-action](https://github.com/openai/codex-action) | [google-github-actions/run-gemini-cli](https://github.com/google-github-actions/run-gemini-cli) | [aws-samples/remote-swe-agents](https://github.com/aws-samples/remote-swe-agents)
* **Scope:** 15 external CI/CD runner repositories triggered by GitHub events, schedules, or PR mentions
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-code-action` | SPDX `MIT` | release `v1` | stars `10,397` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Actions invoke headless `claude`, `codex`, or `gemini` CLIs inside CI jobs. |
| **TUI** | None | Headless CI runners provide no interactive terminal interface. |
| **Desktop GUI** | None | No entry ships a native desktop workspace. |
| **IDE** | None | No entry ships an integrated editor; feedback returns via PR comments. |
| **Web** | Partial | Users interact through GitHub issues, PR threads, check logs, and Actions UI. |
| **Mobile** | None | Access relies on the generic GitHub mobile web or app client. |
| **Tablet** | None | No entry ships a dedicated tablet authoring interface. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Mention-driven Actions triggers:** `claude-code-action`, `codex-action`, and `run-gemini-cli` activate inside GitHub Actions when maintainers comment `@claude`, `@codex`, or label an issue.
* **Event-driven cloud workers:** Sample architectures (`aws-samples/remote-swe-agents`) fan webhook tasks onto AWS Lambda, EC2, or ECS workers asynchronously.
* **OIDC and secret scoping:** Production workflows require tight `permissions:` blocks and short-lived OIDC tokens rather than broad `GITHUB_TOKEN` write grants.
* **CI-side loop latency:** Remote runner spin-up, checkout, and dependency installs run much slower than warm local worktrees.

---

## Core Concepts and Technical Mechanisms

This group covers 15 official or reference CI runners that execute coding agents on remote GitHub Actions runners or AWS workers. Sharbh treats these as optional `Interop` targets rather than its primary execution runtime.

```mermaid
flowchart LR
    Evt["PR Comment / Label / Cron / Webhook"] --> Action["GitHub Action / AWS Lambda Trigger"]
    Action --> Runner["Ephemeral CI Runner (Vendor CLI)"]
    Runner --> Key["Scoped OIDC / Provider API Secret"]
    Runner --> Pr["Commit / Review Comment / Draft PR"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **claude-code-action** | `anthropics/claude-code-action` | `MIT` | GitHub Actions, TypeScript | Detects whether to answer, review, or implement; authenticates via Anthropic API, Bedrock, Vertex, or Foundry. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-claude-code.md` |
| **codex-action** | `openai/codex-action` | Unverified (not in harvest) | GitHub Actions, TypeScript | Runs Codex CLI headlessly under `drop-sudo`, unprivileged-user, or read-only sandbox modes. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **run-gemini-cli** | `google-github-actions/run-gemini-cli` | Unverified (not in harvest) | GitHub Actions, TypeScript | Triggers on events, schedules, or PR mentions such as `@gemini-cli /review` and `/triage`. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **remote-swe-agents** | `aws-samples/remote-swe-agents` | Unverified (not in harvest) | AWS Lambda, EC2 | Runs a serverless Lambda control plane that spawns one EC2 worker per issue or PR session. | `awesome-ade.md`, `awesome-agent-orchestrators.md` |
| **aeon** | `aeonfun/diel-cloud` | `MIT` | JavaScript | Runs unattended on GitHub Actions; dispatches skills to six coding-agent harnesses behind one contract (Claude Code, Grok, Codex, Pi, Vibe, Kimi), with... | `awesome-agent-orchestrators.md` (807 stars) |
| **Frink** | `benord-labs/frink` | `MIT` | TypeScript | Desktop app that starts a Flow from a ticket (Linear, Jira, Shortcut, ClickUp), an alert or event (Sentry, PostHog, Vercel, Cloudflare, Supabase, and... | `awesome-agent-orchestrators.md` (61 stars) |
| **Kombinat** | `Danilqa/kombinat` | `MIT` | TypeScript | Runs agents on a schedule or webhook from markdown routines in your repo that go live once merged, on a Mac or Linux machine with your own logins, MCP... | `awesome-agent-orchestrators.md` (23 stars) |
| **Kraft** | `itsOmidKarami/kraft` | `Apache-2.0` | Python | Local orchestrator that takes each task from spec to pull request in its own git worktree: steps run in order from a YAML chain file, tests and CI are... | `awesome-agent-orchestrators.md` (16 stars) |
| **NEEDLE** | `jedarden/NEEDLE` | `MIT` | Rust | Runs unattended against a shared bead queue (SQLite, atomic claims), dispatching each bead to a headless CLI — Claude Code, Codex, OpenCode, Aider —... | `awesome-agent-orchestrators.md` (33 stars) |
| **Taskuary** | `ldbumble/taskuary` | `MIT` | Python | Local-first work inbox that triages email, chat, issue trackers, and scheduled reports into supervised Claude Code, Codex, Gemini, Cursor, or Copilot... | `awesome-agent-orchestrators.md` (159 stars) |
| **dsh-action** | `Lixiaoyiao/DSH-action` | `MIT` | TypeScript | Runs DeepSeek Harness from GitHub PRs, issues, and CI failures for code reviews, diagnostics, and validated fixes with explicit write controls. | `awesome-agent-orchestrators.md` (75 stars) |
| **MindFlock** | `MindFlock/MindFlock` | `Apache-2.0` | Python | Cross-platform desktop app that polls the Jira, Linear, GitHub Issues, Shortcut and Asana tickets assigned to you and starts a seeded agent session for... | `awesome-agent-orchestrators.md` (18 stars) |
| **Machinist** | `owainlewis/machinist` | `MIT` | Go | Keeps coding agents working on a repository without making a human orchestrate every step from a terminal, pulling tasks from trusted ticket queues... | `awesome-agent-orchestrators.md` (652 stars) |
| **lalph** | `tim-smart/lalph` | `MIT` | TypeScript | Orchestrator driven by whichever source of issues you point it at. | `awesome-agent-orchestrators.md` (137 stars) |
| **TulipFarm** | `TulipFarm/tulipfarm` | `MIT` | TypeScript | Self-hostable business-operations workspace where tasks assigned to agents run against shared data tables, files and knowledge, hold chosen actions for... | `awesome-agent-orchestrators.md` (14 stars) |

---

## Release Notes and Feature Evolution

* **Umbrella snapshot (`2026-12-20`):** Tracks `15` external CI/CD agent runner repositories spanning official vendor Actions, AWS samples, and community orchestrators.
* **Official vendor Actions:** `claude-code-action`, `codex-action`, and `run-gemini-cli` respond to PR comments, labels, schedules, and `@review` mentions.
* **Sandbox-tiered CI modes:** `codex-action` introduces `drop-sudo`, unprivileged-user, and read-only execution modes for untrusted pull requests.
* **Cloud webhook control planes:** `aws-samples/remote-swe-agents` spawns ephemeral EC2 workers per issue or PR via AWS Lambda triggers.
* **Community queue runners:** `aeon` (807 stars), `Machinist` (652 stars), `Taskuary` (159 stars), `lalph` (137 stars), `dsh-action`, and `NEEDLE` expand ticket-to-PR loops.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `permissions:` YAML block | GitHub Actions | Limits `GITHUB_TOKEN` scopes per workflow job. | Required least-privilege baseline before invoking external Actions. |
| OIDC / cloud auth | Provider keys | Authenticates Bedrock, Vertex, Foundry, or API calls cleanly. | Preferred over static long-lived secrets in CI runners. |
| `drop-sudo` / read-only | `codex-action` | Drops privileged escalation on headless CI agent runs. | Minimum bar for any untrusted PR review trigger. |
| Mention/label trigger | Event router | Activates `@claude`, `@codex`, or `@gemini-cli` on issue events. | Must gate external authors with explicit maintainer allowlists. |
| `.github/workflows/*.yml` | Protected path | Controls future privileged workflow execution on GitHub. | Blocked from autonomous agent edits inside Sharbh policies. |
| `srx run --ci` | Portable core | Runs identical verification loops locally, on Rust workers, or K8s. | Primary engine avoiding single-forge GitHub Actions lock-in. |
| `SARIF 2.1.0` output | Evidence format | Exports structured review and security findings across tools. | Signed output ingested cleanly into Sharbh audit flows. |

## Developer Workflow Analysis

1. **Select forge interop:** Teams enable external vendor Actions only when PR-thread triggers or hosted OIDC integrations are required.
2. **Restrict author triggers:** Workflows enforce maintainer allowlists and block edits to `.github/workflows/*.yml` before spawning any agent.
3. **Run scoped verification:** Jobs execute in `drop-sudo` or read-only modes via short-lived OIDC tokens, avoiding broad write grants.
4. **Emit signed evidence:** Sharbh replaces advisory comment prose with `srx run --ci` outputs holding `ChangeId`, `EvidenceTier`, and signed `SARIF 2.1.0`.

## Empirical Metrics and Benchmarks

* **Cluster breadth:** `15` cataloged CI runners span Anthropic, OpenAI, Google, AWS, and community Actions.
* **Actions minute burn:** Every comment-triggered retry provisions a fresh runner VM (`Unmeasured` average cost per merged PR).
* **License audit gap:** Several sample repositories omit explicit SPDX headers in harvest snapshots, requiring review before reuse.

---

## Security Posture, CVEs, and User Pain Points

* **Public-repo prompt injection:** Triggering CI agents from untrusted external PR titles, issue bodies, or review comments risks secret exfiltration and malicious commits without strict author allowlists.
* **Workflow-file privilege escalation:** Allowing agents to modify `.github/workflows/*.yml` grants persistent code execution across future privileged runs.
* **Secret leakage in CI logs:** Verbose agent transcripts risk printing tokens unless scrubbed before log upload.
* **Single-forge coupling:** GitHub Actions YAML patterns do not transfer cleanly to offline local loops or alternative forges.

---

## Architectural Trade-offs and Limitations

* **CI-host lock-in:** Three runners bind workflow triggers, secrets, and review threads tightly to GitHub Actions and GitHub PR events.
* **Cloud bill and startup lag:** Per-session EC2 workers and cold GitHub runners add minutes of latency and variable compute cost.
* **Secret exposure risks:** CI jobs that receive model keys, write tokens, and untrusted PR diffs demand strict sandbox tiers and prompt-injection defenses.
* **Opaque artifact provenance:** Comment replies rarely link findings to cryptographic proof packets, `ChangeId`, or reproducible local test hashes.

---

## SWOT Analysis

* **Strengths:** Zero local setup for `@review` PR threads, explicit `codex-action` sandbox tiers, and enterprise Bedrock/Vertex/Foundry cloud auth.
* **Weaknesses:** GitHub Actions lock-in, slow cold VM spin-up, per-retry minute burn, unverified sample SPDX headers, and opaque comment provenance.
* **Opportunities:** Community runners like `aeon` and `NEEDLE` validate harness-agnostic task queues and atomic SQLite claim patterns.
* **Threats:** Prompt injection in public PR bodies or issue titles can exfiltrate secrets or inject malicious workflow edits.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | External attacker posts spoofed `@claude` or slash comment. | Triggers privileged CI jobs using maintainer API quotas. | Enforce strict maintainer author allowlists on event triggers. |
| Tampering | Agent edits `.github/workflows/*.yml` inside PR branch. | Gains persistent arbitrary code execution in future CI runs. | Protect workflow files unconditionally under `Cedar` rules. |
| Repudiation | Advisory PR comments lack test hashes or `ChangeId` links. | Reviewers cannot verify what commands produced claimed fixes. | Emit signed `SARIF 2.1.0`, `ChangeId`, and `EvidenceTier` artifacts. |
| Information Disclosure | Verbose CI logs print API tokens or private env values. | Leaks secrets to public or broad-team Actions log viewers. | Scrub logs and use short-lived OIDC tokens via proxy controls. |
| Denial of Service | Repeated mention comments spin up costly cold runner VMs. | Exhausts Actions minutes and cloud API billing budgets. | Cap retries, concurrency, and per-PR spend limits in CI. |
| Elevation of Privilege | Broad `GITHUB_TOKEN` write grant combined with untrusted diff. | Pushes unauthorized commits or approves attacker PRs. | Default untrusted triggers to read-only `drop-sudo` sandboxes. |

## Competitive Positioning and TCO

| Tool | License | Hosting Model | Forge Coverage | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **Vendor Actions (`claude`/`codex`/`gemini`)** | Unverified in harvest | GitHub Actions VMs | GitHub only | Per-minute VM pricing + API tokens; slow cold boot. |
| **`remote-swe-agents`** | Unverified in harvest | AWS Lambda + EC2 | GitHub + AWS | Variable cloud EC2 cost; high ops burden. |
| **Community runners (`aeon`/`Machinist`/`NEEDLE`)** | `MIT` / `Apache-2.0` | Self-hosted / Actions | Mixed GitHub/tickets | Zero license cost; smaller maintenance guarantees. |
| **Argo / Tekton** | `Apache-2.0` | Kubernetes cluster | Forge-agnostic | Self-hosted cluster footprint; high control-plane cost. |
| **Sharbh `srx run --ci`** | `MIT` | Local / Rust / K8s | Git, `jj`, GitLab, GitHub | Zero forge lock-in; offline local runs avoid VM burn. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Open-source maintainer:** Wants quick `@review` triage on issues; author-allowlist setup reduces prompt-injection friction.
* **Enterprise DevOps operator:** Runs Bedrock/Vertex auth on private clouds; GitHub YAML lock-in raises forge migration cost.
* **Security team:** Blocks workflow-file mutations and secret leaks in logs; uniform `srx-sandbox` rules lower audit friction.
* **Solo developer team:** Avoids cold VM startup lag and Actions minute churn by running `srx run --ci` locally first.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Public PR prompt injection | Untrusted PR text triggers write-capable CI agent. | Exfiltrates secrets or injects backdoored commits. | Critical | Require maintainer allowlists and read-only default sandboxes. |
| Workflow escalation | Agent alters `.github/workflows/*.yml` in patch commit. | Persists malicious code execution across future runs. | Critical | Block workflow-path writes inside `Cedar` policy checks. |
| Runaway Actions bill | Mention loops spawn fresh cold VM runners repeatedly. | Drains CI minute quotas and token budgets quickly. | Medium | Enforce concurrency groups, timeouts, and retry caps. |
| License audit failure | Sample Action lacks clear SPDX header in release review. | Delays compliance approval for external automation. | Low | Never bundle Action code; verify upstream SPDX before adoption. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitHub repository maintainers, DevOps platform engineers, and enterprise cloud teams (Bedrock, Vertex, Foundry) automating `@review`, `/triage`, and ticket-to-PR workflows across `15` cataloged runners. |
| **Positioning & Messaging** | Official vendor Actions (`claude-code-action`, `codex-action`, `run-gemini-cli`) and community runners pitch zero-local-setup PR automation triggered straight from comments, labels, schedules, or ticket queues. |
| **Distribution & Acquisition Channels** | GitHub Marketplace and Actions YAML snippets (`anthropics/claude-code-action` at `v1`, `10,397` stars), AWS reference architectures (`remote-swe-agents`), and community repos (`aeon` `807` stars, `Machinist` `652` stars). |
| **Pricing, Packaging & Monetization** | Open-source runners (`MIT`/`Apache-2.0`, `$0` software; vendor Action licenses unverified in harvest) shift compute cost onto GitHub Actions VM minutes, AWS Lambda/EC2 bills, and API tokens (`Undisclosed` cost per PR). |
| **Sales Motion & Adoption Loop** | Maintainers drop a workflow YAML file into `.github/workflows/`, add provider OIDC or API secrets, and invoke `@claude`, `@codex`, or `@gemini-cli /review` on pull requests. |
| **Ecosystem, Partnerships & Moats** | Tight GitHub PR event hooks, Bedrock/Vertex/Foundry OIDC auth, and issue-tracker integrations (Jira, Linear, Sentry) anchor forge-native adoption. |
| **Retention, Expansion & Risks** | Cold VM startup lag, Actions minute burn on retries, public-PR prompt injection, `.github/workflows/*.yml` tampering, and single-forge lock-in push teams toward portable runners. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Use external CI Actions strictly as optional PR-thread bridges or `SARIF 2.1.0` producers when remote GitHub mentions or vendor OIDC accounts are required.
* **Zero-lock-in land-and-expand path:** Run primary verification and patch loops with `srx run --ci` identically on local worktrees, Rust workers, or K8s runners. Emit signed `SARIF 2.1.0`, `ChangeId`, and `EvidenceTier` artifacts free of GitHub Actions lock-in.
* **Boundary messaging:** Keep forge Actions optional and untrusted by default—enforce maintainer author allowlists, read-only `drop-sudo` plus `srx-sandbox` confinement, and `Cedar` blocks on `.github/workflows/*.yml` mutations (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes These Runners Effective Today

* **Explicit sandbox tiers:** `codex-action` offers `drop-sudo`, unprivileged-user, and read-only modes tailored to CI risk levels.
* **Zero-local-setup triggers:** Teams can invoke `@review` or `/triage` directly from issue threads without local tooling installs.
* **Enterprise cloud auth:** Support for Bedrock, Vertex, Foundry, and dedicated EC2 workers fits regulated cloud accounts.

### How Sharbh Outperforms or Uses Them as Interop

* **Optional CI target:** Sharbh triggers or ingests `SARIF 2.1.0` reports from external CI Actions only when teams request remote forge interop.
* **Portable `srx run --ci` core:** Sharbh executes identical headless verification and patch loops on local machines, self-hosted Rust workers, or remote K8s runners.
* **Unified sandbox policy:** `srx-sandbox` enforces OS isolation (`Landlock`, `Seatbelt`, microVM) and `Cedar` rules identically in local and CI runs.
* **Signed evidence output:** Every Sharbh CI job emits `ChangeId`, `EvidenceTier`, and signed `SARIF 2.1.0` artifacts instead of advisory prose alone.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero GitHub-only trigger lock-in; Sharbh works identically with local diffs, `jj` revisions, GitLab, and self-hosted forges.
* Zero mandatory cloud Lambda or EC2 control planes for everyday agent review tasks.
* Zero unverified license assumptions before bundling third-party Action code.
* Zero write-privileged agent execution on untrusted external pull requests.

---

## Primary Sources

* [anthropics/claude-code-action](https://github.com/anthropics/claude-code-action)
* [openai/codex-action](https://github.com/openai/codex-action)
* [google-github-actions/run-gemini-cli](https://github.com/google-github-actions/run-gemini-cli)
* [aws-samples/remote-swe-agents](https://github.com/aws-samples/remote-swe-agents)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [GitHub Copilot Coding Agent Dossier](../github-copilot-coding-agent/README.md)
* [Argo Workflows and Tekton Dossier](../argo-workflows-tekton/README.md)
* [Buildkite Dossier](../buildkite/README.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Verification Specification](../../specs/verify.md)
* [Compute Specification](../../specs/compute.md)
* [Kernel Specification](../../specs/kernel.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
