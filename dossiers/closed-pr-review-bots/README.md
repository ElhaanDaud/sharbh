# Closed PR Review Bots (`Greptile`, `BugBot`, `Sourcery`, `Cubic`, `Ellipsis`, `Bito`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Greptile](https://www.greptile.com) | [Cursor Bugbot](https://cursor.com/bugbot) | [Sourcery](https://sourcery.ai) | [Cubic](https://www.cubic.dev) | [Ellipsis](https://www.ellipsis.dev) | [Bito](https://bito.ai)
* **Access & License:** **Proprietary** commercial SaaS platforms (Bito offers a limited free tier plus IDE/CLI plugins; Sourcery offers free OSS tiers; Greptile, Cursor Bugbot, Cubic, and Ellipsis are closed commercial products)
* **Language / Stack:** Closed cloud code-graph indexers, vector stores, proprietary AST engines, Git-host PR bots, and cloud VM autofix agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `Greptile / Cursor Bugbot / Sourcery / Cubic / Ellipsis / Bito` | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `Bito` ships local CLI/plugin tools; most bots trigger via remote `GitHub`/`GitLab` webhooks. |
| **TUI** | None | No dedicated full-screen terminal UI ships. |
| **Desktop GUI** | Partial | `Cursor Bugbot` ties into `Cursor` IDE; others remain web/forge-centric. |
| **IDE** | Partial | `Bito`, `Sourcery`, and `Cursor Bugbot` offer editor hooks for pre-PR feedback and autofix. |
| **Web** | Full | Cloud dashboards manage review rules, PR metrics, codebase graphs, and team billing. |
| **Mobile** | None | Reviewed only inside `GitHub`/`GitLab` mobile web views. |
| **Tablet** | None | Same web-only review surface. |
| **TV** | None | No TV wallboard ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Whole-codebase graph indexing (`Greptile`):** Indexes full repository symbols and cross-file dependencies beyond changed diff hunks.
* **Cloud VM autofix (`Cursor Bugbot Autofix`):** Launches ephemeral cloud VMs to generate and push remediation patches.
* **Multi-agent consensus filters (`Cubic`):** Applies secondary review/ranking passes to cut noisy stylistic comments.
* **Rule-driven PR gates (`Ellipsis`, `Sourcery`, `Bito`):** Enforces custom plain-English repo rules posted directly into PR threads.

---

## Core Concepts & Technical Mechanisms

* **Repo-wide semantic context:** Pulls `callers`, `types`, and cross-file invariants beyond diff hunks to catch multi-file regressions.
* **Closed cloud ingestion pipeline:** Clones private repos onto vendor infrastructure to build `embeddings` and `call graphs`.
* **Automated patch loops:** Pairs PR comments with one-click suggestions or cloud `VM` `autofix` branches.
* **Team rule memory:** Learns recurring feedback to suppress false positives and repeat known anti-patterns.
* **Whole-repo indexing (`Greptile`):** Tracks `symbol` edges across files instead of reviewing isolated patches alone.
* **Ephemeral autofix VMs (`Cursor Bugbot`):** Spins up third-party cloud `VMs` to build and push remediation `diffs`.
* **Multi-pass noise filtering (`Cubic`):** Uses secondary ranking agents to drop low-signal style comments.
* **Plain-English policy rules (`Ellipsis`, `Sourcery`, `Bito`):** Injects team conventions directly into remote `GitHub`/`GitLab` threads.
* **Post-push webhook timing:** Triggers only after remote `PR` creation, delaying feedback relative to local `<200 ms` `VerifyLane 0`.
* **Ephemeral comment governance:** Stores review verdicts in `forge` threads rather than immutable `ChangeId` attestations.

