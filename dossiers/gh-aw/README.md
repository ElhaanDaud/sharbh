# GitHub Agentic Workflows (gh-aw)

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [github/gh-aw](https://github.com/github/gh-aw)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** CLI extension and compiler (`gh aw compile`), **JavaScript** bundled threat-detection/helpers, **GitHub Actions** runtime
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GitHub Agentic Workflows (`gh-aw`)** (`github/gh-aw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/gh-aw` | SPDX `MIT` | release `v1.4.8` | stars `5,872` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `gh aw` GitHub CLI extension compiles Markdown workflow specs into locked `.lock.yml` Actions files. |
| **TUI** | None | No interactive terminal UI ships upstream. |
| **Desktop GUI** | None | No standalone native desktop application ships upstream. |
| **IDE** | Partial | Standard Markdown and YAML editor support with frontmatter schema validation. |
| **Web** | Partial | Executes inside GitHub Actions runners with logs visible in the GitHub web UI. |
| **Mobile** | None | No dedicated app beyond standard GitHub Mobile workflow logs. |
| **Tablet** | None | No tablet-specific layout. |
| **TV** | None | No 10-foot wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* **Static security compile chain:** `gh aw compile --actionlint --zizmor --poutine` validates generated Actions YAML with three security linters in one pass.
* **Bundled JS threat detector (`v1.4+`):** Replaced the deprecated external `github/gh-aw-threat-detection` binary with an inline JS detector running inside the setup action.
* **Committed `.lock.yml` invariant:** Requires committing both the `.md` source workflow and its compiled `.lock.yml` deterministically.
* **`safe-outputs` buffering caps:** Enforces `max-links`, character caps, and schema limits inside a separate privileged write job reading `agent_output.json`.

---

## Core Concepts & Technical Mechanisms

GitHub Agentic Workflows (`github/gh-aw`) is an `MIT` compiler and GitHub CLI extension that turns Markdown + YAML frontmatter specs into least-privilege, auditable GitHub Actions workflows.

* **Markdown-to-Actions compiler:** Authors declare triggers, engines, and permissions in YAML frontmatter plus plain-English instructions; `gh aw compile` emits a locked `.lock.yml` Actions workflow.
* **Read-only agent jobs by default:** Runs coding agents (`Copilot`, `Claude`, `Gemini`, etc.) inside firewalled containers with read-only repo tokens so prompt injections cannot push directly.
* **Buffered `safe-outputs` gate:** Agents propose actions via `MCP` or `agent_output.json`; a separate privileged job validates caps (`max-links`, length limits) and applies approved GitHub API writes.
* **External `safe-outputs` targets:** Routes gated notifications/updates to `Slack`, `Jira`, `Discord`, or `Notion` using scoped credentials outside agent memory.
* **Built-in JS threat-detection job (`v1.4+`):** Runs automatically after main agent execution and before applying `safe-outputs`, checking the *original activation prompt* (never untrusted agent artifacts) for prompt injections and secret leaks.
* **Multi-linter compile checks:** Integrates `--actionlint`, `--zizmor`, and `--poutine` directly into `gh aw compile` to catch workflow injection bugs early.
* **Multi-engine support:** Abstracts `Copilot`, `Claude Code`, `Gemini`, and compatible engines behind one permission and output schema.
* **GitHub platform coupling:** Compiled `.lock.yml` artifacts run strictly on GitHub Actions runners and APIs.
* **Slow CI iteration tax:** Every workflow tweak requires commit, push, and Actions runner boot rather than sub-second local testing.
* **Local pre-flight mirror:** Sharbh copies the same propose-then-gate discipline locally via `Cedar`, `srx-sandbox`, and `srx-oracle` (`ADR-0007`), exporting `gh-aw` Markdown only as optional CI `Interop`.

```mermaid
flowchart LR
    MD["Workflow .md + YAML Frontmatter"] --> Compile["gh aw compile --actionlint --zizmor --poutine"]
    Compile --> Lock[".lock.yml (Committed)"]
    Lock --> Agent["Agent Job (Read-Only Token + Firewall)"]
    Agent -->|"agent_output.json / MCP"| Detect["Threat-Detection Job (Original Intent Check)"]
    Detect --> Safe["Privileged safe-outputs Job (Caps + Writes)"]
    Sharbh["srx-ci Export + srx-oracle Local Pre-Flight"] -.exports optional.-> MD
```

---

## Release Notes and Feature Evolution

* **`v1.4.8` (verified `2026-12-20`, `5,871` stars):** Active `MIT` releases refining `safe-outputs`, engine adapters, and compile-time linters.
* **Bundled threat-detection migration (`v1.4.x`):** Retired the separate `github/gh-aw-threat-detection` binary in favor of a JS detector bundled directly into the setup action, comparing outputs against the original activation prompt.
* **Expanded security linter flags:** Standardized `--actionlint --zizmor --poutine` validation during `gh aw compile`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `gh aw compile` | CLI | Compiles `.md` -> deterministic `.lock.yml` | Exported optionally by `srx-ci` |
| `--actionlint --zizmor --poutine` | Compile flags | Runs 3 Actions static security checks | Complements `srx-verify` CI gates |
| `safe-outputs` | Frontmatter | Buffers writes in separate privileged job | Mirrors `Cedar` + `ApprovalReceipt` gate |
| `max-links` / char caps | `safe-outputs` | Caps outbound spam/injection blast radius | Enforced on `srx-bots` outbound posts |
| Threat-detection job | Runtime (`v1.4+`) | Screens `agent_output.json` vs intent prompt | Mirrors `srx-oracle` independent check |
| Read-only default token | Runner perm | Blocks direct `git push` / write API calls | Default inside `srx-sandbox` workers |

---

## Developer Workflow Analysis

1. **Author & compile:** Engineer writes `.github/workflows/<name>.md` and runs `gh aw compile --actionlint --zizmor --poutine`, committing both `.md` and `.lock.yml`.
2. **Read-only execution:** GitHub Actions boots the agent inside a firewalled runner with a read-only token; proposed writes go into `agent_output.json`.
3. **Intent-anchored threat check:** Bundled JS threat-detection job compares proposals against the original activation prompt before any write executes.
4. **Privileged apply:** Separate `safe-outputs` job enforces caps and executes scoped API calls—mirrored locally in Sharbh before any push consumes Actions minutes.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `5,871` GitHub stars on `github/gh-aw`, release `v1.4.8`, pushed `2026-12-20`, SPDX `MIT`.
* **Security linter integration:** Bundles `3` static Actions analyzers (`actionlint`, `zizmor`, `poutine`) in one compile step.
* **Runner boot & threat-check latency:** Exact Actions minute cost and detection false-positive rates remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Exemplary privilege separation:** Separating read-only agent jobs from threat-checked, capped `safe-outputs` write jobs blocks direct prompt-injected pushes.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `github/gh-aw` `v1.4.8` as of `2026-12-20`; track GitHub Actions expression-injection patterns (mitigated via `zizmor`/`poutine`).
* **GitHub platform lock-in (pain point):** Compiled `.lock.yml` artifacts execute strictly on GitHub Actions, not GitLab, Forgejo, or local laptops.
* **Slow push-and-wait loop (pain point):** Iterating on workflow behavior consumes remote Actions minutes instead of sub-second local feedback.
* **Static-cap ceiling (pain point):** Fixed character and `max-links` limits stop noisy spam but still need semantic review for subtle secret leaks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Official GitHub `MIT` project (`5,871` stars); read-only agent jobs + `safe-outputs` separation; `v1.4+` intent-anchored threat detection; built-in `--actionlint --zizmor --poutine`. |
| **Weaknesses** | Strict GitHub Actions lock-in; slow commit-push-wait iteration loop; Go/JS extension dependency; no local editor, PTY, or worktree runtime. |
| **Opportunities** | `srx-ci` can export verified `gh-aw` Markdown workflows for GitHub repos while Sharbh runs fast local `srx-oracle` pre-flights first. |
| **Threats** | Actions billing spikes from runaway scheduled agent workflows; over-reliance on static caps without semantic secret matching. |

### Strategic Takeaways

* **SO:** Treat `gh-aw` as an optional GitHub Actions `Interop` target exported by `srx-ci` after fast local `srx-oracle` validation.
* **WO:** Reuse the exact propose-then-gate architecture locally via `Cedar` policies, disposable `srx-sandbox` workers, and `ApprovalReceipt` gates.
* **ST:** Always run `--actionlint --zizmor --poutine` and commit deterministic `.lock.yml` outputs when exporting to GitHub.
* **WT:** Never rely on remote push-and-wait CI loops as the primary local agent iteration path.

---

## Competitive Positioning and TCO

| Dimension | `gh-aw` (`v1.4.8`) | Plain GitHub Actions | `srx-ci` + `srx-oracle` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + Actions minutes | Actions minutes | `MIT` (`$0`) | `MIT` core + optional `Interop` |
| **Idle Footprint** | Remote Actions runners | Remote Actions runners | Local pure-Rust worker | Zero cloud wait for local checks |
| **Offline / Air-Gap** | Blocked (GitHub cloud) | Blocked (self-host optional) | Fully offline | `AirgapLocal` default |
| **Extensibility** | `.md` frontmatter + `safe-outputs` | Raw YAML | `SKILL.md` + `Cedar` | Exportable `gh-aw` + local parity |
| **Security Posture** | Read-only + threat job + 3 linters | Manual YAML hygiene | `srx-sandbox` + `Cedar` | Defense-in-depth local + CI |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **GitHub Maintainer** | Run AI triage/docs automation without giving push tokens. | Raw Actions prompts risk prompt-injected PRs/pushes. | Moderate; `.lock.yml` ties to GitHub Actions. | `srx-ci` export + fast local `srx-oracle` pre-flight. |
| **DevSecOps Engineer** | Lint agentic CI workflows for expression injections. | Manual reviews miss subtle Actions pitfalls. | Low; `--actionlint --zizmor --poutine` CLI. | Standardize compile-time checks in CI gates. |
| **Multi-Forge Team** | Keep automation portable across local, GitLab, and GitHub. | `gh-aw` runs strictly on GitHub Actions. | High if locking core logic in `.md`/`.lock.yml`. | Canonical local `srx-ci` IR exporting optional `gh-aw`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Issue comment mimics workflow trigger instruction. | Trigger filters + original activation prompt check. | Public repos still expose untrusted issue text. |
| **Tampering** | Prompt-injected agent edits `.lock.yml` or pushes code. | Read-only token on agent job; writes via `safe-outputs`. | PRs altering `.md`/`.lock.yml` need strict codeowner review. |
| **Repudiation** | Automated write hides which prompt caused action. | Deterministic `.lock.yml` + Actions logs. | Export signed receipts into `srx-audit.db`. |
| **Information Disclosure** | Agent leaks secrets in `safe-outputs` comment. | Bundled JS threat-detection job checks outputs. | Pair with Sharbh linear-time secret matcher. |
| **Denial of Service** | Scheduled agent loop burns Actions minutes or posts spam. | `max-links` / character caps in `safe-outputs`. | Add hard spend/concurrency limits per workflow. |
| **Elevation of Privilege** | Vulnerable Actions YAML grants write token to untrusted step. | `--zizmor` and `--poutine` static compile checks. | Keep `safe-outputs` credentials tightly scoped. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale `.lock.yml` out of sync with `.md`** | Medium | High | Workflow runs old spec or fails | Compile check in CI | Re-run `gh aw compile` and commit both files. |
| **Subtle secret leak past static caps** | High | Medium | Secret posted to public issue/PR | Threat job + secret scan | Revoke token; tighten secret-matcher gate. |
| **Actions minutes spike from cron loop** | Medium | Medium | Elevated GitHub billing | Billing/usage alerts | Cap schedule frequency; pre-flight locally. |
| **False-positive threat-detection block** | Low | Medium | Legitimate `safe-outputs` halted | Job log review | Inspect original intent prompt; adjust rules. |
| **Non-GitHub forge migration** | Medium | Low | `.lock.yml` unusable on GitLab/Forgejo | Architecture audit | Keep canonical logic in forge-neutral `srx-ci`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitHub repository maintainers, DevSecOps engineers, and CI automation teams that run AI triage or docs workflows and refuse to grant push tokens to agents. |
| **Positioning & Messaging** | Frames `gh-aw` (`github/gh-aw`, `MIT`, `v1.4.8`, `5,872` stars) as least-privilege Markdown-to-Actions workflows that pair read-only jobs with `safe-outputs` and intent threat checks. |
| **Distribution & Acquisition Channels** | Distributes as an official GitHub CLI extension (`gh aw`) via GitHub (`5,872` stars, pushed `2026-12-21`) and compiles `.md` specs into Actions `.lock.yml` files. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` open-source tooling while execution consumes standard GitHub Actions runner minutes and configured `Copilot`, `Claude`, or `Gemini` API usage. |
| **Sales Motion & Adoption Loop** | Adopts natively inside GitHub repos: author `.github/workflows/<name>.md`, run `gh aw compile --actionlint --zizmor --poutine`, commit `.lock.yml`, and trigger on repo events. |
| **Ecosystem, Partnerships & Moats** | Deep first-party GitHub Actions integration plus bundled `v1.4+` JS threat detection and `Slack`/`Jira`/`Discord`/`Notion` `safe-outputs` create a strong GitHub ecosystem moat. |
| **Retention, Expansion & Risks** | Strict GitHub Actions lock-in blocks GitLab/Forgejo/local execution, commit-push-wait CI loops stall debug work, and runaway cron jobs risk Actions bill spikes. |

### Sharbh Counter-GTM Playbook

* **Optional GitHub Actions export compatibility:** Position `gh-aw` as a supported `Interop` CI target exported from canonical `srx-ci` specs when repositories already standardize on GitHub Actions.
* **Zero-lock-in local-first workflow path:** Run sub-second local `srx-oracle`, `Cedar` policies, `ApprovalReceipt` gates, and `srx-sandbox` read-only workers (`ADR-0007`). Export deterministic `.md` and `.lock.yml` (`--actionlint --zizmor --poutine`) artifacts only when GitHub Actions runs are required.
* **Forge-neutral boundary messaging:** Keep `gh-aw` strictly optional so canonical workflow logic stays inside `MIT` pure-Rust `srx-ci`. Portable specs run across local laptops, Forgejo, GitLab, and GitHub without cloud CI lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes gh-aw Effective Today

* Exemplary `MIT` CI privilege separation: read-only agent jobs, intent-anchored `v1.4+` JS threat detection, capped `safe-outputs`, and one-command `--actionlint --zizmor --poutine` validation.

### How Sharbh Outperforms or Uses It

* **Optional remote CI `Interop`:** `srx-ci` exports verified Markdown specs for `gh-aw` when repositories target GitHub Actions; `gh-aw` never becomes Sharbh's primary local runtime.
* **Local propose-then-gate mirror:** Applies the same separation locally with `Cedar` policies, disposable `srx-sandbox` workers, and `ApprovalReceipt` gates (`ADR-0007`).
* **Sub-second local pre-flight:** Runs `srx-oracle` locally before any workflow push spends GitHub Actions minutes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Cloud-only CI lock-in as the primary agent execution loop.
* Slow push-and-wait debug cycles for routine workflow edits.
* Direct write credentials inside agent-accessible execution containers.

---

## Primary Sources

* [github/gh-aw GitHub repository](https://github.com/github/gh-aw)
* [GitHub Agentic Workflows Security & Threat Detection Docs](https://github.com/github/gh-aw/blob/main/README.md)
* [gh-aw Releases (`v1.4.8`)](https://github.com/github/gh-aw/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
