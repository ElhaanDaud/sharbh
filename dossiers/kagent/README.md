# kagent

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kagent-dev/kagent](https://github.com/kagent-dev/kagent)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project; originally created at Solo.io)
* **Language / Stack:** Go Kubernetes operator/controller + CRDs (`AgentTemplate`, `Harness`, `Agent`), Python/Go agent engines (ADK-compatible), `Agent Substrate` actor runtime, `MCP` & `A2A`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`kagent`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kagent-dev/kagent` | SPDX `Apache-2.0` | release `v1.1.0` | stars `4,771` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`kagent` (`v1.1.0`) is a CNCF Sandbox (`Apache-2.0`) Kubernetes-native platform for deploying, scaling, and governing AI agents using standard CRDs, `GitOps`, `RBAC`, and observability tooling.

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

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `kagent` CLI plus standard `kubectl` CRD workflows (`apply`, `get`, `describe`). |
| TUI | None | Standard CLI/kubectl output; no terminal multiplexer UI. |
| Desktop GUI | None | No desktop ADE app. |
| IDE | None | Authored via YAML/GitOps in editors; no native IDE extension. |
| Web | Full | Built-in Kubernetes dashboard/UI for inspecting agents, sessions, and tool invocations. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CRD packaging:** Installed into Kubernetes clusters via Helm charts deploying CRDs, controller manager, and optional dashboard/UI pods.
* **`Agent Substrate` wake latency:** Upstream docs cite roughly `~150 ms` actor wakeup from idle suspension for bursty cluster workloads.
* **Gateway pairing:** Frequently paired with `kgateway` / `agentgateway` for centralized LLM credential injection, rate limiting, and audit logs.
* **One-way authoring rule:** Sharbh compiles `.srx/` + `Git` manifests one-way into read-only `kagent` CRDs to prevent bidirectional cluster/local drift.

---

## Architecture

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

* One-way compilation keeps local Git repositories authoritative while giving enterprise ops teams standard Kubernetes reconciliation and `RBAC`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,771` GitHub stars, release `v1.1.0`, pushed `2026-12-18`, license `Apache-2.0` (CNCF Sandbox).
* **Upstream wakeup claim:** `kagent` docs cite ~150 ms wakeup latency for suspended `Agent Substrate` actors; Sharbh has not independently benchmarked cluster actor cold starts.
* **Solo laptop overhead:** Running a Kubernetes control plane and Go operator exceeds local laptop needs compared to `srxd`'s `SQLite`/UDS loop.

---

## Architectural Trade-offs, Security & User Pain Points

* **Bidirectional split-brain hazard:** Treating both local `.srx/` + `Git` and live cluster `kagent` CRDs as writable sources creates silent prompt drift and divergent policy rules.
* **Wrong primary ADE kernel:** Kubernetes CRD reconcile loops are too slow and heavy for interactive `<16 ms` editing, local CoW worktrees, and offline coding sessions.
* **Cluster operational tax:** Requires Kubernetes, Helm, CRD lifecycle management, and `RBAC` engineering unavailable on solo developer machines.
* **Policy translation gap:** Cluster `RBAC` does not automatically enforce fine-grained local `Cedar` taint rules unless metadata is preserved carefully during export.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Standardizes Kubernetes-native AgentOps via clean `AgentTemplate`, `Harness`, and `Agent` CRDs under CNCF `Apache-2.0` governance.
* Integrates naturally with `Argo CD`, `Flux`, `Prometheus`, `MCP`, `A2A`, and `kgateway`.
* `Agent Substrate` idle suspension matches bursty multi-tenant server agent workloads efficiently.

### How Sharbh Outperforms or Uses It
* **Strict one-way export (`.srx/` + `Git` to `kagent` CRDs):** `srx-cluster` (`kube-rs`) compiles local `.srx/` definitions, pinned tool manifests, and policy metadata **one-way** into read-only `kagent` CRDs. Live cluster edits never overwrite repository truth.
* **Zero K8s tax locally:** Default `srxd` carries zero `kagent` CRDs or Go controllers; developers iterate fast and offline on `SQLite`/`Git` and promote to `kagent` only for shared cluster ops.
* **Signed provenance parity:** Carries `Cedar` deny-wins metadata, pinned tool hashes, and `sigstore` attestations inside exported manifests so cluster execution mirrors verified local constraints.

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