```mermaid
flowchart LR
    Pr["GitHub / GitLab PR Webhook"] --> Index["Cloud Code Graph + Vector Index"]
    Index --> Review["Multi-Agent LLM Reviewer"]
    Rules["Team Rules / History"] --> Review
    Review --> Comments["PR Comments + Severity Triage"]
    Comments --> Fix["Cloud VM Autofix Branch"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Diff-bot to code-graph shift** | Platforms (`Greptile`) indexed full repository symbol graphs. | Caught multi-file defects missed by single-hunk prompts. |
| **Noise-filtering & rules** | `Cubic`, `Ellipsis`, `Sourcery`, and `Bito` added multi-pass ranking and custom rules. | Raised comment signal-to-noise without solving cloud egress. |
| **Cloud VM autofix wave** | `Cursor Bugbot` added ephemeral cloud VMs pushing fix branches. | Added third-party code execution and secret-scoping risk. |

* **Release cadence:** Closed SaaS products ship continuously; exact version tags remain `Undisclosed`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Integration | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `GitHub` / `GitLab` App webhooks | Org / repo | Grants repository read/write access and triggers PR reviews. |
| Plain-English review rules | Repo / SaaS | Customizes suppression rules and anti-pattern checks per team. |
| Cloud VM autofix toggles | SaaS dashboard | Enables ephemeral VM execution and automated fix pushes. |
| **Internal prompts / ranking config** | Closed SaaS | Detection prompts and scoring weights remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Install forge App:** Org grants GitHub/GitLab webhook access to index the repo on vendor infrastructure.
2. **Open remote PR:** Developer pushes commits and waits for webhook queueing and cloud indexing.
3. **Read bot comments:** Multi-agent LLM reviewer posts findings ranked by severity inside PR threads.
4. **Trigger autofix:** Developer clicks suggestion or dispatches a cloud VM autofix branch.
5. **Tune team rules:** Reviewers suppress noisy comments inside the vendor dashboard rather than Git-versioned policies.

---

## Empirical Metrics and Benchmarks

* **Benchmark standing:** Public suites such as Martian's `Code Review Bench` compare `Greptile`, `CodeRabbit`, `Cubic`, and peers; rankings shift per release (`Unmeasured` inside Sharbh CI).
* **Webhook vs. local latency:** Cloud indexing and webhook queues add seconds to minutes vs. Sharbh's `<200 ms` local `VerifyLane 0` (`Unmeasured`).
* **Cost per PR:** Per-seat and metered pricing varies across plans (`Undisclosed` fixed table).

---

## Security Posture, CVEs, and User Pain Points

* **Private source egress:** Requires granting third-party SaaS apps GitHub/GitLab read/write access and cloud storage.
* **Vendor cloud VM execution:** Autofix bots run project code and build scripts in third-party VMs requiring strict secret scoping.
* **Comment fatigue & false positives:** Aggressive bots flood large PRs with speculative warnings, slowing human review queues.
* **Closed-source opacity:** Prompts, graph indexes, and ranking logic cannot be audited, self-hosted, or run offline.
* **Late post-push feedback:** Catching defects after opening PRs wastes CI minutes and forces context switches.
* **CVE record:** No verified composite CVE advisory appeared in this snapshot (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Whole-codebase call graphs catch multi-file logic bugs; multi-pass filters cut noise; one-click autofix patches reduce toil. |
| **Weaknesses** | Mandatory private-code cloud egress; closed proprietary prompts; per-seat SaaS rent; late webhook timing; zero offline `Airgap-Local`. |
| **Opportunities** | Developers want repo-wide semantic impact review running locally before `git push` at zero token cost in `VerifyLane 0`. |
| **Threats** | Local `CodeGraph` (`srx-index` + `scip_edges`) paired with `srx-verify` and `Refinery` removes cloud egress and SaaS fees. |

### Strategic Takeaways

* Replicate whole-codebase 1–2 hop impact queries cleanly inside offline `srx-index` (`tree-sitter` + `scip_edges`).
* Shift review left to `<200 ms` local `VerifyLane 0` and sandboxed CoW worktree fixes before any remote push.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Closed PR Bots (`Greptile`/`Bugbot`/etc.)** | Proprietary SaaS platforms | Cloud graphs + VMs; zero offline `Airgap-Local` | Per-seat commercial rent (`Undisclosed`); forge/dashboard lock-in |
| **Open review harnesses (`CodeRabbit`/etc.)** | Mixed OSS/commercial | Often cloud-indexed | Variable SaaS/hosted infra cost |
| **Sharbh (`srx-index` + `srx-verify`)** | Pure-Rust **`MIT`** local reviewer | `<200 ms` `VerifyLane 0` + offline `CodeGraph`; full `Airgap-Local` | Zero license cost; zero extra SaaS seats |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Code reviewer / tech lead** | Catch real multi-file regressions without drowning in style nitpicks. | Low switching cost: move plain-English rules into `srx-verify` / `ast-grep-core`. |
| **Feature developer** | Fix defects right before pushing rather than chasing late PR comments. | Strong pull off remote webhooks to local `VerifyLane 0` + CoW autofix. |
| **CISO / regulated team** | Review code thoroughly without cloning private repos to bot clouds. | Hard blocker in closed SaaS bots; satisfied by offline `srx-index` + `Airgap-Local`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Closed PR Bots | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Broad forge App webhooks and tokens govern PR writes. | Require local SSH-signed commits and `ChangeId` provenance. |
| **Tampering** | Untrusted PR comments can prompt autofix VMs into harmful edits. | Tag PR/review text below user `TrustRank` in `srx-agent`. |
| **Repudiation** | Ephemeral forge comments lack immutable proof receipts. | Record review verdicts inside `srx-audit.db` + `VerificationEnvelope`. |
| **Information Disclosure** | Full private repo clones and secrets sit inside vendor clouds/VMs. | Keep `CodeGraph` and review strictly local in `Airgap-Local` mode. |
| **Denial of Service** | Noisy comment storms and VM rebuild loops stall PR merges. | Run deterministic `<200 ms` `VerifyLane 0` gates before LLM review. |
| **Elevation of Privilege** | Autofix cloud VMs execute untrusted repo build scripts with tokens. | Run local autofixes inside `srx-sandbox` with proxy-injected secrets. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Private repo leak via bot SaaS breach** | Critical | Medium | Vendor advisory | Keep source indexing local in `srx-index` (`Airgap-Local`). |
| **Comment noise makes devs ignore bot** | Medium | High | Dismissal rate | Gate `VerifyLane 0` on deterministic AST/compiler checks first. |
| **Autofix VM pushes broken patch** | High | Medium | CI failure | Verify fixes inside `srx-oracle` + `Refinery` before push. |
| **Late webhook wastes CI runner budget** | Low | High | Queue latency | Catch defects pre-push inside local CoW worktrees. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering leaders and PR reviewers across six SaaS buyers (`Greptile`, `Cursor Bugbot`, `Sourcery`, `Cubic`, `Ellipsis`, `Bito`). |
| **Positioning & Messaging** | Whole-codebase call graphs (`Greptile`), multi-pass filters (`Cubic`), and cloud VM autofixes (`Cursor Bugbot`) automate PR review at scale. |
| **Distribution & Acquisition Channels** | GitHub and GitLab App marketplaces, editor extensions (`Bito`, `Sourcery`, `Cursor`), and public `Code Review Bench` scoreboards. |
| **Pricing, Packaging & Monetization** | Proprietary per-seat and metered SaaS tiers (`Undisclosed` unified rates across all six vendors; limited free tiers on Bito and Sourcery). |
| **Sales Motion & Adoption Loop** | Teams grant forge App permissions on one repository, review automated PR threads, tune plain-English rules, and expand org seats. |
| **Ecosystem, Partnerships & Moats** | Hosted call-graph indexes, learned team suppression memory, and tight GitHub/GitLab/Cursor workflows lock teams into SaaS dashboards. |
| **Retention, Expansion & Risks** | Accumulated team rule memory drives renewal; private-code cloud egress, comment storms, and late post-push webhooks repel regulated orgs. |

### Sharbh Counter-GTM Playbook

* Displace closed PR bots where CISO cloud-egress bans, per-seat SaaS rent, comment fatigue, and late post-push webhook latency block velocity.
* Move plain-English PR rules into `MIT` `srx-verify` (`<200 ms` `VerifyLane 0`, `ast-grep-core`), offline `srx-index` `CodeGraph` (`FF-VRF-001`), and `Refinery` (`ADR-0003`, `ADR-0005`).
* Deliver pre-push `Airgap-Local` semantic review, `srx-sandbox` CoW autofix loops, and signed `VerificationEnvelope` receipts (`ADR-0007`) at zero SaaS seat cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Whole-codebase call-graph context catches multi-file logic bugs missed by diff-only prompts.
* Multi-agent filtering and learned team rules lower PR comment noise.
* Automated remediation turns flagged issues directly into candidate fix patches.

### How Sharbh Outperforms or Uses It

* **Zero-egress local `CodeGraph` (`srx-index`):** Builds offline `tree-sitter` skeletons and `scip_edges` indexes on-device for 1–2 hop caller/impact queries (`ADR-0001`, `ADR-0002`, `FF-VRF-001`).
* **Tiered local review (`srx-verify`):** Runs `VerifyLane 0` deterministic checks (`ast-grep-core`, linters, `srx-lint`) in `<200 ms` with zero tokens, escalating to `srx-oracle` blind holdouts before merge (`ADR-0004`, `ADR-0007`).
* **Isolated CoW autofix (`Refinery`):** Fixes verified defects inside sandboxed local worktrees bound to immutable `ChangeId` attestations instead of remote cloud VMs (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload private source trees to proprietary PR-bot clouds by default.
* Never wait for remote forge webhooks when local pre-push review catches defects first.
* Never run unauditable closed-source review prompts or copy proprietary bot code.

---

## Primary Sources

* [Greptile Official Site](https://www.greptile.com)
* [Cursor Bugbot Documentation](https://cursor.com/bugbot)
* [Cubic Official Site](https://www.cubic.dev)
* [Sourcery Official Site](https://sourcery.ai)
* [Ellipsis Official Site](https://www.ellipsis.dev)
* [Bito Official Site](https://bito.ai)

---

## Cross-References

* [CodeRabbit Dossier](../coderabbit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
