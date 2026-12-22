# Factory SaaS (`factory.com` / Droid 1.0)

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Factory](https://factory.com) | [Factory Docs](https://docs.factory.com)
* **Access & License:** **Proprietary** commercial SaaS (`factory.com`, formerly `factory.ai`; existing baseline plans record Pro `$20`/mo, Plus `$100`/mo, Max `$200`/mo, Teams/Enterprise) *(distinct from Factory Droid CLI tracked in Section 4)*
* **Language / Stack:** Proprietary Droid 1.0 harness, CLI, desktop apps (macOS/Windows), TypeScript SDK, and managed remote "Droid Computers" (internal runtime implementation unverified)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Factory SaaS**
<!-- srx:research:start -->
* **Verified Snapshot:** source `factory.com` (Droid 1.0 + Droid Computers) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `droid` CLI runs terminal agent loops locally or headless in CI pipelines. |
| **TUI** | Full | Terminal UI streams mission steps, tool calls, and diff approvals. |
| **Desktop GUI** | Full | Dedicated macOS and Windows desktop apps manage parallel Droid sessions. |
| **IDE** | Partial | Integrates with local developer editors and PR workflows. |
| **Web** | Full | Cloud portal triggers long-horizon missions from Jira, Linear, Slack, and GitHub. |
| **Mobile** | Indirect | Triggered indirectly through Slack, Linear, or GitHub mobile notifications. |
| **Tablet** | None | Web-only responsive access. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Domain rebrand:** Migrated primary web presence from `factory.ai` to `factory.com` alongside the Droid 1.0 platform launch.
* **Managed remote environments ("Droid Computers"):** Persistent cloud workspaces (available on Plus+ tiers) execute long-horizon refactoring and CI missions asynchronously when laptops sleep.
* **Model-independent harness:** Droid 1.0 abstracts frontier LLM providers behind one mission execution loop across CLI, desktop, IDE, and CI.
* **Enterprise triggers:** Connects Slack, Jira, Linear, and GitHub webhooks to launch autonomous pull-request workflows from backlog tickets.

---

## Core Concepts and Technical Mechanisms

* **Autonomous engineering "Droids":** Specializes agents for coding, multi-file refactoring, testing, CI repair, and backlog triage inside persistent cloud environments.
* **Cross-surface continuity:** Shares one mission model across terminal CLI, desktop app, cloud portal, and CI webhooks.
* **Ticket-to-PR automation:** Reads issue context from Jira/Linear, executes code edits inside remote Droid Computers, runs tests, and opens reviewable pull requests.
* **Commercial managed compute:** Bundles token/usage tiers, persistent remote sandboxes, and enterprise RBAC/audit portals inside SaaS subscriptions.
* **Domain rebrand and launch:** Migrated from `factory.ai` to `factory.com` alongside the `Droid 1.0` harness launch.
* **Managed `Droid Computers`:** Runs persistent remote cloud VMs on `Plus+` tiers so refactoring continues when laptops sleep.
* **Multi-surface CLI and apps:** Ships `droid` CLI, streaming `TUI`, `macOS`/`Windows` desktop apps, `TypeScript` SDK, and web portal.
* **Webhook intake triggers:** Connects `Slack`, `Jira`, `Linear`, and `GitHub` webhooks directly into autonomous PR workflows.
* **Open local-first alternative:** Sharbh replaces closed mission IR and paid VMs with `srx-kernel` Task DAG IR, `srx-cluster`, and `srx-oracle` (`MIT`).

```mermaid
flowchart LR
    Trigger["Slack / Jira / Linear / GitHub"] --> Portal["Factory Cloud Portal (Droid 1.0)"]
    Desktop["macOS / Windows App / CLI"] --> Portal
    Portal --> Droid["Droid Harness (Proprietary)"]
    Droid --> Comp["Droid Computer (Managed Cloud VM)"]
    Comp --> Pr["Tests + Pull Request"]
```

---

## Release Notes and Feature Evolution

* **`factory.ai` to `factory.com` and Droid 1.0:** Rebranded primary domain alongside the Droid 1.0 platform launch spanning CLI, TUI, macOS/Windows desktop apps, TypeScript SDK, and web portal.
* **Managed Droid Computers:** Added persistent remote cloud workspaces (Plus+ tiers) that execute long-horizon refactors and CI repairs asynchronously via Jira, Linear, Slack, and GitHub triggers.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Surface / Tier | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Portal triggers** | Jira, Linear, Slack, GitHub webhooks | Launches autonomous PR missions from tickets | `srx-flow` event triggers |
| **Remote compute** | Droid Computers | Persistent cloud VMs (Plus+ tiers) | Optional `srx-cluster` burst |
| **Shared harness** | Droid 1.0 | Model-independent loop across CLI, desktop, web, CI | Open `srx-agent` + Task DAG IR |
| **Subscription baseline** | `Pro $20`, `Plus $100`, `Max $200`, Teams/Enterprise | Bundled compute and enterprise RBAC/audit | Zero-seat local-first `MIT` core |

---

## Developer Workflow Analysis

1. **Ticket trigger:** Issue or mention arrives through Jira, Linear, Slack, or GitHub webhooks into the Factory Cloud portal.
2. **Remote VM provisioning:** Platform assigns a persistent Droid Computer running the model-independent Droid 1.0 harness.
3. **Async execution and repair:** Agent edits multiple files, runs tests, and repairs CI failures while developer laptops sleep.
4. **Cross-surface review:** Developer inspects mission logs across macOS/Windows desktop apps, CLI, or web and reviews the opened pull request.

---

## Empirical Metrics and Benchmarks

* **Adoption and mission success rate:** Public marketing highlights high throughput on backlog automation; independent December 2026 SWE-bench / enterprise pass rates remain `Undisclosed` or vary by model.
* **Pricing vs. local execution:** Fixed subscription tiers (`$20`-`$200`/mo baseline) add recurring platform margin atop underlying model inference cost; exact live credit tables should be verified on `factory.com`.
* **Sandbox cold-start latency:** Exact Droid Computer provisioning timings remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified:** Proprietary runtime and cloud infrastructure prevent independent source or binary audit.
* **Remote source-code and secret custody:** Running persistent Droid Computers requires hosting private repositories, CI tokens, and tool credentials inside vendor cloud infrastructure.
* **Subscription and platform lock-in:** Deep workflow coupling to Factory's proprietary Droid 1.0 harness and managed cloud blocks direct migration to self-hosted or air-gapped runners.
* **High recurring cost for teams:** Multi-tier SaaS seats (`$100-200`/mo) compound total spend relative to pure local execution plus BYOK/local weights.
* **Closed mission IR:** Teams cannot inspect, diff, or replay proprietary mission DAG graphs outside Factory's UI.

---

## Architectural Trade-offs and Limitations

* **Closed cloud runtime:** Unsuitable for `Airgap-Local` or strict sovereignty deployments requiring zero vendor control plane.
* **No local-first Resource Lease Broker:** Offloads concurrency to paid cloud VMs instead of arbitrating local CPU/RAM/VRAM first.
* **Opaque verification pipeline:** Lacks open, cryptographically chained `ChangeId` attestations and independent blind holdouts.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Cross-surface `Droid 1.0` harness (CLI, TUI, macOS/Windows, web, CI), ticket-to-PR webhooks (`Jira`, `Linear`, `Slack`, `GitHub`), and persistent `Droid Computers` VMs (`Plus+`). |
| **Weaknesses** | Closed proprietary SaaS runtime, remote custody of private repos and CI tokens, recurring seat tiers (`$20`–`$200`/mo baseline), and opaque mission DAG IR. |
| **Opportunities** | Deliver open local-first `srx-kernel` Task DAG IR, zero-custody OS-keyring secrets, `srx-oracle` blind holdouts, and optional `srx-cluster` burst (`kagent`, `Argo`, `Tekton`, `E2B`) under `MIT`. |
| **Threats** | High seat costs compound atop model inference fees; cloud-only orchestration blocks `Airgap-Local` sovereignty teams and raises migration lock-in. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Factory SaaS` (`Droid 1.0`)** | Proprietary (`Pro $20`, `Plus $100`, `Max $200`/mo baseline; Teams/Enterprise custom) | Managed ticket-to-PR cloud portal and persistent `Droid Computers`. | Vendor repo/secret custody and recurring SaaS margin. |
| **`Sharbh srx-kernel`** | `MIT` (`$0` core software) | Local-first `Task DAG IR`, `Local-Full` offline worktrees, and optional `srx-cluster` burst. | Self-managed cluster option when exceeding local hardware. |
| **Open CI / Runner Stacks** | Permissive OSS (`$0` software) | Self-hosted workflow execution (`Argo`, `Tekton`, `SSH`). | Lack unified ADE editing, Refinery, and blind holdouts. |

* **Pricing and benchmark TCO:** Subscription tiers (`$20`–`$200`/mo baseline) sit atop underlying LLM token spend; exact live credit tables, SWE-bench pass rates, and `Droid Computer` cold-start timings remain `Undisclosed`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Engineering Manager / Team Persona:** Triggers async backlog-to-PR missions directly from `Jira`, `Linear`, `Slack`, and `GitHub` webhooks.
* **Cloud-First Developer:** Offloads long-horizon refactors to persistent `Droid Computers` while tracking progress across desktop, CLI, and web.
* **Sovereignty / Airgap Operator:** Moves off closed SaaS seat lock-in to local-first `MIT` `srx-kernel` + self-hosted `srx-cluster` with OS-keyring secret custody.
* **Switching costs:** Low for Git PR outputs and webhook events; high when migrating closed `Droid 1.0` mission state, enterprise RBAC, and `Droid Computer` snapshots.

---

## STRIDE Threat Model

| Threat | Mechanism in `Factory SaaS` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged `Slack`/`Jira`/`Linear`/`GitHub` webhook triggers unauthorized PR missions. | Verify signed webhook payloads before enqueuing `srx-flow` DAG triggers. |
| **Tampering** | Unauditable remote harness mutates code without cryptographically chained proofs. | Attach open `ChangeId` attestations and `srx-oracle` holdouts to every slice. |
| **Repudiation** | Closed mission IR prevents offline replay or independent diff inspection. | Persist deterministic, auditable `srx-kernel` Task DAG IR locally. |
| **Information Disclosure** | Private repos and CI tokens reside on vendor-managed `Droid Computers`. | Keep repos local-first and seal credentials inside the OS keyring. |
| **Denial of Service** | Vendor SaaS outage or credit exhaustion halts automated missions. | Run `Local-Full` offline worktrees with no mandatory vendor control plane. |
| **Elevation of Privilege** | Over-scoped CI tokens inside persistent cloud VMs widen compromise impact. | Use least-privilege `srx-sandbox` isolation and host-side egress proxies. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Vendor lock-in on closed mission IR** | High | High | Migration audit block | Author automation in open `srx-kernel` Task DAG IR. |
| **Secret leak from vendor-hosted `Droid Computer`** | High | Low | Credential / audit review | Keep secrets sealed in local OS keyring and host proxies. |
| **Recurring `$100`–`$200`/mo seat sprawl** | Medium | High | FinOps spend report | Use local-first `MIT` scheduling with optional `srx-cluster` burst. |
| **Cloud outage pauses backlog automation** | Medium | Low | Webhook retry failure | Maintain `Local-Full` offline execution capability. |
| **Unverified PR lands without blind holdout** | High | Medium | Post-merge CI regression | Gate every slice through Refinery and `srx-oracle`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering managers, platform leaders, and cloud-first product teams that want Slack, Jira, Linear, and GitHub tickets turned into pull requests asynchronously on managed VMs. |
| **Positioning & Messaging** | Rebranded from `factory.ai` to `factory.com` alongside `Droid 1.0`, pitching model-independent autonomous Droids and persistent cloud `Droid Computers` that work while laptops sleep. |
| **Distribution & Acquisition Channels** | Direct enterprise and mid-market SaaS acquisition via `factory.com`, `macOS`/`Windows` desktop apps, `droid` CLI funnel, and `TypeScript` SDK integrations. |
| **Pricing, Packaging & Monetization** | Tiers list `Pro $20`/mo, `Plus $100`/mo (with `Droid Computers`), `Max $200`/mo, and custom Enterprise above token spend. Credit tables and ARR remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Land via `droid` CLI or `Pro` seats, expand to `Plus`/`Max` for `Droid Computers`, and convert organizations to Teams/Enterprise `RBAC` and webhooks. |
| **Ecosystem, Partnerships & Moats** | Webhook triggers (`Jira`, `Linear`, `Slack`, `GitHub`), closed `Droid 1.0` mission state, and enterprise `RBAC` portals create high switching costs. |
| **Retention, Expansion & Risks** | `$100–$200`/mo per-seat spend, vendor custody of private repos and CI tokens, opaque mission IR, and zero `Airgap-Local` support block regulated teams. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target engineering organizations facing `$100–$200`/mo seat sprawl on `Plus`/`Max` tiers, vendor repo custody objections, or `Airgap-Local` compliance blocks on `Droid Computers`.
* **Migration & proof-of-value:** Keep `Jira`, `Linear`, `Slack`, and `GitHub` triggers via `srx-flow` (`ADR-0001`, `ADR-0002`, `FF-ORC-001`) and run `srx-kernel` `Task DAG IR` offline. Burst optionally to `srx-cluster` (`kagent`, `Argo`, `Tekton`, `SSH`, `E2B`, `ADR-0005`, `ADR-0006`) and gate slices with `Refinery` and `srx-oracle`.
* **Counter-messaging:** Keep private code and OS-keyring credentials strictly under local custody (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`) with `$0` `MIT` scheduling instead of closed SaaS seat rent.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean ticket-to-PR automation bridging Slack, Jira, Linear, and GitHub into persistent autonomous workspaces.
* Consistent model-independent harness spanning CLI, TUI, desktop, and CI environments.

### How Sharbh Outperforms or Uses It

* **Open local-first Task DAG IR (`srx-kernel`):** Replaces closed Droid mission graphs with auditable, deterministic DAG nodes across `srx` CLI, TUI, `srx-ui` desktop, and CI (`ADR-0001`, `ADR-0002`, `FF-ORC-001`).
* **Self-hosted cluster burst (`srx-cluster`):** Replaces proprietary Droid Computers with optional open `kagent`, `Argo`, `Tekton`, SSH, or `E2B` targets while keeping solo work `Local-Full` offline (`ADR-0005`, `ADR-0006`).
* **Zero-custody credentials + `srx-verify`:** Keeps secrets sealed in the OS keyring and gates every merged slice sequentially through Refinery and `srx-oracle` blind holdouts (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never lock core autonomous mission orchestration behind a closed-source SaaS runtime.
* Never mandate persistent vendor-hosted cloud VMs for tasks local worktrees run offline.
* Never charge `$100-200`/mo seat rent for open scheduling and merge-queue primitives.

---

## Primary Sources

* [Factory Official Site (`factory.com`)](https://factory.com)
* [Factory Documentation](https://docs.factory.com)
* [Factory Droid CLI Repository / Guides](https://github.com/Factory-AI)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
