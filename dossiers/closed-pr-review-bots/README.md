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
| **CLI** | Partial | Bito ships local CLI/plugin tools; most bots trigger primarily via remote GitHub/GitLab webhooks. |
| **TUI** | None | No dedicated full-screen terminal UI ships. |
| **Desktop GUI** | Indirect | Cursor Bugbot ties tightly into Cursor IDE; other platforms remain web/forge-centric. |
| **IDE** | Partial | Bito, Sourcery, and Cursor Bugbot offer editor integration for pre-PR feedback and autofix handoff. |
| **Web** | Full | Cloud dashboards manage review rules, PR metrics, codebase graphs, and team billing. |
| **Mobile** | None | Reviewed inside GitHub/GitLab mobile web views only. |
| **Tablet** | None | Same web-only review surface. |
| **TV** | None | No TV wallboard ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Whole-codebase graph indexing (`Greptile`):** Indexes full repository symbols and cross-file dependencies instead of reviewing isolated diff hunks alone.
* **Cloud VM autofix (`Cursor Bugbot Autofix`):** Spins up ephemeral cloud virtual machines to generate and push remediation patches for flagged defects.
* **Multi-agent consensus filters (`Cubic`):** Uses secondary review/ranking passes to cut noisy stylistic comments and boost signal-to-noise ratio.
* **Rule-driven PR gates (`Ellipsis`, `Sourcery`, `Bito`):** Enforces custom plain-English repository rules and style conventions posted directly into PR review threads.

---

## Core Concepts and Technical Mechanisms

* **Repo-wide semantic context:** Pulls callers, types, and cross-file invariants beyond the changed lines to spot multi-file regressions.
* **Closed cloud ingestion pipeline:** Clones or indexes private repositories inside vendor infrastructure to build embeddings and call graphs.
* **Automated patch loops:** Pairs PR comment generation with one-click suggestions or autonomous cloud VM autofix branches.
* **Team rule memory:** Learns recurring team feedback to suppress false positives and repeat known anti-patterns.

```mermaid
flowchart LR
    Pr["GitHub / GitLab PR Webhook"] --> Index["Cloud Code Graph + Vector Index"]
    Index --> Review["Multi-Agent LLM Reviewer"]
    Rules["Team Rules / History"] --> Review
    Review --> Comments["PR Comments + Severity Triage"]
    Comments --> Fix["Cloud VM Autofix Branch"]
```

---

## Empirical Metrics and Benchmarks

* **Relative benchmark standing:** Public suites such as Martian's Code Review Bench compare Greptile, CodeRabbit, Cubic, and peers on bug recall versus noise; exact rankings shift per release (`Unmeasured` inside Sharbh harnesses).
* **Local pre-push latency vs. webhook review:** Cloud indexing plus webhook queues introduce multi-second to multi-minute delays versus Sharbh's `<200 ms` local `VerifyLane 0` (`Unmeasured`).
* **Cost per PR at scale:** Per-seat and metered review fees vary significantly across plans (`Undisclosed` fixed table).

---

## Security Posture, CVEs, and User Pain Points

* **Private source-code egress:** Requires granting third-party SaaS apps GitHub/GitLab repository read/write access and cloud indexing storage.
* **Vendor cloud VM execution:** Autonomous autofix bots run project code and build scripts inside third-party VMs requiring secret scoping.
* **Comment fatigue and false positives:** Aggressive bots flood large PRs with speculative warnings, slowing human review queues instead of accelerating them.
* **Closed-source opacity:** Detection prompts, graph indexes, and ranking logic cannot be audited, self-hosted freely, or reproduced offline.
* **Late feedback timing:** Catching defects after opening remote PRs wastes CI cycles and context-switches developers back from later tasks.

---

## Architectural Trade-offs and Limitations

* **Per-seat commercial rent:** Stacks extra monthly subscriptions atop IDE and LLM provider spend.
* **No local offline mode:** Fails completely inside `Airgap-Local` or strict-sovereignty repositories.
* **Disconnected from merge-queue provenance:** Review verdicts live in ephemeral forge comments rather than immutable `ChangeId` attestations.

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
