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
* **Disqualification rationale:** Imminent permanent shutdown (`2026-12-31`) plus proprietary closed cloud-only design remove any integration or runtime viability.

---

## Core Concepts & Technical Mechanisms

Google Jules was a proprietary Google Labs asynchronous coding agent that cloned GitHub repos into Google Cloud Linux VMs, now in read-only shutdown mode ahead of permanent termination on December 31, 2026.

* **Asynchronous issue-to-PR VM loop:** Cloned GitHub repos into disposable cloud VMs, authored step plans for review, ran `pytest`, `npm test`, and `cargo test`, and opened pull requests asynchronously.
* **Multi-surface Alpha triggers:** Combined `jules.google` web dashboard, `Jules Tools` CLI, and an Alpha `REST` API for scripted task queueing and webhook alerts.
* **Single-vendor Gemini execution:** Relied exclusively on Google-hosted `Gemini 2.5 Pro` / `Gemini 3 Pro` models without `BYOK` or local-weight fallback.
* **Plan-approval checkpoint:** Presented an editable multi-step diff plan before editing repository files, curbing blind autonomous drift.
* **GitHub-centric PR integration:** Used the `"jules"` issue label as a zero-config asynchronous backlog trigger.
* **Ecosystem consolidation target:** Google moved async coding workflows toward `Google Antigravity` and native Gemini developer surfaces ahead of `2026-12-31` termination.
* **Read-only sunset window (`2026-11-11`):** Stopped accepting new tasks eleven weeks before year-end; permanent shutdown lands `2026-12-31`.
* **Cloud-only custody:** Required granting repository clone access to ephemeral proprietary cloud VMs outside local worktree state.
* **Disconnected from local caches:** Cloud PRs bypassed local `LSP` diagnostics, compiler caches, and `ChangeId` provenance logs.
* **Zero open-source escape hatch:** No self-hosted runner, source repository, `ACP` endpoint, or open protocol spec shipped.

```mermaid
flowchart LR
    Issue["GitHub Issue (label: jules)"] --> Api["jules.google / Jules Tools (Read-Only 2026-11-11)"]
    Api --> Vm["Google Cloud VM (Gemini 2.5 / 3 Pro)"]
    Vm --> Plan["Step Plan + Tests + PR"]
    Api -. "Shutdown 2026-12-31" .-> Eol["Consolidated into Google Antigravity"]
```

---

## Release Notes and Feature Evolution

* **Launch & Alpha phase:** Introduced `jules.google`, `"jules"` issue-label automation, `Jules Tools` CLI, and Alpha REST API backed by Gemini 2.5 Pro / 3 Pro.
* **Read-only cutover (`2026-11-11`):** Stopped accepting new tasks and transitioned the web app and APIs to read-only mode.
* **Permanent shutdown (`2026-12-31`, verified `2026-12-20`):** Eleven days remaining until termination; async coding work consolidated into Google Antigravity.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Trigger | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `"jules"` issue label | GitHub | Triggers async cloud VM task (deprecated) | Local Task DAG IR queue trigger |
| Step-plan checkpoint | Workflow | Editable plan before code mutation | Typed `srx-kernel` plan + `Cedar` gate |
| `Jules Tools` CLI | CLI | Scripted task queueing (read-only) | Native `srx` pure-Rust CLI |
| Alpha REST API | Integration | Webhook/task API (EOL `2026-12-31`) | Local `srxd` RPC + `ACP` |
| Model selection | Inference | Google-hosted Gemini only | Model-neutral `srx-llm` + local weights |

---

## Developer Workflow Analysis

1. **Historical trigger:** Maintainer labeled a GitHub issue `"jules"` or queued a task via `jules.google` / `Jules Tools`.
2. **Cloud plan & run:** Google Cloud VM cloned the repository, proposed an editable step plan, ran tests, and opened a PR.
3. **Current EOL state:** Read-only since `2026-11-11`; teams must migrate off Jules before permanent shutdown on `2026-12-31`.
4. **Sharbh approach:** Runs asynchronous task waves locally across CoW Git/Jujutsu worktrees (`srx-kernel` + `Refinery`) with optional `srx-cluster` K8s burst and zero SaaS shutdown risk.

---

## Empirical Metrics and Benchmarks

