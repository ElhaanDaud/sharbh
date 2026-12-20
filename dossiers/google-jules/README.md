# Google Jules

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Google Jules](https://jules.google) | [Google Blog: Jules](https://blog.google)
* **Access & License:** **Proprietary** Google Labs cloud service (entered read-only / stopped accepting new tasks **November 11, 2026**; permanent shutdown **December 31, 2026**)
* **Language / Stack:** Google Cloud Linux VMs powered by Gemini (2.5 Pro / 3 Pro), web app (`jules.google`), CLI (`Jules Tools`), and Alpha REST API (internal runtime stack unverified)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Google Jules**
<!-- srx:research:start -->
* **Verified Snapshot:** source `jules.google` (read-only `2026-11-11`; permanent shutdown `2026-12-31`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | `Jules Tools` CLI and Alpha REST API stop accepting tasks ahead of December 31, 2026 shutdown. |
| **TUI** | None | No local offline terminal UI shipped. |
| **Desktop GUI** | None | Cloud web app only. |
| **IDE** | None | Operated asynchronously via GitHub PRs rather than inside local editors. |
| **Web** | Deprecated | `jules.google` entered read-only mode November 11, 2026; permanent shutdown December 31, 2026. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shutdown timeline:** Stopped accepting new tasks and entered read-only mode on **November 11, 2026**; permanent shutdown scheduled **December 31, 2026** (eleven days after this snapshot).
* **Issue-label trigger (`"jules"`):** Historically cloned GitHub repositories into ephemeral Google Cloud VMs whenever a maintainer applied the `"jules"` issue label, generated a step plan, ran tests, and opened a PR.
* **Product consolidation:** Google folded async coding-agent work into **Google Antigravity** and native Gemini developer surfaces.
* **Disqualification rationale:** Imminent permanent shutdown (`2026-12-31`) plus proprietary closed cloud-only design eliminate any integration or runtime viability.

---

## Core Concepts and Technical Mechanisms

* **Asynchronous issue-to-PR VM loop:** Cloned GitHub repos into disposable cloud VMs, authored explicit implementation plans for review, executed test commands (`pytest`, `npm test`, `cargo test`), and submitted pull requests asynchronously.
* **Multi-surface Alpha triggers:** Combined `jules.google` web dashboard, `Jules Tools` CLI, and an Alpha REST API for scripted task queueing and webhook notifications.
* **Single-vendor Gemini execution:** Relied exclusively on Google-hosted Gemini 2.5 Pro / 3 Pro models without BYOK or local-weight fallback.
* **Plan-approval checkpoint:** Presented an editable multi-step diff plan before executing repository edits, reducing blind autonomous drift.
* **Ecosystem consolidation target:** Google moved async coding workflows toward `Google Antigravity` and native Gemini developer surfaces ahead of `2026-12-31` termination.

```mermaid
flowchart LR
    Issue["GitHub Issue (label: jules)"] --> Api["jules.google / Jules Tools (Read-Only 2026-11-11)"]
    Api --> Vm["Google Cloud VM (Gemini 2.5 / 3 Pro)"]
    Vm --> Plan["Step Plan + Tests + PR"]
    Api -. "Shutdown 2026-12-31" .-> Eol["Consolidated into Google Antigravity"]
```

---

## Empirical Metrics and Benchmarks

* **Remaining operational window:** `0` new tasks accepted since November 11, 2026; `11` days remaining until permanent shutdown on December 31, 2026.
* **Offline parity:** `0%` offline operation; proprietary cloud VMs only.
* **Historical SWE benchmarks:** Published Google blog claims are superseded by EOL status (`Unmeasured` independently inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Abrupt Labs service sunsetting:** Teams automating backlog triage around `"jules"` labels and Alpha APIs faced forced migration within weeks of read-only cutover.
* **Cloud-only source custody:** Required cloning private GitHub repositories onto Google Cloud VMs managed by a closed experimental service.
* **Single-model lock-in:** Offered zero ability to swap models, run offline weights, or self-host the runner.
* **Disconnected from local ADE state:** Cloud PRs bypassed local worktree editors, compiler caches, and `ChangeId` provenance logs.

---

## Architectural Trade-offs and Limitations

* **Permanent end of life:** Dead product as of December 31, 2026.
* **Closed proprietary runtime:** Zero open-source code, crates, or self-hosted escape hatch.
* **GitHub-centric PR loop:** Lacked local-first edit/compile/debug speed and multi-forge portability.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* No longer viable for new adoption; serves solely as a clean historical pattern for issue-label-triggered asynchronous PR workers running inside disposable sandboxes.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Rejected outright due to permanent shutdown (`2026-12-31`) and proprietary cloud-only architecture (`ADR-0001`, `ADR-0006`).
* **Durable local-first replacement (`srx-kernel` + `Refinery`):** Executes asynchronous background PR tasks natively across Task DAG IR worktree waves with local Tier 1/2 sandboxes and optional `srx-cluster` K8s burst (`ADR-0002`, `ADR-0003`, `ADR-0004`, `FF-ORC-001`).
* **Immune to vendor shutdowns:** Runs `MIT` pure-Rust binaries offline over local Git/Jujutsu repos with model-neutral routing (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never build core developer automation on experimental proprietary SaaS products subject to abrupt shutdown.
* Never couple background PR agents exclusively to one vendor's cloud VMs and Gemini APIs.
* Never strand async tasks outside local editing and verification tooling.

---

## Primary Sources

* [Google Jules Official Site](https://jules.google)
* [Google Blog: Introducing Jules](https://blog.google)
* [Google Antigravity Dossier](../google-antigravity/README.md)

---

## Cross-References

* [Firebase Studio Dossier](../firebase-studio/README.md)
* [Google Antigravity Dossier](../google-antigravity/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
