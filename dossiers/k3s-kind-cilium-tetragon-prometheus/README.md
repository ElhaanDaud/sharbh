# `k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k3s](https://github.com/k3s-io/k3s) | [kind](https://github.com/kubernetes-sigs/kind) | [Cilium](https://github.com/cilium/cilium) | [Tetragon](https://github.com/cilium/tetragon) | [Prometheus](https://github.com/prometheus/prometheus)
* **Access & License:** CNCF / **Apache-2.0** (all five projects)
* **Language / Stack:** **Go** control planes, **Linux eBPF** kernel probes and networking (`Cilium`, `Tetragon`), and time-series metrics scraping (`Prometheus`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k3s-io/k3s` | SPDX `Apache-2.0` | release `v1.37.4+k3s1` | stars `34,758` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `k3s`, `kind`, `cilium`, `tetra`, and `promtool` manage clusters, `eBPF` policies, and rule checks. |
| **TUI** | Partial | `tetra getevents` streams live `JSON`/text syscall events in terminals; no ADE TUI ships. |
| **Desktop GUI** | None | Operational infrastructure components only. |
| **IDE** | Indirect | `YAML` policy schemas and `PromQL` files edited inside any IDE. |
| **Web** | Partial | `Prometheus` web UI, `Alertmanager`, and `Hubble UI` show cluster graphs and metrics. |
| **Mobile** | None | Alerting routes indirectly via `PagerDuty`/`Slack` webhooks. |
| **Tablet** | None | Web dashboards only. |
| **TV** | Indirect | Wallboard dashboards render `Prometheus`/`Grafana` metrics. |

### Hidden Flags, Environment Variables, and Wrappers

* **Lightweight Kubernetes (`k3s`):** Single `<100 MB` binary replacing `etcd` with `SQLite` by default for edge nodes, CI runners, and local tests.
* **Docker-node clusters (`kind`):** Spawns ephemeral multi-node Kubernetes clusters in Docker strictly for CI and `srx-cluster` CRD checks.
* **`eBPF` networking (`Cilium`) + security (`Tetragon`):** Hooks Linux kernel syscalls, sockets, and paths without sidecar delay, killing forbidden execs via `TracingPolicy`.
* **Metrics scraping (`Prometheus`):** Pulls `OTLP`/`Prometheus` counters from `srx-cluster` (queue depth, RSS, dropped telemetry).

---

## Core Concepts and Technical Mechanisms

This composite CNCF `Apache-2.0` stack pairs `k3s`/`kind` Kubernetes testbeds with `Cilium`/`Tetragon` Linux `eBPF` enforcement and `Prometheus` scraping for optional `srx-cluster` burst fleets.

* **`k3s` single-binary control plane:** Packs Kubernetes into `<100 MB` backed by `SQLite` for lightweight CI and edge nodes.
* **`kind` ephemeral test clusters:** Runs multi-node clusters inside Docker containers to test `srx-cluster` CRDs offline with zero cloud spend.
* **One-way CRD testbeds:** Validates `Argo`, `Tekton`, and `kagent` exports against real Kubernetes APIs offline.
* **`Cilium` `eBPF` CNI:** Applies L3/L4/L7 `NetworkPolicy` and `CiliumNetworkPolicy` rules replacing slow `iptables` chains.
* **Egress lattice parity:** Mirrors Sharbh's `Airgap-Local`, `LAN/VPN-Mesh`, and `Internet-Relay` lattice inside cluster nodes.
* **`Tetragon` syscall enforcement:** Stops forbidden execs, `/etc/shadow` reads, or rogue egress straight inside the Linux kernel via `TracingPolicy`.
* **`tetra getevents` stream:** Surfaces live `JSON`/text kernel audit events for runtime incident triage.
* **`Prometheus` metrics scrape:** Collects portable `OTLP`/`Prometheus` counters (queue depth, worker RSS, dropped telemetry).
* **`promtool` rule validation:** Checks alerting and recording rules statically before cluster rollout.
* **Cluster-only scope:** Stays external to solo laptops, where native `Landlock`/`Seatbelt` and `srx diag top` run zero-cluster.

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

## Release Notes and Feature Evolution

* **CNCF `Apache-2.0` ecosystem:** All five projects (`k3s`, `kind`, `Cilium`, `Tetragon`, `Prometheus`) operate under permissive `Apache-2.0` governance.
* **`eBPF` convergence:** `Cilium` and `Tetragon` shifted cluster egress and syscall enforcement into Linux kernel probes without user-space sidecars.
* **Sharbh intake status (verified `2026-12-20`):** Optional `srx-cluster` **`Interop`** plane; zero cluster binaries enter solo laptop installers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `k3s` / `kind` cluster | CI/cluster | Offline Kubernetes API testbed | Validates `srx-cluster` CRDs |
| `CiliumNetworkPolicy` | Node/pod | L3/L4/L7 `eBPF` egress rule | Mirrors egress lattice |
| `TracingPolicy` | Kernel | `Tetragon` syscall kill/audit | Defense-in-depth burst gate |
| `Prometheus` scrape | Metrics | Pulls `OTLP`/counter endpoints | Opt-in cluster telemetry |
| `srx diag top` | Solo local | Per-PID RSS/VRAM/FD counters | Replaces cluster on laptops |

---

## Developer Workflow Analysis

1. **Stay clusterless locally:** Solo developers use `Landlock`/`seccomp` or `Seatbelt` plus `srx diag top`.
2. **Test CRDs offline:** CI boots ephemeral `k3s` or `kind` clusters to check `srx-cluster` controllers with zero cloud spend.
3. **Apply `eBPF` egress:** Production Linux nodes enforce `CiliumNetworkPolicy` matching Sharbh egress tiers.
4. **Enforce syscalls:** `Tetragon` `TracingPolicy` halts forbidden execs or sensitive file reads in-kernel.
5. **Scrape opt-in counters:** `Prometheus` pulls `srx-telemetry` counters only when cluster burst mode runs.

---

## Empirical Metrics and Benchmarks

* **`k3s` binary size:** Full Kubernetes control plane ships inside a `<100 MB` binary (`k3s.io`).
* **`eBPF` vs. sidecar overhead:** `Cilium` and `Tetragon` avoid `iptables` linear scaling and user-space hops; exact Sharbh burst-fleet overhead stays `Unmeasured`.
* **Solo laptop overhead:** Running local clusters adds major daemon RAM over `srxd` (`<50 MB` idle RSS target).

---

## Security Posture, CVEs, and User Pain Points

* **Privileged Linux kernel floor:** `Cilium` and `Tetragon` need Linux `eBPF` capabilities; macOS laptops need Linux VMs.
* **Solo-dev ops complexity:** Managing kubeconfigs, CNIs, `TracingPolicy`, and retention burdens single-machine ADE users.
* **Misconfig blast radius:** Broad RBAC or missing `NetworkPolicy` exposes pod tokens and cluster metadata.
* **Kernel version skew:** Older hosts lack newer `eBPF` helper/ring-buffer features for strict kills.
* **CVEs and advisories:** Composite five-project entry; no single composite NVD CVE applies as of `2026-12-20`. Track each upstream project advisory separately.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | All five CNCF `Apache-2.0`; offline `k3s`/`kind` testbeds; fast kernel `eBPF` egress/audit; portable `Prometheus` metrics. |
| **Weaknesses** | Heavy ops stack for solo laptops; Linux-only `eBPF` privileges; kernel version skew; RBAC misconfig risk. |
| **Opportunities** | Verify `srx-cluster` CRDs offline in CI and align burst-node egress with `Cilium`/`Tetragon` (`FF-CLU-001`). |
| **Threats** | Weak `NetworkPolicy` defaults leaking cluster metadata or weakening local `Landlock`/`Seatbelt` rules. |

### Strategic Takeaways

* **SO:** Use `k3s`/`kind` for offline CI verification and align burst nodes with `Cilium`/`Tetragon` (`FF-CLU-001`).
* **WO:** Keep solo laptops zero-cluster with `srx diag top` and local `AdeSpanEvent` `JSONL`/`OTLP` sinks (`ADR-0001`, `ADR-0002`).
* **ST:** Keep local `Landlock`/`Seatbelt` fail-closed regardless of downstream cluster `eBPF` rules (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Go` control-plane binaries or require `eBPF` privileges in `srx`/`srxd` (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `k3s/Cilium/Tetragon/Prom` (`Apache-2.0`) | Managed Cloud K8s | `Sharbh` Local (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (infra cost only) | Control-plane + node fees | `MIT` core (`$0`) | Zero forced cloud |
| **Idle Footprint** | Multi-daemon cluster RAM | Remote cloud nodes | Zero cluster (`<50 MB` idle) | Lean laptop UX |
| **Offline / Air-Gap** | Local `k3s`/`kind` possible | Blocked (cloud API) | Full `AirgapLocal` default | Local-first |
| **Enforcement Layer** | Linux kernel `eBPF` | Same + cloud IAM | `Landlock`/`seccomp`/`Seatbelt` | Defense in depth |
| **Sharbh Status** | Optional `srx-cluster` `Interop` | Excluded from core | Built-in solo path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Cluster SRE** | Enforce burst egress & syscalls. | `iptables` + sidecars lag. | Low; standard K8s CRDs. | `Cilium`/`Tetragon` parity. |
| **CI Engineer** | Test burst controllers offline. | Cloud K8s costs money. | Zero; `k3s`/`kind` local. | Zero-cloud CI harness. |
| **Solo Developer** | Inspect RSS/VRAM/telemetry fast. | Kubeconfigs overwhelm laptops. | Zero; `srx diag top`. | Built-in zero-K8s diag. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue pod mimics burst worker. | K8s identity + `Cilium` identity. | Require `mTLS` in `srx-cluster`. |
| **Tampering** | Compromised pod edits `/etc`. | `Tetragon` `TracingPolicy`. | Keep guest rootfs read-only. |
| **Repudiation** | Disputed burst syscall event. | `tetra getevents` JSON logs. | Correlate with `VerificationEnvelope`. |
| **Information Disclosure** | Pod queries node metadata API. | `CiliumNetworkPolicy` deny. | Deny cloud metadata IP default. |
| **Denial of Service** | Metric scrape floods burst CPU. | `Prometheus` scrape caps. | Rate-limit telemetry counters. |
| **Elevation of Privilege** | Broad RBAC / privileged pod. | Pod Security Standards. | Deny host-network / privileged pods. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Missing `NetworkPolicy` default** | Critical | Medium | Metadata / egress leak | Policy audit CI | Ship default-deny `Cilium` rules. |
| **Host kernel lacks `eBPF` helpers** | High | Medium | `Tetragon` kill fails | Node probe check | Upgrade kernel or block burst label. |
| **Local cluster RAM bloat on laptop** | Medium | High | Slow dev machine | `srx diag top` | Keep solo sessions clusterless. |
| **Broken `PromQL` alert rule** | Low | Medium | Missed capacity alert | `promtool check rules` | Gate rule PRs with `promtool`. |
| **Cloud CRD drift vs. local tests** | Medium | Medium | Prod burst failure | `kind`/`k3s` CI run | Test every CRD change in `kind`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, cluster SREs, and CI infrastructure teams who operate edge or multi-node Kubernetes (`k3s`/`kind`), `eBPF` security (`Cilium`/`Tetragon`), and metrics (`Prometheus`). |
| **Positioning & Messaging** | Vendor-neutral CNCF `Apache-2.0` infrastructure stack that unites `<100 MB` K8s (`k3s`), Docker test clusters (`kind`), kernel `eBPF` enforcement, and `PromQL` observability. |
| **Distribution & Acquisition Channels** | CNCF ecosystem distribution, GitHub releases (`k3s-io/k3s` `v1.37.4+k3s1` at `34,758` stars across this 5-repo stack), OCI registries, Helm charts, and distro packages. |
| **Pricing, Packaging & Monetization** | All five CNCF projects ship free under `Apache-2.0` (`$0` software license). Monetization sits with downstream enterprise support vendors and cloud providers (`Undisclosed` here). |
| **Sales Motion & Adoption Loop** | Infra-led bottom-up adoption: test manifests offline in `kind` or `k3s`, enforce `CiliumNetworkPolicy` and `Tetragon` `TracingPolicy` in Linux CI/prod, and scrape `/metrics` with `Prometheus`. |
| **Ecosystem, Partnerships & Moats** | De facto Kubernetes CRD, `eBPF`, and `OTLP`/`Prometheus` wire standards backed by broad CNCF maintainer governance and zero single-vendor lock-in. |
| **Retention, Expansion & Risks** | Deep `YAML`/`CRD` and `PromQL` investment anchors cluster teams. Risks for ADE users include Linux `eBPF` privileges, kernel skew, and solo-laptop RAM overhead. |

### Sharbh Counter-GTM Playbook

* Integrate this five-project CNCF `Apache-2.0` stack strictly as an optional `srx-cluster` `Interop` plane (`FF-CLU-001`). Use `k3s`/`kind` for offline CI CRD verification and mirror Sharbh's egress lattice onto `Cilium` and `Tetragon` on burst nodes (`ADR-0004`, `ADR-0006`).
* Give solo developers a zero-cluster laptop path with native `Landlock`/`seccomp` or `Seatbelt`, `srx diag top`, and local `AdeSpanEvent` `JSONL`/`OTLP` telemetry (`ADR-0001`, `ADR-0002`, `ADR-0005`). Enable `srx-telemetry` `Prometheus` exports only when cluster burst runs.
* Communicate clear boundaries: never bundle `Go` control-plane binaries or require Kubernetes, Docker, or `eBPF` privileges inside Sharbh's `MIT` desktop or `<50 MB` `srxd` core (`ADR-0003`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reproducible offline Kubernetes test harnesses (`k3s`/`kind`) verify burst controllers with zero cloud spend.
* Defense-in-depth `eBPF` egress (`Cilium`), syscall auditing (`Tetragon`), and portable metrics (`Prometheus`) under CNCF `Apache-2.0` governance.

### How Sharbh Outperforms or Uses It

* **Optional cluster `Interop` plane (`srx-cluster`):** Uses `k3s`/`kind` solely for integration tests and aligns production cluster nodes with `Cilium` `NetworkPolicy` and `Tetragon` `TracingPolicy` (`ADR-0004`, `ADR-0006`, `FF-CLU-001`).
* **Zero cluster overhead on solo laptops:** Replaces cluster stacks locally with built-in `srx diag top` (per-PID RSS/PSS/VRAM/FDs/dropped telemetry) and local `AdeSpanEvent` `JSONL`/`OTLP` sinks (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **Unified telemetry format (`srx-telemetry`):** Exports `OTLP`/`Prometheus` counters only when a user enables cluster burst (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require Kubernetes, Docker, `eBPF` privileges, or `Prometheus` to run solo local Sharbh sessions.
* Never embed `Go` control-plane binaries inside Sharbh's core `MIT` desktop or daemon.
* Never weaken local `Landlock`/`Seatbelt` defaults because cluster policies exist downstream.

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
