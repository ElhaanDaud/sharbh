# Tetragon

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cilium/tetragon](https://github.com/cilium/tetragon) *(`tetragon.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **C / eBPF** (`7.6 MB` `bpf/`) + **Go** (`go 1.27.0`, `4.9 MB`) kernel-level security observability and runtime enforcement (`api/`, `bpf/`, `cmd/`, `pkg/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Tetragon** (`cilium/tetragon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cilium/tetragon` | SPDX `Apache-2.0` | release `v1.8.0` | stars `5,334` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tetra` CLI (`tetra getevents`, `tracingpolicy`, `status`) streaming JSON/text kernel security events. |
| **TUI** | Partial | Live colorized `tetra getevents` terminal event stream; no full interactive TUI. |
| **Desktop GUI** | None | Headless Linux DaemonSet/agent. |
| **IDE** | None | CRD YAML editing (`TracingPolicy`) only. |
| **Web** | None | No built-in web UI; exports to Prometheus/gRPC/OTel/SIEM stacks. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Completes 5-of-5 cluster graduation:** Graduates `tetragon` out of [k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md) (alongside `k3s`, `kind`, `cilium`, and `prometheus`).
* **Massive `v1.8.0` momentum:** Shipped `566` PRs and `1,260` commits — `+123%` PR velocity over `v1.7.0` (`253` PRs) and `+202%` over `v1.6.0` (`187` PRs).
* **Core Go/eBPF stack (`go.mod`):** Pins `go 1.27.0`, `cel-go` (`v0.33.5`), `cilium/ebpf` (`v0.22.1`), and `little-vm-helper` (`v0.0.35`).
* **Synchronous in-kernel enforcement:** `TracingPolicy` CRDs can kill offending processes (`Sigkill`) or override syscall returns synchronously inside Linux `eBPF`.

---

## Core Concepts and Technical Mechanisms

* **In-kernel `eBPF` security sensors (`bpf/`):** Observes `process_exec`, `kprobe`, `tracepoint`, file opens, and network sockets directly in the `Linux` kernel (`7.6 MB` `C`) with low overhead.
* **Synchronous `TracingPolicy` enforcement:** Applies `CEL` (`cel-go v0.33.5`) selectors to block or terminate unauthorized syscalls before execution completes.
* **Tamper-resistant telemetry:** Captures process lineage and `Kubernetes` pod identity inside kernel space, resisting userspace log evasion.
* **Structured event export:** Emits `JSON` / `gRPC` event streams (`tetra getevents`) and `Prometheus` metrics compatible with external `SIEM` and `OTLP` pipelines.
* **Linux-only kernel privilege boundary:** Requires `CAP_BPF`/`CAP_SYS_ADMIN` on Linux hosts, placing Tetragon strictly outside cross-platform workstation ADE cores.
* **Why Sharbh uses it as Interop:** Sharbh isolates local agent tasks natively with cross-platform pure-Rust `srx-sandbox` and `srx-policy` (`Cedar`), invoking external `tetragon` (`Apache-2.0`) strictly as optional Linux/Kubernetes runtime `Interop` for `TracingPolicy` review and event consumption.

```mermaid
flowchart LR
    Policy["Repo TracingPolicy YAML"] --> Review["Sharbh srx-sandbox / Diff Review"]
    Review -.->|"Human Gate Before Apply"| Tetra["Tetragon v1.8.0 (Apache-2.0, eBPF)"]
    Tetra --> Events["tetra getevents / SIEM / Prometheus"]
```

---

## Release Notes and Feature Evolution

* **`v1.8.0` (`2026-10-30`, pushed `2026-12-22`, `5,333` stars, `Apache-2.0`):** Major release combining `566` PRs and `1,260` commits (`+123%` PR growth vs `v1.7.0`) on `go 1.27.0`, `cel-go v0.33.5`, and `cilium/ebpf v0.22.1`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/cilium/tetragon`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `bpf/`, `api/`, `cmd/`, `docs/`, `examples/`, `contrib/`, `Dockerfile.coccinelle`.
* **Governance docs:** `AUTHORS`, `MAINTAINERS.md`, `SECURITY.md`, `USERS.md`, `CODE_OF_CONDUCT.md`.

---

## Developer Workflow Analysis

1. **Validate `TracingPolicy` offline:** Review selectors, `Sigkill` actions, and path scopes inside `srx-sandbox` before cluster apply.
2. **Start in audit-only mode:** Deploy new `TracingPolicy` rules without enforcement actions first to catch false-positive kills on production workloads.
3. **Consume `tetra getevents` read-only:** Ingest redacted JSON summaries for incident review without exposing live cluster control credentials.
4. **Separate workstation vs cluster:** Keep local dev sandboxing on cross-platform `srx-sandbox` and run Tetragon strictly on Linux CI/prod nodes.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,333` stars and `676` forks on `cilium/tetragon` (`Apache-2.0`), release `v1.8.0` (`566` PRs, `1,260` commits).
* **Kernel probe overhead:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High kernel privilege requirement:** Tetragon runs privileged `eBPF` probes inside Linux kernels; bugs or misconfigured `TracingPolicy` CRDs carry system-wide impact.
* **Self-inflicted outage risk (`Sigkill`):** Overly broad `kprobe`/`TracingPolicy` selectors can synchronously kill legitimate system daemons or workloads.
* **Sensitive argument capture:** Recording full `argv` and environment/file arguments in `process_exec` events can leak secrets into SIEM logs unless filtered.
* **User pain points:** Steep Linux kernel `eBPF`/BTF prerequisites; writing correct `kprobe` signatures; high event volume requiring careful filtering.

---

## SWOT Analysis

* **Strengths:** Fast-growing `Cilium` sibling (`5,333` stars, `Apache-2.0`, `566` PRs in `v1.8.0`), synchronous kernel enforcement, and tamper-resistant `eBPF` visibility.
* **Weaknesses:** Linux-kernel-only (`BTF`/`eBPF`); privileged host agent; high blast radius from bad `Sigkill` policies; secret risk in `argv` logs.
* **Opportunities:** Gives Linux Kubernetes and CI operators a strong external runtime backstop complementing Sharbh's `srx-sandbox` and `srx-policy` (`Cedar`).
* **Threats:** Competes with Falco (`Apache-2.0`) and commercial EDR/CWPP runtime agents.

---

## Competitive Positioning and TCO

| Dimension | Tetragon (`v1.8.0`) | Sharbh Sandbox (`srx-sandbox` / `srx-policy`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | C/`eBPF` (`7.6 MB`) + Go (`1.27.0`) | Pure Rust (`Edition 2024`) |
| Platform | Linux kernel only | Cross-platform workstation ADE |
| Policy language | `TracingPolicy` + `CEL` | `Cedar` policy + OS sandbox |
| Enforcement | Synchronous kernel `Sigkill` | Pre-exec gate + sandbox isolation |
| Role in Sharbh | Optional Linux runtime `Interop` | First-party workstation guard |

* **Operational TCO:** Pairs deep production kernel defense with zero-privilege cross-platform workstation safety inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Runtime security engineer:** Wants kernel-level detection and synchronous blocking of unexpected shells, file writes, or network egress inside pods.
* **Platform / SRE team:** Wants low-overhead `eBPF` process/socket telemetry exported cleanly to Prometheus and SIEM pipelines.
* **Developer:** Wants offline `TracingPolicy` review inside Sharbh without running privileged `eBPF` probes on macOS/Windows laptops.
* **Switching costs:** Medium for teams maintaining custom `kprobe` `TracingPolicy` libraries; zero for Sharbh core because Tetragon stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Tetragon (`v1.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Process masquerades userspace logs | Kernel-space lineage capture |
| **Tampering** | Malicious PR weakens `TracingPolicy` | Diff + human gate before apply |
| **Repudiation** | Dropped events under flood | Keep primary audit in `srx-audit.db` |
| **Information Disclosure** | Secrets inside `process_exec` `argv` | Filter & redact sensitive args |
| **Denial of Service** | Bad `Sigkill` kills core service | Audit-only staging before enforce |
| **Elevation of Privilege** | Privileged `eBPF` agent exposure | Keep Tetragon external to ADE |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Broad `Sigkill` `TracingPolicy` applied | Workload outage | Critical | Dry-run / staging | Stage in alert-only mode first |
| `process_exec` exports secret `argv` | Credential leak to SIEM | Critical | Redaction policy | Strip sensitive flags/env vars |
| Missing Linux kernel `BTF` support | Agent startup failure | High | Pre-flight check | Verify kernel matrix before deploy |
| High syscall event rate floods sink | Telemetry loss | Medium | Drop counter | Scope selectors tightly in policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineering teams, Kubernetes SREs, and enterprises needing low-overhead `eBPF` runtime security. |
| **Positioning & Messaging** | Markets `eBPF`-based security observability and runtime enforcement (`tetragon.io`, `v1.8.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `cilium/tetragon` (`5,333` stars), Helm charts, container images, and `tetra` CLI releases. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial enterprise support revenue and ARR (Isovalent/Cisco) are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Cilium ecosystem attach: teams running Cilium CNI adopt Tetragon to add kernel runtime enforcement on the same `eBPF` foundation. |
| **Ecosystem, Partnerships & Moats** | Rapid `v1.8.0` contributor growth (`566` PRs), `Cilium` brand equity, and unique in-kernel `Sigkill` enforcement. |
| **Retention, Expansion & Risks** | Growing policy stickiness; kernel/BTF complexity and Falco competition challenge standalone adoption outside Cilium estates. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `tetragon` strictly as optional Linux `Apache-2.0` `Interop` for `TracingPolicy` validation and external event review.
* **Zero-lock-in land-and-expand path:** Enforce everyday workstation isolation in cross-platform pure-Rust `srx-sandbox` and `srx-policy` (`Cedar`).
* **Boundary messaging:** Stage `TracingPolicy` rules in audit mode before `Sigkill`, redact `argv` secrets, and keep `CAP_BPF` off developer machines (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Tetragon Effective Today

* Accelerates `eBPF` runtime security rapidly (`5,333` stars, `Apache-2.0`, `566` PRs in `v1.8.0`) with tamper-resistant kernel telemetry and synchronous `TracingPolicy` enforcement.

### How Sharbh Outperforms or Uses It

* **Cross-platform local guard:** Protects developer tasks via `srx-sandbox` and `srx-policy` (`Cedar`) across macOS, Linux, and Windows without `CAP_BPF`.
* **Safe policy staging:** Reviews `TracingPolicy` YAML diffs offline and flags aggressive `Sigkill` actions before apply.
* **Secret-safe log ingest:** Redacts sensitive `argv` payloads when displaying `tetra getevents` excerpts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring privileged Linux `eBPF` agents inside a cross-platform ADE binary.
* Capturing raw unredacted process `argv` containing secrets into log sinks.
* Applying unreviewed synchronous `Sigkill` enforcement policies directly to production.

---

## Primary Sources

* [cilium/tetragon Repository (Apache-2.0)](https://github.com/cilium/tetragon)
* [Tetragon Official Website](https://tetragon.io)
* [Tetragon `v1.8.0` Release Notes](https://github.com/cilium/tetragon/releases/tag/v1.8.0)

---

## Cross-References

* [Cluster Dossier: k3s-kind-cilium-tetragon-prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [Cilium Dossier](../cilium/README.md)
* [kind Dossier](../kind/README.md)
* [K3s Dossier](../k3s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
