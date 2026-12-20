# Dependabot

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dependabot/dependabot-core](https://github.com/dependabot/dependabot-core)
* **Access & License:** `dependabot/dependabot-core` **MIT** (relicensed from Prosperity Public License 2.0 by GitHub); hosted GitHub Dependabot service **Proprietary**
* **Language / Stack:** Ruby (`dependabot-core`) + Go wrapper CLI (`dependabot/cli`), typically run in per-ecosystem updater containers
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dependabot (`dependabot-core`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dependabot/dependabot-core` | SPDX `MIT` | release `v0.409.0` | stars `5,911` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dependabot (`dependabot-core` `v0.409.0`) is GitHub's `MIT`-licensed dependency-update engine written in Ruby. Paired with the companion `dependabot/cli` binary, it resolves outdated or vulnerable packages across 20+–30+ ecosystems and computes updated manifest/lockfile diffs.

* **`MIT` relicensing milestone:** Transitioned from the restrictive Prosperity Public License 2.0 to permissive `MIT`, enabling self-hosters and alternate forges (`Forgejo`, `GitLab`, `Gitea`) to audit and embed `dependabot-core`.
* **Per-ecosystem Ruby updaters:** Isolates manifest parsing, registry resolution, changelog fetching, and lockfile regeneration for `Cargo`, `npm`, `Bundler`, `pip`, `Maven`, `Gradle`, `Go`, `Docker`, `Terraform`, and `GitHub Actions`.
* **Declarative `dependabot.yml`:** Configures update schedules, target directories, grouping rules, open-PR caps, and ignored versions inside `.github/dependabot.yml`.
* **Security advisory integration:** Pairs lockfile resolution with vulnerability databases to open targeted patching bumps automatically.
* **Official `dependabot/cli` runner:** Provides a standalone Go CLI (`dependabot update <ecosystem> <repo>`) executing local or self-hosted update jobs outside GitHub's proprietary scheduler.
* **Diff-only open-source boundary:** `dependabot/cli` generates local file diffs and update plans; it does not open pull requests automatically without wrapper scripts (such as `example-cli-usage`).
* **Private registry proxy auth:** Accepts scoped tokens (such as `LOCAL_GITHUB_ACCESS_TOKEN`) through proxy configs so updater containers never expose credentials straight to untrusted post-install scripts.
* **Hosted vs OSS split:** GitHub's scheduling engine, UI badges, alert triage, and coordination infrastructure remain proprietary SaaS.
* **Container-per-ecosystem isolation:** Official runs pull dedicated Docker images bundling Ruby plus native ecosystem package managers (`cargo`, `node`, `python`, `go`).
* **Stale PR rebasing:** Hosted service rebases open dependency branches automatically when base branches advance.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Companion `dependabot/cli` runs `dependabot update` locally or inside custom CI pipelines. |
| TUI | None | Structured CLI/JSON job logs only. |
| Desktop GUI | None | No desktop app. |
| IDE | Partial | Schema validation for `dependabot.yml`; no native IDE runtime plugin. |
| Web | Full | Hosted GitHub UI (proprietary) renders alerts, PRs, and update logs. |
| Mobile | None | No native mobile app (reachable via GitHub Mobile web/PR views). |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI invocation:** `dependabot update --directory <dir> --package-ecosystem <eco>` (or YAML job-file inputs) runs one updater container and outputs JSON/diff payloads.
* **Credential proxy vars:** `LOCAL_GITHUB_ACCESS_TOKEN` and proxy configs isolate registry tokens from updater subprocesses.
* **Self-hosted wrappers:** Community tools wrap `dependabot/cli` or `dependabot-core` for `GitLab CI`, `Azure DevOps`, and `Forgejo`/`Gitea` automated PR creation.
* **Ecosystem breadth note:** Covers fewer total ecosystems than `AGPL-3.0` `Renovate` (90+), while staying permissively `MIT`-licensed.

---

## Architecture

```mermaid
flowchart LR
  Cfg["dependabot.yml / Job Spec"] --> CLI["dependabot/cli (Go Runner)"]
  CLI --> Proxy["Auth Credential Proxy"]
  CLI --> Core["dependabot-core Container (Ruby + Ecosystem Tools)"]
  Core --> Reg["Package Registries + Advisories"]
  Core --> Diff["Updated Manifests / Lockfile Diffs"]
  Diff --> Forge["Custom PR Script or Hosted GitHub PRs"]
```

* Keeping `dependabot-core` isolated inside per-ecosystem containers prevents Ruby and native package managers from polluting the host ADE runtime.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `5,911` GitHub stars, release `v0.409.0`, pushed `2026-12-20`, license `MIT` (`dependabot/dependabot-core`).
* **Updater image cost:** Container-per-ecosystem images add substantial disk and cold-start overhead relative to local Rust `cargo update` / advisory audits.
* **Benchmark note:** Sharbh contains no local runtime comparison between `dependabot-core` `v0.409.0` and `Renovate` `45.44.5`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Ruby + container weight:** Embedding Ruby interpreters and multi-ecosystem Docker images inside a `<50 MB` idle Rust ADE is impractical.
* **No built-in PR creation in CLI:** Self-hosters using `dependabot/cli` must write or adopt wrapper glue to open branches and PRs on non-GitHub forges.
* **GitHub-centric hosted UX:** Zero-config alerts, scheduling, and UI controls live strictly inside proprietary GitHub SaaS.
* **Remote PR focus:** Operates around asynchronous forge PR loops rather than immediate local CoW worktree verification lanes.
* **Breaking bump noise:** Automated lockfile bumps can break builds or licenses unless gated through local test/policy queues before merge.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` core updater library spanning major ecosystems (`Cargo`, `npm`, `pip`, `Go`, `Maven`, `Docker`, `GitHub Actions`).
* Widely adopted `dependabot.yml` config format and predictable GitHub security patching.
* Clean credential-proxy separation keeping registry secrets outside ecosystem subprocesses.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Never embeds Ruby or `dependabot-core` containers inside `srxd`. Teams consume Dependabot PRs via `srx-vcs` or invoke containerized `dependabot/cli` jobs optionally inside CI lanes.
* **Native Rust audits locally:** Runs Rust advisory, license, and lockfile checks (`cargo-deny` / `cargo-audit` patterns) offline locally with zero Ruby containers or GitHub push required.
* **Refinery pre-merge gating:** Routes dependency bump branches through local Refinery (`sccache`, `cargo-nextest`, `cargo test --doc`, `VerificationEnvelope`) to catch transitive regressions before merge.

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
