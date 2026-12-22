# Agent Substrate

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/agent-sandbox](https://github.com/kubernetes-sigs/agent-sandbox) | [gVisor](https://github.com/google/gvisor) | [Kata Containers](https://github.com/kata-containers/kata-containers)
* **Access & License:** CNCF Sandbox / Kubernetes SIG Apps, **Apache-2.0** (Google / gVisor lineage)
* **Language / Stack:** **Go** Kubernetes controllers (`Sandbox`, `SandboxTemplate`, `SandboxWarmPool` CRDs) backed by `gVisor` user-space kernels or `Kata Containers` microVMs via `RuntimeClass`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Agent Substrate`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/agent-sandbox` | SPDX `Apache-2.0` | release `v1.0.15` | stars `4,966` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Controlled through `kubectl` CRDs and `srx-cluster` burst adapters. |
| **TUI** | None | Infrastructure controller only. |
| **Desktop GUI** | None | Not a workstation application. |
| **IDE** | None | Called transparently behind remote `SandboxProvider` endpoints. |
| **Web** | None | Exposed through cluster operator dashboards only. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **CRD primitives (Kubernetes SIG Apps):** Exposes `Sandbox`, `SandboxTemplate`, and `SandboxWarmPool` resources to manage long-lived isolated single-pod AI agent workloads.
* **Suspend-to-storage resume target:** Snapshots idle agent memory and filesystem state to persistent storage to pack dormant agents per cluster node, with a `<500 ms` wake target on webhooks, review comments, or cron events.
* **`RuntimeClass` kernel isolation:** Selects `gVisor` (syscall interception user-space kernel) or `Kata Containers` (hardware-virtualized microVMs) rather than shared-kernel Linux containers.
* **`SandboxProvider` capability bit:** Maps directly onto Sharbh's `supports_suspend_resume = true` trait contract on cluster nodes.

---

## Core Concepts and Technical Mechanisms

`Agent Substrate` combines `kubernetes-sigs/agent-sandbox` CRDs with `gVisor` or `Kata Containers` `RuntimeClass` backends to pack dormant AI agents densely on self-hosted Kubernetes clusters.

* **High-density agent packing:** Cuts cluster cost for mostly-idle coding and PR-review fleets through memory snapshot and restore instead of RAM reservation for dormant pods.
* **`Sandbox` CRD lifecycle:** Models each isolated agent workspace as one declarative Kubernetes `Sandbox` object with stable identity and persistent volume claims.
* **`SandboxTemplate` reuse:** Defines reproducible container images, `RuntimeClass` selectors, and resource quotas across fleet jobs.
* **Warm-pool pre-allocation (`SandboxWarmPool`):** Keeps pre-initialized environments ready so burst tasks start without cold image pulls.
* **`gVisor` user-space kernel:** Intercepts guest Linux syscalls in user space to reduce direct host-kernel attack surface.
* **`Kata Containers` microVMs:** Adds hardware virtualization boundaries (`KVM`) for workloads requiring full kernel isolation.
* **Suspend-to-storage checkpoints:** Writes idle memory and disk deltas to persistent storage with a `<500 ms` target wake time on webhooks or timers.
* **Capability-bit contract:** Aligns with Sharbh's `SandboxProvider` trait field `supports_suspend_resume = true` for remote burst selection.
* **Open CNCF `Apache-2.0` governance:** Avoids proprietary cloud sandbox SaaS lock-in for teams on self-hosted Kubernetes clusters.
* **External burst boundary:** Keeps Go controllers and cluster storage outside `srxd` and solo laptop installers.

```mermaid
flowchart LR
    Burst["srx-cluster Burst Request"] --> Crd["Sandbox / SandboxWarmPool CRD"]
    Crd --> Rc["RuntimeClass (gVisor / Kata microVM)"]
    Rc --> Active["Active Agent Pod"]
    Active -- "Idle timeout" --> Snap["Suspend Snapshot (Storage)"]
    Snap -- "<500 ms wake" --> Active
```

---

## Release Notes and Feature Evolution

* **Kubernetes SIG Apps consolidation:** Standardized `Sandbox`, `SandboxTemplate`, and `SandboxWarmPool` CRDs inside `kubernetes-sigs/agent-sandbox` (`Apache-2.0`).
* **`RuntimeClass` dual-backend posture:** Supports both `gVisor` syscall interception and `Kata Containers` microVMs for tenant isolation.
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional Kubernetes burst **`Interop`** target mapped to `srx-cluster`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Field | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Sandbox` CRD | Cluster | Single-pod isolated agent lifecycle | External `srx-cluster` target |
| `SandboxTemplate` | Cluster | Base image, limits, `RuntimeClass` | Approved fleet template |
| `SandboxWarmPool` | Cluster | Pre-warmed idle pod reserve | Burst cold-start buffer |
| `RuntimeClass` | Node | Selects `gVisor` or `Kata` backend | Required over plain runc |
| `supports_suspend_resume` | Trait bit | Advertises checkpoint wake support | `SandboxProvider` contract |

---

## Developer Workflow Analysis

1. **Provision cluster templates:** Platform team registers `SandboxTemplate` and `SandboxWarmPool` CRDs with `gVisor` or `Kata`.
2. **Dispatch burst job:** `srx-cluster` claims a warm pod through `SandboxProvider` when local laptop capacity runs short.
3. **Proxy credentials out-of-guest:** Host egress proxy injects short-lived tokens so zero secrets enter guest RAM.
4. **Suspend idle pods:** Cluster snapshots dormant workspaces to persistent storage and frees node RAM.
5. **Wake and relay provenance:** Webhooks wake the pod, and `srx-cluster` returns `ChangeId` and `VerificationEnvelope` records locally.

---

## Empirical Metrics and Benchmarks

* **Resume latency target:** Designed for `<500 ms` suspend-to-storage resume on warm cluster nodes (`Unmeasured` independently inside Sharbh CI).
* **Node density ratio:** Exact dormant-to-active agent packing ratios vary by snapshot storage IOPS and guest heap size (`Unmeasured`).
* **Local workstation fit:** Unsuitable for solo laptops due to Kubernetes control-plane and persistent snapshot-store requirements.

---

## Security Posture, CVEs, and User Pain Points

* **Snapshot secret hygiene:** Suspending sandbox memory to storage risks capture of credentials or tainted files if raw secrets ever enter guest RAM.
* **Cluster ops overhead:** Needs Kubernetes scheduling, snapshot storage backends, and `gVisor`/microVM host support (`KVM` or nested virtualization).
* **Kernel/runtime CVE tracking:** Operators must patch `gVisor`, `Kata`, and host kernels regularly; `RuntimeClass` narrows but does not erase guest-escape risk.
* **Not solo-friendly:** Excess complexity for single-developer Mac or Linux laptops.
* **CVEs and advisories:** Composite entry; no single composite NVD CVE version applies as of `2026-12-20`. Track `gVisor`, `Kata`, and Kubernetes advisories individually.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Open CNCF `Apache-2.0` CRDs; `<500 ms` suspend-resume target; strong `gVisor`/`Kata` isolation; no SaaS sandbox lock-in. |
| **Weaknesses** | Go Kubernetes control plane; persistent snapshot storage dependency; heavy ops footprint; unsuitable for solo laptops. |
| **Opportunities** | Remote burst `SandboxProvider` for large dormant PR-review and CI agent fleets (`FF-CLU-001`). |
| **Threats** | Secrets leaked into disk snapshots and unpatched `gVisor`/`Kata` host-escape vulnerabilities. |

### Strategic Takeaways

* **SO:** Expose `Agent Substrate` behind `srx-cluster` `SandboxProvider` (`supports_suspend_resume = true`) for remote burst fleets (`FF-CLU-001`).
* **WO:** Keep solo laptops on local Tier 1 microVMs (`apple/containerization`, Linux KVM) or Tier 2 `Landlock`/`Seatbelt` (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).
* **ST:** Keep all API keys and Git tokens outside guest pods inside host credential-injecting egress proxies (`ADR-0005`, `ADR-0007`).
* **WT:** Never bundle Go Kubernetes controllers or snapshot-store requirements into Sharbh's core `MIT` runtime.

---

## Competitive Positioning and TCO

| Dimension | `Agent Substrate` (`Apache-2.0` `Interop`) | Proprietary Cloud Sandboxes | `Sharbh` Local Tiers (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (infra cost only) | Usage-billed SaaS | `MIT` core (`$0`) | Zero vendor lock |
| **Idle Footprint** | High density via suspend snapshots | Vendor-managed | Laptop-only, zero K8s | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Self-hosted cluster possible | Requires cloud internet | Full `AirgapLocal` default | Local-first |
| **Isolation Model** | `gVisor` / `Kata` `RuntimeClass` | Vendor microVMs | Tier 1 microVM / Tier 2 OS | Defense in depth |
| **Sharbh Status** | Optional K8s `Interop` | Excluded from core | Built-in local tiers | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Platform Engineer** | Pack hundreds of idle PR agents cheaply. | Paying RAM for dormant pods. | Low; standard K8s CRDs. | `srx-cluster` burst adapter. |
| **Security Engineer** | Isolate untrusted shell runs safely. | Shared-kernel runc risk + snapshot leaks. | Low; zero-secret guest rule. | Host egress proxy + `RuntimeClass`. |
| **Solo Developer** | Run fast isolated tasks on a laptop. | K8s control plane is overkill. | Zero; local sandbox default. | Zero-K8s Tier 1/2 tiers. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims burst identity. | K8s RBAC + workload identity. | Verify `srx-cluster` mutual TLS. |
| **Tampering** | Altered snapshot restores poisoned state. | Persistent storage integrity controls. | Hash/sign checkpoints before resume. |
| **Repudiation** | Disputed remote agent commit. | K8s audit logs. | Relay `ChangeId` + `VerificationEnvelope`. |
| **Information Disclosure** | Snapshot disk captures live API tokens. | Guest isolation boundaries. | Enforce zero-secret guest + egress proxy. |
| **Denial of Service** | Wake storm exhausts cluster IOPS. | `SandboxWarmPool` caps. | Rate-limit burst wakes in `srx-cluster`. |
| **Elevation of Privilege** | Guest escapes `gVisor` or `Kata`. | User-space kernel / microVM. | Track upstream CVE patches continuously. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raw secret captured in disk snapshot** | Critical | Medium | Credential leak on storage | Secret scan / proxy audit | Rotate keys; keep secrets in host proxy. |
| **Snapshot storage latency spike** | High | Medium | Slow wake past `<500 ms` | Wake timer alert | Scale NVMe storage or cold-start pool. |
| **Unpatched `gVisor` / `Kata` host CVE** | Critical | Low | Cluster node compromise | Runtime version probe | Drain node and patch `RuntimeClass`. |
| **Lost `VerificationEnvelope` on burst** | Medium | Medium | Broken local provenance | Envelope receipt check | Retry relay or mark run unverified. |
| **Nested virtualization missing** | Medium | High | `Kata` pod start failure | Node capability label | Route to `gVisor` or bare-metal node. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams and enterprise SREs who pack hundreds of dormant PR-review or CI coding agents onto self-hosted clusters. |
| **Positioning & Messaging** | CNCF Sandbox / Kubernetes SIG Apps substrate (`Sandbox`, `SandboxTemplate`, `SandboxWarmPool` CRDs) that pairs `gVisor` and `Kata` with `<500 ms` suspend-to-storage wake. |
| **Distribution & Acquisition Channels** | GitHub (`kubernetes-sigs/agent-sandbox`, `4,966` stars, `v1.0.15`, pushed `2026-12-19`), `google/gvisor`, `kata-containers/kata-containers`, and Kubernetes `kubectl` manifests. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source infrastructure stack; users pay only underlying cluster compute and NVMe snapshot storage rather than per-seat SaaS sandbox fees. |
| **Sales Motion & Adoption Loop** | Platform engineer deploys `SandboxWarmPool` CRDs with `gVisor` or `Kata` `RuntimeClass`, cuts idle RAM bills via disk suspend, and wakes pods from webhooks. |
| **Ecosystem, Partnerships & Moats** | Neutral CNCF/Kubernetes governance and Google `gVisor`/`Kata` lineage eliminate proprietary cloud-sandbox lock-in for self-hosted enterprise fleets. |
| **Retention, Expansion & Risks** | Warm-pool density keeps platform teams invested; solo-laptop K8s complexity, snapshot credential capture, storage IOPS latency spikes, and nested-virt gaps restrict desktop reach. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Expose `kubernetes-sigs/agent-sandbox` (`v1.0.15`) + `gVisor`/`Kata` strictly behind `srx-cluster`'s `SandboxProvider` trait (`supports_suspend_resume = true`, `FF-CLU-001`) for remote burst fleets.
* **Zero-lock-in land-and-expand path:** Keep solo laptops on zero-K8s Tier-1 microVMs (`apple/containerization`, Linux KVM) and Tier-2 `Landlock`/Seatbelt (`ADR-0001`–`ADR-0003`, `ADR-0008`). Burst to clusters with host-proxy zero-secret guests (`ADR-0005`, `ADR-0007`).
* **Clear boundary messaging:** Keep Go Kubernetes controllers and persistent snapshot storage strictly external and optional—never bundled inside Sharbh's `MIT` desktop binary.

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
