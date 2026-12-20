# Renovate

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [renovatebot/renovate](https://github.com/renovatebot/renovate)
* **Access & License:** **AGPL-3.0** *(strong copyleft)* — maintained by **Mend** (formerly WhiteSource), which also sells commercial Community/Enterprise agreements
* **Language / Stack:** **TypeScript** (Node.js runtime)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Renovate**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `renovatebot/renovate` | SPDX `AGPL-3.0` | release `45.44.5` | stars `23,573` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Renovate (`renovatebot/renovate`) is a widely deployed dependency automation bot covering 90+ package managers (Cargo, npm, Docker, Terraform, GitHub Actions, and more) across GitHub, GitLab, Bitbucket, Azure DevOps, and Gitea. It offers fine-grained `renovate.json` grouping, scheduling, lockfile maintenance, and automated PR rebasing.

---

## Architectural Trade-offs & Limitations

* **Strong Copyleft (`AGPL-3.0`):** `AGPL-3.0` directly violates Sharbh's `MIT` licensing policy for modifying, embedding, vendoring, or offering networked services built on its code.
* **Heavy Node.js Runtime & Forge Coupling:** Requires Node.js and targets remote Git forge PR pipelines rather than local-first multi-agent worktree verification lanes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broadest package-manager coverage (90+ ecosystems) and expressive grouping/scheduling rules (`renovate.json`) across nearly all Git hosting providers.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** `AGPL-3.0` strong copyleft prevents embedding, modifying, or bundling Renovate in Sharbh's `MIT` core.
* **No direct integration or bundling:** Sharbh excludes Renovate from its Cargo graph, release archives, and default workflows. Users may continue running Renovate independently inside their own external CI pipelines, while Sharbh reviews any resulting PRs through `srx-vcs` and Refinery.
* **Permissive local alternative:** Sharbh keeps local Cargo dependency/license/advisory checks in native Rust lanes and treats `MIT`-licensed `dependabot-core` strictly as an optional external `Interop` target where needed.

### Structural Weaknesses Sharbh Refuses to Inherit
* `AGPL-3.0` copyleft contagion entering an `MIT OR Apache-2.0` ADE or networked daemon service.
* Heavy Node.js updater runtimes embedded inside Sharbh's `<50 MB` idle control plane.
* Relying exclusively on remote forge PR bots instead of local pre-merge verification gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
