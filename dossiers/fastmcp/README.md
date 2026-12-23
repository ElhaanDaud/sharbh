# FastMCP

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [PrefectHQ/fastmcp](https://github.com/PrefectHQ/fastmcp) *(transferred from `jlowin/fastmcp`; `gofastmcp.com`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (+ TypeScript `@prefecthq/fastmcp-ts`) MCP application framework (`fastmcp_events/`, `fastmcp_remote/`, `fastmcp_slim/`, `fastmcp_tasks/`, `conformance/`, `pyproject.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **FastMCP** (`PrefectHQ/fastmcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `PrefectHQ/fastmcp` | SPDX `Apache-2.0` | release `v4.2.10` | stars `29,073` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Python/TS developer framework tooling and remote/task subpackages. |
| **TUI** | None | Framework SDK; no standalone terminal workbench. |
| **Desktop GUI** | None | Renders interactive tool UIs inside host conversations via the `MCP Apps` pillar. |
| **IDE** | None | SDK consumed by external `MCP` hosts and IDEs. |
| **Web** | Partial | Supports interactive `MCP Apps` UIs and hosted docs at `gofastmcp.com`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Modular subpackage layout:** Splits optional surfaces across `fastmcp_events/`, `fastmcp_remote/`, `fastmcp_slim/`, `fastmcp_tasks/`, and `conformance/`.
* **Dual Python and TypeScript SDKs:** Publishes PyPI `fastmcp` alongside npm `@prefecthq/fastmcp-ts`.
* **Security and lint hygiene:** Root repo enforces `.gitleaks.toml`, `loq.toml`, `SECURITY.md`, `justfile`, and `.agents/` / `AGENTS.md`.
* **Historical lineage:** FastMCP 1.0 was incorporated into the official `MCP` Python SDK in 2024; Prefect now maintains the standalone framework.

---

## Core Concepts and Technical Mechanisms

* **Three-pillar `MCP` framework:** `PrefectHQ/fastmcp` unifies **Servers** (tools, resources, prompts), **Apps** (`MCP Apps`), and **Clients** (transport negotiation, auth, and protocol lifecycle).
* **Decorator schema synthesis:** The `@mcp.tool` decorator inspects typed Python functions and generates JSON Schema definitions, argument validation, and tool descriptions.
* **Modular Python subpackages:** The repository separates event hooks, remote proxies, slim builds, and task runners into `fastmcp_events/`, `fastmcp_remote/`, `fastmcp_slim/`, and `fastmcp_tasks/`.
* **Dual-language SDK layout:** Python `fastmcp` ships via `pyproject.toml` and `.python-version`, while TypeScript `@prefecthq/fastmcp-ts` builds from `ts/` and `package.json`.
* **Protocol transport layer:** Servers exchange `MCP` messages over local `stdio` streams or remote `Streamable HTTP` endpoints with client-negotiated auth.
* **Interactive `MCP Apps` pillar:** Tool responses return embedded web UIs for host conversations, which demand strict iframe `CSP` sandboxing inside ADE panes.
* **Built-in conformance suite:** The `conformance/` directory validates wire compatibility and schema behavior across `MCP` protocol transports and `v4.2.10` releases.
* **Repository hygiene tooling:** Root manifests enforce `.gitleaks.toml` secret scans, `loq.toml` lint rules, `justfile` recipes, and `AGENTS.md` instructions.
* **Lineage and SDK split:** FastMCP 1.0 entered the official `MCP` Python SDK in 2024, while Prefect maintains standalone `v4.2.10` separately.
* **Sharbh `Interop` boundary:** `srx-mcp` (`rmcp`) mounts FastMCP processes out-of-process so `srxd` consumes Python tools without a bundled Python or Node runtime.
* **Hardened policy enforcement:** Sharbh isolates `stdio` servers under `Landlock` or `Seatbelt` and injects credentials through `ByoProxyInjected` (`ADR-0007`). It logs `Cedar` `CMD_MCP_CALL` grants in `srx-audit.db` and uses `WASI 0.3` for first-party extensions.

```mermaid
flowchart LR
    Dev["Python / TS Tool Author"] --> Dec["@mcp.tool Decorator + Schema Gen"]
    Dec --> Srv["FastMCP Server (Apache-2.0)"]
    Srv --> Apps["MCP Apps Interactive UIs"]
    Srv --> Wire["Standard MCP (stdio / Streamable HTTP)"]
    Wire --> Sharbh["Sharbh srx (Rust rmcp + Cedar Grants)"]
```

---

## Release Notes and Feature Evolution

* **`v4.2.10` (`2026-12-15`, pushed `2026-12-21`, `29,073` stars, `2,779` forks, `Apache-2.0`):** Active Prefect-maintained framework featuring `fastmcp_events`, `fastmcp_remote`, `fastmcp_slim`, `fastmcp_tasks`, `MCP Apps` support, conformance testing, and companion `@prefecthq/fastmcp-ts`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Python manifest:** Defines dependencies and entry points inside `pyproject.toml` and `.python-version`.
* **TypeScript companion:** Publishes `@prefecthq/fastmcp-ts` under the `ts/` tree with root `package.json` and `package-lock.json`.
* **Workflow helpers:** Ships `justfile`, `.changeset/`, `dev-docs/`, `docs/`, and `examples/`.

---

## Developer Workflow Analysis

1. **Install framework:** Developer installs `fastmcp` via PyPI (or `@prefecthq/fastmcp-ts` via npm).
2. **Declare typed tools:** Engineer annotates Python functions with `@mcp.tool` for automatic schema generation and validation.
3. **Add `MCP Apps` or tasks:** Operator attaches interactive UIs, event hooks, or remote transport auth using modular subpackages.
4. **Connect from Sharbh:** Sharbh mounts the running server externally as an `MCP` `Interop` target gated by per-session `Cedar` grants (`CMD_MCP_CALL`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python/TS server framework running out-of-process from `srx`).
* **GitHub traction:** `29,073` stars, `2,779` forks, and `200` open issues on `PrefectHQ/fastmcp` (`Apache-2.0`), release `v4.2.10`.

---

## Security Posture, CVEs, and User Pain Points

* **Third-party Python server blast radius:** Running arbitrary FastMCP servers locally exposes host files and env vars unless isolated with `Landlock`/`Seatbelt` or containers.
* **Interactive `MCP Apps` UI trust:** Embedded web UIs returned by external servers require strict sandboxed iframe/CSP isolation inside host ADEs.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `200` open issues; Python runtime memory footprint and virtualenv management per external server.

---

## Architectural Trade-offs and Limitations

* **Python/TS ecosystem vs pure-Rust core:** Ideal for third-party authors building Python tools, yet incompatible as Sharbh's primary in-process Rust runtime.
* **External process boundary:** Treating FastMCP servers strictly as `Interop` targets preserves Sharbh's low-RSS pure-Rust `rmcp` / `srx-mcp` core.
* **Framework churn:** Moving from v1 (in official SDK) through standalone v4 requires host conformance checks against the active `MCP` spec.

---

## SWOT Analysis

* **Strengths:** De facto Python `MCP` framework (`29,073` stars, `Apache-2.0`), clean `@mcp.tool` DX, `MCP Apps` support, built-in `conformance/` suite, and Prefect backing.
* **Weaknesses:** Python/Node runtime footprint, `200` open issues, and un-sandboxed default execution for local stdio servers.
* **Opportunities:** Gives Sharbh a rich external ecosystem of `MCP` tools and `MCP Apps` over standard wire protocols with zero Python core coupling.
* **Threats:** Unverified community FastMCP servers can smuggle prompt injections or unsafe `MCP Apps` scripts without strict host isolation.

---

## Competitive Positioning and TCO

| Dimension | FastMCP (`v4.2.10`) | Sharbh `srx-mcp` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + TS (`@prefecthq/fastmcp-ts`) | Pure-Rust `rmcp` / `srx-mcp` |
| Core role | Authoring external `MCP` servers/apps | Host client, sandbox, and `WASI 0.3` runtime |
| Tool schema check | Auto-generated from type hints | Validated locally before prompt injection |
| Auth custody | Client/server transport auth | OS keyring + `ByoProxyInjected` |
| Isolation | Caller-managed | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** Supporting FastMCP servers as standard `MCP` `Interop` targets captures Python's huge tool ecosystem at zero Rust-core bloat.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Tooling engineer:** Wants to wrap existing Python services into typed `MCP` servers quickly using `@mcp.tool`.
* **Platform operator:** Wants to connect team-maintained FastMCP servers into Sharbh behind `Cedar` grants and OS sandboxing.
* **Security team:** Needs untrusted `MCP Apps` UIs and stdio FastMCP servers isolated from host credentials and ambient filesystem access.
* **Switching costs:** Low; servers expose standard `MCP` wire contracts rather than proprietary Sharbh APIs.

---

## STRIDE Threat Model

| Category | Risk in FastMCP (`v4.2.10`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Remote server impersonates trusted tool catalog | Verify OAuth metadata and pin registry entries |
| **Tampering** | Compromised PyPI dependency alters tool output | Sandbox stdio servers and verify tool schemas |
| **Repudiation** | Remote calls lack host-signed audit trails | Record every `CMD_MCP_CALL` in `srx-audit.db` |
| **Information Disclosure** | Stdio server reads host env API keys | Strip ambient env; inject via `ByoProxyInjected` |
| **Denial of Service** | Large `fastmcp_tasks` responses flood context | Enforce payload and step caps inside `srxd` |
| **Elevation of Privilege** | Embedded `MCP Apps` script escapes preview pane | Strict sandboxed CSP and process isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Python virtualenv mismatch breaks stdio server | Tool unavailable | Medium | Startup health probe | Log clear error and isolate server crash |
| Malicious `MCP Apps` payload runs JS | Host UI compromise | High | Sandbox CSP gate | Render `MCP Apps` in restricted sandbox only |
| Over-broad remote tool permissions | Unintended SaaS writes | High | `Cedar` grant check | Require per-session approval for write tools |
| Schema drift after `v4.x` upgrade | Invalid tool arguments | Low | Conformance check | Validate tool JSON schemas on connect |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python and TypeScript AI tooling engineers, enterprise platform teams, and `MCP` server authors who wrap internal APIs with `@mcp.tool` decorators and `MCP Apps`. |
| **Positioning & Messaging** | Markets `FastMCP` (`PrefectHQ/fastmcp`, `gofastmcp.com`, `v4.2.10`) as the de facto `Apache-2.0` three-pillar `MCP` framework unifying **Servers**, **Apps**, and **Clients**. |
| **Distribution & Acquisition Channels** | Distributes via PyPI (`fastmcp`), npm (`@prefecthq/fastmcp-ts`), `gofastmcp.com` docs, Prefect community reach, and GitHub (`29,073` stars, `2,779` forks, `200` open issues). |
| **Pricing, Packaging & Monetization** | Core Python and TypeScript SDKs ship free under `Apache-2.0` (`$0`); commercial Prefect orchestration or hosted enterprise pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-first OSS funnel: annotate Python functions with `@mcp.tool` for automatic JSON Schema generation, add `MCP Apps` UIs or `fastmcp_tasks`, and validate via `conformance/`. |
| **Ecosystem, Partnerships & Moats** | Originates from FastMCP 1.0 (incorporated into the official `MCP` Python SDK in 2024) and expands across `fastmcp_events`, `fastmcp_remote`, `fastmcp_slim`, and `fastmcp_tasks`. |
| **Retention, Expansion & Risks** | Python virtualenv and Node runtime footprint, un-sandboxed local `stdio` servers reading host env vars, and untrusted third-party `MCP Apps` scripts pose host security risks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Mount team-maintained FastMCP servers strictly as out-of-process `MCP` `Interop` targets inside `srx-mcp` (`rmcp`) so Sharbh captures Python tools with zero Python inside `srxd`.
* **Zero-lock-in expansion path:** Isolate external FastMCP servers behind `Landlock`/`Seatbelt` (`ADR-0007`), `ByoProxyInjected` auth, per-session `Cedar` `CMD_MCP_CALL` grants in `srx-audit.db`, and sandboxed `MCP Apps` CSP. Offer native `WASI 0.3` and `rmcp` servers for first-party tools.
* **Boundary messaging:** Keep external Python and TypeScript servers optional over standard `MCP` wire contracts. Never embed Python or Node.js inside the `MIT` Rust ADE core.

---

## How Sharbh Surpasses or Uses This

### What Makes FastMCP Effective Today

* Makes `MCP` server, client, and `MCP Apps` authoring remarkably fast (`29,073` stars, `Apache-2.0`) through `@mcp.tool` decorators, automatic schema validation, modular subpackages, and conformance tests.

### How Sharbh Outperforms or Uses It

* **Zero-bloat `Interop` target:** Connects to FastMCP servers cleanly over standard `MCP` without embedding Python or TypeScript into Sharbh's pure-Rust workspace.
* **Hardened host boundary:** Wraps every external stdio or remote FastMCP call in `Landlock`/`Seatbelt`, `ByoProxyInjected` auth, and per-session `Cedar` grants (`ADR-0007`).
* **Native Rust alternative:** Offers `WASI 0.3` components and `rmcp`-backed servers for latency-sensitive, zero-Python first-party extensions.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python and Node.js runtime baselines inside the core ADE daemon.
* Un-sandboxed local stdio subprocesses with ambient access to host environment variables.
* Un-gated rendering of interactive third-party `MCP Apps` UIs.

---

## Primary Sources

* [PrefectHQ/fastmcp Repository (Apache-2.0)](https://github.com/PrefectHQ/fastmcp)
* [PrefectHQ/fastmcp Releases](https://github.com/PrefectHQ/fastmcp/releases)
* [PrefectHQ/fastmcp Issues](https://github.com/PrefectHQ/fastmcp/issues)
* [FastMCP Documentation (gofastmcp.com)](https://gofastmcp.com)

---

## Cross-References

* [MCP Inspector Dossier](../mcp-inspector/README.md)
* [GitHub MCP Server Dossier](../github-mcp-server/README.md)
* [rmcp Dossier](../rmcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
