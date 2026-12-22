# Codex Cloud

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [OpenAI Codex](https://openai.com/codex/) | [OpenAI Codex Docs](https://developers.openai.com/codex/)
* **Access & License:** **Proprietary** OpenAI cloud SaaS (distinct from open-source `Apache-2.0` `openai/codex` CLI)
* **Language / Stack:** Managed OpenAI containers / microVMs plus Agents SDK partner compute providers (Modal, E2B, Cloudflare, Daytona); internal backend implementation unverified
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Codex Cloud**
<!-- srx:research:start -->
* **Verified Snapshot:** source `openai.com/codex` (managed cloud tasks + default-off network) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Companion `openai/codex` CLI dispatches or pulls cloud tasks; local mode tracked separately. |
| **TUI** | Indirect | Terminal checks track cloud job status through OpenAI CLI/API hooks. |
| **Desktop GUI** | Indirect | ChatGPT / Codex desktop app launches and reviews cloud tasks beside local worktrees. |
| **IDE** | Partial | VS Code extension bridges cloud task diffs and PR handoffs locally. |
| **Web** | Full | Primary cloud dashboard running parallel background coding tasks and PR reviews. |
| **Mobile** | Full | Companion ChatGPT mobile app monitors and steers cloud jobs. |
| **Tablet** | Partial | Responsive web and ChatGPT tablet client access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default-off egress posture:** Network access starts disabled inside `Codex Cloud` containers; users allowlist domains per environment.
* **Vault-managed secrets:** Runtime secrets inject outside repository source trees.
* **Partner compute adapters:** OpenAI `Agents SDK` ecosystems connect remote sandboxes across `Modal`, `E2B`, `Cloudflare`, and `Daytona`.
* **Pre-warmed environment cache:** Setup scripts snapshot dependencies to shrink startup lag across parallel jobs.

---

## Core Concepts and Technical Mechanisms

`Codex Cloud` (`Proprietary` SaaS, distinct from `Apache-2.0` `openai/codex` CLI) runs parallel background coding tasks inside default-off-network managed containers that emit reviewable PR diffs.

* **Control-plane / compute split:** Separates the trusted `OpenAI` scheduler from untrusted repo build and test containers (`microVM` / container tier).
* **Default-off egress:** Blocks outbound network calls by default until users explicitly allowlist target domains (`Airgap`-style default).
* **Vault-managed secrets:** Injects environment credentials at runtime outside `Git` trees and prompt context.
* **Pre-warmed snapshots:** Caches setup-script dependencies so parallel jobs start faster without full reinstalls.
* **Parallel background queues:** Runs bug fixes, refactors, and upgrades asynchronously while developer laptops sleep.
* **PR-first handoff:** Outputs diffs, test logs, and branch updates built for `GitHub` and `GitLab` `PR` review.
* **Partner compute adapters:** Extends `Agents SDK` remote sandboxes onto `Modal`, `E2B`, `Cloudflare`, and `Daytona`.
* **Multi-surface supervision:** Monitors active cloud jobs across `Web`, `Mobile`, Desktop app, and companion `CLI`.
* **Zero offline mode:** Operates `0%` offline because scheduling and compute require `OpenAI` cloud access.
* **Proprietary runtime boundary:** Keeps scheduling, isolation internals, and telemetry closed and unauditable.

```mermaid
flowchart LR
    User["Web / Mobile / Codex App / CLI"] --> Ctrl["OpenAI Codex Control Plane (Proprietary)"]
    Ctrl --> Vault["Vault-Managed Secrets"]
    Ctrl --> Env["Pre-Warmed Container / microVM (Net Off)"]
    Vault --> Env
    Env --> Pr["Diff + Test Logs + GitHub PR"]
```

---

## Release Notes and Feature Evolution

* **Managed cloud task expansion:** Shipped parallel async coding queues with default-off egress, opt-in allowlists, and vault-managed secrets.
* **Desktop + mobile supervision:** Added `Codex` app and `ChatGPT` mobile monitoring for long-running cloud jobs.
* **Sharbh intake status (verified `2026-12-20`):** Optional BYO-subscription async PR **`Interop`** target only; local tasks run inside `srx-kernel` + `srx-sandbox`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Network allowlist | Environment | Starts OFF; explicit domain list | Mirrored in `AirgapLocal` |
| Vault secrets | Cloud UI | Injected at runtime off-repo | Host egress proxy in Sharbh |
| Setup snapshot script | Environment | Pre-warms build deps | CoW worktree + `sccache` |
| Partner sandbox SDK | Remote | `Modal`/`E2B`/`Cloudflare`/`Daytona` | Optional `srx-cluster` burst |
| Subscription quota | Account | `Plus`/`Pro`/`Enterprise` caps | Avoided in local `srx` |

---

## Developer Workflow Analysis

1. **Dispatch async PR job:** BYO-subscribed user optionally sends an isolated repo task to `Codex Cloud`.
2. **Keep network default-off:** Environment runs build/tests with only allowlisted domains enabled.
3. **Pull PR diff locally:** Developer imports the resulting branch into a local `srx-vcs` worktree.
4. **Verify independently:** `srx-verify` and `srx-oracle` run deterministic checks and blind holdouts locally.
5. **Run core work offline:** Interactive coding, debugging, and `<200 ms` checks execute `Local-Full` inside Sharbh.

---

## Empirical Metrics and Benchmarks

* **Cold-start vs. pre-warmed latency:** Exact container boot times stay `Undisclosed` outside vendor docs.
* **Task completion and quota burn:** Parallel credit/rate-limit burn varies across `Plus`/`Pro`/`Enterprise` tiers (`Unmeasured` inside Sharbh CI).
* **Offline capability:** `0%` offline operation; requires active `OpenAI` cloud connectivity.

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud control plane:** Scheduling, isolation layers, and container telemetry stay proprietary and unauditable.
* **Third-party source custody:** Repos and secrets sit inside `OpenAI`-hosted infrastructure.
* **Subscription/quota lock-in:** Parallel jobs hit plan caps and bind CI-like work to one vendor bill.
* **No self-hosted parity:** Cannot run identical `Codex Cloud` containers inside an `AirgapLocal` datacenter.
* **CVEs and advisories:** Proprietary closed SaaS; no public NVD CVE identifier applies directly as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean default-off egress; vault-managed secrets; pre-warmed parallel jobs; strong PR handoff and mobile supervision. |
| **Weaknesses** | Proprietary closed SaaS; `0%` offline support; source custody trade-off; vendor quota caps; no `ChangeId` provenance. |
| **Opportunities** | Let BYO-subscribed users pull PR outputs into `Refinery` while keeping core work local-first (`FF-CLU-002`). |
| **Threats** | Quota/outage stalls and policy drift between cloud allowlists and local `AirgapLocal` defaults. |

### Strategic Takeaways

* **SO:** Treat `Codex Cloud` as an optional async PR target for BYO-subscription users only (`FF-CLU-002`).
* **WO:** Mirror default-off egress and host-injected credentials natively across local Tier 1/2 sandboxes and `srx-cluster` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **ST:** Re-verify returned cloud PR diffs locally with `srx-verify` and blind `srx-oracle` holdouts (`ADR-0001`, `ADR-0006`).
* **WT:** Never bind local orchestration IR or offline workflows to one vendor's hosted plan (`ADR-0002`, `ADR-0003`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Codex Cloud` (`Proprietary` `Interop`) | Open `openai/codex` CLI | `Sharbh srx-cluster` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Commercial SaaS plan (`Proprietary`) | `Apache-2.0` CLI (`$0` + API) | `MIT` core (`$0` + own infra) | Zero forced SaaS |
| **Idle Footprint** | Zero local RAM (cloud-hosted) | Local CLI process | Zero idle; lazy burst | `<50 MB` idle RSS |
| **Offline / Air-Gap** | `0%` offline (cloud-only) | Local endpoint possible | Full `AirgapLocal` default | Local-first |
| **Egress Default** | Default-off + allowlist | OS wrapper needed | Default-off + host proxy | Fail-closed |
| **Sharbh Status** | Optional PR `Interop` | Separate CLI dossier | Built-in local + burst | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **BYO-Plan Engineer** | Offload async bug-fix PRs. | Laptop battery/RAM drain. | Zero; pull PRs into `Refinery`. | Local verify on return. |
| **Security Engineer** | Keep repos inside own infra. | Cloud custody blocks adoption. | Zero; use local + `srx-cluster`. | Self-hosted parity. |
| **Solo Developer** | Code offline on flights/LAN. | `0%` offline cloud mode. | Zero; `Local-Full` kernel. | Direct offline loops. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered PR claims cloud verify. | GitHub PR checks / commit sig. | Re-run `srx-verify` locally. |
| **Tampering** | Cloud agent modifies test suite. | PR diff review. | Check against blind `srx-oracle`. |
| **Repudiation** | Missing sub-commit edit history. | Remote PR summary only. | Tag import inside `ChangeId` log. |
| **Information Disclosure** | Repo/secret leaves org boundary. | Default-off egress allowlist. | Avoid cloud on `AirgapLocal` repos. |
| **Denial of Service** | Vendor quota cap halts job queue. | Plan limits / wait queues. | Run fallback on local `srx-agent`. |
| **Elevation of Privilege** | Broad allowlist opens exfil path. | Opt-in domain list. | Audit allowlist strictly per repo. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cloud outage / quota exhaustion** | High | Medium | Async PR queue stalls | API error status | Continue locally in `srx-agent`. |
| **Unapproved repo sent to SaaS** | Critical | Low | IP / compliance breach | `AirgapLocal` policy | Keep sensitive repos local-only. |
| **Over-broad egress allowlist** | High | Medium | Data exfiltration path | Allowlist diff review | Reset to default-off egress. |
| **Returned PR fails local tests** | Medium | High | Broken merge candidate | Local `srx-verify` | Reject in `Refinery` merge gate. |
| **Missing local edit provenance** | Low | High | Hard post-mortem audit | `ChangeId` check | Record PR import envelope locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual `ChatGPT` `Plus`/`Pro` developers and `Enterprise` engineering orgs offloading asynchronous bug-fix and refactor PRs to managed cloud sandboxes. |
| **Positioning & Messaging** | Markets zero-battery-drain parallel cloud execution inside default-off-network containers with vault-managed secrets and clean `GitHub`/`GitLab` PR handoffs. |
| **Distribution & Acquisition Channels** | Embeds directly inside `openai.com/codex`, `ChatGPT` Web and Mobile apps, `Codex` desktop app, VS Code extension, and companion `openai/codex` CLI. |
| **Pricing, Packaging & Monetization** | Bundled as proprietary SaaS inside commercial `Plus`/`Pro`/`Enterprise` plans (`Undisclosed` standalone compute unit rates in dossier) with rolling task quotas. |
| **Sales Motion & Adoption Loop** | Existing `ChatGPT` subscribers dispatch parallel background tasks from mobile or web, review PR diffs, and expand org seats into `Enterprise`. |
| **Ecosystem, Partnerships & Moats** | Extends partner compute through `Agents SDK` adapters (`Modal`, `E2B`, `Cloudflare`, `Daytona`) and pre-warmed dependency snapshots. |
| **Retention, Expansion & Risks** | Retains users via multi-surface convenience, yet faces `0%` offline operation, third-party source custody objections, and vendor quota caps. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `Codex Cloud` strictly as an optional async PR `Interop` target (`FF-CLU-002`) for BYO-subscribed teams pulling diffs into `Refinery`.
* **Zero-lock-in land-and-expand:** Re-verify every returned cloud PR locally inside `srx-verify` and blind `srx-oracle` holdouts (`ADR-0001`, `ADR-0006`), while running interactive and offline tasks `Local-Full` inside `srx-kernel` and `srx-sandbox` (`ADR-0007`).
* **Boundary messaging:** Never bind local ADE orchestration or air-gapped workflows to one vendor's proprietary cloud plan when self-hosted `srx-cluster` and local CoW worktrees mirror default-off egress natively.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean default-off network posture paired with opt-in domain allowlists and vault-managed secret injection.
* Parallel pre-warmed background jobs deliver reviewable PR diffs without taxing laptop battery or RAM.

### How Sharbh Outperforms or Uses It

* **Optional remote PR bridge (`Interop`):** Treats `Codex Cloud` strictly as an optional async PR target for BYO-subscription users—never as Sharbh's local runtime (`ADR-0001`, `ADR-0006`, `FF-CLU-002`).
* **Open local-first execution (`srx-kernel` + `srx-sandbox`):** Mirrors default-off egress and host-injected credentials natively across local Tier 1/2 sandboxes and self-hosted `srx-cluster` burst nodes (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Offline worktree and `Refinery` continuity:** Runs solo tasks `Local-Full` offline with `ChangeId` provenance and sequential blind-holdout checks (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make a proprietary cloud sandbox mandatory for background coding jobs.
* Never default sandboxed agent networking to unrestricted outbound internet.
* Never bind local orchestration IR to one vendor's hosted subscription tier.

---

## Primary Sources

* [OpenAI Codex Product Page](https://openai.com/codex/)
* [OpenAI Codex Documentation](https://developers.openai.com/codex/)
* [openai/codex Repository (`Apache-2.0` CLI)](https://github.com/openai/codex)
* [OpenAI Codex App Dossier](../openai-codex-app/README.md)

---

## Cross-References

* [OpenAI Codex App Dossier](../openai-codex-app/README.md)
* [Claude Code Web Dossier](../claude-code-web/README.md)
* [GitHub Agent HQ Dossier](../github-agent-hq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
