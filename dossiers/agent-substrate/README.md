# Agent Substrate

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/agent-sandbox](https://github.com/kubernetes-sigs/agent-sandbox) | [gVisor](https://github.com/google/gvisor) | [Kata Containers](https://github.com/kata-containers/kata-containers)
* **Access & License:** CNCF Sandbox / Kubernetes SIG Apps, **Apache-2.0** (Google / gVisor lineage)
* **Language / Stack:** **Go** Kubernetes controllers (`Sandbox`, `SandboxTemplate`, `SandboxWarmPool` CRDs) backed by `gVisor` user-space kernels or `Kata Containers` microVMs via `RuntimeClass`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Agent Substrate`**
<!-- srx:research:start -->
* **Verified Snapshot:** composite CNCF `Agent Substrate` / `kubernetes-sigs/agent-sandbox` (`gVisor` / `Kata` `RuntimeClass`) | SPDX `Apache-2.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Controlled via `kubectl` CRDs and `srx-cluster` burst adapters. |
| **TUI** | None | Infrastructure controller only. |
| **Desktop GUI** | None | Not a workstation application. |
| **IDE** | None | Invoked transparently behind remote `SandboxProvider` endpoints. |
| **Web** | None | Exposed through cluster operator dashboards only. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **CRD primitives (Kubernetes SIG Apps):** Exposes `Sandbox`, `SandboxTemplate`, and `SandboxWarmPool` resources to manage long-running isolated single-pod AI agent workloads cleanly.
* **Suspend-to-storage resume target:** Snapshots idle agent memory and filesystem state to persistent storage to pack high ratios of dormant agents per cluster node, resuming in **`<500 ms`** on webhooks, review comments, or cron wakes.
* **`RuntimeClass` kernel isolation:** Selects `gVisor` (syscall interception user-space kernel) or `Kata Containers` (hardware-virtualized microVMs) rather than plain shared-kernel Linux containers.
* **`SandboxProvider` capability bit:** Maps cleanly to Sharbh's `supports_suspend_resume = true` trait contract on cluster nodes.

---

## Core Concepts and Technical Mechanisms

* **High-density agent packing:** Solves cluster economics for fleets of mostly-idle coding and PR-review agents through memory snapshot/restore instead of paying RAM for dormant pods.
* **Stronger tenant boundary:** Replaces shared-kernel Linux containers with `gVisor` or `Kata` microVMs to confine untrusted agent shell executions.
* **Warm-pool pre-allocation (`SandboxWarmPool`):** Keeps pre-initialized environments ready so burst tasks start rapidly without cold image pulls.
* **Open CNCF `Apache-2.0` governance:** Avoids proprietary cloud sandbox SaaS lock-in for teams operating self-hosted Kubernetes clusters.

```mermaid
flowchart LR
    Burst["srx-cluster Burst Request"] --> Crd["Sandbox / SandboxWarmPool CRD"]
    Crd --> Rc["RuntimeClass (gVisor / Kata microVM)"]
    Rc --> Active["Active Agent Pod"]
    Active -- "Idle timeout" --> Snap["Suspend Snapshot (Storage)"]
    Snap -- "<500 ms wake" --> Active
```

---

## Empirical Metrics and Benchmarks

* **Resume latency target:** Designed for **`<500 ms`** suspend-to-storage resume on warm cluster nodes (`Unmeasured` independently inside Sharbh CI).
* **Node density ratio:** Exact dormant-to-active agent packing ratios vary by snapshot storage IOPS and agent heap size (`Unmeasured`).
* **Local workstation fit:** Inapplicable to solo laptops due to Kubernetes control-plane and persistent snapshot-store requirements.

---

## Security Posture, CVEs, and User Pain Points

* **Snapshot secret hygiene:** Suspending sandbox memory to storage risks persisting transient credentials or tainted files inside disk snapshots if long-lived secrets ever enter the guest environment.
* **Cluster ops overhead:** Requires Kubernetes scheduling, snapshot storage backends, and `gVisor`/microVM host support (`KVM` or nested virtualization).
* **Kernel/runtime CVE tracking:** Operators must patch `gVisor`, `Kata`, and host kernels continuously; `RuntimeClass` isolation narrows but does not eliminate all guest-escape risks.
* **Not solo-friendly:** Overkill for single-developer Mac/Linux laptops.

---

## Architectural Trade-offs and Limitations

* **External cluster target only:** Never embedded inside `srxd` or desktop installers.
* **Persistent storage dependency:** Suspend/resume performance hinges on fast network/NVMe snapshot storage throughput.
* **No unified ADE provenance:** Needs `srx-cluster` to relay `ChangeId`, `VerificationEnvelope`, and audit metadata back to the local kernel.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Solves dormant-agent density economics with `<500 ms` suspend-to-storage resume on self-hosted clusters.
* Built under CNCF `Apache-2.0` governance atop proven `gVisor` and `Kata Containers` isolation.

### How Sharbh Outperforms or Uses It

* **Optional K8s `SandboxProvider` target (`srx-cluster`):** Maps cleanly onto Sharbh's `SandboxProvider` trait (`supports_suspend_resume = true`) for remote burst fleets (`ADR-0004`, `ADR-0006`, `FF-CLU-001`).
* **Zero-secret guest invariant:** Keeps all API keys and Git tokens outside guest pods inside host credential-injecting egress proxies so suspended memory images never capture raw credentials (`ADR-0005`, `ADR-0007`).
* **Fast local workstation tiers:** Uses Tier 1 `apple/containerization` (macOS Apple Silicon) or local microVMs (Linux) and Tier 2 `Landlock`/`seccomp` or Seatbelt on solo laptops (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require Kubernetes, `gVisor`, or snapshot storage to run Sharbh on a solo laptop.
* Never leave long-lived credentials inside guest sandbox RAM where suspend snapshots can capture them.
* Never embed Go cluster controllers inside Sharbh's core `MIT` runtime.

---

## Primary Sources

* [kubernetes-sigs/agent-sandbox Repository (`Apache-2.0`)](https://github.com/kubernetes-sigs/agent-sandbox)
* [google/gvisor Repository (`Apache-2.0`)](https://github.com/google/gvisor)
* [kata-containers/kata-containers Repository (`Apache-2.0`)](https://github.com/kata-containers/kata-containers)
* [k3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)

---

## Cross-References

* [k3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
