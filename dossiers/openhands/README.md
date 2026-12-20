# OpenHands (formerly OpenDevin)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenHands/OpenHands](https://github.com/OpenHands/OpenHands)
* **Access & License:** Dual-licensed — open-source **MIT** core (`software-agent-sdk`, `agent_server`, `Agent Canvas`, standard tools); source-available **PolyForm Free Trial / Commercial** for `enterprise` backend (RBAC, SSO/SAML, billing, Slack/Jira/GitHub apps)
* **Language / Stack:** Python V1 SDK (4 packages: `openhands.sdk` with immutable Pydantic models, `openhands.tools`, `openhands.workspace`, `openhands.agent_server` REST/WebSocket API) + React/TypeScript frontend (`Agent Canvas`); optional LiteLLM Proxy, PostgreSQL, Redis, S3/MinIO, Docker/Kubernetes
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenHands**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenHands/OpenHands` | SPDX `MIT` | release `v1.57.0` | stars `95,919` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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
* **Non-permissive enterprise boundary:** RBAC, SSO/SAML, and connector governance require PolyForm Free Trial / commercial licensing incompatible with Sharbh's `MIT` core.
* **Not designed for local Git-worktree fleet multiplexing:** Targets containerized remote tasks rather than low-overhead local CoW worktrees and native PTY multiplexing.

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