* **Remaining operational window:** `0` new tasks accepted since November 11, 2026; `11` days remaining until permanent shutdown on December 31, 2026.
* **Offline parity:** `0%` offline operation; proprietary cloud VMs only.
* **Historical SWE benchmarks:** Published Google blog claims are superseded by EOL status (`Unmeasured` independently inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Abrupt Labs service sunsetting (pain point):** Teams building backlog automation around `"jules"` labels and Alpha APIs faced forced migration within weeks of read-only cutover.
* **Cloud-only source custody:** Required cloning private GitHub repositories onto Google Cloud VMs managed by a closed experimental service.
* **Single-model lock-in:** Offered zero ability to swap models, run offline weights, or self-host the runner.
* **Disconnected from local ADE state:** Cloud PRs bypassed local worktree editors, compiler caches, and `ChangeId` provenance logs.
* **CVEs and advisories:** Internal closed cloud infrastructure; public CVE disclosures remain `Undisclosed` ahead of EOL.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean historical UX for issue-label-triggered async PRs and editable step-plan checkpoints before mutation. |
| **Weaknesses** | Read-only `2026-11-11` and permanent shutdown `2026-12-31`; proprietary closed cloud-only runtime; single-vendor Gemini lock-in; `0%` offline support. |
| **Opportunities** | Preserving the editable step-plan checkpoint and sandboxed async worker pattern inside local `srx-kernel` + `Refinery` waves. |
| **Threats** | Operational breakage for teams still tied to `"jules"` webhooks, Alpha REST APIs, or experimental Labs services. |

### Strategic Takeaways

* **SO:** Run async PR-generating waves locally in `MIT` Rust over Task DAG IR worktrees (`FF-ORC-001`).
* **WO:** Keep editable step-plan approval checkpoints inside `srx-kernel` before agents edit primary files.
* **ST:** Never bind core developer workflows to proprietary experimental SaaS products or single-vendor cloud VMs.
* **WT:** Preserve local compiler caches, `ChangeId` logs, and offline operation independent of vendor product consolidations.

---

## Competitive Positioning and TCO

| Dimension | `Google Jules` (EOL) | `Google Antigravity` (Target) | `Sharbh` (`Refinery`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Proprietary (shutting down) | Proprietary ecosystem | `MIT` core (`$0`) | Allowlisted only |
| **Idle Footprint** | Cloud VM only (read-only) | Vendor IDE / cloud | `<50 MB` local `srxd` | Local-first |
| **Offline / Air-Gap** | `0%` offline | Partial / vendor-dependent | Full `AirgapLocal` default | Zero vendor lock |
| **Model Choice** | Gemini 2.5/3 Pro only | Vendor-focused | Model-neutral `srx-llm` | BYOK + local |
| **Sharbh Status** | **Disqualified** (EOL) | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **OSS Maintainer** | Delegate labeled issues to async PR workers. | `"jules"` service ends `2026-12-31`. | Low; replace label webhook/workflow. | Local `Refinery` wave automation. |
| **Enterprise Eng Lead** | Keep async agent code inside own boundary. | Cloud VMs clone private repos offsite. | High if tied to Alpha REST API. | Local Tier 1/2 sandbox + `srx-cluster`. |
| **Offline Developer** | Run background coding tasks without cloud. | `0%` offline parity on Jules. | Zero; Sharbh ships local binaries. | `MIT` pure-Rust `srx-kernel`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted issue author applies `"jules"` label. | Repo maintainer label perms. | Fail-closed `TrustRank` + `Cedar` gate. |
| **Tampering** | Prompt injection in issue body alters step plan. | Editable plan approval UX. | Blind `srx-oracle` + locked policy checks. |
| **Repudiation** | Disputed async PR changes after EOL purge. | GitHub PR history only. | Signed local `ChangeId` + `srx-audit.db`. |
| **Information Disclosure** | Private repo code copied to closed cloud VM. | Cloud tenant isolation. | Local-first `AirgapLocal` default. |
| **Denial of Service** | Service sunset halts entire async backlog flow. | Read-only notice `2026-11-11`. | Self-hosted `MIT` pure-Rust `srxd`. |
| **Elevation of Privilege** | Generated test script escapes VM or steals creds. | Ephemeral cloud VM. | Local `srx-sandbox` least-privilege jail. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Permanent shutdown (`2026-12-31`)** | Critical | Confirmed | Complete workflow outage | Read-only API errors | Migrate immediately to local `Refinery`. |
| **Cloud data residency violation** | High | Medium | Private source leaves org | Egress audit | Execute tasks strictly in local sandboxes. |
| **Single-model vendor outage** | High | Medium | All async tasks stall | HTTP `5xx` / timeout | Multi-provider fallback in `srx-llm`. |
| **Stale branch conflict on async PR** | Medium | High | Manual rebase rework | Merge conflict | Local CoW worktrees + `Refinery` rebase. |
| **Blind autonomous edit drift** | Medium | Medium | Unwanted multi-file diff | Plan diff review | Mandatory step-plan checkpoint + oracle. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historical OSS maintainers and engineering leads who tested `"jules"` issue-label async PRs before the November 11, 2026 read-only cutover. |
| **Positioning & Messaging** | Former Google Labs asynchronous cloud VM agent (`jules.google`, `Jules Tools`, Alpha REST API) sunsetting permanently on December 31, 2026 into `Google Antigravity`. |
| **Distribution & Acquisition Channels** | Cloud web portal (`jules.google`), `Jules Tools` CLI, Alpha REST API, and GitHub `"jules"` issue-label triggers; all new task intake halted `2026-11-11`. |
| **Pricing, Packaging & Monetization** | Proprietary Google Labs cloud service in read-only EOL shutdown; historical commercial unit economics and seat counts remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Previously relied on zero-config `"jules"` GitHub label triggers and editable step plans before Google consolidated teams onto `Google Antigravity` and Gemini surfaces. |
| **Ecosystem, Partnerships & Moats** | Tightly coupled to Google Cloud Linux VMs, `Gemini 2.5 Pro` / `Gemini 3 Pro`, and GitHub PR workflows with zero self-hosted runner or `ACP` escape hatch. |
| **Retention, Expansion & Risks** | Confirmed permanent shutdown on `2026-12-31` breaks `"jules"` webhooks and Alpha API pipelines, while cloud VMs fail `AirgapLocal` and data residency rules. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Rescue teams stranded by Jules's `2026-11-11` read-only freeze and `2026-12-31` shutdown from proprietary cloud lock-in (`ADR-0001`, `ADR-0006`).
* **Migration to `MIT` Rust crates:** Move `"jules"` async backlog triggers to `MIT` `srx-kernel` Task DAG IR worktree waves, `Refinery` queues, `srx-sandbox`, and optional `srx-cluster` K8s burst (`FF-ORC-001`, `ADR-0002`, `ADR-0004`).
* **Auditability & governance messaging:** Preserve editable step-plan checkpoints locally with `srx-llm` model neutrality, `AirgapLocal` offline custody, signed `ChangeId` trails, and `srx-audit.db` receipts (`ADR-0005`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* No longer viable for new adoption; serves solely as a clean historical pattern for issue-label-triggered asynchronous PR workers running inside disposable sandboxes with editable step plans.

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
