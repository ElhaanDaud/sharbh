# kagent

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kagent-dev/kagent](https://github.com/kagent-dev/kagent)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project; originally created at Solo.io)
* **Language / Stack:** Go Kubernetes operator/controller + CRDs (`AgentTemplate`, `Harness`, `Agent`), Python/Go agent engines (ADK-compatible), `Agent Substrate` actor runtime, `MCP` & `A2A`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kagent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kagent-dev/kagent` | SPDX `Apache-2.0` | release `v1.1.0` | stars `4,785` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kagent` CLI plus standard `kubectl` CRD workflows (`apply`, `get`, `describe`). |
| **TUI** | None | Standard CLI/`kubectl` output; no terminal multiplexer UI. |
| **Desktop GUI** | None | No desktop ADE app. |
| **IDE** | None | Authored via YAML/`GitOps` in editors; no native IDE extension. |
| **Web** | Full | Built-in Kubernetes dashboard/UI for inspecting agents, sessions, and tool invocations. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **CRD packaging:** Installed into Kubernetes clusters via Helm charts deploying CRDs, controller manager, and optional dashboard/UI pods.
* **`Agent Substrate` wake latency:** Upstream docs cite roughly `~150 ms` actor wakeup from idle suspension for bursty cluster workloads.
* **Gateway pairing:** Frequently paired with `kgateway` / `agentgateway` for centralized LLM credential injection, rate limiting, and audit logs.
* **One-way authoring rule:** Sharbh compiles `.srx/` + `Git` manifests one-way into read-only `kagent` CRDs to prevent bidirectional cluster/local drift.

---

## Core Concepts and Technical Mechanisms

`kagent` (`v1.1.0`, `Apache-2.0`, `4,771` stars) is a CNCF Sandbox Kubernetes-native platform for deploying, scaling, and governing AI agents using standard CRDs, `GitOps`, `RBAC`, and observability tooling.

* **Three-CRD decomposition:** Splits definitions into `AgentTemplate` (prompts, LLM config, tools), `Harness` (runtime image, worker pool, execution environment), and `Agent` (binds template and harness).
* **`Agent Substrate` sandboxing:** Runs each agent session inside an isolated sandbox actor that suspends when idle to reclaim cluster compute and wakes on incoming requests.
* **Standard Kubernetes `GitOps`:** Reconciles agent topologies, prompts, and attached tools through `kubectl`, `Argo CD`, or `Flux` alongside regular microservices.
* **Multi-framework execution:** Runs native Go/Python engines (including Google Agent Development Kit patterns), coding scaffolds (`Claude`, `Codex`), or custom container images.
* **`MCP` tool integration:** Connects cluster agents cleanly to external `MCP` servers covering `Argo CD`, `Prometheus`, logs, and cloud APIs.
* **`A2A` multi-agent delegation:** Supports Agent2Agent (`A2A`) topologies where coordinator agents delegate specialized tasks to domain agents.
* **Gateway integration (`kgateway`):** Funnels outbound model and tool calls through Kubernetes AI gateways (`kgateway`, `agentgateway`) for egress control and telemetry.
* **Cluster `RBAC` governance:** Applies native Kubernetes `RBAC` rules controlling who may create, mutate, or invoke agent resources.
* **SRE/platform automation focus:** Targets multi-hop networking triage, `Gateway API`/`HTTPRoute` debugging, `Prometheus` alert analysis, `Argo Rollouts`, and CVE monitoring.
* **CNCF Sandbox neutrality:** Permissive `Apache-2.0` governance aligns cleanly with enterprise cloud-native infrastructure stacks.

```mermaid
flowchart LR
  Repo["Sharbh .srx/ + Git (Canonical Source)"] --> Exp["srx-cluster One-Way Exporter (kube-rs)"]
  Exp --> CRD["kagent CRDs (AgentTemplate / Harness / Agent)"]
  CRD --> Ctrl["kagent Controller (Go / K8s)"]
  Ctrl --> Sub["Agent Substrate Isolated Session Actors"]
  Sub --> MCP["MCP Servers (Argo CD / Prometheus)"]
  Sub --> GW["kgateway / agentgateway (LLM Egress)"]
  Sub --> A2A["A2A Peer Agent Delegation"]
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`4,771` stars, pushed `2026-12-18`):** Active CNCF Sandbox `Apache-2.0` release with `AgentTemplate`/`Harness`/`Agent` CRDs, `Agent Substrate`, `MCP`, and `A2A` support.
* **Solo.io to CNCF Sandbox:** Establishes vendor-neutral governance for Kubernetes-native AgentOps.
* **Sharbh intake status (verified `2026-12-20`):** One-way cluster export **`Interop`** target via `srx-cluster` (`kube-rs`); zero K8s tax locally.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `AgentTemplate` CRD | K8s API | Prompts, model config, tool refs | Exported one-way from `.srx/` |
| `Harness` CRD | K8s API | Runtime image & worker pool | Exported one-way from `.srx/` |
| `Agent` CRD | K8s API | Binds template + harness | Read-only in cluster |
| Helm chart | Install | Deploys CRDs, controller, web UI | External ops team managed |
| `kgateway` / `agentgateway` | Egress | LLM proxy, limits, audit logs | Mirrors host egress proxy |

---

## Developer Workflow Analysis

1. **Local authoring in Sharbh:** Engineer edits and tests agent specs, pinned tool hashes, and `Cedar` policies locally on `SQLite`/`Git`.
2. **One-way CRD export:** `srx-cluster` (`kube-rs`) renders read-only `AgentTemplate`, `Harness`, and `Agent` manifests into `GitOps` repos (`Argo CD`/`Flux`).
3. **Cluster reconciliation:** `kagent` controller reconciles pods and `Agent Substrate` actors, routing egress through `kgateway` and exposing traces in its web UI.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `4,771` GitHub stars, release `v1.1.0`, pushed `2026-12-18`, license `Apache-2.0` (CNCF Sandbox).
* **Upstream wakeup claim:** `kagent` docs cite `~150 ms` wakeup latency for suspended `Agent Substrate` actors; Sharbh has not independently benchmarked cluster actor cold starts (`Unmeasured`).
* **Solo laptop overhead:** Running a Kubernetes control plane and Go operator exceeds local laptop needs compared to `srxd`'s `SQLite`/UDS loop (`<50 MB` idle RSS target).

---

## Security Posture, CVEs, and User Pain Points

* **Bidirectional split-brain hazard:** Treating both local `.srx/` + `Git` and live cluster `kagent` CRDs as writable sources creates silent prompt drift and divergent policy rules.
* **Wrong primary ADE kernel:** Kubernetes CRD reconcile loops are too slow and heavy for interactive `<16 ms` editing, local CoW worktrees, and offline coding sessions.
* **Cluster operational tax:** Requires Kubernetes, Helm, CRD lifecycle management, and `RBAC` engineering unavailable on solo developer machines.
* **Policy translation gap:** Cluster `RBAC` does not automatically enforce fine-grained local `Cedar` taint rules unless metadata is preserved carefully during export.
* **CVE status:** `Undisclosed` in repo snapshot; inherited attack surface includes Go controller privileges, cluster `RBAC`, and `A2A`/`MCP` endpoints.

---

## SWOT Analysis

* **Strengths:** Clean three-CRD design; CNCF Sandbox `Apache-2.0` governance; native `GitOps`, `MCP`, `A2A`, and `kgateway` alignment; idle actor suspension.
* **Weaknesses:** Heavy Kubernetes/Go control plane; slow reconcile loop for interactive editing; bidirectional drift risk if mutated live.
* **Opportunities:** Export verified `.srx/` definitions one-way into `kagent` CRDs for enterprise SRE and shared server workloads.
* **Threats:** Live-cluster edits bypass Git review; `RBAC` alone misses `Cedar` taint rules; controller compromise impacts multi-tenant agents.

### Strategic Takeaways

* Enforce strict one-way compilation (`.srx/` + `Git` -> read-only `kagent` CRDs) so local repositories remain single source of truth.
* Keep Kubernetes out of solo laptop defaults while offering clean cluster promotion through `srx-cluster`.

---

## Competitive Positioning and TCO

| Dimension | `kagent` (`Apache-2.0` K8s) | Managed Cloud Agent Ops | `srxd` Local (`SQLite`/UDS) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` + K8s infra cost | Per-seat / per-task SaaS | `MIT` (`$0` local) | Core strictly `MIT` |
| **Idle Footprint** | K8s cluster + Go controller (GBs) | Cloud-hosted (egress cost) | `<50 MB` idle RSS | Zero K8s locally |
| **Governance** | K8s `RBAC` + `GitOps` | Vendor IAM | `Cedar` deny-wins local | Parity on export |
| **Offline / Air-Gap** | Air-gapped cluster possible | None (SaaS) | Full offline default | Local-first |
| **Sharbh Status** | One-way export `Interop` | Excluded | Primary ADE kernel | Zero split-brain |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform / SRE Lead** | Deploy governed agents in K8s. | Ad-hoc scripts dodge `GitOps`/`RBAC`. | Low; standard Helm + CRDs. | One-way `srx-cluster` export. |
| **App Developer** | Iterate on agent prompts fast. | K8s reconcile stalls edit-test loops. | Zero; iterate locally first. | Fast offline `srxd` kernel. |
| **Security Architect** | Preserve local policies in prod. | Cluster `RBAC` drops taint rules. | Low; embed metadata in export. | `Cedar` + `sigstore` parity. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthenticated `A2A` peer invokes agent. | Cluster network/mTLS options. | Require `SPIFFE` SVIDs on `A2A` hops. |
| **Tampering** | Admin edits live `AgentTemplate` CRD. | `GitOps` drift detection. | Mark exported CRDs read-only / prune drift. |
| **Repudiation** | Unattributed tool call inside cluster pod. | Gateway/UI logs. | Emit `VerificationEnvelope` & OTLP traces. |
| **Information Disclosure** | Agent queries unauthorized `MCP` secret. | K8s `RBAC` + `kgateway`. | Mirror `Cedar` deny rules in gateway policy. |
| **Denial of Service** | Bursty `A2A` recursion exhausts nodes. | `Agent Substrate` suspension. | Set per-CRD concurrency and token caps. |
| **Elevation of Privilege** | Over-scoped controller ServiceAccount. | Helm `RBAC` defaults. | Audit least-privilege controller roles. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Live-cluster CRD prompt drift** | High | Medium | Prod differs from Git | `Argo CD` / `Flux` diff | Re-apply one-way `srx-cluster` export. |
| **Missing `Cedar` taint parity** | High | Medium | Cluster allows denied egress | Export policy validator | Fail export if `Cedar` rules drop. |
| **`Agent Substrate` cold-start lag** | Low | Medium | Delayed first reply (`~150 ms+`) | OTLP latency metric | Tune warm pool replicas in `Harness`. |
| **`kgateway` misroute / outage** | Medium | Low | Blocked LLM calls | Gateway healthcheck | Fail closed; alert SRE on-call. |
| **CRD API bump breaks exporter** | Medium | Medium | Broken `GitOps` sync | CI schema test | Pin `kagent` `v1.1.0` CRD schemas. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform engineers and enterprise SRE leads who deploy multi-tenant `MCP` and `A2A` agents inside existing `Kubernetes` and `GitOps` (`Argo CD`/`Flux`) estates. |
| **Positioning & Messaging** | Kubernetes-native CNCF Sandbox agent platform (`v1.1.0`) that standardizes prompts, runtimes, and `Agent Substrate` actors (`~150 ms` cited wakeup) via `AgentTemplate`, `Harness`, and `Agent` CRDs. |
| **Distribution & Acquisition Channels** | CNCF Sandbox community (created at Solo.io, `kagent-dev/kagent`, `4,785` stars), Helm chart installs, `kagent` CLI, and co-adoption with `kgateway` and `Argo CD`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CNCF Sandbox software (`$0`). Users fund Kubernetes cluster compute and LLM usage; commercial enterprise control planes remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Platform-led `GitOps` rollout: install Helm chart and web UI, pair with `kgateway` for keys and telemetry, and let app teams bind `AgentTemplate` and `Harness` resources. |
| **Ecosystem, Partnerships & Moats** | Standards alignment across `Kubernetes` `RBAC`, `MCP`, `A2A`, `Prometheus`, `Argo CD`, and Google ADK patterns builds strong cloud-native platform inertia. |
| **Retention, Expansion & Risks** | Cluster CRD workflows and `Agent Substrate` pooling lock in SRE automation. Risks include slow CRD edit-test loops, solo-laptop cluster weight, and live-cluster vs. Git drift. |

### Sharbh Counter-GTM Playbook

* Position `kagent` as an optional shared-cluster promotion target (`FF-CLS-002`). `srx-cluster` (`kube-rs`) exports verified `.srx/` definitions, pinned tool hashes, and `Cedar`/`sigstore` metadata one-way into read-only `kagent` CRDs (`ADR-0001`, `ADR-0006`).
* Let engineers iterate offline at `<50 MB` idle RSS on `SQLite`/`Git` inside `srxd` with zero Kubernetes tax (`ADR-0002`, `ADR-0004`). Promote workloads to `kagent` only when multi-tenant cluster scaling is needed.
* Enforce one-way source-of-truth messaging: `Git` plus `.srx/` stays canonical (`ADR-0003`, `ADR-0008`). This blocks bidirectional cluster/local split-brain prompt drift and keeps `kagent` optional on laptops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Standardizes Kubernetes-native AgentOps via clean `AgentTemplate`, `Harness`, and `Agent` CRDs under CNCF `Apache-2.0` governance.
* Integrates naturally with `Argo CD`, `Flux`, `Prometheus`, `MCP`, `A2A`, and `kgateway`.
* `Agent Substrate` idle suspension matches bursty multi-tenant server agent workloads efficiently.

### How Sharbh Outperforms or Uses It

* **Strict one-way export (`.srx/` + `Git` to `kagent` CRDs):** `srx-cluster` (`kube-rs`) compiles local `.srx/` definitions, pinned tool manifests, and policy metadata **one-way** into read-only `kagent` CRDs. Live cluster edits never overwrite repository truth (`ADR-0001`, `ADR-0006`, `FF-CLS-002`).
* **Zero K8s tax locally:** Default `srxd` carries zero `kagent` CRDs or Go controllers; developers iterate fast and offline on `SQLite`/`Git` and promote to `kagent` only for shared cluster ops (`ADR-0002`, `ADR-0004`).
* **Signed provenance parity:** Carries `Cedar` deny-wins metadata, pinned tool hashes, and `sigstore` attestations inside exported manifests so cluster execution mirrors verified local constraints (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No bidirectional CRD vs local-repo split-brain authority.
* No Kubernetes or Go control loop required for desktop agent execution.
* No unverified live-cluster prompt edits bypassing Git review.

---

## Primary Sources

* [kagent-dev/kagent GitHub repository](https://github.com/kagent-dev/kagent)
* [kagent official documentation](https://kagent.dev/)
* [kagent-dev/kagent releases (v1.1.0)](https://github.com/kagent-dev/kagent/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
