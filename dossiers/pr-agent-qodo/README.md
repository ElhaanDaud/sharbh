# PR-Agent / Qodo

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [The-PR-Agent/pr-agent](https://github.com/The-PR-Agent/pr-agent)
* **Access & License:** Community repo (`The-PR-Agent/pr-agent`) **MIT** *(historical license churn: Apache-2.0 -> AGPL-3.0 -> MIT)*; Qodo platform / Merge Pro **Proprietary**
* **Language / Stack:** **Python** CLI & Git-host actions (`PR-Agent`); commercial multi-agent SaaS / on-prem platform (`Qodo`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **PR-Agent / Qodo** (`The-PR-Agent/pr-agent`, fka `Codium-ai/pr-agent` / `qodo-ai/pr-agent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `The-PR-Agent/pr-agent` | SPDX `MIT` | release `v0.51.0` | stars `17,170` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Python CLI plus `Qodo Command` (`qodo review`, webhook server, MCP server hooks). |
| **TUI** | None | No full-screen terminal UI ships upstream. |
| **Desktop GUI** | None | No standalone native desktop client ships. |
| **IDE** | Partial | Legacy standalone IDE plugins deprecated in favor of CLI and agent-native local review workflows. |
| **Web** | Commercial | Qodo offers `--ui` local web mode and commercial Merge Pro web dashboards; open `PR-Agent` posts comments on Git hosts. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Slash-command PR triggers:** Supports `/describe`, `/review`, `/improve`, `/ask`, and test-generation hooks inside PR comment threads on GitHub, GitLab, Bitbucket, and Azure DevOps.
* **`Qodo Command` `--ui` mode:** Launches a local browser review mode alongside CLI MCP hooks and webhook server options.
* **Historical license churn audit:** Moved `Apache-2.0` (July 2023) -> `AGPL-3.0` (`qodo-ai/pr-agent`) -> community `MIT` (`The-PR-Agent/pr-agent`, April 2026), creating provenance hazards for unpinned forks.
* **Token-budgeted diff compression:** Trims lockfiles and generated outputs automatically so oversized diffs stay within fixed LLM context limits.

---

## Core Concepts & Technical Mechanisms

PR-Agent automates pull-request summaries, risk commentary, inline suggestions, and test generation over Git host APIs using Python prompt pipelines, while Qodo commercializes multi-repo governance.

* **Discrete PR workflow commands:** Splits code review into `/describe` (summary/labels), `/review` (risk grading/findings), `/improve` (inline patch suggestions), `/ask` (diff Q&A), and test generation.
* **Heuristic diff compression:** Prioritizes changed hunks, drops lockfiles and generated artifacts, and sorts files to fit model token budgets.
* **Multi-host Git API integration:** Connects to GitHub, GitLab, Bitbucket, and Azure DevOps via REST/GraphQL webhooks and CI Actions.
* **Qodo Rules and Skills (commercial):** Extends core review with proprietary cross-repo compliance engines and agentic review policies.
* **Agentic Toolbox pivot:** Retires legacy standalone IDE plugins and `@qodo/command` actions in favor of unified CLI (`qodo review`), `--ui`, and MCP hooks.
* **Ownership donation (April 2026):** Qodo transferred open `PR-Agent` to community-run `The-PR-Agent/pr-agent` under `MIT` while keeping enterprise governance proprietary.
* **Remote-diff blind spot:** Reviews serialized text diffs over REST/GraphQL rather than local CoW worktrees, live compiler diagnostics, or `SCIP`/LSP symbol graphs.
* **Passive comment loop:** Posts Markdown comments on remote PRs instead of validating suggested tests directly inside an isolated merge queue.
* **Historical `AGPL-3.0` contamination hazard:** Any unpinned commit from the `qodo-ai/pr-agent` `AGPL-3.0` window breaks `MIT` clean-room hygiene.
* **Sharbh native closure:** Replaces remote Python webhooks with pure-Rust `srx-verify` + `srx-vcs` (`ChangeId` diffs, `Tree-sitter`/`SCIP` subgraphs, `srx-oracle` execution, and `Refinery` merge queue).

```mermaid
flowchart LR
    Local["Local git / jj Diff (ChangeId)"] --> Index["srx-index Tree-sitter + SCIP Subgraph"]
    Index --> Verify["srx-verify (Summary / Risk / Patch / Test Gaps)"]
    Playbooks["CAS-Pinned SKILL.md + .srx/taste.md + ast-grep-core"] --> Verify
    Verify --> Oracle["srx-oracle Isolated Worktree Test Run"]
    Oracle --> Queue["Refinery Merge Queue"]
```

---

## Release Notes and Feature Evolution

* **`v0.51.0` (verified `2026-12-20`, `17,159` stars):** Active community-maintained release under `The-PR-Agent/pr-agent` (`MIT`) after ownership transfer.
* **Community donation & relicensing (April 2026):** Moved from `qodo-ai/pr-agent` (`AGPL-3.0`) to independent `The-PR-Agent/pr-agent` (`MIT`), leaving commercial Merge Pro inside Qodo.
* **Initial release (July 2023):** Launched by CodiumAI (later Qodo) under `Apache-2.0` before intermediate shift to `AGPL-3.0`.
* **Agentic Toolbox shift:** Qodo consolidated IDE extensions and legacy actions into `Qodo Command` CLI with local review, `--ui`, and MCP server support.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `/describe` | PR comment | Generates PR summary and labels | `srx-verify` local change summary |
| `/review` | PR comment | Emits risk score and diff findings | `srx-verify` + `ast-grep-core` diagnostics |
| `/improve` | PR comment | Proposes inline patch hunks | Verified patch inside CoW worktree |
| `/ask` | PR comment | Answers questions over PR diff | `srx-index` `SCIP` symbol-subgraph Q&A |
| `pr_reviewer` TOML config | Repo config | Configures token caps and filters | `.srx/taste.md` + `SKILL.md` playbooks |
| `qodo review --ui` | CLI flag | Opens local review web interface | Native `srx-ui` / `srx-tui` / `srx-web` |

---

## Developer Workflow Analysis

1. **Remote PR trigger:** Developer pushes a branch; Git host webhook invokes Python `PR-Agent` Action to fetch serialized diffs over REST/GraphQL.
2. **Heuristic hunk trim:** `PR-Agent` drops lockfiles/generated outputs to fit token limits and prompts external LLMs with `/describe`, `/review`, or `/improve`.
3. **Passive feedback:** Bot posts Markdown comments on the PR without compiling or running suggested tests inside a worktree.
4. **Sharbh upgrade:** `srx-verify` runs locally on `ChangeId` diffs using exact `SCIP`/Tree-sitter subgraphs, runs generated tests via `srx-oracle`, and feeds verified patches into `Refinery`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `17,159` GitHub stars on `The-PR-Agent/pr-agent`, release `v0.51.0`, pushed `2026-12-19`, SPDX `MIT`.
* **License history:** Three distinct license states (`Apache-2.0` -> `AGPL-3.0` -> `MIT`) across repository history (`2023–2026`).
* **Review latency & precision:** Exact false-positive rates and diff-to-comment latency versus local pure-Rust `srx-verify` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **License-churn risk (pain point):** Historical `AGPL-3.0` commits inside `qodo-ai/pr-agent` create compliance exposure for any unpinned fork or copied prompt snippet.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `The-PR-Agent/pr-agent` `v0.51.0` as of `2026-12-20`; track Python webhook dependencies and prompt-injection risks in PR bodies.
* **Prompt injection via PR text (pain point):** Untrusted PR descriptions, commit messages, and code comments travel directly into LLM review prompts with Git-host write tokens nearby.
* **No local compiler/test grounding (pain point):** Serialized diff reviews lack typecheckers, LSP diagnostics, and real test execution, producing speculative comments.
* **Open-core split (pain point):** Org-wide rules and multi-repo indexing stay behind commercial Qodo Merge Pro.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clear review-action UX (`/describe`, `/review`, `/improve`, `/ask`); `17,159` stars; multi-Git-host coverage; pragmatic lockfile/diff budgeting; community `MIT` stewardship. |
| **Weaknesses** | Severe license history (`Apache-2.0 -> AGPL-3.0 -> MIT`); Python webhook overhead; lacks AST/SCIP/compiler grounding; passive PR comments without test execution; open-core split. |
| **Opportunities** | Pure-Rust `srx-verify` + `srx-vcs` + `srx-oracle` turns passive diff comments into executed, `ChangeId`-tracked merge-queue verification offline. |
| **Threats** | Native coding agents and Git hosts absorbing `/describe` and `/review` features directly; license distrust from prior `AGPL-3.0` shift. |

### Strategic Takeaways

* **SO:** Reproduce the discrete summary/risk/patch/test workflow natively in pure-Rust `srx-verify` with exact `Tree-sitter` + `SCIP` subgraphs.
* **WO:** Execute suggested tests immediately in isolated worktrees via `srx-oracle` instead of posting unverified Markdown advice.
* **ST:** Enforce uniform CAS-pinned `SKILL.md` playbooks, `.srx/taste.md`, and `ast-grep-core` rules pre-commit, pre-push, and in CI—free of SaaS upsells.
* **WT:** Maintain a zero-copy clean-room wall against `PR-Agent` code and prompts to avoid any `AGPL-3.0` historical contamination.

---

## Competitive Positioning and TCO

| Dimension | `PR-Agent` (`v0.51.0`) / `Qodo` | `CodeRabbit` / GitHub Copilot PR | `srx-verify` + `srx-oracle` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` community / Proprietary Qodo | Commercial SaaS | `MIT` (`$0`) | `MIT` core + BYOK/local weights |
| **Idle Footprint** | Python container / CI Action | Remote SaaS | In-process Rust worker | Zero Python, zero remote webhook |
| **Offline / Air-Gap** | Needs Git-host API + LLM API | Cloud-only SaaS | Fully local + local weights | `AirgapLocal` default |
| **Extensibility** | TOML prompts / Qodo Rules | SaaS org settings | `SKILL.md` + `ast-grep-core` | Pre-commit -> CI parity |
| **Governance / Risk** | Historical `AGPL-3.0` churn | Vendor lock-in | Clean-room `MIT` + `ChangeId` | Verified merge-queue closure |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Code Reviewer** | Triage large PRs fast with risk grading and summaries. | Speculative comments ignore real compiler/test output. | Low; clean workflow mental model. | Local `srx-verify` summaries backed by `SCIP` + live tests. |
| **Repo Maintainer** | Enforce coding rules uniformly before merge. | Open-core splits lock multi-repo rules in SaaS. | Low; replace TOML rules with `SKILL.md` + `.srx/taste.md`. | Identical local pre-commit, pre-push, and CI enforcement. |
| **Legal / OSS Lead** | Avoid historical copyleft contamination. | `Apache-2.0 -> AGPL-3.0 -> MIT` audit burden. | High if pinning older forks. | Pure clean-room `MIT` Rust implementation. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged Git-host webhook triggers bogus review runs. | Webhook secret validation on CI/Actions. | Misconfigured self-hosted deployments risk spoofing. |
| **Tampering** | Prompt injection in PR body steers `/improve` patch. | Human review before merging suggestions. | Needs `TrustRank::UntrustedExternal` isolation on PR text. |
| **Repudiation** | Review comment edited or bot skipped without audit trail. | Git host PR comment history. | No local hash-chained `srx-audit.db` tied to `ChangeId`. |
| **Information Disclosure** | Private diff sent to remote LLM or SaaS webhook. | Self-hosted CLI with BYOK endpoint option. | Remote Git-host API round-trip violates `AirgapLocal`. |
| **Denial of Service** | Massive PR triggers huge context spend / webhook timeouts. | Lockfile exclusion and token-budget compression. | Needs persistent SQLite 5-breaker cost caps. |
| **Elevation of Privilege** | Over-scoped Git-host bot token merges or pushes code. | Read/comment scopes recommended in docs. | Keep merge rights behind `ApprovalReceipt` gates. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Historical `AGPL-3.0` commit reuse** | Critical | Low | License breach in `MIT` product | Clean-room / `cargo-deny` audit | Copy zero code or prompts from `PR-Agent`. |
| **PR prompt injection alters review** | High | Medium | Misleading approval or unsafe patch | `TrustRank` taint tags + human check | Run suggested patches through `srx-oracle` tests. |
| **Missed cross-file bug from diff trim** | Medium | High | Bug slips past review | Exact `SCIP` subgraph check | Replace heuristic trim with `srx-index` call graph. |
| **Git-host API rate limit / outage** | Low | Medium | Delayed review comments | Action retry / error log | Run reviews locally on `git`/`jj` diffs. |
| **Runaway LLM bill on large refactor PR** | Medium | Medium | Elevated API spend | Cost alerts | Enforce `srx-llm` token caps + circuit breakers. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering managers, repo maintainers, and code reviewers on GitHub, GitLab, Bitbucket, and Azure DevOps who automate PR triage and compliance rules. |
| **Positioning & Messaging** | Slash-command PR automation (`/describe`, `/review`, `/improve`, `/ask`) in community `MIT` `PR-Agent` (`v0.51.0`) paired with commercial Qodo Merge Pro governance. |
| **Distribution & Acquisition Channels** | `The-PR-Agent/pr-agent` (`17,170` stars), Git-host CI Actions and webhooks, `Qodo Command` CLI (`--ui`, MCP hooks), and `docs.pr-agent.ai`. |
| **Pricing, Packaging & Monetization** | Open-core split after April 2026 community donation: `MIT` `PR-Agent` CLI/Actions (`$0`) feed proprietary Qodo Merge Pro and cross-repo rules (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Zero-friction PR comment triggers and token-budgeted diff compression win single-repo teams; org-wide Qodo Rules and multi-repo indexing drive enterprise upgrades. |
| **Ecosystem, Partnerships & Moats** | Broad four-forge webhook reach (GitHub, GitLab, Bitbucket, Azure DevOps), though retired IDE plugins and three license shifts (`Apache-2.0 -> AGPL-3.0 -> MIT`) eroded trust. |
| **Retention, Expansion & Risks** | Speculative comments without compiler or test execution, `AGPL-3.0` fork-history risk, and Git-host native review bots threaten long-term retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Win teams frustrated by passive PR comment noise without real test runs, commercial Qodo SaaS gates, or `AGPL-3.0` historical provenance exposure.
* **Migration & proof-of-value:** Replace TOML `pr_reviewer` webhooks with clean-room `MIT` `srx-verify`, `srx-vcs` `ChangeId` diffs, `srx-index` `Tree-sitter`/`SCIP` subgraphs, `ast-grep-core` + `.srx/taste.md` playbooks, and `srx-oracle` + `Refinery` merge queues.
* **Counter-messaging:** Ship identical pre-commit, pre-push, and CI verification locally offline with zero Python containers, zero Git-host round-trips, and zero `PR-Agent` code or prompt reuse.

---

## How Sharbh Surpasses or Uses This

### What Makes PR-Agent / Qodo Effective Today

* Clean separation of PR review ergonomics into discrete commands (`/describe`, `/review`, `/improve`, `/ask`) plus pragmatic lockfile/generated-file budgeting.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-verify` + `srx-vcs`:** Generates change summaries, risk scores, inline patch suggestions, and test gaps straight from local `git`/`jj` diffs and immutable `ChangeId` provenance—zero Python runtime, zero Git-host API round-trip.
* **Exact `SCIP` subgraphs:** Replaces heuristic hunk truncation with exact `Tree-sitter` + `SCIP`/LSP symbol subgraphs from `srx-index`.
* **Local rules & merge-queue closure:** Replaces commercial "Rules and Skills" SaaS with CAS-pinned `SKILL.md` playbooks, `.srx/taste.md`, and `ast-grep-core` Tier 0 rules; executes suggested tests inside isolated worktrees via `srx-oracle` feeding `Refinery`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero code or prompt reuse from PR-Agent (blocking any historical `AGPL-3.0` contamination).
* Never couples developer review feedback to remote Git-host webhooks or Python service containers.
* Never locks core repository rule enforcement behind proprietary SaaS tiers.

---

## Primary Sources

* [The-PR-Agent/pr-agent GitHub repository](https://github.com/The-PR-Agent/pr-agent)
* [PR-Agent Official Documentation](https://docs.pr-agent.ai/)
* [PR-Agent Releases (`v0.51.0`)](https://github.com/The-PR-Agent/pr-agent/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 6, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
