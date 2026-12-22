# ToolHive

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [stacklok/toolhive](https://github.com/stacklok/toolhive)
* **Access & License:** Open-source, **Apache-2.0** (`stacklok/toolhive` and `stacklok/toolhive-core`)
* **Language / Stack:** Go (`thv` CLI, desktop UI, gateway proxy, registry server, and Kubernetes operator) with shared `toolhive-core` packages (OCI handling, CEL policies, OTel metrics)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ToolHive** (`stacklok/toolhive`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stacklok/toolhive` | SPDX `Apache-2.0` | release `v0.81.0` | stars `2,401` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `thv` Go CLI handles `run`, `list`, `stop`, `rm`, `secret`, `registry`, and proxy lifecycle. |
| **TUI** | None | Standard CLI output; desktop UI serves graphical workflows. |
| **Desktop GUI** | Full | ToolHive desktop app provides server catalog, container status, and secret controls. |
| **IDE** | Partial | Configures `MCP` endpoints for VS Code, Cursor, Claude, and compatible editors. |
| **Web** | Partial | Registry and proxy admin endpoints expose status and metrics over HTTP. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Custom container socket:** `thv` auto-detects Docker, Podman, Colima, or Rancher Desktop sockets and honors `DOCKER_HOST`.
* **Permission profile flag:** `--permission-profile` restricts mounted host paths and outbound network access for each container.
* **Virtual aggregation (`vMCP`):** `VirtualMCPServer` CRD merges multiple downstream `MCP` servers behind one authenticated endpoint.
* **Secret CLI scope:** `thv secret set` stores encrypted credentials in the OS-keyring-backed vault instead of plaintext files.

---

## Core Concepts and Technical Mechanisms

ToolHive (`v0.81.0`, `Apache-2.0`) isolates each `MCP` server inside a container and centralizes lifecycle management, secret storage, policy checks, and telemetry in `Go`.

* **Container-per-`MCP` isolation:** Runs servers over `Docker`, `Podman`, `Colima`, or `Rancher Desktop` sockets so `MCP` code cannot read host files directly.
* **Kubernetes operator CRDs:** Defines `MCPServer`, `MCPRemoteProxy`, and `VirtualMCPServer` (`vMCP`) resources for fleet operations and aggregation.
* **Semantic tool search:** Indexes registered `MCP` catalogs to return relevant tools per prompt (docs claim up to ~`85%` token cuts).
* **Encrypted secret store:** Derives keys with `Argon2id`, stores master keys in `Keychain`/`Secret Service`/`KWallet`, and injects secrets at runtime.
* **Vetted registry server:** Publishes curated `MCP` definitions with pinned container digests and default permission profiles.
* **OpenTelemetry emission:** Exports `OTel` traces and `Prometheus` metrics via shared `toolhive-core` packages.
* **`CEL` policy engine:** Evaluates Common Expression Language rules inside `toolhive-core` for authorization decisions.
* **Permission profiles (`--permission-profile`):** Bounds mounted host paths and outbound network egress per `MCP` container.
* **Single `thv` Go CLI:** Unifies `run`, `list`, `stop`, `rm`, `secret`, `registry`, and proxy commands with a desktop UI.
* **Out-of-process `Go` boundary:** Keeps `thv` and container daemons outside Sharbh's pure-Rust `srxd` binary.

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar (srx.policy_applied=true)"]
  Gate --> Proxy["Host Egress Proxy (Secret Injection)"]
  Proxy --> THV["thv CLI / VirtualMCPServer (Out-of-Process)"]
  THV --> Cont["Container Runtime (Docker / Podman / Colima)"]
  THV --> OTel["OTel Traces and Prometheus Metrics"]
```

---

## Release Notes and Feature Evolution

* **Kubernetes `vMCP` and registry expansion:** Added `MCPServer`, `MCPRemoteProxy`, and `VirtualMCPServer` CRDs with semantic tool catalog search.
* **`v0.81.0` (`2,401` stars, pushed `2026-12-19`):** Active `Apache-2.0` release with `Argon2id` OS-keyring secrets, `CEL` policies, and `toolhive-core`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `thv` / `vMCP` **`Interop`** target behind `AgentPolicyGate`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `DOCKER_HOST` | Env var | Points `thv` to container socket | External daemon only |
| `--permission-profile` | CLI flag | Caps mounts and egress per container | Mapped to `Cedar` bounds |
| `thv secret set` | Vault CLI | `Argon2id` + OS keyring storage | Adapted via host proxy |
| `VirtualMCPServer` CRD | Cluster | Merges downstream `MCP` endpoints | Lives inside `srx-cluster` |
| `srx.policy_applied=true` | Header | Marks single policy decision hop | Stops `CEL`/`Cedar` drift |

---

## Developer Workflow Analysis

1. **Attach existing `thv` fleet:** Teams running ToolHive expose `thv` or `vMCP` endpoints behind Sharbh's single `AgentPolicyGate` hop.
2. **Keep solo laptops daemonless:** Local Sharbh runs native OS sandboxing (`Landlock`/microVM) with zero `Docker` prerequisite.
3. **Inject secrets at proxy:** Sharbh keeps `Argon2id`/OS-keyring secrets strictly inside the host egress proxy rather than `/proc/<pid>/environ`.
4. **Prevent double-policy drift:** `srx.policy_applied=true` marks Sharbh's authoritative `Cedar` check.
5. **Isolate cluster CRDs:** Kubernetes `MCPServer` bridges stay inside lazily spawned `srx-cluster`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,401` GitHub stars, release `v0.81.0`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`stacklok/toolhive`).
* **Token savings claim:** ToolHive docs report semantic tool search trims prompt tool definitions by up to ~`85%` on large registries.
* **Benchmark note:** Sharbh holds no measured cold-start latency comparison between `thv` container isolation and native `Landlock`/microVM workers (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory container daemon:** Local isolation needs `Docker`, `Podman`, `Colima`, or `Rancher Desktop`, adding RAM and cold-start cost.
* **Go binary boundary:** Cannot link directly inside Sharbh's pure-Rust Cargo graph; needs external CLI/HTTP transport.
* **Env-var secret exposure:** Plaintext secrets in container `/proc/<pid>/environ` leak to compromised `MCP` server code and debug dumps.
* **Policy engine drift:** Combining ToolHive `CEL` rules with Sharbh `Cedar` creates divergent outcomes if both fire independently.
* **Double-hop latency:** Chaining `VirtualMCPServer` behind local proxies adds serialization and network delay.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.81.0` as of `2026-12-20`; env-var secret exposure remains the primary risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` container-per-`MCP` design (`2,401` stars, `v0.81.0`); `vMCP` CRDs; `Argon2id` + OS keyring; semantic catalog search. |
| **Weaknesses** | Mandatory container daemon; Go binary boundary; `/proc/<pid>/environ` secret risk; competing `CEL` policy engine; double-hop latency. |
| **Opportunities** | Let K8s/Docker teams keep `thv` fleets externally behind `AgentPolicyGate` and proxy-only secrets (`FF-MCP-002`). |
| **Threats** | Compromised `MCP` containers dumping plaintext env-var secrets and divergent `CEL`/`Cedar` rules causing false allows. |

### Strategic Takeaways

* **SO:** Connect existing `thv` and `vMCP` deployments out-of-process behind `AgentPolicyGate` (`FF-MCP-002`).
* **WO:** Run solo local `MCP` tools daemonless inside `Landlock`/microVM Rust workers with zero `Docker` tax (`ADR-0001`, `ADR-0002`).
* **ST:** Adapt `Argon2id` + OS keyring storage inside Sharbh's host egress proxy so secrets never enter `/proc/<pid>/environ` (`ADR-0005`, `ADR-0007`).
* **WT:** Never run competing `CEL` and `Cedar` policy passes; mark one authoritative decision with `srx.policy_applied=true` (`ADR-0004`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `ToolHive` (`Apache-2.0` `Interop`) | Bare `stdio` `MCP` | `Sharbh srx-mcp` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` OSS) | N/A (unconfined) | `MIT` core (`$0`) | Clean-room `MIT` |
| **Idle Footprint** | `Go` + `Docker`/`Podman` daemon | Zero daemon | Native Rust worker | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs pre-pulled images | Local only | Full `AirgapLocal` default | Local-first |
| **Secret Injection** | Container env vars | Host env vars | Host egress proxy only | Zero guest secrets |
| **Sharbh Status** | Optional `thv` `Interop` | Unsafe default | Built-in daemonless gate | Single `Cedar` hop |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **K8s Platform Eng** | Run vetted `MCP` fleets centrally. | Manual image/secret sprawl. | Zero; keep `vMCP` CRDs external. | `srx-cluster` bridge. |
| **Solo Developer** | Run local `MCP` tools safely. | `Docker` daemon eats RAM. | Zero; native `srx-mcp` sandbox. | Daemonless Rust workers. |
| **Security Engineer** | Stop `MCP` secret theft. | Secrets in `/proc/<pid>/environ`. | Low; move keys to host proxy. | Proxy-only injection. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue container joins `vMCP`. | Pinned registry digests. | Verify signatures before launch. |
| **Tampering** | Untrusted `MCP` alters host files. | Container mount profiles. | Pair with `srx-sandbox` path caps. |
| **Repudiation** | Disputed `MCP` tool action. | `OTel` traces + `Prometheus`. | Log decision in `VerificationEnvelope`. |
| **Information Disclosure** | `MCP` dumps `/proc/<pid>/environ`. | `Argon2id` at-rest vault. | Inject secrets at host proxy only. |
| **Denial of Service** | Container sprawl drains laptop RAM. | Manual `thv stop` / limits. | Prefer daemonless workers locally. |
| **Elevation of Privilege** | `CEL`/`Cedar` drift allows action. | `--permission-profile` caps. | Single `Cedar` gate (`policy_applied`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Plaintext secret read from `environ`** | Critical | Medium | API key theft | Proxy policy audit | Inject secrets at host proxy only. |
| **Divergent `CEL` vs. `Cedar` rule** | High | Medium | Unexpected allow/deny | `srx.policy_applied` check | Enforce single `AgentPolicyGate` hop. |
| **Container daemon missing on laptop** | Medium | High | `thv` fails to start | `srx doctor` probe | Use native `Landlock`/microVM path. |
| **Double-hop `vMCP` proxy latency** | Low | Medium | Slow tool round-trips | `OTel` span timing | Connect direct for trusted local tools. |
| **Cold container pull offline** | Medium | Medium | Blocked `AirgapLocal` run | Image cache check | Pin local digests or use native Rust. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets Kubernetes platform teams, enterprise security engineers, and multi-IDE developers running vetted, container-isolated `MCP` server fleets. |
| **Positioning & Messaging** | Positions as an `Apache-2.0` container-per-`MCP` gateway and registry (`v0.81.0`, `2,401` stars) uniting `Docker`/`Podman`/`K8s` isolation, `Argon2id` secrets, `CEL` policies, and semantic search. |
| **Distribution & Acquisition Channels** | Distributes via `stacklok/toolhive` and `stacklok/toolhive-core` on `GitHub`, `thv` Go CLI, desktop app, `K8s` operator CRDs, and `docs.stacklok.com/toolhive`. |
| **Pricing, Packaging & Monetization** | Ships `$0` OSS under `Apache-2.0` (`Undisclosed` commercial enterprise support or cloud control-plane tiers from `Stacklok`). |
| **Sales Motion & Adoption Loop** | Teams run `thv` over `DOCKER_HOST` or deploy `VirtualMCPServer` CRDs and `thv secret set`. Semantic catalog search claims ~`85%` tool-token cuts. |
| **Ecosystem, Partnerships & Moats** | Built on curated `MCP` registries with pinned digests, `OTel`/`Prometheus` observability, `CEL` authorization, and broad `VS Code`/`Cursor`/`Claude` setup automation. |
| **Retention, Expansion & Risks** | Expands via `vMCP` cluster aggregation; risks include mandatory local container daemons, plaintext `/proc/<pid>/environ` container secrets, `CEL` policy drift, and double-hop proxy latency. |

### Sharbh Counter-GTM Playbook

* **Optional fleet bridge:** Attach existing `thv` and `VirtualMCPServer` (`vMCP`) deployments as optional out-of-process `Interop` (`FF-MCP-002`) behind Sharbh's single `AgentPolicyGate` (`srx.policy_applied=true`) and `srx-cluster` bridge.
* **Zero-lock-in local path:** Run solo laptop `MCP` tools daemonless inside native `Landlock`/microVM pure-Rust workers (`ADR-0001`, `ADR-0002`, `ADR-0008`). Adapt `Argon2id` and OS-keyring storage strictly inside Sharbh's host egress proxy (`ADR-0005`, `ADR-0007`).
* **Clear boundary messaging:** Keep `Go` binaries and `Docker`/`Podman` daemons external to `srxd`, prevent `/proc/<pid>/environ` secret leaks, and stop competing `CEL` and `Cedar` policy evaluations (`ADR-0004`, `ADR-0006`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean container-per-server isolation for teams standardized on `Docker`, `Podman`, or Kubernetes `MCPServer` and `VirtualMCPServer` CRDs.
* OS-keyring master key paired with `Argon2id` derivation keeps encrypted secret stores off disk in plaintext.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** Attaches existing `thv` or `vMCP` endpoints behind Sharbh's single `AgentPolicyGate` hop, `Cedar` rules, and host egress proxy (`ADR-0001`, `ADR-0004`, `FF-MCP-002`).
* **Daemonless local isolation:** Solo macOS and Linux laptops use native OS sandboxing (`Landlock`/microVM) and disposable Rust workers with zero `Docker` prerequisite (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Proxy-only secret injection:** Adapts `Argon2id` plus OS-keyring storage inside a short-lived Rust helper and injects credentials only at the host egress proxy—never into child `/proc/<pid>/environ` (`ADR-0005`, `ADR-0006`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No mandatory `Docker`, `Podman`, or `Colima` daemon for local `MCP` execution.
* No plaintext `API` keys injected into child process environments.
* No competing `CEL` and `Cedar` policy passes; `srx.policy_applied=true` marks Sharbh's single `AgentPolicyGate` decision.

---

## Primary Sources

* [stacklok/toolhive GitHub repository](https://github.com/stacklok/toolhive)
* [stacklok/toolhive-core GitHub repository](https://github.com/stacklok/toolhive-core)
* [ToolHive official documentation](https://docs.stacklok.com/toolhive)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
