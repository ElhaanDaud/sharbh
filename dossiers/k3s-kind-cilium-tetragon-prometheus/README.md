# `k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k3s](https://github.com/k3s-io/k3s) | [kind](https://github.com/kubernetes-sigs/kind) | [Cilium](https://github.com/cilium/cilium) | [Tetragon](https://github.com/cilium/tetragon) | [Prometheus](https://github.com/prometheus/prometheus)
* **Access & License:** CNCF / **Apache-2.0** (all five projects)
* **Language / Stack:** **Go** control planes, **Linux eBPF** kernel probes and networking (`Cilium`, `Tetragon`), and time-series metrics scraping (`Prometheus`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `k3s / kind / Cilium / Tetragon / Prometheus` (CNCF) | SPDX `Apache-2.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `k3s`, `kind`, `cilium`, `tetra`, and `promtool` drive cluster creation, eBPF policies, and rule checks. |
| **TUI** | Partial | `tetra getevents` streams live JSON/text syscall events in terminals; no full ADE TUI ships. |
| **Desktop GUI** | None | Operational infrastructure components only. |
| **IDE** | Indirect | YAML policy schemas and PromQL files edited inside any IDE. |
| **Web** | Partial | Prometheus web UI, Alertmanager, and Hubble UI expose cluster graphs and metrics dashboards. |
| **Mobile** | None | Alerting routes indirectly via PagerDuty/Slack webhooks. |
| **Tablet** | None | Web dashboards only. |
| **TV** | Indirect | Wallboard dashboards commonly render Prometheus/Grafana metrics. |

### Hidden Flags, Environment Variables, and Wrappers

* **Lightweight Kubernetes (`k3s`):** Single-binary (`<100 MB`) CNCF-graduated cluster replacing etcd with SQLite by default for edge nodes, CI runners, and local integration tests.
* **Docker-node test clusters (`kind`):** Spawns ephemeral multi-node Kubernetes clusters inside Docker containers solely for automated CI and `srx-cluster` CRD verification.
* **eBPF networking (`Cilium`) + runtime security (`Tetragon`):** Hooks directly into Linux kernel syscalls, sockets, and file paths without user-space sidecar latency, enforcing `TracingPolicy` kills on forbidden execs or egress.
* **Metrics scraping (`Prometheus`):** Pulls OTLP/Prometheus counters exported by `srx-cluster` (queue depth, worker RSS, dropped-telemetry counters).

---

## Core Concepts and Technical Mechanisms

* **Zero-cloud integration testbeds (`k3s`/`kind`):** Validates `srx-cluster`, `Argo`, `Tekton`, and one-way `kagent` CRD exports offline without paid cloud clusters.
* **Kernel-level L3/L4/L7 egress (`Cilium`):** Mirrors Sharbh's `Airgap-Local`, `LAN/VPN-Mesh`, and `Internet-Relay` egress lattice with Kubernetes `NetworkPolicy` and `CiliumNetworkPolicy` rules.
* **In-kernel syscall enforcement (`Tetragon`):** Stops unauthorized shell spawns, sensitive file reads (`/etc/shadow`), or unexpected egress immediately inside the Linux kernel.
* **Standardized observability (`Prometheus`):** Exports portable alerting and capacity counters across multi-node burst fleets.

```mermaid
flowchart LR
    Test["srx-cluster Burst Job"] --> K8s["k3s / kind Local or Prod Cluster"]
    K8s --> Cil["Cilium eBPF CNI (L3/L4/L7 Egress)"]
    K8s --> Tet["Tetragon eBPF (Syscall Enforcement)"]
    K8s --> Prom["Prometheus (OTLP / Metrics Scrape)"]
    Tet --> Alert["Security Event Stream"]
    Prom --> Alert
```

---

## Empirical Metrics and Benchmarks

* **`k3s` binary size:** Packages full Kubernetes control plane in `<100 MB` single binary (`k3s.io`).
* **eBPF vs. sidecar overhead:** `Cilium` and `Tetragon` avoid iptables linear scaling and user-space proxy hops; exact cluster overhead inside Sharbh burst fleets remains `Unmeasured`.
* **Solo laptop overhead:** Running clusters locally adds significant daemon memory versus `srxd` (`<50 MB` idle RSS target).

---

## Security Posture, CVEs, and User Pain Points

* **Privileged Linux kernel requirement:** `Cilium` and `Tetragon` require Linux kernels with eBPF capabilities; native macOS laptops cannot run them outside Linux VMs.
* **Operational complexity for solo devs:** Managing kubeconfigs, CNIs, `TracingPolicy` CRDs, and Prometheus retention creates heavy overhead unsuitable for single-machine ADE users.
* **Cluster misconfiguration blast radius:** Overly broad RBAC or disabled `NetworkPolicy` defaults expose pod credentials and cluster metadata endpoints.
* **Kernel version skew:** Older host kernels lack modern eBPF helper/ring-buffer features required by strict enforcement policies.

---

## Architectural Trade-offs and Limitations

* **External Go/eBPF infrastructure:** Kept completely outside Sharbh's desktop/CLI binaries (`srx`, `srxd`).
* **Cluster-only scope:** Solo laptops rely on OS-native `Landlock` + `seccompiler` (Linux) or Seatbelt (macOS) instead of Kubernetes.
* **Linux-only runtime enforcement:** Cannot provide identical eBPF telemetry on native macOS or Windows workstations.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reproducible offline K8s test harnesses (`k3s`/`kind`) verify burst controllers with zero cloud spend.
* Defense-in-depth eBPF egress (`Cilium`), syscall auditing (`Tetragon`), and portable metrics (`Prometheus`) under CNCF `Apache-2.0` governance.

### How Sharbh Outperforms or Uses It

* **Optional cluster `Interop` plane (`srx-cluster`):** Uses `k3s`/`kind` solely for integration tests and aligns production cluster nodes with `Cilium` NetworkPolicies and `Tetragon` TracingPolicies (`ADR-0004`, `ADR-0006`, `FF-CLU-001`).
* **Zero cluster overhead on solo laptops:** Replaces cluster stacks locally with built-in `srx diag top` (per-PID RSS/PSS/VRAM/FDs/dropped telemetry) and local `AdeSpanEvent` JSONL/OTLP sinks (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **Unified telemetry format (`srx-telemetry`):** Exports OTLP/Prometheus counters only when a user enables cluster burst (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require Kubernetes, Docker, eBPF privileges, or Prometheus to run solo local Sharbh sessions.
* Never embed Go control-plane binaries inside Sharbh's core `MIT` desktop or daemon.
* Never weaken local `Landlock`/Seatbelt defaults because cluster policies exist downstream.

---

## Primary Sources

* [k3s-io/k3s Repository (`Apache-2.0`)](https://github.com/k3s-io/k3s)
* [kubernetes-sigs/kind Repository (`Apache-2.0`)](https://github.com/kubernetes-sigs/kind)
* [cilium/cilium Repository (`Apache-2.0`)](https://github.com/cilium/cilium)
* [cilium/tetragon Repository (`Apache-2.0`)](https://github.com/cilium/tetragon)
* [prometheus/prometheus Repository (`Apache-2.0`)](https://github.com/prometheus/prometheus)

---

## Cross-References

* [Agent Substrate Dossier](../agent-substrate/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
