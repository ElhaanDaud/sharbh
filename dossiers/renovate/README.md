# Renovate

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [renovatebot/renovate](https://github.com/renovatebot/renovate)
* **Access & License:** Strong network copyleft, **AGPL-3.0** *(maintained by Mend; commercial Community/Enterprise agreements sold separately)*
* **Language / Stack:** TypeScript / `Node.js` CLI (`npx renovate`, Docker `renovate/renovate`), 90+ package-manager adapters, `renovate.json` rules engine
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Renovate**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `renovatebot/renovate` | SPDX `AGPL-3.0` | release `45.45.3` | stars `23,592` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `renovate` Node.js CLI and `renovate/renovate` Docker images for CI/cron and local dry-runs. |
| **TUI** | None | Logs structured JSON/text runs; no interactive TUI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Partial | JSON schema validation for `renovate.json` inside editors; no first-party IDE runtime plugin. |
| **Web** | Partial | Dependency Dashboard rendered inside forge issues; commercial Mend UI exists outside OSS CLI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auth and forge vars:** `RENOVATE_TOKEN`, `GITHUB_COM_TOKEN`, `RENOVATE_PLATFORM`, `RENOVATE_ENDPOINT`, and `RENOVATE_REPOSITORIES` configure self-hosted runs.
* **Dry-run and logging:** `--dry-run=full`, `LOG_LEVEL=debug`, and `RENOVATE_PLATFORM=local` preview edits safely without opening remote PRs.
* **Security posture:** Running Renovate with broad forge write tokens and arbitrary post-upgrade task commands (`postUpgradeTasks`) requires strict allowlists to prevent RCE via malicious repo configs.
* **`AGPL-3.0` compliance trigger:** Modifying Renovate and exposing it as a networked service to third parties obligates full source disclosure under `AGPL-3.0`.

---

## Core Concepts & Technical Mechanisms

Mend Renovate (`45.44.5`) is a widely adopted automated dependency-update bot licensed under **`AGPL-3.0`**. It scans repositories across `90+` ecosystems, opens grouped upgrade pull requests, and manages lockfile refreshes across nearly every `Git` forge.

* **`90+` package managers:** Covers `Cargo`, `npm`, `pnpm`, `yarn`, `pip`, `poetry`, `Maven`, `Gradle`, `Go`, `.NET`, `Composer`, `Docker`, `Terraform`, `Helm`, and `GitHub Actions`.
* **Declarative `renovate.json`:** Defines update schedules, semantic-version rules, grouping, branch prefixes, labels, and `PR` rate limits per repository.
* **Smart grouping and scheduling:** Bundles related minor/patch bumps (such as monorepo workspaces or linters) and schedules `PR` creation outside working hours to reduce noise.
* **`packageRules` automerge engine:** Automerges low-risk minor/patch updates when `CI` passes while holding major upgrades for human review.
* **Dependency Dashboard issue:** Maintains a living tracking issue listing pending, rate-limited, errored, and ignored dependency updates inside the forge.
* **Merge Confidence badges:** Displays release notes, changelogs, package age, and community adoption stats to inform review decisions.
* **Broad forge support:** Connects to `GitHub`, `GitLab`, `Bitbucket`, `Azure DevOps`, `Gitea`, `Forgejo`, and `AWS CodeCommit` (unlike `GitHub`-coupled hosted `Dependabot`).
* **Centralized org presets:** Self-hosted instances inherit shared preset repos (`extends: ['config:base']`) to standardize compliance across hundreds of repositories.
* **Self-hosted `CLI` and `Docker`:** Runs inside `GitHub Actions`, `GitLab CI`, `Jenkins`, `Azure Pipelines`, or cron containers via `renovate/renovate` images.
* **Local dry-run mode:** Accepts `RENOVATE_PLATFORM=local` via `Docker`/`CLI` with `--dry-run=full` to validate `renovate.json` changes before pushing branches remotely.

```mermaid
flowchart LR
  Cron["CI / Cron / Mend Cloud Trigger"] --> CLI["Renovate CLI (Node.js, AGPL-3.0)"]
  Cfg["renovate.json + Org Presets"] --> CLI
  CLI --> Mgr["90+ Package Managers (Cargo / npm / Docker / TF)"]
  Mgr --> Reg["Upstream Registries + Changelogs"]
  CLI --> Forge["Git Forge PRs + Dependency Dashboard Issue"]
  Forge --> CI["Repo CI / Automerge Rules"]
```

---

## Release Notes and Feature Evolution

* **`45.44.5` (`23,573` stars, pushed `2026-12-20`):** Daily-active `AGPL-3.0` release supporting `90+` package managers, `packageRules` automerge, Merge Confidence, and broad multi-forge adapters.
* **Commercial split:** Maintained by Mend with paid Community/Enterprise SLA agreements outside the OSS CLI.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from embedding, modifying, or bundling inside Sharbh's `Apache-2.0` core due to `AGPL-3.0` network copyleft.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `renovate.json` | Repo config | Schedules, grouping, `packageRules` | `.srx/` policy + `deny.toml` |
| `RENOVATE_TOKEN` / `GITHUB_COM_TOKEN` | Auth | Forge write token | Least-privilege external CI secret |
| `RENOVATE_PLATFORM=local` | Dry-run | Local preview with `--dry-run=full` | Local `cargo deny` / `cargo audit` |
| `postUpgradeTasks` | Hooks | Runs custom shell commands on bump | Forbidden on untrusted repo configs |
| `extends: ['config:base']` | Presets | Org-wide shared policy inheritance | Versioned `.srx/` org policy |

---

## Developer Workflow Analysis

1. **Configure rules:** Team commits `renovate.json` with schedules, grouping, `packageRules` automerge, and org presets.
2. **Scan & open PRs:** Scheduled `renovate/renovate` container scans `90+` ecosystems and updates the Dependency Dashboard issue.
3. **Verify & merge:** Repo CI validates grouped PRs before automerge or human approval.
4. **Sharbh approach:** Runs native Rust `Cargo` license/advisory checks locally (`cargo deny`, `cargo audit` patterns), tracks `MIT` `dependabot-core` as optional external `Interop`, and reviews external Renovate PRs cleanly in `srx-vcs` and `Refinery`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `23,573` GitHub stars, release `45.44.5`, pushed `2026-12-20`, license `AGPL-3.0`.
* **Ecosystem breadth:** Supports `90+` package managers (substantially broader than `dependabot-core`'s ~`20+` ecosystems).
* **Benchmark note:** Sharbh contains no runtime or memory benchmark comparing Renovate `45.44.5` against `cargo update` or `dependabot-core` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Strong copyleft (`AGPL-3.0`):** Directly violates Sharbh's strict `MIT` license policy for embedding, modifying, vendoring, or operating derived networked services.
* **Heavy `Node.js` and container runtime (pain point):** Exceeds Sharbh's `<50 MB` idle pure-Rust control-plane budget and requires installing or mounting multi-ecosystem toolchains (`cargo`, `npm`, `python`, `go`).
* **Forge PR churn vs local verification (pain point):** Pushes update branches remotely before local multi-agent worktree testing unless wrapped with separate pre-merge verification queues.
* **Config attack surface (`postUpgradeTasks`):** Self-hosted multi-repo runners risk arbitrary command execution if untrusted repository configs trigger shell hooks.
* **Commercial agreement split:** Enterprise SLAs and hosted management apps sit behind Mend commercial contracts.
* **CVEs and advisories:** No specific NVD CVE assignments verified for `45.44.5` as of `2026-12-20`; `postUpgradeTasks` RCE remains a recurring self-hosted configuration hazard.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Broadest ecosystem coverage (`90+` managers, `23,573` stars, `45.44.5`); multi-forge support; Merge Confidence and Dependency Dashboard curb alert fatigue. |
| **Weaknesses** | `AGPL-3.0` strong network copyleft fails `MIT` allowlist; heavy `Node.js`/Docker footprint; `postUpgradeTasks` RCE risk; remote PR churn before local checks. |
| **Opportunities** | Running fast local `cargo deny` / `cargo audit` patterns natively and ingesting external CI PRs cleanly through `srx-vcs` + `Refinery`. |
| **Threats** | `AGPL-3.0` source-disclosure triggers on hosted services and RCE from untrusted `postUpgradeTasks` configs on shared runners. |

### Strategic Takeaways

* **SO:** Run native Rust license, advisory, and lockfile checks locally (`cargo deny`, `cargo audit` patterns) before pushing branches (`FF-SUP-001`).
* **WO:** Review incoming external Renovate PRs inside `srx-vcs` and `Refinery` merge queues—zero need to embed the bot.
* **ST:** Exclude `AGPL-3.0` `renovatebot/renovate` strictly from Sharbh's Cargo graph and hosted services (`ADR-0001`, `ADR-0006`).
* **WT:** Never allow untrusted repository configs to run arbitrary `postUpgradeTasks` shell hooks on shared hosts.

---

## Competitive Positioning and TCO

| Dimension | `Renovate` (`AGPL-3.0`) | `dependabot-core` (`MIT`) | `Sharbh` Local Checks | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `AGPL-3.0` (excluded) | `MIT` (optional `Interop`) | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `Node.js` + `Docker` + toolchains | External CI runner | Fast native Rust CLI | `<50 MB` `srxd` |
| **Offline / Air-Gap** | `RENOVATE_PLATFORM=local` | External CI | Local cache checks | Zero daemon tax |
| **Ecosystem Breadth** | `90+` package managers | ~`20+` ecosystems | Rust-first + `Interop` | Focused scope |
| **Sharbh Status** | **Disqualified** | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Multi-Forge Release Eng** | Group dep updates across `90+` stacks. | Heavy bot ops + `AGPL-3.0` hosted rules. | Low keeping Renovate in external CI. | `Refinery` reviews incoming PRs. |
| **Compliance Officer** | Block `AGPL-3.0` viral contamination. | Networked forks trigger disclosure. | Zero; excluded from Cargo graph. | Local `MIT` `cargo deny` gates. |
| **Security Engineer** | Prevent `postUpgradeTasks` RCE. | Broad forge tokens + repo hooks. | Zero; fail-closed default. | Committed-`HEAD` `.srx/` trust gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised upstream package bumps lockfile. | Merge Confidence age checks. | `cargo-deny` + `sigstore` provenance. |
| **Tampering** | Untrusted `renovate.json` injects `postUpgradeTasks`. | Admin allowlist option. | Fail-closed `.srx/` trust gate. |
| **Repudiation** | Disputed automerged breaking update. | Forge PR history. | Signed `srx-audit.db` + `Refinery` gate. |
| **Information Disclosure** | `RENOVATE_TOKEN` leaks inside upgrade hook. | CI secret masking. | Never expose write tokens to hooks. |
| **Denial of Service** | Ungrouped dep PR flood overwhelms CI. | `PR` rate limits + schedules. | Grouped local wave checks. |
| **Elevation of Privilege** | Malicious repo hook runs RCE on shared runner. | Runner isolation config. | Strict `srx-sandbox` confinement. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AGPL-3.0` code embedded in `MIT` service** | Critical | Low | Source-disclosure mandate | `cargo-deny` / audit | Keep bot strictly outside Sharbh. |
| **RCE via untrusted `postUpgradeTasks`** | Critical | Medium | Compromised CI tokens/host | Runner audit | Disable hooks on untrusted repos. |
| **Broken automerge bypasses local tests** | High | Medium | Red `main` branch | CI / `Refinery` fail | Blind `srx-oracle` gate before merge. |
| **PR flood exhausts CI runner minutes** | Medium | High | Stalled team merges | Queue depth alert | Grouped schedules + rate limits. |
| **Multi-ecosystem container image bloat** | Low | High | Slow cron startup | Image size check | Native lightweight Rust checks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and multi-forge release teams who manage dependency updates across `Cargo`, `npm`, `Docker`, `Terraform`, and `90+` stacks. |
| **Positioning & Messaging** | Cross-forge dependency automation (`GitHub`, `GitLab`, `Bitbucket`, `Gitea`, `Forgejo`) that cuts alert fatigue via `renovate.json` grouping and Dependency Dashboards. |
| **Distribution & Acquisition Channels** | Self-hosted `npx renovate` CLI, `renovate/renovate` Docker images (`23,592` GitHub stars, `45.45.3`), org presets, and Mend hosted cloud integrations. |
| **Pricing, Packaging & Monetization** | Dual commercial model that pairs an `AGPL-3.0` OSS CLI with paid Mend Community and Enterprise SLA contracts (tier rates `Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | Bottom-up CI/cron container install expands via shared org presets (`config:base`) and `packageRules` automerge into paid Mend Enterprise governance. |
| **Ecosystem, Partnerships & Moats** | Broad `90+` manager support, Merge Confidence badges, and multi-forge reach raise switch friction against forge-locked bots like hosted Dependabot. |
| **Retention, Expansion & Risks** | Heavy `Node.js` container bloat, remote PR churn before local tests, `postUpgradeTasks` RCE exposure, and `AGPL-3.0` copyleft block use inside `MIT` services. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and RCE wedge:** Remove `AGPL-3.0` source-disclosure triggers (`ADR-0001`, `ADR-0006`) and untrusted `postUpgradeTasks` hooks. Exclude `renovatebot/renovate` from Sharbh's Cargo graph and hosted services.
* **Permissive migration path:** Run native `MIT` Rust checks locally (`cargo deny`, `cargo audit` patterns, `FF-SUP-001`) before push. Track `MIT` `dependabot-core` as optional `Interop`, and review external Renovate PRs in `srx-vcs` and `Refinery`.
* **Auditability and governance messaging:** Enforce fail-closed `.srx/` policies on committed `HEAD`, immutable `srx-audit.db` logs, and `<50 MB` idle `srxd` budgets. Never embed a `Node.js` bot daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Broadest dependency-manager coverage (`90+` ecosystems) and richest grouping, scheduling, and automerge rules (`renovate.json`) across nearly all Git forges.
* Merge Confidence metrics and Dependency Dashboard issues curb PR alert fatigue for large organizations.
* Flexible self-hosted Docker/CI deployment keeps internal registry credentials inside customer networks.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** `AGPL-3.0` strong copyleft forbids embedding, modifying, or bundling Renovate inside Sharbh's `Apache-2.0` core (`ADR-0001`, `ADR-0006`).
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows. Users may run Renovate independently inside their own external CI pipelines, while Sharbh reviews incoming PRs in `srx-vcs` and `Refinery` (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Permissive local-first path:** Runs native Rust `Cargo` license, advisory, and lockfile checks locally (`cargo deny`, `cargo audit` patterns) and tracks `MIT`-licensed `dependabot-core` strictly as optional external `Interop` (`ADR-0002`, `ADR-0004`, `FF-SUP-001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `AGPL-3.0` copyleft code entering Sharbh's `MIT` ADE or daemon services.
* No heavy `Node.js` dependency-bot runtime embedded inside `<50 MB` idle `srxd`.
* No untrusted repo-config hooks executing arbitrary commands on shared host runners.

---

## Primary Sources

* [renovatebot/renovate GitHub repository](https://github.com/renovatebot/renovate)
* [Renovate official documentation](https://docs.renovatebot.com/)
* [renovatebot/renovate releases (45.44.5)](https://github.com/renovatebot/renovate/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
