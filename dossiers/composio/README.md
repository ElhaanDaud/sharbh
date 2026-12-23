# Composio

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [ComposioHQ/composio](https://github.com/ComposioHQ/composio)
* **Access & License:** Open-source, **MIT** *(SDK/CLI monorepo MIT; hosted SaaS auth/toolkit plane at composio.dev requires `COMPOSIO_API_KEY`)*
* **Language / Stack:** **TypeScript** & **Python** SDK monorepo + CLI (`ts/packages/core`, `ts/packages/slim`, `ts/packages/cli`, `python/`, `harness/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Composio** (`ComposioHQ/composio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ComposioHQ/composio` | SPDX `MIT` | release `@composio/cli@0.6.9` | stars `31,699` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `composio` CLI (`ts/packages/cli`) to search, execute, and script tools from the shell. |
| **TUI** | None | Scriptable CLI commands; no dedicated terminal UI workbench. |
| **Desktop GUI** | None | No native desktop application inside this monorepo. |
| **IDE** | None | Provides agent SDK adapters rather than an IDE shell. |
| **Web** | Partial | Hosted dashboard (`dashboard.composio.dev`) and docs portal (`docs.composio.dev`); SDK repo is headless. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hosted plane API key:** SDK sessions require `COMPOSIO_API_KEY` obtained from `dashboard.composio.dev/settings`.
* **Dual TypeScript packages:** `@composio/core` intentionally ships TS source and docs so coding agents inspect its API; `@composio/slim` provides a smaller identical API footprint.
* **Security and lint hygiene:** Root repo enforces `.gitleaks.toml`, `.ast-grep`, `.oxlintrc.json`, and `AGENTS.md` / `CONTEXT7.md`.
* **Cross-platform install:** Ships `INSTALL.md`, `install.ps1`, npm `@composio/core`, and PyPI `composio`.

---

## Core Concepts and Technical Mechanisms

* **Pre-authenticated toolkit catalog:** Composio exposes `2000+` SaaS toolkits (`1000+` in the repository summary) through unified tool search and remote `MCP` endpoints.
* **Per-user scoped sessions:** Operators call `composio.create("user_123")` to isolate triggers, auth state, and `session.tools()` per user identifier.
* **Hosted API key plane:** Runtime sessions authenticate against `dashboard.composio.dev/settings` with `COMPOSIO_API_KEY` to fetch managed OAuth credentials.
* **TypeScript monorepo packages:** The repository splits TypeScript modules across `ts/packages/core`, `ts/packages/slim`, and `ts/packages/cli`.
* **Agent-inspectable SDK source:** `@composio/core` bundles TypeScript source and docs for coding agents, while `@composio/slim` ships a smaller runtime footprint.
* **Python SDK and test harness:** The monorepo pairs the `python/` PyPI `composio` package with cross-SDK verification suites under `harness/`.
* **Native CLI scripting (`composio`):** `@composio/cli` lets engineers search, inspect, and execute connected SaaS actions directly from shell scripts.
* **Framework provider adapters:** First-party adapters integrate `OpenAI Agents`, `Claude Agent SDK`, `Vercel AI SDK`, and `LangChain` across TypeScript and Python.
* **Lazy tool search:** Agents query relevant actions on demand so large SaaS JSON schemas do not fill base prompt context windows.
* **Repository security and lint checks:** Root configs enforce `.gitleaks.toml`, `.ast-grep`, `.oxlintrc.json`, `AGENTS.md`, `CONTEXT7.md`, and `INSTALL.md` (`install.ps1`).
* **Optional `MCP` `Interop` bridge:** Sharbh connects to Composio solely over standard `MCP` rather than embedding TypeScript or Python runtimes in `srxd`.
* **Host-side credential and policy guard:** `srx` injects `COMPOSIO_API_KEY` via `ByoProxyInjected`, gates `CMD_MCP_CALL` with `Cedar` (`ADR-0007`), and logs to `srx-audit.db`.

```mermaid
flowchart LR
    Agent["Agent SDK (TS / Python / CLI)"] --> Sess["composio.create(user_id)"]
    Sess --> Search["Tool Search + Context Management"]
    Search --> Auth["Hosted Auth Plane (COMPOSIO_API_KEY)"]
    Auth --> Apps["2000+ Pre-Auth SaaS Toolkits / MCP"]
```

---

## Release Notes and Feature Evolution

* **`@composio/cli@0.6.9` (`2026-12-20`, pushed `2026-12-21`, `31,700` stars, `5,054` forks, `MIT`):** Active TypeScript/Python monorepo expanding from `1000+` to `2000+` pre-authenticated toolkits, per-user session scoping, `@composio/slim`, CLI scripting, and `MCP` remote server support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package layout:** Splits TypeScript code across `ts/packages/core`, `ts/packages/slim`, and `ts/packages/cli`, Python code in `python/`, and tests in `harness/`.
* **Agent-friendly packaging:** Bundles TypeScript source and docs inside `@composio/core` so coding agents read exact signatures locally.
* **API credential:** Authenticates remote calls with `COMPOSIO_API_KEY`.

---

## Developer Workflow Analysis

1. **Create API key:** Operator generates `COMPOSIO_API_KEY` inside `dashboard.composio.dev/settings`.
2. **Install SDK or CLI:** Engineer installs `@composio/core`, `@composio/slim`, PyPI `composio`, or the `composio` CLI.
3. **Instantiate scoped session:** Developer calls `composio.create("user_123")` to retrieve per-user `session.tools()` without pasting raw SaaS OAuth tokens into prompts.
4. **Search and execute actions:** Agent invokes remote `MCP` or adapter tools across `2000+` connected apps and triggers.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Python SDKs delegating execution to a remote hosted plane).
* **GitHub traction:** `31,700` stars, `5,054` forks, and `155` open issues on `ComposioHQ/composio` (`MIT`).

---

## Security Posture, CVEs, and User Pain Points

* **Hosted SaaS OAuth concentration:** Centralizing third-party OAuth tokens on a hosted control plane (`composio.dev`) creates a high-value cloud target and vendor dependency.
* **Over-scoped connector risk:** Handing broad SaaS toolkits to autonomous agents without strict per-tool `Cedar` policies risks unintended writes or data leaks.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** SDK is `MIT`, but production OAuth/toolkit management requires `COMPOSIO_API_KEY` and cloud connectivity; adds TypeScript/Python runtimes rather than a local Rust binary.

---

## Architectural Trade-offs and Limitations

* **Hosted auth plane vs local-first custody:** Sharbh forbids mandatory cloud custody of user OAuth tokens and API keys.
* **Multi-language SDK vs Rust core:** Composio centers on TS and Python adapters while Sharbh builds its core runtime, `MCP` client, and proxy in pure Rust.
* **Complementary optional connector:** Teams that already run Composio can connect it safely as an optional external `MCP` target without coupling `srx` core to SaaS infrastructure.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`31,700` stars, `MIT` SDK), `2000+` pre-authenticated SaaS connectors, lazy tool search, per-user session scoping, and strong adapter coverage.
* **Weaknesses:** Hosted SaaS dependency for managed OAuth (`COMPOSIO_API_KEY`), TS/Python runtime focus, and cloud concentration of third-party credentials.
* **Opportunities:** Reinforces lazy tool search and agent-inspectable SDK docs while Sharbh keeps Composio available strictly as an optional `MCP` `Interop` connector.
* **Threats:** Rapid adoption of native local-first `MCP` servers with OS-keyring OAuth reduces reliance on proprietary hosted connector planes.

---

## Competitive Positioning and TCO

| Dimension | Composio (`@composio/cli@0.6.9`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` SDK/CLI (hosted SaaS plane) | Clean-room `MIT` core |
| Runtime stack | TypeScript + Python + cloud plane | Local-first Rust `srx` / `srxd` |
| Credential custody | Hosted `composio.dev` OAuth vault | Local OS keyring + `ByoProxyInjected` |
| Tool discovery | Lazy tool search (`2000+` SaaS) | Lazy `MCP` + `WASI 0.3` catalog |
| Policy enforcement | Per-user session scoping | Fine-grained `Cedar` grants (`CMD_MCP_CALL`) |
| Integration mode | Optional external `MCP` target | First-party core control plane |

* **Operational TCO:** Treating Composio as optional `Interop` avoids rebuilding 2,000 SaaS OAuth apps on day one while keeping Sharbh zero-cloud-dependency by default.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Integration engineer:** Wants ready-made OAuth connectors for external SaaS apps without writing custom API wrappers per vendor.
* **Security operator:** Wants local OS-keyring custody and per-tool `Cedar` grants whenever an agent reaches external SaaS systems.
* **Platform team:** Wants lazy tool search so large connector catalogs never flood prompt context budgets.
* **Switching costs:** Low; Sharbh consumes Composio through standard `MCP` interfaces rather than hard-coding SDK internals.

---

## STRIDE Threat Model

| Category | Risk in Composio | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stolen `COMPOSIO_API_KEY` impersonates tenant sessions | Store optional API key in OS keyring with egress proxy |
| **Tampering** | Prompt injection triggers destructive SaaS write tool | Per-session `Cedar` grants + approval cards |
| **Repudiation** | Remote SaaS calls occur outside local audit logs | Log every `MCP` invocation in `srx-audit.db` |
| **Information Disclosure** | Over-broad SaaS OAuth scope leaks email/docs | Default-deny taint checks + scoped `MCP` allowlists |
| **Denial of Service** | Heavy toolkit schemas bloat context tokens | Lazy tool search + per-call payload caps |
| **Elevation of Privilege** | Cross-user session mixing in multi-tenant bots | Strict per-session capability scoping in `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Cloud control-plane outage | External SaaS actions stall | Medium | `MCP` health check | Isolate core ADE flows from SaaS connector uptime |
| Over-scoped SaaS OAuth grant | Data exposure or unintended edits | High | `Cedar` policy check | Enforce least-privilege per-tool grant prompts |
| `COMPOSIO_API_KEY` leak in env | Tenant session hijack | High | Secret scanner | Inject via host-side `ByoProxyInjected` |
| Tool schema churn breaks prompts | Failed agent tool invocations | Medium | Contract schema check | Pin and validate lazy `MCP` schemas locally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agentic SaaS builders, AI integration engineers, and platform teams connecting coding or workflow bots to hundreds of external OAuth apps. |
| **Positioning & Messaging** | Markets `2000+` pre-authenticated SaaS toolkits (`1000+` in repo summary) with lazy tool search and per-user session scoping (`composio.create`). |
| **Distribution & Acquisition Channels** | Spreads via `ComposioHQ/composio` (`31,699` stars, `5,054` forks), npm (`@composio/core`, `@composio/slim`, `@composio/cli@0.6.9`), PyPI (`composio`), and remote `MCP`. |
| **Pricing, Packaging & Monetization** | Splits an `MIT` TypeScript/Python SDK monorepo from the hosted `composio.dev` OAuth control plane (`COMPOSIO_API_KEY`); commercial SaaS pricing tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developers generate `COMPOSIO_API_KEY` on `dashboard.composio.dev`, test `@composio/core` adapters, and expand multi-tenant user sessions in production. |
| **Ecosystem, Partnerships & Moats** | Maintains strong network effects through `OpenAI Agents`, `Claude Agent SDK`, `Vercel AI SDK`, `LangChain` adapters, and agent-readable SDK packaging. |
| **Retention, Expansion & Risks** | Retains users via broad OAuth connector coverage, yet risks cloud OAuth concentration, TS/Python runtime bloat, and local-first `MCP` disintermediation. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Connect `Composio` strictly as an optional external `MCP` target (`srx`) so operators reach `2000+` SaaS apps without rebuilding vendor OAuth wrappers.
* **Zero-lock-in land-and-expand:** Keep `COMPOSIO_API_KEY` sealed inside host-side `ByoProxyInjected` (`ADR-0007`), gate each `CMD_MCP_CALL` with `Cedar` grants, and log invocations in `srx-audit.db` while local `MCP` and `WASI 0.3` tools mature.
* **Boundary messaging:** Use `Composio` for external SaaS connectors only when needed, while Sharbh keeps core credentials in the local OS keyring with zero mandatory cloud custody.

---

## How Sharbh Surpasses or Uses This

### What Makes Composio Effective Today

* Solves a real enterprise bottleneck (`31,700` stars) with `2000+` pre-authenticated SaaS connectors, lazy tool search, per-user session scoping, and agent-readable SDK packaging (`@composio/core`).

### How Sharbh Outperforms or Uses It

* **Optional `MCP` `Interop` target:** Connects to Composio cleanly via standard `MCP` when operators choose a hosted SaaS connector catalog, without bundling TS/Python SDKs into `srx`.
* **Local-first credential custody:** Keeps API keys and OAuth tokens in the local OS keyring behind `ByoProxyInjected` for zero mandatory cloud trust (`ADR-0007`).
* **Per-tool `Cedar` governance:** Gates every `MCP` tool invocation with explicit per-session grants and append-only `srx-audit.db` receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory hosted cloud control plane (`COMPOSIO_API_KEY`) for core agent workflows.
* Centralized third-party OAuth token custody outside the operator's machine.
* Heavy TypeScript and Python runtime dependencies inside the local ADE core.

---

## Primary Sources

* [ComposioHQ/composio Repository (MIT)](https://github.com/ComposioHQ/composio)
* [ComposioHQ/composio Releases](https://github.com/ComposioHQ/composio/releases)
* [ComposioHQ/composio README](https://github.com/ComposioHQ/composio/blob/main/README.md)
* [Composio Documentation](https://docs.composio.dev)
* [Composio Platform](https://composio.dev)

---

## Cross-References

* [OpenHuman Dossier](../openhuman/README.md)
* [Official MCP Registry Dossier](../official-mcp-registry/README.md)
* [ToolHive Dossier](../toolhive/README.md)
* [MCP Protocol Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
