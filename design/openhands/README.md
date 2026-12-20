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

## Core Concepts & Technical Mechanisms

* **Opt-in V1 sandboxing:** Moved away from mandatory Docker sidecars (V0) to local execution by default with ephemeral Docker/K8s pods when isolation is requested.
* **Stateless composable SDK:** Splits core types, tools, workspace adapters, and REST/WebSocket server (`openhands.agent_server`), decoupling UI clients from local, remote, or cloud execution backends with MCP alignment.

### Surfaces and Unofficial / Power-User Variations
* **Web GUI (`Agent Canvas`):** Runs a React and TypeScript browser interface backed by `openhands.agent_server`.
* **Native CLI (`OpenHands CLI`):** Runs directly on the host without Docker and contrasts with the container-oriented Web GUI.
* **Programmatic SDK:** Both surfaces sit alongside the four-package V1 Python SDK for custom agent pipelines.

---

## Architectural Trade-offs & Limitations

* **Heavy deployment footprint:** Python + optional LiteLLM/PostgreSQL/Redis/S3/Docker/K8s stack far exceeds a local-first desktop/CLI ADE's idle RSS and offline goals.
* **Non-permissive enterprise boundary:** RBAC, SSO/SAML, and connector governance require PolyForm Free Trial / commercial licensing incompatible with Sharbh's `MIT` core.
* **Not designed for local Git-worktree fleet multiplexing:** Targets containerized remote tasks rather than low-overhead local CoW worktrees and native PTY multiplexing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean V1 separation between immutable SDK state, workspace providers, and a stateless REST/WebSocket `agent_server` supporting opt-in Docker/K8s container sandboxes.
* Broad ecosystem adoption and MCP compatibility for remote containerized agent runs.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connects exclusively to the MIT `openhands.agent_server` over REST/WebSocket or **MCP** behind `AgentPolicyGate` and the host egress proxy for optional remote containerized tasks.
* **Zero Python/PolyForm/LiteLLM inside core:** Primary orchestration runs natively inside pure-Rust `srxd` (`<50 MB` idle RSS), `srx-agent`, `srx-vcs` CoW worktrees, and optional `srx-cluster` (`kagent`/`Argo`/`Tekton`), keeping solo local workflows `Local-Full` offline.

### Structural Weaknesses Sharbh Refuses to Inherit
* Python + Postgres/Redis/S3/LiteLLM runtime weight on a developer laptop (including `LiteLLM` supply-chain exposure).
* PolyForm Free Trial restrictions gating governance/policy controls behind commercial licensing.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
