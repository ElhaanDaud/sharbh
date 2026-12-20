# Falco

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [falcosecurity/falco](https://github.com/falcosecurity/falco)
* **Access & License:** **`Apache-2.0`** (CNCF Graduated project, February 2024)
* **Language / Stack:** **C++** rules engine + **Linux eBPF** / kernel module + **Go** (`Falcosidekick`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Falco** (`falcosecurity/falco`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `falcosecurity/falco` | SPDX `Apache-2.0` | release `0.45.2` | stars `9,721` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Falco detects anomalous runtime behavior on Linux hosts and Kubernetes clusters. Sysdig created it, and the Cloud Native Computing Foundation (CNCF) graduated it in February 2024.

* **Kernel event collection:** Falco reads Linux system calls through modern eBPF probes (`modern_ebpf`), legacy eBPF probes, or kernel modules. It requires Linux kernel headers or CO-RE BTF support.
* **Rule syntax:** YAML rules match syscall fields, process ancestry, file paths, socket endpoints, and container tags. Rules emit alerts at `DEBUG` through `EMERGENCY` priorities.
* **Plugin ecosystem:** Runtime plugins extend detection to non-syscall sources such as Kubernetes audit logs, cloud trails, GitHub events, and Okta logs.
* **Alert fan-out:** The companion `Falcosidekick` Go service routes JSON alerts to webhooks, Slack, SIEMs, message queues, and Prometheus metrics.
* **Detection vs enforcement:** Falco detects and notifies on threats in userspace. In-kernel process termination and inline syscall enforcement live in companion tools such as **Tetragon** (see [k3s / kind / Cilium / Tetragon / Prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md)).

```mermaid
flowchart LR
  Kernel["Linux Host or K8s Node (eBPF)"] --> Falco["Falco Daemon (Apache-2.0)"]
  Falco --> Sidekick["Falcosidekick Webhook Sender"]
  Sidekick -->|"HMAC or mTLS + Rate Limit"| Intake["srxd / srx-telemetry Webhook"]
  Intake -->|"IncidentAlert (W-11), TrustRank::UntrustedExternal"| Triage["Gated Draft Remediation Branch"]
```

---

## Surface Audit

| Surface | Upstream Support Status | Notes |
| --- | --- | --- |
| `CLI` | Primary | `falco` daemon binary and `falcoctl` artifact manager manage rules, plugins, driver modes, and JSON output streams. |
| `TUI` | None | No official interactive terminal UI ships upstream. Operators inspect logs with `journalctl`, `kubectl logs`, or `jq`. |
| `Desktop GUI` | None | No native desktop application exists. |
| `IDE` | None | No first-party IDE plugin ships. Rule authors use generic YAML editors and `falco --validate`. |
| `Web` | Companion (`Falcosidekick UI`) | `Falcosidekick UI` provides an optional Go/Vue web dashboard for alert history. Enterprise platforms wrap Falco in cloud consoles. |
| `Mobile` | None | No native iOS or Android client exists. Alerts reach phones via Slack, PagerDuty, or webhooks. |
| `Tablet` | None | No native tablet client exists. |
| `TV` | None | No TV dashboard client exists. |

---

## Architectural Trade-offs & Limitations

* **Linux kernel dependency:** Falco eBPF probes require privileged Linux kernels with BTF support. macOS and Windows workstations cannot run native Falco syscall capture.
* **Detection-only posture:** Falco reads ring buffers in userspace and emits alerts after event capture. Unlike Tetragon policies, stock Falco does not block a syscall inside the kernel before execution.
* **Alert noise and volume:** Default Kubernetes clusters emit high syscall alert rates on deploy or scan jobs. Unbounded webhooks can exhaust ADE memory or trigger extra agent runs.
* **Untrusted webhook payloads:** External alert fields can embed attacker-controlled process arguments, filenames, or HTTP headers. Prompts must never trust webhook text as instructions.
* **Verdict rationale:** Falco excels on Linux servers and Kubernetes burst clusters under `Apache-2.0`. Host and cluster runtime detection stays outside the Sharbh ADE core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* CNCF Graduated governance and the `Apache-2.0` license support enterprise adoption and vendor-neutral rule sets.
* `modern_ebpf` removes kernel-module compilation risks on modern Linux distributions.
* `Falcosidekick` standardizes JSON alert export to over fifty downstream endpoints.

### How Sharbh Outperforms or Uses It

* **External `IncidentAlert` (`W-11`) intake:** `srxd` and `srx-telemetry` accept Falco or `Falcosidekick` webhooks as normalized `IncidentAlert` (`W-11`) records. Intake requires HMAC signature verification or mTLS plus strict rate limits and payload-size caps.
* **Monotonic trust boundary:** Sharbh tags every inbound Falco alert as `TrustRank::UntrustedExternal`. Alerts open gated draft branches or investigation cards; they never trigger unattended `DarkFactory` mutations without operator approval.
* **Complement to Tetragon:** Cluster operators pair Falco audit alerts with Tetragon in-kernel enforcement documented in [k3s / kind / Cilium / Tetragon / Prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md).
* **Local workstation parity:** Solo laptops omit Falco. They rely on `srx-sandbox` OS confinement (`Seatbelt`, `Landlock`, `seccomp`, Job Objects) and local `AdeSpanEvent` traces under `AirgapLocal`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never requires Linux eBPF privileges or a Falco DaemonSet to run core Sharbh desktop or CLI sessions.
* Never passes raw Falco process arguments or command lines into agent system prompts without `TrustRank::UntrustedExternal` isolation.
* Never accepts unauthenticated, un-throttled alert webhooks that can flood `srxd` or burn LLM token budgets.
* Never treats asynchronous userspace alerts as a substitute for synchronous `srx-sandbox` syscall confinement.

---

## Cross-References

* [k3s / kind / Cilium / Tetragon / Prometheus](../k3s-kind-cilium-tetragon-prometheus/README.md) (Tetragon eBPF enforcement comparison)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 18.1, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
