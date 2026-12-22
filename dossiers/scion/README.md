# Scion

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [GoogleCloudPlatform/scion](https://github.com/GoogleCloudPlatform/scion)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Go** multi-agent orchestration testbed (`Hub` control plane, `Runtime Brokers`, `sciontool` PID-1 OTLP forwarder, OCI containers: Docker / Podman / Apple Container)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Scion** (`GoogleCloudPlatform/scion`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GoogleCloudPlatform/scion` | SPDX `Apache-2.0` | release `v0.4.0` | stars `2,241` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `scion` CLI launches and coordinates parallel containerized agent runs across Git worktrees. |
| **TUI** | Partial | Terminal viewers and workstation logs; no full IDE/multiplexer TUI. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No IDE extension ships upstream. |
| **Web** | Partial | Local workstation dashboard loop plus cloud observability views (Cloud Trace / Monitoring / OTLP). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Telemetry precedence hierarchy:** Resolves `~/.scion/settings.yaml` (global) -> `.scion/settings.yaml` (project) -> `SCION_TELEMETRY_*` / `SCION_OTEL_*` env vars (highest priority).
* **`sciontool` PID-1 forwarder:** Runs inside each agent container receiving local OTLP gRPC (`4317`) and HTTP (`4318`) streams with privacy redaction and string hashing.
* **Template `telemetry:` guard:** Treats telemetry as container infrastructure, ignoring template-inline `telemetry:` overrides outside simple on/off toggles.
* **Multi-mode deployment:** Switches across **Workstation** (local laptop), **Single-Node**, and **HA** (Cloud Run / GKE) modes.

---

## Core Concepts & Technical Mechanisms

Scion (`GoogleCloudPlatform/scion`) is an `Apache-2.0` Go "hypervisor for agents" that orchestrates parallel agents in isolated OCI containers with normalized OpenTelemetry (`OTLP`) pipelines.

* **Hub + Runtime Broker split:** Separates the central control plane (**Hub**) from execution layers (**Runtime Brokers**) managing Docker, Podman, or Apple Container runtimes.
* **`sciontool` PID-1 init sidecar:** Supervises each container from inside, capturing native harness OTLP traces/metrics plus structured hook events (shell calls, tool calls, file edits).
* **Local OTLP receiver (`4317`/`4318`):** Accepts standard gRPC (`4317`) and HTTP (`4318`) telemetry so agents never manage external cloud exporter credentials directly.
* **Built-in privacy filtering:** Redacts tokens and hashes sensitive strings inside `sciontool` before forwarding spans out of the container.
* **Strict settings hierarchy:** Orders global `~/.scion/settings.yaml`, project `.scion/settings.yaml`, and `SCION_TELEMETRY_*` / `SCION_OTEL_*` env overrides cleanly.
* **Parallel Git worktree runs:** Spins up least-privilege container environments mapped across concurrent Git worktrees.
* **Multi-mode scale-out:** Runs locally in Workstation mode or scales to Single-Node / HA deployments on Cloud Run and GKE pushing to Google Cloud Trace/Monitoring or any OTLP collector.
* **Dynamic coordination topologies:** Adjusts agent fan-out and collaboration graphs dynamically across experiments.
* **Container daemon requirement:** Depends on Docker, Podman, or Apple Container rather than daemonless `Landlock` + `seccompiler` / Seatbelt sandboxes.
* **No ADE or `Cedar` taint layer:** Serves as an orchestration/eval testbed—omitting code editing, GPU terminals, `Cedar` taint gates, and cryptographic audit receipts.

```mermaid
flowchart LR
    CLI["scion CLI / Hub Control Plane"] --> Broker["Runtime Broker (Docker / Podman / Apple Container)"]
    Broker --> Box["Agent Container (Worktree Mount)"]
    Box --> Tool["sciontool PID-1 (OTLP 4317/4318 + Token Redaction)"]
    Tool --> OTLP["Local Dashboard / Cloud OTLP Collector"]
    Sharbh["Sharbh srx-remote + srx-telemetry (OTLP)"] -.optional fleet benchmark.-> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.4.0` (verified `2026-12-20`, `2,237` stars):** Matured `sciontool` PID-1 OTLP forwarding, privacy redaction/hashing, and multi-mode Workstation/Single-Node/HA deployment.
* **OCI runtime breadth:** Added Runtime Broker flexibility across Docker, Podman, and Apple Container.
* **Settings governance:** Locked template `telemetry:` blocks out of altering infrastructure-level exporter configuration.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `~/.scion/settings.yaml` | Global config | Organization-wide defaults | `UserGlobal` policy floor (never weakened) |
| `.scion/settings.yaml` | Project config | Repo-level overrides | Treated as `RepoUnverified` in Sharbh |
| `SCION_TELEMETRY_*` / `SCION_OTEL_*` | Env vars | Highest-priority telemetry overrides | Mapped to `srx-telemetry` OTLP config |
| `sciontool` `4317` / `4318` | Container PID 1 | Local gRPC/HTTP OTLP receiver | Matches `srxd` native OTLP collector |
| Runtime Broker backend | Host config | Docker, Podman, or Apple Container | Optional `srx-remote`; local uses `srx-sandbox` |
| Template `telemetry:` | Agent template | Ignored outside binary on/off | Mirrors infra-above-prompt rule |

---

## Developer Workflow Analysis

1. **Provisioning:** Operator triggers parallel agent runs via `scion` CLI; Runtime Broker boots OCI containers with isolated Git worktrees.
2. **In-container supervision:** `sciontool` runs as PID 1, receiving OTLP spans on `4317`/`4318` and normalizing harness hooks.
3. **Privacy-safe export:** `sciontool` redacts tokens and hashes sensitive strings before forwarding to Workstation viewer or Cloud Trace/OTLP.
4. **Sharbh `Interop`:** `srx-remote` targets Scion optionally for cloud container-fleet benchmarks while local runs stay daemonless inside `srxd`, `srx-sandbox`, and `srx-telemetry`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,237` GitHub stars on `GoogleCloudPlatform/scion`, release `v0.4.0`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Runtime modes:** `3` deployment tiers (Workstation, Single-Node, HA on Cloud Run/GKE) with standard OTLP ports `4317` / `4318`.
* **Container overhead & redaction cost:** Exact per-container RSS, startup latency, and `sciontool` throughput overhead remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Strong telemetry isolation:** Keeping cloud exporter credentials in `sciontool` (outside agent prompts) plus automatic token redaction prevents casual secret leakage in traces.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `GoogleCloudPlatform/scion` `v0.4.0` as of `2026-12-20`; track OCI runtime and Go dependency advisories.
* **Container daemon tax (pain point):** Mandatory Docker/Podman/Apple Container overhead slows routine solo coding compared with daemonless `Landlock`/Seatbelt.
* **Project override hazard (pain point):** Project-level `.scion/settings.yaml` overrides must never weaken global security or disable redaction silently.
* **Testbed-only scope (pain point):** Omits editor, GPU terminal, diff review, `Cedar` taint tracking, and cryptographic `srx-audit.db` proof chains.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Google Cloud `Apache-2.0` backing (`2,237` stars); crisp Hub/Broker split; `sciontool` PID-1 OTLP forwarder (`4317`/`4318`) with token redaction; multi-mode Workstation-to-GKE scaling. |
| **Weaknesses** | Mandatory OCI container daemon locally; Go control plane separate from Rust ADE kernel; no editor/TUI/diff UI; lacks `Cedar` taint gates and cryptographic audit proofs. |
| **Opportunities** | Adopting Scion's PID-1/host-side OTLP forwarding and redaction pattern inside `srx-telemetry` while keeping Scion as an optional `srx-remote` benchmark target. |
| **Threats** | Rapid consolidation of orchestration inside full ADEs and K8s job runners (`srx-cluster`) narrowing demand for standalone Go testbeds. |

### Strategic Takeaways

* **SO:** Target Scion optionally via `srx-remote` for cloud container-fleet benchmarks while keeping `srxd`, `srx-sandbox`, and `srx-cluster` primary.
* **WO:** Reuse the `sciontool` architectural lesson—host-side OTLP collection with token redaction—natively inside `srx-telemetry` (`ADR-0007`).
* **ST:** Enforce `UserGlobal` fail-closed precedence so repo `.scion/settings.yaml` files can never weaken redaction or egress rules.
* **WT:** Never require local container daemons for everyday single-developer worktree tasks.

---

## Competitive Positioning and TCO

| Dimension | `Scion` (`v0.4.0`) | `Cloudflare OS` | `srx-cluster` + `srx-sandbox` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) + GCP compute | `Apache-2.0` + CF billing | `MIT` (`$0`) | `MIT` core + optional `Interop` |
| **Idle Footprint** | Go Hub + OCI container daemon | Serverless edge | `<50 MB` `srxd`, zero Docker needed | Daemonless local default |
| **Offline / Air-Gap** | Workstation mode + local OTLP | Blocked (edge cloud) | Fully offline | `AirgapLocal` default |
| **Extensibility** | Hub/Broker + `OTLP` + templates | Dynamic Workers + Gatekeepers | `Cedar` + `WASI 0.3` + `OTLP` | Open `OTLP` + proof chains |
| **Governance / Audit** | Token redaction + infra override rule | Gatekeeper logs | `srx-audit.db` hash chain | Non-bypassable `UserGlobal` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Eval Engineer** | Compare parallel agents in clean containers with uniform traces. | Each agent emits incompatible logs and leaks tokens. | Low; standard `OTLP` `4317`/`4318`. | Optional `srx-remote` Scion benchmark + native `OTLP`. |
| **Platform Architect** | Keep exporter credentials out of untrusted agent containers. | Agents holding cloud keys leak credentials in traces. | Low; PID-1 sidecar pattern maps directly. | Built-in `srx-telemetry` host collection + redaction. |
| **Solo Developer** | Run fast isolated worktrees without Docker overhead. | Container daemons burn RAM on laptops. | Zero; omit Scion locally. | Daemonless Tier 2 `srx-sandbox` (`Landlock`/Seatbelt). |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue process posts fake spans to local `4317`/`4318`. | Container-scoped `sciontool` PID-1 loopback receiver. | Bind strictly per-sandbox socket/namespace. |
| **Tampering** | Malicious repo `.scion/settings.yaml` disables telemetry. | Env vars override project settings; templates restricted. | Repo configs must never beat `UserGlobal` floors. |
| **Repudiation** | Telemetry dropped or scrubbed hiding destructive tool call. | Normalized span export across harnesses. | Pair `OTLP` with append-only `srx-audit.db`. |
| **Information Disclosure** | Agent leaks API keys or secrets inside span attributes. | `sciontool` token redaction and string hashing. | Regex scrubbing misses novel formats; keep keys out of env. |
| **Denial of Service** | Agent spams high-cardinality spans exhausting collector RAM. | Batched forwarding inside `sciontool`. | Add hard rate/cardinality caps in `srx-telemetry`. |
| **Elevation of Privilege** | Container escape on shared OCI host kernel. | Least-privilege container configs per Broker. | Needs Tier 1 microVM escalation for untrusted code. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Repo config weakens telemetry/redaction** | High | Medium | Blind spots or secret leaks | Config precedence audit | Enforce non-weakening `UserGlobal` floor. |
| **Novel secret escapes redaction regex** | High | Medium | Token exposed in cloud traces | Pre-export entropy/matcher | Never put raw API keys in container env. |
| **OCI daemon unavailable locally** | Low | High | Local fleet cannot start | `srx doctor` probe | Use daemonless `srx-sandbox` locally. |
| **Span burst floods Cloud Trace bill** | Medium | Medium | Elevated observability spend | Cardinality/rate metrics | Enforce sampling and budget caps in `srx-telemetry`. |
| **Orphaned container holds worktree lock** | Low | Medium | Blocked next run | Broker healthcheck | Reap stale containers via lease timeout. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent evaluation engineers and cloud platform architects who benchmark parallel containerized coding agents with unified OpenTelemetry (`OTLP`) traces. |
| **Positioning & Messaging** | Google Cloud `Apache-2.0` Go "hypervisor for agents" that splits a `Hub` control plane, OCI `Runtime Brokers`, and `sciontool` PID-1 `OTLP` (`4317`/`4318`) token redaction. |
| **Distribution & Acquisition Channels** | `GoogleCloudPlatform/scion` GitHub (`2,241` stars, `v0.4.0`), `googlecloudplatform.github.io/scion/`, and Cloud Run / GKE observability templates. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source Go testbed; cloud scale-out monetizes indirectly via GCP Cloud Run, GKE, and Cloud Trace/Monitoring compute (`Undisclosed` fleet spend). |
| **Sales Motion & Adoption Loop** | Teams trial `Workstation` OCI containers locally via `scion` CLI and expand to `Single-Node` or `HA` Cloud Run/GKE fleets over standard `OTLP` pipelines. |
| **Ecosystem, Partnerships & Moats** | Google Cloud credibility, multi-runtime `Broker` support (Docker, Podman, Apple Container), and PID-1 `sciontool` credential isolation anchor eval workflows. |
| **Retention, Expansion & Risks** | Mandatory OCI daemon tax slows solo local work, repo `.scion/settings.yaml` needs strict hierarchy guards, and missing editor/TUI/`Cedar`/proof chains limit ADE adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position Scion as an optional `srx-remote` `Interop` target for cloud OCI container-fleet benchmarks over standard `OTLP` (`4317`/`4318`).
* **Zero-lock-in path to native workflows:** Run everyday local worktrees daemonless inside `<50 MB` `srxd`, `srx-sandbox` (`Landlock`/Seatbelt), `srx-cluster`, and `srx-telemetry` with zero Docker daemon required locally.
* **Boundary messaging:** Adopt Scion's host-side OTLP redaction pattern natively in `srx-telemetry` while Scion stays external. Enforce `UserGlobal` fail-closed policy floors (`ADR-0007`), and bind traces to hash-chained `srx-audit.db` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes Scion Effective Today

* Clean `Apache-2.0` Google Cloud testbed (`2,237` stars) separating `Hub` control plane from `Runtime Brokers`, with `sciontool` PID-1 OTLP forwarding (`4317`/`4318`) and built-in token redaction.

### How Sharbh Outperforms or Uses It

* **Optional remote benchmark `Interop`:** `srx-remote` can dispatch fleet experiments to Scion environments while keeping `srxd`, `srx-sandbox`, and `srx-cluster` primary locally (zero Docker required).
* **Open `OTLP` with proof chains:** `srx-telemetry` adopts Scion's host-side OTLP collection and redaction model natively while linking traces to hash-chained `srx-audit.db` receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring local container daemons for everyday single-developer worktree tasks.
* Allowing repository-level config files to weaken global security or redaction floors.
* Separating telemetry evaluation from cryptographic audit and proof chains.

---

## Primary Sources

* [GoogleCloudPlatform/scion GitHub repository](https://github.com/GoogleCloudPlatform/scion)
* [Scion Telemetry & Architecture Documentation](https://googlecloudplatform.github.io/scion/)
* [Scion Releases (`v0.4.0`)](https://github.com/GoogleCloudPlatform/scion/releases)

---

## Cross-References

* [cloud-sandboxes Cluster Dossier](../cloud-sandboxes/README.md)
* [OpenTelemetry GenAI Dossier](../opentelemetry-genai/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
