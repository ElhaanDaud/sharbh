# OpenHands (formerly OpenDevin)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenHands/OpenHands](https://github.com/OpenHands/OpenHands)
* **Access & License:** Dual-licensed — open-source **MIT** core (`software-agent-sdk`, `agent_server`, `Agent Canvas`, standard tools); source-available **PolyForm Free Trial / Commercial** for `enterprise` backend (RBAC, SSO/SAML, billing, Slack/Jira/GitHub apps)
* **Language / Stack:** Python V1 SDK (4 packages: `openhands.sdk` with immutable Pydantic models, `openhands.tools`, `openhands.workspace`, `openhands.agent_server` REST/WebSocket API) + React/TypeScript frontend (`Agent Canvas`); optional LiteLLM Proxy, PostgreSQL, Redis, S3/MinIO, Docker/Kubernetes
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenHands**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenHands/OpenHands` | SPDX `MIT` | release `v1.57.0` | stars `95,989` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `openhands` CLI runs locally without Docker and exposes `openhands acp`. |
| **TUI** | Partial | Terminal prompts and preferences stored in `~/.openhands/cli_config.json`. |
| **Desktop GUI** | None | Browser-driven `Agent Canvas` instead of a native desktop binary. |
| **IDE** | Companion | `openhands acp` connects to VS Code, JetBrains, and Zed over ACP. |
| **Web** | Full | React/TypeScript `Agent Canvas` backed by `openhands.agent_server`. |
| **Mobile** | Indirect | Accessible via browser UI only. |
| **Tablet** | Indirect | Same web UI surface. |
| **TV** | None | No TV display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sandbox env vars:** `SANDBOX_HOST_PORT` and `SANDBOX_VOLUMES` bind ports and mounts for `ghcr.io/openhands/agent-server`.
* **Sandbox CLI (`sbx`):** `sbx settings ls` and `sbx settings set` inspect and override daemon sandbox options.
* **ACP IDE bridge:** `openhands acp` connects external editors to the V1 agent runtime over ACP.

---

## Core Concepts and Technical Mechanisms

* **Opt-in V1 sandboxing:** Moved away from mandatory V0 Docker sidecars to local execution by default with ephemeral Docker/K8s pods on request.
* **Stateless composable SDK:** Splits `openhands.sdk` (immutable Pydantic models), `openhands.tools`, `openhands.workspace`, and `openhands.agent_server` REST/WebSocket API.
* **Dual UI/SDK surface:** Powers both `Agent Canvas` Web GUI and headless Python pipelines with MCP compatibility.
* **Persistent CLI state (`~/.openhands/`):** Stores backend settings in `config.toml` (`[core]`, `[sandbox]`, `[llm]`) plus CLI preferences in `agent_settings.json`, `cli_config.json`, and `mcp.json`.
* **Container binding controls:** Configures `ghcr.io/openhands/agent-server` mounts and ports via `SANDBOX_HOST_PORT` and `SANDBOX_VOLUMES`.
* **Sandbox management CLI (`sbx`):** Inspects and overrides daemon sandbox settings cleanly through `sbx settings ls` and `sbx settings set`.
* **IDE adapter bridge (`openhands acp`):** Connects external editors (VS Code, JetBrains, Zed) directly to the V1 agent runtime over open `ACP`.
* **Dual-license enterprise boundary:** Keeps core `software-agent-sdk` and `agent_server` under `MIT` while gating RBAC, SSO/SAML, billing, and Slack/Jira/GitHub apps behind PolyForm Free Trial.
* **Optional infrastructure sprawl:** Adds optional `LiteLLM` proxy, PostgreSQL, Redis, S3/MinIO, and Docker/K8s services beyond lean laptop ADE targets.
* **Declarative backend sections:** Reads `config.toml` and `config.template.toml` split into `[core]`, `[sandbox]`, and `[llm]` tables alongside `~/.openhands/agent_settings.json`.
* **Stateless REST/WebSocket control:** Decouples `Agent Canvas` (`React`/`TypeScript`) from `openhands.agent_server` so remote jobs stream over standard HTTP/WS or `openhands acp`.

```mermaid
flowchart LR
    Clients["Agent Canvas (Web) / CLI / openhands acp"] --> Srv["openhands.agent_server (REST / WS)"]
    Srv --> Sdk["V1 SDK (sdk / tools / workspace)"]
    Sdk --> Sbx["Opt-in Docker / K8s Sandbox (ghcr.io)"]
    Sdk --> Ent["Enterprise Controls (PolyForm Commercial)"]
