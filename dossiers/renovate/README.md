# Renovate

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [renovatebot/renovate](https://github.com/renovatebot/renovate)
* **Access & License:** Strong network copyleft, **AGPL-3.0** *(maintained by Mend; commercial Community/Enterprise agreements sold separately)*
* **Language / Stack:** TypeScript / `Node.js` CLI (`npx renovate`, Docker `renovate/renovate`), 90+ package-manager adapters, `renovate.json` rules engine
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Renovate**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `renovatebot/renovate` | SPDX `AGPL-3.0` | release `45.44.5` | stars `23,573` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Mend Renovate (`45.44.5`) is a widely adopted automated dependency-update bot licensed under **`AGPL-3.0`**. It scans repositories across 90+ ecosystems, opens grouped upgrade pull requests, and manages lockfile refreshes across nearly every Git forge.

* **90+ package managers:** Covers `Cargo`, `npm`, `pnpm`, `yarn`, `pip`, `poetry`, `Maven`, `Gradle`, `Go`, `.NET`, `Composer`, `Docker`, `Terraform`, `Helm`, and `GitHub Actions`.
* **Declarative `renovate.json`:** Defines update schedules, semantic-version rules, grouping, branch prefixes, labels, and PR rate limits per repository.
* **Smart grouping and scheduling:** Bundles related minor/patch bumps (such as monorepo workspaces or linters) and schedules PR creation outside working hours to reduce noise.
* **`packageRules` automerge engine:** Automerges low-risk minor/patch updates when CI passes while holding major upgrades for human review.
* **Dependency Dashboard issue:** Maintains a living tracking issue listing pending, rate-limited, errored, and ignored dependency updates inside the forge.
* **Merge Confidence badges:** Displays release notes, changelogs, package age, and community adoption/passing stats to inform review decisions.
* **Broad forge support:** Connects to `GitHub`, `GitLab`, `Bitbucket`, `Azure DevOps`, `Gitea`, `Forgejo`, and `AWS CodeCommit` (unlike GitHub-coupled hosted Dependabot).
* **Centralized org presets:** Self-hosted instances inherit shared preset repos (`extends: ['config:base']`) to standardize compliance across hundreds of repositories.
* **Self-hosted CLI and Docker:** Runs inside `GitHub Actions`, `GitLab CI`, `Jenkins`, `Azure Pipelines`, or cron containers via `renovate/renovate` images.
* **Local dry-run mode:** Accepts a `local` platform target via Docker/CLI to validate `renovate.json` changes before pushing branches remotely.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `renovate` Node.js CLI and `renovate/renovate` Docker images for CI/cron and local dry-runs. |
| TUI | None | Logs structured JSON/text runs; no interactive TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | Partial | JSON schema validation for `renovate.json` inside editors; no first-party IDE runtime plugin. |
| Web | Partial | Dependency Dashboard rendered inside forge issues; commercial Mend UI exists outside OSS CLI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auth and forge vars:** `RENOVATE_TOKEN`, `GITHUB_COM_TOKEN`, `RENOVATE_PLATFORM`, `RENOVATE_ENDPOINT`, and `RENOVATE_REPOSITORIES` configure self-hosted runs.
* **Dry-run and logging:** `--dry-run=full`, `LOG_LEVEL=debug`, and `RENOVATE_PLATFORM=local` preview edits safely without opening remote PRs.
* **Security posture:** Running Renovate with broad forge write tokens and arbitrary post-upgrade task commands (`postUpgradeTasks`) requires strict allowlists to prevent RCE via malicious repo configs.
* **`AGPL-3.0` compliance trigger:** Modifying Renovate and exposing it as a networked service to third parties obligates full source disclosure under `AGPL-3.0`.

---

## Architecture

```mermaid
flowchart LR
  Cron["CI / Cron / Mend Cloud Trigger"] --> CLI["Renovate CLI (Node.js, AGPL-3.0)"]
  Cfg["renovate.json + Org Presets"] --> CLI
  CLI --> Mgr["90+ Package Managers (Cargo / npm / Docker / TF)"]
  Mgr --> Reg["Upstream Registries + Changelogs"]
  CLI --> Forge["Git Forge PRs + Dependency Dashboard Issue"]
  Forge --> CI["Repo CI / Automerge Rules"]
```

* Renovate is engineered as a remote forge batch updater rather than a lightweight local-first ADE verification lane.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `23,573` GitHub stars, release `45.44.5`, pushed `2026-12-20`, license `AGPL-3.0`.
* **Ecosystem breadth:** Supports 90+ package managers (substantially broader than `dependabot-core`'s ~20+ ecosystems).
* **Benchmark note:** Sharbh contains no runtime or memory benchmark comparing Renovate `45.44.5` against `cargo update` or `dependabot-core`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Strong copyleft (`AGPL-3.0`):** Directly violates Sharbh's strict `MIT` license policy for embedding, modifying, vendoring, or operating derived networked services.
* **Heavy `Node.js` and container runtime:** Exceeds Sharbh's `<50 MB` idle pure-Rust control-plane budget and requires installing or mounting multi-ecosystem toolchains (`cargo`, `npm`, `python`, `go`).
* **Forge PR churn vs local verification:** Pushes update branches remotely before local multi-agent worktree testing unless wrapped with separate pre-merge verification queues.
* **Config attack surface (`postUpgradeTasks`):** Self-hosted multi-repo runners risk arbitrary command execution if untrusted repository configs trigger shell hooks.
* **Commercial agreement split:** Enterprise SLAs and hosted management apps sit behind Mend commercial contracts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broadest dependency-manager coverage (90+ ecosystems) and richest grouping, scheduling, and automerge rules (`renovate.json`) across nearly all Git forges.
* Merge Confidence metrics and Dependency Dashboard issues curb PR alert fatigue for large organizations.
* Flexible self-hosted Docker/CI deployment keeps internal registry credentials inside customer networks.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** `AGPL-3.0` strong copyleft forbids embedding, modifying, or bundling Renovate inside Sharbh's `MIT` core.
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows. Users may run Renovate independently inside their own external CI pipelines, while Sharbh reviews incoming PRs in `srx-vcs` and Refinery.
* **Permissive local-first path:** Runs native Rust `Cargo` license, advisory, and lockfile checks locally (`cargo deny`, `cargo audit` patterns) and tracks `MIT`-licensed `dependabot-core` strictly as optional external `Interop`.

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
