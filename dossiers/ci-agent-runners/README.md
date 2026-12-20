# CI Agent Runners and Event-Driven Cloud Actions

* **Category:** Section 12. CI/CD, Build, Monorepo, and Release Automation (Domain D)
* **Access & License:** Official vendor Actions and AWS sample code (exact licenses unverified in harvest metadata)
* **Language / Stack:** GitHub Actions YAML, TypeScript, Node.js, AWS Lambda, and EC2 worker orchestration
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [anthropics/claude-code-action](https://github.com/anthropics/claude-code-action) | [openai/codex-action](https://github.com/openai/codex-action) | [google-github-actions/run-gemini-cli](https://github.com/google-github-actions/run-gemini-cli) | [aws-samples/remote-swe-agents](https://github.com/aws-samples/remote-swe-agents)
* **Scope:** 15 external CI/CD runner repositories triggered by GitHub events, schedules, or PR mentions
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `15` CI/CD runner repositories (official vendor Actions + AWS samples) | verified `2026-12-20` (`manual`)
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
| **claude-code-action** | `anthropics/claude-code-action` | Unverified (not in harvest) | GitHub Actions, TypeScript | Detects whether to answer, review, or implement; authenticates via Anthropic API, Bedrock, Vertex, or Foundry. | `awesome-ade.md`, `awesome-agent-orchestrators.md`, `awesome-claude-code.md` |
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
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