```

---

## Release Notes and Feature Evolution

* **`v1.57.0` (`pushed 2026-12-20`, `95,919` stars, `MIT` core):** Consolidated the four-package V1 Python SDK refactor, moved sandboxing from mandatory Docker sidecars to opt-in Docker/K8s isolation, stored CLI preferences in `~/.openhands/`, and exposed `openhands acp`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Env / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Backend config** | `config.toml` / `config.template.toml` | `[core]`, `[sandbox]`, `[llm]` sections | Canonical `.srx/config.toml` |
| **CLI state & prefs** | `~/.openhands/agent_settings.json`, `cli_config.json`, `mcp.json` | Persisted agent, TUI, and MCP settings | `.srx/` unified config + `srx-mcp` |
| **Container env vars** | `SANDBOX_HOST_PORT`, `SANDBOX_VOLUMES` | Host bindings for `ghcr.io/openhands/agent-server` | `srx-sandbox` isolated mounts |
| **Sandbox CLI** | `sbx settings ls`, `sbx settings set` | Daemon sandbox settings inspection/override | `srx config inspect` |
| **IDE integration** | `openhands acp` | Connects external IDEs over ACP | Optional BYO `Interop` target |

---

## Developer Workflow Analysis

1. **Local or container start:** Developer launches `openhands` CLI locally or starts `ghcr.io/openhands/agent-server` with `SANDBOX_VOLUMES`.
2. **Surface selection:** Developer steers work from `Agent Canvas` Web GUI, CLI, Python V1 SDK, or external IDEs over `openhands acp`.
3. **Opt-in isolation:** Untrusted builds execute inside ephemeral Docker or Kubernetes sandboxes while trusted local loops run directly on host.
4. **Enterprise governance:** Teams seeking RBAC, SSO/SAML, or Slack/Jira connectors add the commercial PolyForm backend layer.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `95,919` GitHub stars (`OpenHands/OpenHands`, `v1.57.0`, pushed `2026-12-20`).
* **Deployment footprint:** Python + optional LiteLLM/PostgreSQL/Redis/S3/Docker stack RSS remains `Unmeasured` against `srxd` (`<50 MB` idle RSS target).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** V1 runs locally by default unless Docker/K8s isolation is enabled explicitly.
* **Non-permissive enterprise boundary (pain point):** RBAC, SSO/SAML, and connector governance require PolyForm Free Trial / commercial licensing.
* **Supply-chain exposure (pain point):** Optional `LiteLLM` proxy dependency expands Python transitive risk relative to pure Rust.

---

## Architectural Trade-offs and Limitations

* **Heavy deployment footprint:** Python + optional LiteLLM/PostgreSQL/Redis/S3/Docker/K8s stack far exceeds a local-first desktop/CLI ADE's idle RSS and offline goals.
* **Non-permissive enterprise boundary:** RBAC, SSO/SAML, and connector governance require PolyForm Free Trial / commercial licensing incompatible with Sharbh's `Apache-2.0` core.
* **Not designed for local Git-worktree fleet multiplexing:** Targets containerized remote tasks rather than low-overhead local CoW worktrees and native PTY multiplexing.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive open-source adoption (`95,919` stars, `v1.57.0`) with `MIT` core V1 Python SDK and `agent_server`. | Heavy optional stack (Python + `LiteLLM` + Postgres + Redis + S3 + Docker/K8s) bloats laptop RSS. |
| Clean four-package refactor (`sdk`, `tools`, `workspace`, `agent_server` REST/WS) plus `openhands acp`. | Enterprise RBAC, SSO/SAML, and connector governance require PolyForm Free Trial / commercial licensing. |
| `Agent Canvas` Web GUI, CLI (`openhands`), `sbx` settings CLI, and MCP compatibility. | V1 defaults to local host execution unless Docker/K8s sandboxes are enabled explicitly. |
| Connects cleanly to VS Code, JetBrains, and Zed over open `ACP` without mandatory IDE lock-in. | Optional `LiteLLM` proxy dependency expands Python transitive supply-chain exposure. |

| Opportunities | Threats |
| :--- | :--- |
| Connect optionally out-of-process to `MIT` `openhands.agent_server` over REST/WS or `MCP` behind `AgentPolicyGate`. | PolyForm commercial licensing blocks core governance reuse inside permissive `MIT` ADEs. |
| Keep primary orchestration pure Rust inside `<50 MB` `srxd`, CoW worktrees, and optional `srx-cluster`. | Unsandboxed V1 default host runs surprise users expecting V0 Docker isolation automatically. |
| Reuse stateless REST/WS task-server ideas without importing Python, Postgres, Redis, or `LiteLLM`. | Heavy container-task design misses local `<16 ms` editing, CoW worktrees, and native PTY mux. |
| Offer `Local-Full` offline workflows beating multi-service Docker/K8s setup friction. | `LiteLLM` supply-chain advisories tarnish downstream Python-wrapped deployments. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Attach `MIT` `openhands.agent_server` strictly as optional remote `Interop` behind `AgentPolicyGate` and the host egress proxy.
* **WO (Weaknesses + Opportunities):** Keep zero Python, PolyForm, Postgres/Redis, or `LiteLLM` inside Sharbh core; run `srxd` (`<50 MB`) and `srx-vcs` CoW worktrees natively.
* **ST (Strengths + Threats):** Keep open `ACP` and `MCP` compatibility while enforcing fail-closed `Tier2OsSandbox` / `Tier1MicroVm` by default locally.
* **WT (Weaknesses + Threats):** Never ship `LiteLLM` supply-chain exposure or gate core security/policy controls behind PolyForm commercial licenses.

## Competitive Positioning and TCO

| Dimension | OpenHands (`v1.57.0`) | Direct Rivals (`devin` / `gas-town-beads`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` core SDK/UI; PolyForm Free Trial / commercial for RBAC/SSO/apps. | `devin`: `$0`–`$200`/mo + ACU. `gas-town`: `MIT` Go + Dolt. | `MIT` pure-Rust core; zero PolyForm gate or SaaS billing. |
| **Idle Footprint** | Python + optional Postgres/Redis/S3/Docker RSS `Unmeasured` in Sharbh. | `devin`: cloud VMs. `gas-town`: Go + Dolt + `tmux`. | `<50 MB` idle `srxd` + local CoW worktrees (zero Python). |
| **Offline / Air-Gap** | Local CLI runs offline; full enterprise stack needs multi-service ops. | `devin`: `0%` cloud offline. `gas-town`: local Dolt. | `Local-Full` air-gapped runtime with `srx-llm` and `srx-index`. |
| **Extensibility** | V1 Python SDK, `openhands acp`, `MCP`, `sbx` CLI, `SANDBOX_VOLUMES`. | `devin`: `DeepWiki` MCP. `gas-town`: Gas City packs. | `MCP`, `ACP` v2, Task DAG IR, `srx-cluster`, and `WASI 0.3`. |
| **Governance / License** | `MIT` core (`95,919` stars) + PolyForm commercial `enterprise`. | `devin`: proprietary. `gas-town`: `MIT` + Apache-2.0. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Remote Container Operator** | Run isolated headless coding tasks inside ephemeral Docker or K8s pods. | Must manage Python, optional `LiteLLM`, Postgres, Redis, and S3 stacks. | Low: `openhands.agent_server` connects cleanly via REST/WS/`MCP`. | Optional `Interop` bridge + native `srx-cluster` (`kagent`/`Argo`/`Tekton`). |
| **Local Worktree Developer** | Execute fast parallel edits offline on a laptop with zero Docker bloat. | V1 defaults to unsandboxed host execution; container setup stays heavy. | Low: `mcp.json` and `config.toml` concepts map straight to `.srx/`. | Instant CoW worktrees + `<50 MB` `srxd` + `Tier2OsSandbox` default. |
| **Enterprise Governance Lead** | Enforce RBAC, audit logs, and policy walls without PolyForm licensing. | RBAC, SSO/SAML, and connector governance require commercial PolyForm. | Medium: commercial enterprise contracts and SSO integrations. | `MIT` `Cedar` `AgentPolicyGate` + hash-chained `srx-audit` WAL. |

