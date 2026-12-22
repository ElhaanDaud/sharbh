# Falco

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [falcosecurity/falco](https://github.com/falcosecurity/falco)
* **Access & License:** **`Apache-2.0`** (CNCF Graduated project, February 2024)
* **Language / Stack:** **C++** rules engine + **Linux eBPF** (`modern_ebpf` CO-RE) / kernel module + **Go** (`Falcosidekick`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Falco** (`falcosecurity/falco`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `falcosecurity/falco` | SPDX `Apache-2.0` | release `0.45.2` | stars `9,732` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `falco` daemon binary and `falcoctl` artifact manager configure rules, plugins, drivers, and JSON streams. |
| **TUI** | None | No official interactive terminal UI; operators inspect alerts with `journalctl`, `kubectl logs`, or `jq`. |
| **Desktop GUI** | None | No standalone desktop application ships upstream. |
| **IDE** | None | No first-party IDE plugin; rule authors validate YAML via `falco --validate`. |
| **Web** | Partial | Companion Go/Vue `Falcosidekick UI` provides an alert history dashboard; cloud platforms wrap Falco separately. |
| **Mobile** | None | No native iOS or Android app; alerts arrive via Slack, PagerDuty, or webhooks. |
| **Tablet** | None | No native tablet client ships upstream. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default `modern_ebpf` CO-RE probe:** Runs BPF ring-buffer tracing programs compiled once against kernel BTF, replacing external kernel-header builds and legacy probes.
* **`falcoctl` artifact manager:** Installs, verifies, and updates rule bundles and runtime plugins outside core binary releases.
* **`falco --validate`:** Performs static YAML rule syntax checks in CI pipelines without privileged kernel capture.
* **Companion `Falcosidekick` fan-out:** Routes JSON alert events across `50+` sinks (webhooks, Slack, Prometheus, SIEMs, message queues).

---

## Core Concepts & Technical Mechanisms

Falco detects anomalous runtime activity on Linux hosts and Kubernetes clusters. Created by Sysdig and CNCF Graduated in February 2024, it monitors kernel syscalls and external audit streams in userspace.

* **CO-RE `modern_ebpf` driver:** Uses BPF ring buffers and BTF tracing programs embedded in modern releases so operators avoid compiling kernel modules (`kmod`).
* **Legacy driver retirement:** Phased out legacy eBPF probes in favor of `modern_ebpf` (primary default) and `kmod` for older kernels.
* **Declarative YAML rules:** Matches syscall metadata, process ancestry, file paths, network endpoints, and container labels with `DEBUG` to `EMERGENCY` severities.
* **Plugin architecture:** Extends detection beyond syscalls to Kubernetes audit logs, cloud trails, GitHub events, and Okta logs.
* **`Falcosidekick` fan-out:** Decouples alert routing into a companion Go service exporting JSON payloads to webhooks, Slack, SIEMs, and Prometheus.
* **Detection-only posture:** Reads ring buffers asynchronously in userspace; **does not** kill processes or block syscalls inline inside the kernel.
* **Enforcement complement (`Tetragon`):** Inline syscall blocking and in-kernel process termination belong to companion tools such as Cilium `Tetragon`.
* **Trust boundary separation:** Raw process arguments, filenames, and headers captured from workloads cross an untrusted boundary into userspace rules and downstream alerts.
* **Linux-only capture:** Requires privileged Linux kernels with BTF support; macOS and Windows workstations have no native syscall capture.
* **Webhook ingestion boundary (`W-11`):** Sharbh accepts Falco/`Falcosidekick` alerts strictly as rate-limited, HMAC/mTLS-verified `IncidentAlert` records tagged `TrustRank::UntrustedExternal`.

```mermaid
flowchart LR
    Kernel["Linux Host / K8s Node (modern_ebpf)"] --> Falco["Falco Daemon (Apache-2.0, Detection Only)"]
    Falco --> Sidekick["Falcosidekick Webhook Fan-Out"]
    Sidekick -->|"HMAC / mTLS + Rate Limit"| Intake["srxd / srx-telemetry Webhook"]
    Intake -->|"IncidentAlert (W-11), UntrustedExternal"| Triage["Gated Draft Investigation Branch"]
```

---

## Release Notes and Feature Evolution

* **`0.45.2` (verified `2026-12-20`, `9,721` stars):** Continues active `Apache-2.0` hardening across `modern_ebpf`, `falcoctl`, and rule/plugin ecosystem support.
* **CNCF Graduated milestone (February 2024):** Established vendor-neutral governance and long-term enterprise stability.
* **`modern_ebpf` default transition:** Standardized CO-RE BTF tracing probes and phased out legacy eBPF probe maintenance.
* **Async syscall gap tracking:** Extended coverage discussion around asynchronous paths (such as `io_uring`) via specialized plugins and companion tooling.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `engine.kind: modern_ebpf` | `falco.yaml` | Selects CO-RE BTF eBPF ring-buffer probe | Cluster-side only; never required locally |
| `json_output: true` | `falco.yaml` | Emits structured JSON alert lines | Parsed by `srx-telemetry` webhook intake |
| `rules_files` | `falco.yaml` | Loads default and custom YAML rule packs | Validated via `falco --validate` in cluster CI |
| `Falcosidekick` webhook | Companion Go | Posts JSON alerts with optional auth headers | Requires HMAC or mTLS + size/rate caps |
| `priority` filter | Rule YAML | `DEBUG` through `EMERGENCY` alert levels | Maps into `IncidentAlert` (`W-11`) triage |
| `falcoctl` artifact index | CLI | Pulls rule and plugin OCI bundles | Disabled inside `AirgapLocal` clusters |

---

## Developer Workflow Analysis

1. **Cluster deployment:** Platform team runs Falco DaemonSet (`modern_ebpf`) plus `Falcosidekick` on Linux Kubernetes burst clusters.
2. **Event detection:** Falco parses kernel syscall streams against YAML rules and emits JSON alerts when unexpected shells, file writes, or egress occur.
3. **Authenticated delivery:** `Falcosidekick` signs and posts alerts via HMAC/mTLS to `srxd` / `srx-telemetry` webhook intake.
4. **Gated remediation:** Sharbh tags the `IncidentAlert` (`W-11`) as `TrustRank::UntrustedExternal` and opens a draft investigation branch requiring operator sign-off before mutation.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `9,721` GitHub stars on `falcosecurity/falco`, release `0.45.2`, pushed `2026-12-14`, SPDX `Apache-2.0`.
* **Fan-out breadth:** Companion `Falcosidekick` routes alerts to `50+` downstream destinations.
* **Ring-buffer CPU/RAM & drop rates:** Exact syscall throughput overhead and alert noise volume under ADE build clusters remain `Unmeasured` inside Sharbh benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Threat-model boundary:** Falco is a userspace runtime *detector*, not an inline kernel *enforcer*; bypasses or `io_uring` gaps represent detection coverage limits rather than guaranteed prevention.
* **CVEs and advisories:** No major NVD CVE entries disclosed directly for CNCF `falcosecurity/falco` as of `2026-12-20` (avoid search collisions with unrelated CrowdStrike Falcon or PHP Falco advisories); track `falcosecurity/libs` parsing advisories.
* **Alert flood risk (pain point):** Default Kubernetes rules generate heavy noise during CI builds and container scans, flooding downstream webhooks and agent budgets.
* **Prompt-injection via process args (pain point):** Attacker-controlled command lines, filenames, or HTTP headers travel inside alert payloads and must stay quarantined as untrusted data.
* **No workstation parity (pain point):** Requires privileged Linux BTF kernels; macOS and Windows developer laptops cannot run native capture.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | CNCF Graduated `Apache-2.0` governance; `modern_ebpf` CO-RE removes kernel-header builds; `50+` `Falcosidekick` integrations; mature plugin model for audit/cloud logs. |
| **Weaknesses** | Detection-only (no inline syscall block); Linux-only privileged BTF requirement; noisy default K8s rules; `io_uring` evasion requires extra plugins; C++/Go runtime outside ADE core. |
| **Opportunities** | Clean `IncidentAlert` (`W-11`) webhook intake lets enterprise K8s burst clusters feed gated triage directly into Sharbh without adding kernel privileges locally. |
| **Threats** | In-kernel enforcement tools (Cilium `Tetragon`) reducing demand for alert-only daemons; alert fatigue causing teams to mute critical signals. |

### Strategic Takeaways

* **SO:** Integrate Falco strictly as an optional external cluster `Interop` source feeding HMAC/mTLS-verified `IncidentAlert` (`W-11`) records.
* **WO:** Pair cluster Falco alerts with `Tetragon` for inline enforcement and `srx-sandbox` for synchronous workstation confinement.
* **ST:** Quarantine every inbound alert field as `TrustRank::UntrustedExternal` so hostile command lines never steer agent prompts.
* **WT:** Require strict payload-size caps and rate limits on webhook intake to prevent alert floods from exhausting `srxd` RAM or LLM budgets.

---

## Competitive Positioning and TCO

| Dimension | `Falco` (`0.45.2`) | Cilium `Tetragon` | `srx-sandbox` (Local) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` core + optional cluster `Interop` |
| **Idle Footprint** | Privileged Linux DaemonSet | Privileged Linux DaemonSet | `0 MB` extra daemon | `<50 MB` `srxd`, zero eBPF locally |
| **Offline / Air-Gap** | Local rules; disable `falcoctl` | Local CRDs | Fully offline | `AirgapLocal` default |
| **Extensibility** | YAML rules + C/Go plugins | TracingPolicy CRDs | `Cedar` -> `Landlock`/Seatbelt | Unified `IncidentAlert` (`W-11`) |
| **Enforcement Model** | Async userspace detection | Inline in-kernel block | Synchronous pre-exec confine | Local confine + cluster alert triage |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **K8s SRE / Platform Lead** | Detect anomalous container behavior across burst clusters. | Raw webhook floods overwhelm chat and ticket queues. | Low; keep existing Falco + `Falcosidekick` YAML. | Authenticated `W-11` intake opening gated draft triage branches. |
| **Security Analyst** | Triage runtime incidents with minimal false positives. | Alert fatigue and untrusted payload formatting risks. | Low; standard JSON webhook schema. | `TrustRank::UntrustedExternal` isolation + linked `AdeSpanEvent` traces. |
| **Solo Developer** | Isolate local agent tools without privileged daemons. | Cannot run Linux eBPF probes on macOS/Windows laptops. | Zero; omit Falco locally. | Daemonless `srx-sandbox` (`Landlock`/Seatbelt) with zero root setup. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Attacker posts forged Falco JSON alert to `srxd` webhook. | Require HMAC signature or mTLS on intake. | Default `Falcosidekick` HTTP webhooks lack signing unless enabled. |
| **Tampering** | Compromised container alters `falcoctl` rules or config. | Host-level read-only DaemonSet mounts. | Shared-node root escapes remain outside userspace Falco. |
| **Repudiation** | Alert dropped silently during ring-buffer overflow. | Internal drop metrics and Prometheus export. | Needs explicit `CoverageGap` notice on dropped bursts. |
| **Information Disclosure** | Alert payload carries secrets from process `cmdline`. | Redact fields inside `srx-telemetry` intake. | Upstream Falco emits raw syscall args by default. |
| **Denial of Service** | Noisy build job triggers alert storm flooding `srxd`. | Rate limits and payload-size caps at webhook edge. | Unbounded auto-remediation would burn LLM budgets. |
| **Elevation of Privilege** | Prompt injection hidden inside alert `proc.cmdline`. | Tag every alert `TrustRank::UntrustedExternal`. | Never run unattended `DarkFactory` edits from alerts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unauthenticated webhook flood** | High | Medium | `srxd` memory spike or budget burn | Rate-limit / `429` telemetry | Reject unsigned traffic; enforce strict caps. |
| **Prompt injection in `proc.cmdline`** | Critical | Medium | Unwanted remediation action | `TrustRank` taint enforcement | Keep remediation gated on human approval. |
| **Missing kernel BTF on old node** | Medium | Medium | `modern_ebpf` fails to start | DaemonSet startup error | Use `kmod` fallback on Linux or `Tetragon`. |
| **Ring-buffer drop under syscall burst** | Medium | High | Missed runtime detection event | Falco drop counter metric | Tune buffer size; record `CoverageGap`. |
| **Async `io_uring` evasion** | High | Low | Undetected cluster file/net I/O | Security audit / plugin check | Add `io_uring` plugin or `Tetragon` enforcement. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers, SREs, and container security teams on Linux production or CI burst clusters who need runtime syscall and audit visibility. |
| **Positioning & Messaging** | Markets Falco (`falcosecurity/falco`, `falco.org`) as the CNCF Graduated (`February 2024`) `Apache-2.0` standard for Linux eBPF (`modern_ebpf` CO-RE) and cloud-audit threat detection. |
| **Distribution & Acquisition Channels** | CNCF ecosystem distribution, Helm charts, `falcoctl` OCI artifact bundles, Linux packages, and GitHub traction (`9,732` stars at `0.45.2`, pushed `2026-12-21`). |
| **Pricing, Packaging & Monetization** | Core C++ daemon, `falcoctl`, and Go `Falcosidekick` ship free under `Apache-2.0` (`$0`). Commercial enterprise support sells via vendors like Sysdig (`Undisclosed` terms). |
| **Sales Motion & Adoption Loop** | Open-source infrastructure adoption: deploy `modern_ebpf` DaemonSets, validate YAML via `falco --validate`, route `Falcosidekick` to `50+` sinks, and expand to enterprise SIEM/CNAPP suites. |
| **Ecosystem, Partnerships & Moats** | CNCF Graduated governance, `modern_ebpf` CO-RE portability, `50+` `Falcosidekick` connectors, and plugins for Kubernetes, Okta, and GitHub audit logs form a durable standard. |
| **Retention, Expansion & Risks** | Detection-only design (no inline block like `Tetragon`), noisy K8s rules, `io_uring` gaps, and Linux BTF limits block macOS/Windows laptop adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect Falco and `Falcosidekick` as an optional Linux cluster `Interop` source. Feed `HMAC`/`mTLS` `IncidentAlert` (`W-11`) records into `srxd` and `srx-telemetry`.
* **Zero-lock-in expansion path:** Keep `falco.yaml` DaemonSets and pair them with `Tetragon` in burst clusters. Run `srx-sandbox` (`Landlock`, `seccompiler`, Seatbelt) and `AdeSpanEvent` locally under `AirgapLocal`.
* **Boundary messaging:** Never mandate Linux eBPF daemons on workstations. Enforce payload caps and `TrustRank::UntrustedExternal` on `proc.cmdline` alerts behind human review.

---

## How Sharbh Surpasses or Uses This

### What Makes Falco Effective Today

* CNCF Graduated `Apache-2.0` governance, `modern_ebpf` CO-RE deployment without kernel-header churn, and `50+` `Falcosidekick` alert integrations.

### How Sharbh Outperforms or Uses It

* **External `IncidentAlert` (`W-11`) intake:** `srxd` and `srx-telemetry` ingest Falco/`Falcosidekick` webhooks strictly behind HMAC or mTLS verification, payload-size caps, and rate limits.
* **Monotonic trust boundary:** Marks every inbound alert `TrustRank::UntrustedExternal`; alerts open gated draft investigation branches and never trigger unattended `DarkFactory` mutations.
* **Local workstation parity:** Solo laptops skip Falco completely, relying on synchronous `srx-sandbox` confinement (`Landlock` + `seccompiler` / Seatbelt) and local `AdeSpanEvent` traces under `AirgapLocal`.
* **Complements `Tetragon`:** Cluster operators pair Falco audit alerts with `Tetragon` inline kernel enforcement.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never requires Linux eBPF privileges or a Falco DaemonSet for local Sharbh desktop/CLI sessions.
* Never injects raw Falco process arguments into agent prompts without `TrustRank::UntrustedExternal` isolation.
* Never treats async userspace alerts as a substitute for synchronous `srx-sandbox` syscall confinement.

---

## Primary Sources

* [falcosecurity/falco GitHub repository](https://github.com/falcosecurity/falco)
* [Falco Official Documentation](https://falco.org/docs/)
* [Falco Threat Model Documentation](https://github.com/falcosecurity/falco/blob/master/THREAT_MODEL.md)
* [Falco Releases (`0.45.2`)](https://github.com/falcosecurity/falco/releases)

---

## Cross-References

* [k3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [Linux Landlock + seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
