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
* **Subscription and platform lock-in:** Deep workflow coupling to Factory's proprietary Droid 1.0 harness and managed cloud blocks seamless migration to self-hosted or air-gapped runners.
* **High recurring cost for teams:** Multi-tier SaaS seats (`$100-200`/mo) compound total spend relative to pure local execution plus BYOK/local weights.
* **Closed mission IR:** Teams cannot inspect, diff, or replay proprietary mission DAG graphs outside Factory's UI.

---

## Architectural Trade-offs and Limitations

* **Closed cloud runtime:** Unsuitable for `Airgap-Local` or strict sovereignty deployments requiring zero vendor control plane.
* **No local-first Resource Lease Broker:** Offloads concurrency to paid cloud VMs instead of arbitrating local CPU/RAM/VRAM first.
* **Opaque verification pipeline:** Lacks open, cryptographically chained `ChangeId` attestations and independent blind holdouts.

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