## STRIDE Threat Model

| Threat Category | Attack Vector in OpenHands | Current Mitigation (`v1.57.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue client connects to exposed `SANDBOX_HOST_PORT` or `agent_server` WS. | Opt-in Docker/K8s isolation; PolyForm gates SSO/RBAC. | Permissioned `UDS` `srx-proto` IPC + Ed25519 peer auth on remotes. |
| **Tampering** | Compromised Python transitive dep (for example `LiteLLM`) alters tool calls. | Standard Python packaging inside optional containers. | Zero Python/`LiteLLM` in core; strict `cargo-deny` Rust allowlist. |
| **Repudiation** | Unattended remote tasks mutate code without tamper-evident provenance. | REST/WS task logs; enterprise governance in PolyForm tier. | Hash-chained `srx-audit` WAL under `MIT` binding leases and diffs. |
| **Information Disclosure** | Broad `SANDBOX_VOLUMES` mount exposes host secrets inside container. | User-configured volume mounts and `sbx` settings CLI. | Strict per-lease mounts + zero ambient secrets + egress proxy. |
| **Denial of Service** | Multi-service stack (Postgres/Redis/S3/Docker) saturates laptop RAM/CPU. | Opt-in V1 local mode skips mandatory V0 Docker sidecar. | `<50 MB` `srxd` + `Resource Lease Broker` + 5 circuit breakers. |
| **Elevation of Privilege** | V1 default host run executes arbitrary commands with full user UID. | Requires opting into Docker/K8s pods explicitly. | Fail-closed `Tier2OsSandbox` (`Landlock`/`Seatbelt`) active by default. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **V1 default runs unsandboxed on host** | Critical | High | Prompt-injected command edits host dotfiles/secrets. | Missing Docker/K8s flag warning at launch. | Enforce `Tier2OsSandbox` by default with zero opt-in lag. |
| **`LiteLLM` transitive supply-chain flaw** | Critical | Medium | Compromised Python proxy steals API keys/prompts. | Dependency advisory scan (`pip`/OSV). | Exclude `LiteLLM` completely; use pure-Rust `srx-llm`. |
| **PolyForm clause blocks enterprise fork** | High | Medium | Legal rejects internal governance customization. | License audit on `enterprise/` directory. | Keep `Cedar` policy/audit controls strictly inside `MIT` core. |
| **Heavy multi-service stack swamps laptop** | Medium | High | Swapping and battery drain from Docker/DB/Redis. | OS memory pressure across container stack. | Run `srxd` + SQLite WAL locally; burst remotely via `srx-cluster`. |
| **Broad `SANDBOX_VOLUMES` leaks host files** | High | Medium | Container reads unrelated repos or `~/.ssh`. | Static mount-list check before container start. | Restrict mounts strictly to disposable task CoW worktree. |
| **External `agent_server` version drift** | Low | Medium | REST/WS schema mismatch breaks `Interop` calls. | Handshake/schema version error on connect. | Isolate behind `srx-agent` adapter trait with version check. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Remote container operators, Python agent builders, and enterprise platform leads running headless coding tasks in Docker or Kubernetes pods. |
| **Positioning & Messaging** | Composable `MIT` V1 Python SDK (`v1.57.0`, `95,989` stars) pairing `Agent Canvas` Web UI, `openhands acp`, and opt-in container sandboxes. |
| **Distribution & Acquisition Channels** | GitHub (`OpenHands/OpenHands`), `docs.openhands.dev`, `ghcr.io/openhands/agent-server` images, Python V1 packages, and IDE ACP bridges. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` core SDK and `Agent Canvas`; `enterprise` RBAC, SSO/SAML, billing, and Slack/Jira/GitHub apps require PolyForm Free Trial or commercial fees (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bottom-up `openhands` CLI and `Agent Canvas` adoption expands into containerized K8s clusters and paid PolyForm enterprise governance. |
| **Ecosystem, Partnerships & Moats** | Broad Python SDK ecosystem (`sdk`, `tools`, `workspace`, `agent_server`), `ACP` support for VS Code/JetBrains/Zed, and `sbx` CLI tooling create strong stickiness. |
| **Retention, Expansion & Risks** | Unsandboxed V1 host defaults, heavy Python/Postgres/Redis/Docker stack (`Unmeasured` RSS), `LiteLLM` transitive risk, and PolyForm gates push teams toward local Rust ADEs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Attach strictly to the `MIT` `openhands.agent_server` over REST/WS or `MCP` behind `AgentPolicyGate` for optional remote container tasks, excluding PolyForm enterprise code.
* **Zero-lock-in expansion path:** Run solo and local worktree workflows natively on `<50 MB` `srxd`, `srx-vcs` CoW worktrees, `Tier2OsSandbox` (`Landlock`/`Seatbelt`), pure-Rust `srx-llm`, and `MIT` `Cedar` + `srx-audit` WAL, bursting out via `srx-cluster`.
* **Boundary messaging:** Teams keep existing `OpenHands` container pipelines as an optional `Interop` target while avoiding PolyForm governance lock-in, `LiteLLM` supply-chain exposure, and Python laptop bloat.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean V1 separation between immutable SDK state, workspace providers, and a stateless REST/WebSocket `agent_server` supporting opt-in Docker/K8s container sandboxes.
* Broad ecosystem adoption and MCP compatibility for remote containerized agent runs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connects exclusively to the `MIT` `openhands.agent_server` over REST/WebSocket or **MCP** behind `AgentPolicyGate` and the host egress proxy for optional remote containerized tasks.
* **Zero Python/PolyForm/LiteLLM inside core:** Primary orchestration runs natively inside pure-Rust `srxd` (`<50 MB` idle RSS), `srx-agent`, `srx-vcs` CoW worktrees, and optional `srx-cluster` (`kagent`/`Argo`/`Tekton`), keeping solo local workflows `Local-Full` offline.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python + Postgres/Redis/S3/LiteLLM runtime weight on a developer laptop (including `LiteLLM` supply-chain exposure).
* PolyForm Free Trial restrictions gating governance/policy controls behind commercial licensing.

---

## Primary Sources

* [OpenHands/OpenHands GitHub Repository](https://github.com/OpenHands/OpenHands)
* [OpenHands Official Documentation](https://docs.openhands.dev)

---

## Cross-References

* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
