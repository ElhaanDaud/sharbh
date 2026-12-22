# Dependabot

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dependabot/dependabot-core](https://github.com/dependabot/dependabot-core)
* **Access & License:** `dependabot/dependabot-core` **MIT** (relicensed from Prosperity Public License 2.0 by GitHub); hosted GitHub Dependabot service **Proprietary**
* **Language / Stack:** Ruby (`dependabot-core`) + Go wrapper CLI (`dependabot/cli`), typically run in per-ecosystem updater containers
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dependabot (`dependabot-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dependabot/dependabot-core` | SPDX `MIT` | release `v0.409.0` | stars `5,911` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Companion `dependabot/cli` runs `dependabot update` locally or inside custom CI pipelines. |
| **TUI** | None | Structured CLI and JSON job logs only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Partial | Schema validation for `dependabot.yml`; no native IDE runtime plugin. |
| **Web** | Full | Hosted GitHub UI (proprietary) renders alerts, PRs, and update logs. |
| **Mobile** | None | No native mobile app (reachable via GitHub Mobile web/PR views). |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI invocation:** `dependabot update --directory <dir> --package-ecosystem <eco>` (or YAML job-file inputs) runs one updater container and outputs JSON/diff payloads.
* **Credential proxy vars:** `LOCAL_GITHUB_ACCESS_TOKEN` and proxy configs isolate registry tokens from updater subprocesses.
* **Self-hosted wrappers:** Community tools wrap `dependabot/cli` or `dependabot-core` for `GitLab CI`, `Azure DevOps`, and `Forgejo`/`Gitea` automated PR creation.
* **Ecosystem breadth note:** Covers fewer total ecosystems than `AGPL-3.0` `Renovate` (90+), while staying permissively `MIT`-licensed.

---

## Core Concepts and Technical Mechanisms

`Dependabot` (`dependabot-core` `v0.409.0`, `MIT`, `5,911` stars) is GitHub's Ruby dependency-update engine. Paired with the Go `dependabot/cli` runner, it resolves outdated or vulnerable packages across 20+–30+ ecosystems and emits updated manifest/lockfile diffs.

* **`MIT` relicensing milestone:** Moved from the Prosperity Public License 2.0 to permissive `MIT`, allowing self-hosters and alternate forges (`Forgejo`, `GitLab`, `Gitea`) to audit and run `dependabot-core`.
* **Per-ecosystem Ruby updaters:** Isolates manifest parsing, registry resolution, changelog fetching, and lockfile regeneration for `Cargo`, `npm`, `Bundler`, `pip`, `Maven`, `Gradle`, `Go`, `Docker`, `Terraform`, and `GitHub Actions`.
* **Declarative `dependabot.yml`:** Configures update schedules, target directories, grouping rules, open-PR caps, and ignored versions inside `.github/dependabot.yml`.
* **Security advisory integration:** Pairs lockfile resolution with vulnerability databases to emit targeted patch bumps automatically.
* **Official `dependabot/cli` runner:** Provides a standalone Go CLI (`dependabot update <ecosystem> <repo>`) executing local or self-hosted update jobs outside GitHub's proprietary scheduler.
* **Diff-only open-source boundary:** `dependabot/cli` emits local file diffs and update plans; it opens pull requests only via wrapper scripts (such as `example-cli-usage`).
* **Private registry proxy auth:** Accepts scoped tokens (such as `LOCAL_GITHUB_ACCESS_TOKEN`) through proxy configs so updater containers hide credentials from untrusted post-install scripts.
* **Hosted vs OSS split:** GitHub's scheduling engine, UI badges, alert triage, and coordination infrastructure remain proprietary SaaS.
* **Container-per-ecosystem isolation:** Official runs pull dedicated `Docker` images bundling Ruby plus native ecosystem package managers (`cargo`, `node`, `python`, `go`).
* **Stale PR rebasing:** Hosted service rebases open dependency branches automatically when base branches advance.

```mermaid
flowchart LR
  Cfg["dependabot.yml / Job Spec"] --> CLI["dependabot/cli (Go Runner)"]
  CLI --> Proxy["Auth Credential Proxy"]
  CLI --> Core["dependabot-core Container (Ruby + Ecosystem Tools)"]
  Core --> Reg["Package Registries + Advisories"]
  Core --> Diff["Updated Manifests / Lockfile Diffs"]
  Diff --> Forge["Custom PR Script or Hosted GitHub PRs"]
```

---

## Release Notes and Feature Evolution

* **`MIT` relicensing transition:** Relicensed `dependabot/dependabot-core` from Prosperity Public License 2.0 to permissive `MIT`, unlocking broader forge reuse.
* **`v0.409.0` (`5,911` stars, pushed `2026-12-20`):** Active Ruby core release line with ongoing ecosystem updater maintenance and `dependabot/cli` container parity.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** only; zero Ruby runtime or updater containers inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.github/dependabot.yml` | Repo config | Schedules, grouping, PR caps, ignores | Read by `srx-vcs` / CI only |
| `dependabot update` | CLI cmd | Runs one container updater, emits diff | Optional CI leaf `Interop` |
| `LOCAL_GITHUB_ACCESS_TOKEN` | Env var | Scoped token passed via auth proxy | Host proxy only; never sandbox |
| `example-cli-usage` | Wrapper | Opens forge PRs from diff payloads | External forge automation |
| Hosted Dependabot Alerts | SaaS | Proprietary GitHub scheduling & triage | Consumed as incoming PRs |

---

## Developer Workflow Analysis

1. **Hosted GitHub PR loop:** Teams commit `.github/dependabot.yml`; GitHub schedules container runs and opens grouped or advisory-driven PRs.
2. **Self-hosted CLI loop:** CI runners on `GitLab`, `Forgejo`, or `Gitea` invoke `dependabot/cli` with job YAML files and submit PRs through wrapper scripts.
3. **Sharbh integration loop:** Sharbh treats Dependabot PRs as untrusted candidate branches entering local **Refinery** (`sccache`, `cargo-nextest`, license allowlist, `VerificationEnvelope`) before merge.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `5,911` GitHub stars, release `v0.409.0`, pushed `2026-12-20`, license `MIT` (`dependabot/dependabot-core`).
* **Updater image cost:** Container-per-ecosystem images add substantial disk and cold-start overhead relative to local Rust `cargo update` and offline advisory audits (`Unmeasured` exact image MB in repo).
* **Benchmark note:** Sharbh contains no local runtime comparison between `dependabot-core` `v0.409.0` and `Renovate` `45.44.5`.

---

## Security Posture, CVEs, and User Pain Points

* **Ruby + container weight:** Embedding Ruby interpreters and multi-ecosystem `Docker` images inside a `<50 MB` idle Rust ADE violates Sharbh's footprint target.
* **No built-in PR creation in CLI:** Self-hosters using `dependabot/cli` must write or adopt wrapper glue to open branches and PRs on non-GitHub forges.
* **GitHub-centric hosted UX:** Zero-config alerts, scheduling, and UI controls live strictly inside proprietary GitHub SaaS.
* **Remote PR focus:** Operates around asynchronous forge PR loops rather than immediate local CoW worktree verification lanes.
* **Breaking bump noise:** Automated lockfile bumps break builds or introduce excluded licenses unless gated through local test and policy queues before merge.
* **CVE status:** `Undisclosed` in repo snapshot; monitor upstream `dependabot-core` and underlying ecosystem package-manager advisories.

---

## SWOT Analysis

* **Strengths:** Permissive `MIT` core engine; clean credential-proxy separation; wide adoption of `.github/dependabot.yml`; reliable GitHub security patching.
* **Weaknesses:** Heavy Ruby + container-per-ecosystem runtime; diff-only OSS CLI lacking native PR creation; proprietary hosted scheduler and UI.
* **Opportunities:** Clean forge-neutral CI integration via `dependabot/cli`; pre-merge gating of bump PRs inside Sharbh's Refinery queue.
* **Threats:** `Renovate` covers 90+ ecosystems vs Dependabot's smaller set; untrusted package post-install scripts during lockfile regeneration; SaaS lock-in on GitHub.

### Strategic Takeaways

* Consume Dependabot PRs cleanly as external `Interop` inputs while running fast native Rust advisory and license checks locally.
* Never merge automated dependency bumps without full local build, test, and `Cargo` license allowlist verification.

---

## Competitive Positioning and TCO

| Dimension | `Dependabot` (`MIT` core / SaaS) | `Renovate` (`AGPL-3.0`) | Native Rust (`cargo-deny` / `cargo-audit` patterns) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` core; hosted GitHub SaaS | `AGPL-3.0` (`Disqualified` link) | Permissive OSS (`$0` local) | Core strictly `MIT` |
| **Idle Footprint** | Multi-GB container images on run | Heavy `Node.js` + container runs | Small native binary (`<50 MB`) | `<50 MB` idle RSS |
| **Ecosystem Breadth** | 20+–30+ ecosystems | 90+ ecosystems | Rust / `Cargo` native | Polyglot via CI `Interop` |
| **Offline / Air-Gap** | Needs registries & container pulls | Needs registries & `Node.js` | Offline advisory DB cache | Local-first |
| **Sharbh Status** | Optional CI leaf `Interop` | Excluded from linkage | Built-in local lane | Zero Ruby in `srxd` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Maintainer** | Patch vulnerable lockfiles fast. | Hosted bumps break builds or licenses. | Low; keep `dependabot.yml`. | Refinery gates every bump PR. |
| **Self-Host Admin** | Run updates off GitHub SaaS. | `dependabot/cli` lacks PR creation. | Medium; wrapper scripts needed. | Clean CI leaf `Interop`. |
| **Rust Systems Dev** | Audit `Cargo.lock` offline. | Container images stall laptops. | Zero; native CLI checks. | Instant local Rust audit path. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged dependency PR mimics Dependabot. | GitHub App signatures on SaaS. | Verify author identity before auto-queue. |
| **Tampering** | Malicious `build.rs` or post-install script alters repo. | Isolated updater containers. | Enforce `Cedar` and network limits in CI. |
| **Repudiation** | Unclear origin of lockfile mutation. | Job JSON logs and commit trailers. | Record bump digest in `VerificationEnvelope`. |
| **Information Disclosure** | Registry token leaks into subprocess env. | Credential proxy (`LOCAL_GITHUB_ACCESS_TOKEN`). | Keep raw tokens strictly outside sandboxes. |
| **Denial of Service** | PR storm floods CI runners. | `open-pull-requests-limit` & grouping. | Cap Refinery queue concurrency per repo. |
| **Elevation of Privilege** | Vulnerable transitive crate enters `srxd`. | Manual review and CI tests. | Enforce `Cargo` license allowlist and audit gate. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Incompatible license introduced** | High | Medium | Legal/clean-room violation | License allowlist check | Block merge in Refinery. |
| **Breaking minor/major bump** | Medium | High | Broken main branch CI | `cargo-nextest` & doc tests | Reject PR and pin version. |
| **Token leaked in updater job** | Critical | Low | Private registry compromise | Proxy config audit | Rotate token; isolate proxy. |
| **Container cold-start stall** | Low | High | Slow CI/local update run | CI timing telemetry | Run updates on scheduled CI only. |
| **CLI diff without PR wrapper** | Low | Medium | Unsubmitted updates on non-GitHub forge | Empty PR queue | Add minimal CI PR adapter. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GitHub repository maintainers, DevSecOps teams, and self-hosted forge admins (`GitLab`, `Forgejo`, `Gitea`, `Azure DevOps`) who automate lockfile security bumps. |
| **Positioning & Messaging** | Default GitHub dependency-update standard (`dependabot-core` `v0.409.0`) that pairs `.github/dependabot.yml` declarative rules with `MIT` container updaters and `dependabot/cli`. |
| **Distribution & Acquisition Channels** | Built-in GitHub UI and security alerts funnel, `dependabot/dependabot-core` (`5,911` stars), standalone Go `dependabot/cli`, and ecosystem container images. |
| **Pricing, Packaging & Monetization** | `dependabot-core` and `dependabot/cli` are free `MIT` (relicensed from Prosperity Public License 2.0). Hosted GitHub Dependabot scheduling and triage UI run as proprietary GitHub SaaS (`Undisclosed` enterprise splits in dossier). |
| **Sales Motion & Adoption Loop** | Platform-embedded adoption: commit `.github/dependabot.yml` for instant hosted PRs. Self-hosters run `dependabot/cli` inside custom CI jobs with `LOCAL_GITHUB_ACCESS_TOKEN` and PR wrapper scripts. |
| **Ecosystem, Partnerships & Moats** | Deep native GitHub advisory integration, credential-proxy isolation, and broad lockfile coverage (`Cargo`, `npm`, `Bundler`, `pip`, `Maven`, `Gradle`, `Go`, `Docker`, `Terraform`, `GitHub Actions`). |
| **Retention, Expansion & Risks** | Covers fewer ecosystems (`20+`–`30+`) than `AGPL-3.0` `Renovate` (`90+`), relies on heavy Ruby containers, lacks native PR submission in `dependabot/cli`, and breaks untested builds. |

### Sharbh Counter-GTM Playbook

* **Optional CI forge bridge:** Consume Dependabot PRs via `srx-vcs` or invoke containerized `dependabot/cli` jobs strictly out-of-process in CI lanes (`FF-BLD-004`, `ADR-0001`, `ADR-0006`).
* **Zero-lock-in native workflow:** Route bump branches through `srx-verify` and **Refinery** (`sccache`, `cargo-nextest`, `cargo test --doc`, `Cargo` allowlist, `VerificationEnvelope`). Run offline Rust advisory and lockfile checks locally (`ADR-0002`–`ADR-0005`).
* **Optional-tool boundary:** Keep Ruby interpreters and multi-gigabyte updater containers completely outside `<50 MB` `srxd` so local Rust hygiene needs zero Docker or GitHub SaaS dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` core updater library spanning major ecosystems (`Cargo`, `npm`, `pip`, `Go`, `Maven`, `Docker`, `GitHub Actions`).
* Widely adopted `dependabot.yml` config format and predictable GitHub security patching.
* Clean credential-proxy separation keeping registry secrets outside ecosystem subprocesses.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Never embeds Ruby or `dependabot-core` containers inside `srxd`. Teams consume Dependabot PRs via `srx-vcs` or invoke containerized `dependabot/cli` jobs optionally inside CI lanes (`ADR-0001`, `ADR-0006`, `FF-BLD-004`).
* **Native Rust audits locally:** Runs Rust advisory, license, and lockfile checks (`cargo-deny` / `cargo-audit` patterns) offline locally with zero Ruby containers or GitHub push required (`ADR-0002`, `ADR-0003`).
* **Refinery pre-merge gating:** Routes dependency bump branches through local `srx-verify` and Refinery (`sccache`, `cargo-nextest`, `cargo test --doc`, `VerificationEnvelope`) to catch transitive regressions before merge (`ADR-0004`, `ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Ruby runtime or ecosystem updater containers bundled inside Sharbh's `MIT` binary.
* No dependency-hygiene workflow locked exclusively to hosted GitHub PR pipelines.
* No automated dependency bumps merged without full local build, test, and license verification.

---

## Primary Sources

* [dependabot/dependabot-core GitHub repository](https://github.com/dependabot/dependabot-core)
* [dependabot/cli standalone Go runner](https://github.com/dependabot/cli)
* [dependabot-core MIT relicensing announcement](https://github.blog/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
