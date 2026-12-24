# Kubeshark

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [kubeshark/kubeshark](https://github.com/kubeshark/kubeshark) *(`kubeshark.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.25.0`) eBPF TLS-decrypting Kubernetes L4/L7 API traffic analyzer with MCP server (`cmd/`, `config/`, `debounce/`, `errormessage/`, `helm-chart/`, `integration/`, `internal/`, `kubernetes/`, `manifests/`, `mcp/`, `misc/`, `semver/`, `skills/`, `utils/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubeshark** (`kubeshark/kubeshark`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubeshark/kubeshark` | SPDX `Apache-2.0` | release `v53.6.0` | stars `12,180` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubeshark` Go CLI (`cmd/`) deploying workers, capturing traffic, and managing snapshots. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Uses browser dashboard via port-forward. |
| **IDE** | Partial | Ships `.claude-plugin/`, `skills/`, and `mcp/` for agentic IDE workflows. |
| **Web** | Full | Live packet and API traffic viewer bundled with Helm/CLI deployment. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `up9inc/mizu` redirects to `kubeshark/kubeshark` on GitHub.
* **Agentic MCP and skills surface:** Repository ships `mcp/`, `skills/`, and `.claude-plugin/` directories alongside Go code.
* **S3 snapshot TLS knob (`v53.6.0`):** `tap.snapshots.cloud.s3.insecureSkipVerify` defaults to off; keep TLS verification enabled.
* **Trace diagnostics (`v53.6.0`):** Adds `logLevel: trace` and clearer REST, MCP, and Connect-RPC authentication denial diagnostics.

---

## Core Concepts and Technical Mechanisms

* **eBPF TLS-decrypting capture (`kubernetes/`, `internal/`):** Intercepts Kubernetes L4/L7 API traffic including HTTP, gRPC, and Kafka payloads without sidecars.
* **Custom packet parser (`kubeshark/gopacket`):** Decodes captured frames into structured request and response views for live debugging.
* **Built-in MCP server (`mcp/`):** Exposes tools such as `start_kubeshark` and `download_file` for AI agent traffic inspection.
* **Agent plugin packaging (`.claude-plugin/`, `skills/`):** Ships ready-made skill definitions for agentic coding workflows.
* **Snapshot persistence (`tap.snapshots.cloud.s3`):** Stores captured traffic bundles in S3-compatible object storage with `insecureSkipVerify` off by default.
* **Multi-protocol auth diagnostics (`v53.6.0`):** Improves error reporting for REST, MCP, and Connect-RPC authentication denials.
* **Trace logging control (`v53.6.0`):** Adds `logLevel: trace` to inspect worker and capture behavior during incidents.
* **MCP argument-injection flaw (`GHSA-8vf2-hxg5-crqh` / `CVE-2026-129236`):** High-severity `2026-08-13` advisory shows `start_kubeshark` argument injection redirects container images.
* **MCP arbitrary file write (`GHSA-gj7r-p794-hhq5` / `CVE-2026-129235`):** Medium-severity `2026-08-13` advisory reports `download_file` writes to unvalidated local paths.
* **Why Sharbh uses it as Interop:** Sharbh invokes Kubeshark strictly as an optional external cluster tracer inside `srx-sandbox` (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), disabling untrusted MCP write/exec tools and requiring patched releases.

```mermaid
flowchart LR
    K8s["Kubernetes Cluster eBPF Capture"] --> KS["Kubeshark v53.6.0 (Apache-2.0)"]
    KS --> API["REST / MCP / Connect-RPC (Read-Only)"]
    API --> Srx["Sharbh srx-sandbox and srx-verify"]
```

---

## Release Notes and Feature Evolution

* **`v53.6.0` (`2026-10-21`, `12,180` stars, `562` forks, `Apache-2.0`):** Added `tap.snapshots.cloud.s3.insecureSkipVerify` (off by default), `logLevel: trace`, and improved REST, MCP, and Connect-RPC auth denial diagnostics.
* **Go toolchain baseline:** Targets `go 1.25.0` with custom `kubeshark/gopacket` dependency.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/kubeshark/kubeshark`, `go 1.25.0`, `kubeshark/gopacket`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.claude-plugin/`, `cmd/`, `config/`, `debounce/`, `errormessage/`, `helm-chart/`, `integration/`, `internal/`, `kubernetes/`, `manifests/`, `mcp/`, `misc/`, `semver/`, `skills/`, `utils/`.
* **Configuration surface:** YAML and Helm values covering `tap.snapshots.cloud.s3.insecureSkipVerify`, `logLevel`, capture namespaces, and MCP/REST auth settings.
* **Keybindings:** Browser viewer shortcuts only; CLI has none.

---

## Developer Workflow Analysis

1. **Pin patched `v53.6.0+` releases:** Avoid older MCP builds exposed to `CVE-2026-129236` and `CVE-2026-129235`.
2. **Isolate capture namespaces:** Run eBPF workers with least-privilege RBAC and scrub PII/secrets from captured payloads.
3. **Gate MCP tool calls:** Block `start_kubeshark` image overrides and confine `download_file` outputs inside `srx-sandbox` (`ADR-0008`).
4. **Keep S3 TLS verification on:** Leave `tap.snapshots.cloud.s3.insecureSkipVerify` set to `false`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,180` stars and `562` forks on `kubeshark/kubeshark` (`Apache-2.0`), release `v53.6.0`.
* **eBPF capture overhead and node RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-8vf2-hxg5-crqh` / `CVE-2026-129236` (High, `2026-08-13`):** Argument injection in MCP `start_kubeshark` redirects deployed container images.
* **`GHSA-gj7r-p794-hhq5` / `CVE-2026-129235` (Medium, `2026-08-13`):** Unvalidated local path write in MCP `download_file`.
* **Sensitive payload risk:** TLS decryption captures bearer tokens, cookies, and API payloads in plaintext inside cluster workers.
* **User pain points:** High node privileges required for eBPF, large snapshot storage growth, and security review friction for plaintext API capture.

---

## Architectural Trade-offs and Limitations

* **Deep TLS visibility vs. privileged eBPF risk:** Inspecting decrypted payloads accelerates microservice debugging, yet introduces severe data-exposure and container-override blast radii.
* **External cluster tool:** Sharbh never embeds eBPF capture drivers or Go packet decoders inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular `Apache-2.0` Kubernetes API watcher (`12,180` stars, `562` forks) with sidecar-free eBPF TLS capture. | `2026` MCP advisories in `start_kubeshark` arg injection (`CVE-2026-129236`) and `download_file` path write (`CVE-2026-129235`). |
| Ships REST, Connect-RPC, MCP, `.claude-plugin/`, and `skills/` integration surfaces. | Requires privileged node capture and exposes decrypted secrets unless strictly scrubbed. |

| Opportunities | Threats |
| :--- | :--- |
| Gives Sharbh users live Kubernetes L4/L7 traces during incident debugging. | [Cilium](../cilium/README.md) (`Apache-2.0`) and [Tetragon](../tetragon/README.md) (`Apache-2.0`) already cover eBPF observability/security in many clusters. |
| Stronger `v53.6.0` auth diagnostics improve enterprise MCP governance. | Organizations ban plaintext TLS capture in regulated production namespaces. |

* **Strategic takeaway:** Offer Kubeshark strictly as optional external `Apache-2.0` `Interop` with MCP write/exec tools gated behind `srx-policy` and `srx-sandbox`.

---

## Competitive Positioning and TCO

| Dimension | Kubeshark (`v53.6.0`) | Cilium Hubble (`Apache-2.0`) | Sharbh Telemetry (`srx-verify`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | L4/L7 decrypted API viewer + MCP | CNI flow observability | Local trace/event review |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local registry | Supported | Fail-closed local-first default |
| Extensibility | MCP, REST, Connect-RPC, skills | eBPF + OTel | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` OSS license cost; cluster snapshot storage and security-review cost scale with capture volume.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend Kubernetes engineer:** Wants instant L7 request/response visibility without injecting sidecar proxies.
* **SRE incident responder:** Wants filtered API snapshots to diagnose failing microservice handshakes.
* **AI agent developer:** Wants structured traffic inspection via MCP without risking unvalidated local writes.
* **Switching costs:** Low; Kubeshark runs on demand as an ephemeral troubleshooting deployment.

---

## STRIDE Threat Model

| Category | Risk in Kubeshark (`v53.6.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Weak auth on REST/MCP/Connect-RPC | Require authenticated endpoints (`v53.6.0` checks) |
| **Tampering** | `start_kubeshark` image injection (`CVE-2026-129236`) | Block arbitrary MCP deploy flags in `srx-policy` |
| **Repudiation** | Unrecorded snapshot downloads | Audit MCP tool invocations inside `srxd` |
| **Information Disclosure** | Plaintext TLS secrets in snapshots | Redact tokens; forbid `insecureSkipVerify` |
| **Denial of Service** | Unbounded capture floods node memory | Scope capture namespaces and retention caps |
| **Elevation of Privilege** | `download_file` path traversal (`CVE-2026-129235`) | Confine downloads to `srx-sandbox` workspace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| MCP arg injection deploys rogue image (`CVE-2026-129236`) | High | Medium | Cluster code execution | MCP policy gate | Pin `v53.6.0+`; block image flags |
| MCP `download_file` arbitrary write (`CVE-2026-129235`) | Medium | Medium | Host file overwrite | Sandbox path check | Confine output path; upgrade |
| `insecureSkipVerify` enabled on S3 | High | Low | Snapshot MITM exposure | Config lint | Keep flag `false` |
| Secrets leaked in captured HTTP logs | High | High | Credential compromise | Secret scanner | Restrict capture namespaces; purge |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, SREs, and platform teams debugging microservice API traffic without sidecar overhead. |
| **Positioning & Messaging** | Markets "API traffic viewer for Kubernetes" (`kubeshark.com`, `v53.6.0`) with eBPF TLS capture and MCP support. |
| **Distribution & Acquisition Channels** | Distributed via `kubeshark/kubeshark` (`12,180` stars), Helm charts, CLI binaries, `.claude-plugin/`, and `skills/`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial enterprise offerings report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Developer troubleshooting pull: engineers run one CLI command to view live API traffic during incidents. |
| **Ecosystem, Partnerships & Moats** | Early MCP/skill adoption (`12,180` stars) plus deep Kubernetes L7 protocol decoding. |
| **Retention, Expansion & Risks** | Security teams restrict always-on TLS capture; competes with Cilium Hubble and OTel tracing stacks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Consume Kubeshark traces strictly as optional read-only `Apache-2.0` `Interop` inside `srx-verify`.
* **Zero-lock-in land-and-expand path:** Let users invoke Kubeshark ephemerally without bundling privileged eBPF code inside Sharbh.
* **Boundary messaging:** Gate `start_kubeshark` and `download_file` MCP tools behind `srx-policy` and `srx-sandbox` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubeshark Effective Today

* Delivers sidecar-free `Apache-2.0` eBPF L4/L7 Kubernetes API inspection (`v53.6.0`, `12,180` stars) with built-in MCP and `skills/`.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed MCP consumption:** Calls Kubeshark inside `srx-sandbox` with `srx-policy` blocking unsafe deploy or path-write parameters (`srxd`, `ADR-0008`).
* **Fail-closed TLS defaults:** Keeps `tap.snapshots.cloud.s3.insecureSkipVerify` disabled.
* **Lean ADE core:** Keeps Go packet parsers and privileged eBPF workers completely outside Sharbh's Rust runtime.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Passing unvalidated MCP tool arguments into container deployment commands (`CVE-2026-129236`).
* Writing downloaded MCP artifacts to unvalidated local paths (`CVE-2026-129235`).
* Leaving decrypted TLS payloads unredacted inside long-lived snapshot stores.

---

## Primary Sources

* [kubeshark/kubeshark Repository (Apache-2.0)](https://github.com/kubeshark/kubeshark)
* [Kubeshark Official Website](https://kubeshark.com)
* [Kubeshark `v53.6.0` Release Notes](https://github.com/kubeshark/kubeshark/releases/tag/v53.6.0)
* [GHSA-8vf2-hxg5-crqh (`CVE-2026-129236` MCP `start_kubeshark`)](https://github.com/kubeshark/kubeshark/security/advisories/GHSA-8vf2-hxg5-crqh)
* [GHSA-gj7r-p794-hhq5 (`CVE-2026-129235` MCP `download_file`)](https://github.com/kubeshark/kubeshark/security/advisories/GHSA-gj7r-p794-hhq5)

---

## Cross-References

* [Cilium Dossier](../cilium/README.md)
* [Tetragon Dossier](../tetragon/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
