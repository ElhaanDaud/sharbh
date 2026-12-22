# Centaur

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [paradigmxyz/centaur](https://github.com/paradigmxyz/centaur)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** (verified via GitHub `/license` API; flagged `NOASSERTION` by classifier)
* **Language / Stack:** **Rust** control plane (`api-rs`), **Postgres** durable event transcripts, **Kubernetes** per-thread sandbox pods, **`iron-proxy`** egress firewall
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`centaur`** (`paradigmxyz/centaur`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `paradigmxyz/centaur` | SPDX `NOASSERTION` | release `v2026.12.18` | stars `1,501` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages self-hosted deployment and workflow configuration. |
| **TUI** | None | No native terminal UI ships upstream. |
| **Desktop GUI** | None | No native GPU desktop client ships upstream. |
| **IDE** | None | No IDE extension or native code editor exists. |
| **Web** | Partial | Slack-native thread workflow plus self-hosted web administration. |
| **Mobile** | Partial | Indirect access through official Slack mobile apps. |
| **Tablet** | Partial | Indirect access through official Slack tablet apps. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Self-hosted control plane:** Runs `api-rs` as a Rust backend service paired with Postgres for durable transcripts.
* **Slack app trigger:** Listens for `@centaur` mentions inside Slack channels and threads to start or steer runs.
* **Kubernetes pod isolation:** Provisions one sandbox pod per Slack thread for workload separation.
* **Credential-injecting egress proxy:** Routes outbound sandbox requests through `iron-proxy` so guest pods never hold raw API secrets.

---

## Core Concepts & Technical Mechanisms

Centaur (`paradigmxyz/centaur`) is a Rust multiplayer agent runtime built by Paradigm and Tempo under `Apache-2.0 OR MIT`. It pairs Slack threads with durable Postgres event transcripts, per-thread Kubernetes pods, and an `iron-proxy` egress firewall.

* **Rust control plane (`api-rs`):** Coordinates incoming Slack events, thread state, tool registries, and sandbox pod lifecycles in memory-safe Rust.
* **Postgres durable transcripts:** Stores immutable event streams inside Postgres so restarted services recover thread state without data loss.
* **Slack `@centaur` threads:** Uses shared Slack channels as the multiplayer interface where team members trigger, observe, and steer agent runs.
* **Per-thread Kubernetes pods:** Schedules an isolated Kubernetes sandbox pod for each conversation thread to bound blast radius.
* **Egress credential injection (`iron-proxy`):** Intercepts outbound HTTP calls and attaches provider credentials outside the sandbox pod.
* **Shared team tool catalog:** Exposes common tool definitions across team members operating inside one self-hosted deployment.
* **Durable workflow recovery:** Replays stored transcript events after control-plane crashes or rolling updates.
* **Kubernetes operational baseline:** Requires cluster orchestration, Postgres hosting, and ingress configuration before one developer can run an agent locally.
* **Proprietary SaaS chat coupling:** Routes primary human-agent collaboration through Slack rather than a local-first workspace.
* **Missing proof and diff kernel:** Omits native `ChangeId` stacked diffs, CoW worktrees, blind `srx-oracle` checks, and `Cedar` taint policies.

```mermaid
flowchart LR
    Slack["Slack @centaur Thread"] --> API["api-rs (Rust Control Plane)"]
    API --> PG["Postgres Durable Event Transcript"]
    API --> Pod["Per-Thread Kubernetes Sandbox Pod"]
    Pod --> Proxy["iron-proxy (Egress Credential Injection)"]
    Sharbh["Sharbh srxd (Local-First + Optional srx-cluster + srx-collab)"] -.supersedes.-> API
```

---

## Release Notes and Feature Evolution

* **`v2026.12.18` (verified `2026-12-20`, `1,498` stars):** Active Paradigm and Tempo release providing `api-rs`, Postgres durable transcripts, per-thread Kubernetes pods, and `iron-proxy`.
* **License verification:** GitHub `/license` API confirms dual `Apache-2.0 OR MIT` terms despite classifier `NOASSERTION` output.
* **Recent push cadence:** Repository updated on `2026-12-20`, reflecting active multiplayer agent development.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `api-rs` service | Control plane | Rust HTTP and webhook runtime | `srxd` daemon IPC + optional `srx-cluster` |
| Postgres database | Persistence | Durable event transcript store | Local `SQLite` / `CAS` log + optional Postgres `Interop` |
| `@centaur` mention | Slack UX | Starts or resumes multiplayer thread | `srx-collab` rooms + optional `srx-bots` webhook |
| Per-thread pod | Sandbox | Isolated Kubernetes pod per thread | Local `Landlock`/`Seatbelt` default + optional `srx-cluster` |
| `iron-proxy` | Network egress | Injects API credentials outside pod | `srx-policy` egress broker + zero raw secrets in guest |
| Team tool registry | Extensions | Shared tools per deployment | Signed `MCP` + `WASI 0.3` lazy tool registry |

---

## Developer Workflow Analysis

1. **Cluster deployment:** Platform engineers deploy `api-rs`, Postgres, `iron-proxy`, and Kubernetes pod RBAC rules before first use.
2. **Thread invocation:** Any team member posts `@centaur` inside a Slack thread to start a durable workflow.
3. **Isolated execution:** Centaur spawns a Kubernetes pod for the thread and routes outbound calls through `iron-proxy`.
4. **Sharbh upgrade:** A developer runs `srx` locally with zero Docker or Kubernetes setup, shares rooms through `srx-collab`, and enables `srx-cluster` only for remote scale.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,498` GitHub stars on `paradigmxyz/centaur`, release `v2026.12.18`, pushed `2026-12-20`.
* **Pod cold-start latency:** Exact per-thread Kubernetes pod boot time remains `Unmeasured`.
* **Control-plane RSS:** Production idle memory footprint for `api-rs` plus Postgres remains `Unmeasured`.
* **Throughput:** Concurrent multiplayer thread capacity per cluster node remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Credential isolation strength:** `iron-proxy` keeps raw provider credentials outside sandbox pods, reducing exfiltration impact inside agent shells.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `paradigmxyz/centaur` `v2026.12.18` as of `2026-12-20`.
* **Cluster setup friction (pain point):** Solo developers cannot run local agents without Kubernetes and Postgres infrastructure.
* **SaaS lock-in (pain point):** Core multiplayer history and thread approvals depend on Slack uptime, retention plans, and workspace policies.
* **No local code workspace (pain point):** Developers switch between Slack, terminals, and editors to inspect diffs or run local tests.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong engineering pedigree (`paradigmxyz` and Tempo, `1,498` stars); dual `Apache-2.0 OR MIT` Rust core (`api-rs`); Postgres durable transcripts; `iron-proxy` egress credential injection. |
| **Weaknesses** | Mandatory Kubernetes and Postgres baseline; Slack SaaS dependency; no native TUI, Desktop GUI, IDE, or TV surface; lacks `ChangeId` diffs and blind `srx-oracle` checks. |
| **Opportunities** | Adopting `iron-proxy`-style credential injection outside local sandboxes while keeping zero-Docker local execution as the default in Sharbh. |
| **Threats** | Enterprises tightening Slack data-residency rules; lightweight local-first ADEs removing cluster prerequisites for everyday coding. |

### Strategic Takeaways

* **SO:** Build an outbound credential-injecting egress proxy directly into `srx-policy` so sandboxes never see raw API keys.
* **WO:** Keep Kubernetes isolated inside optional `srx-cluster` while defaulting to zero-Docker local OS sandboxes.
* **ST:** Ship local-first `srx-collab` rooms with `loro` CRDT docs and signed COBs, keeping Slack optional via `srx-bots`.
* **WT:** Never require Postgres or a remote cluster before a single developer can start one isolated agent task.

---

## Competitive Positioning and TCO

| Dimension | `Centaur` (`v2026.12.18`) | Local Docker Sandboxes | `Sharbh` (`srxd` + `srx-cluster`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0 OR MIT` + infra cost | Mixed + Docker host | `MIT` core (`$0` local) | Zero mandatory cloud SaaS |
| **Minimum Infra** | Kubernetes + Postgres + Slack | Docker Engine | Single native binary | Zero-Docker default |
| **Credential Isolation** | `iron-proxy` egress injection | Env vars or manual proxy | Built-in `srx-policy` proxy | Zero guest secrets |
| **Offline / Air-Gap** | Blocked by Slack SaaS | Partial | Full `AirgapLocal` default | Complete local operation |
| **Code Surfaces** | Slack threads only | CLI / API only | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform Engineer** | Isolate shared team agent runs with zero leaked secrets. | Must operate Kubernetes, Postgres, and Slack bots together. | Medium; cluster manifests and Postgres schemas. | Zero-config `srx-policy` proxy plus optional `srx-cluster`. |
| **Team Lead** | Steer multiplayer agent threads alongside teammates. | Slack threads split code context away from diffs and tests. | Medium; Slack history lock-in. | `srx-collab` rooms bound straight to `ChangeId` diffs. |
| **Solo Developer** | Run fast isolated agents on a laptop offline. | Centaur cluster baseline blocks lightweight local work. | Low; local-first `srx` starts immediately. | Native OS sandbox default with zero cluster setup. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged Slack webhook triggers unauthorized pod run. | Slack request signature checks expected in `api-rs`. | Treat external chat triggers as `TrustRank::UntrustedExternal`. |
| **Tampering** | Compromised pod alters durable transcript history. | Transcripts live outside pod inside Postgres. | Add hash-chained `DSSE` receipts for tamper evidence. |
| **Repudiation** | Disputed agent action inside a shared Slack thread. | Postgres records event sequence. | Bind actions to SSH/Ed25519 identity inside `srx-audit.db`. |
| **Information Disclosure** | Sandbox process reads and exfiltrates API keys. | `iron-proxy` injects credentials outside the pod. | Add domain allowlists and response DLP scrubbing. |
| **Denial of Service** | Flood of `@centaur` mentions exhausts cluster pods. | Kubernetes quotas bound pod count. | Enforce per-user `srx-llm` budgets and lease caps. |
| **Elevation of Privilege** | Container escape grants access to cluster secrets. | Per-thread pod isolation reduces blast radius. | Pair optional microVMs with strict `Cedar` rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Slack outage halts team access** | Medium | Low | Team cannot invoke or steer agents | Webhook timeout | Local-first `srx-collab` continues offline cleanly. |
| **Postgres outage blocks durable writes** | High | Low | New events fail to persist | DB health probe | Local append-only `CAS` log avoids hard DB dependency. |
| **`iron-proxy` misroutes credential header** | Critical | Low | Secret sent to wrong upstream host | Egress host audit | Strict host-pinned `Cedar` credential rules fail closed. |
| **Runaway pod stays scheduled after idle** | Medium | Medium | Elevated cluster compute spend | Lease TTL alarm | `srxd` Resource Broker reaps expired leases automatically. |
| **Untrusted external prompt hits `@centaur`** | High | Medium | Unapproved tool execution in pod | Taint policy event | Block tainted calls without explicit human approval. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and multiplayer teams at crypto or fintech organizations (such as Paradigm and Tempo) running Slack-driven cloud agent pods. |
| **Positioning & Messaging** | `Centaur` pitches durable multiplayer agent execution in Rust (`api-rs`) with Postgres transcripts, per-thread Kubernetes isolation, and `iron-proxy` zero-secret pods. |
| **Distribution & Acquisition Channels** | Open-source releases at `paradigmxyz/centaur` (`v2026.12.18`, `1,501` stars), Paradigm engineering channels, and self-hosted cluster deployments. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0 OR MIT` software (`$0` license). Operators self-fund Kubernetes, Postgres, Slack workspace, and LLM API bills (`Undisclosed` hosted tier). |
| **Sales Motion & Adoption Loop** | Platform teams deploy `api-rs`, Postgres, `iron-proxy`, and Kubernetes RBAC, then developers invoke `@centaur` inside Slack threads for shared tasks. |
| **Ecosystem, Partnerships & Moats** | Paradigm and Tempo Rust pedigree, `iron-proxy` credential injection, and native Slack thread ergonomics drive team adoption without local IDE installs. |
| **Retention, Expansion & Risks** | Mandatory Kubernetes and Postgres baselines block solo laptop usage. Slack data-residency rules and missing local diff views fragment developer flow. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Capture teams stalled by Kubernetes and Postgres cluster setup for single-developer runs, Slack data-residency restrictions, or context-switching out of Slack to review diffs.
* **Migration and proof-of-value motion:** Start developers on single-binary `srxd` with local `Landlock`/`Seatbelt` sandboxes and `srx-policy` egress credential injection (`ADR-0001`). Bind `loro` CRDT `srx-collab` rooms to `ChangeId` diffs, keeping `srx-cluster` (`ADR-0008`) and `srx-bots` Slack webhooks optional.
* **Counter-messaging:** Keep `iron-proxy`-grade secret custody and durable transcripts in a local-first `MIT` Rust daemon with six-surface parity, making Kubernetes and Slack strictly optional.

---

## How Sharbh Surpasses or Uses This

### What Makes Centaur Effective Today

* Strong Paradigm and Tempo Rust engineering (`1,498` stars) under dual `Apache-2.0 OR MIT` licensing.
* Combines durable Postgres event transcripts with per-thread Kubernetes isolation cleanly.
* Keeps raw secrets outside sandbox pods through the `iron-proxy` credential-injecting firewall.

### How Sharbh Outperforms or Uses It

* **Local-first default with optional K8s (`srx-cluster`):** Runs zero-Docker locally on macOS, Linux, and Windows while isolating `kube` inside optional `srx-cluster` (`ADR-0008`).
* **Zero-SaaS multiplayer (`srx-collab`):** Ships `loro` CRDT docs, Kanban boards, signed Git COBs, and P2P huddles without Slack lock-in.
* **Built-in egress proxy and Slack bridge (`srx-bots`):** Matches `iron-proxy` credential isolation inside `srx-policy` and treats optional Slack webhooks as `TrustRank::UntrustedExternal` inputs (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory Kubernetes and Postgres infrastructure before running one local agent task.
* Coupling primary multiplayer UX to proprietary SaaS chat platforms.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Centaur.

---

## Primary Sources

* [paradigmxyz/centaur GitHub repository](https://github.com/paradigmxyz/centaur)
* [Centaur Releases (`v2026.12.18`)](https://github.com/paradigmxyz/centaur/releases)
* [Paradigm Engineering](https://www.paradigm.xyz/)

---

## Cross-References

* [cloud-sandboxes Cluster Dossier](../cloud-sandboxes/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
