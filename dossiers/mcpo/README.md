# mcpo

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [open-webui/mcpo](https://github.com/open-webui/mcpo) *(`docs.openwebui.com`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python `3.11+`** MCP-to-OpenAPI HTTP proxy (`uv.lock`, `pyproject.toml`, Docker `ghcr.io/open-webui/mcpo:main`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **mcpo** (`open-webui/mcpo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-webui/mcpo` | SPDX `MIT` | release `v0.0.23` | stars `4,449` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mcpo` proxy CLI via `uvx mcpo`, `pip install mcpo`, or non-root Docker (`ghcr.io/open-webui/mcpo:main`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Headless HTTP proxy server. |
| **IDE** | None | Consumed by Open WebUI and any OpenAPI-capable client. |
| **Web** | Partial | Auto-generated interactive OpenAPI documentation endpoint served at `/docs`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transport bridging flags:** Supports local stdio MCP commands plus remote servers via `--server-type "sse"` and `--server-type "streamable-http"` with custom `--header` JSON injection.
* **Safe localhost default vs. Docker:** Listens on `127.0.0.1` by default (`--host 0.0.0.0` opt-in), whereas the official Docker image binds all interfaces as a non-root user.
* **Claude Desktop config compatibility:** `--config /path/to/config.json` serves multiple MCP servers from one proxy instance using Claude Desktop's JSON schema.
* **Auth and security guides:** Ships `OAUTH_GUIDE.md`, `SECURITY.md`, `--api-key`, `CHANGELOG.md`, and `Dockerfile`.

---

## Core Concepts and Technical Mechanisms

* **MCP-to-OpenAPI translation:** Wraps stdio, SSE, or Streamable HTTP MCP servers and exposes every tool as a plain REST endpoint with auto-generated OpenAPI schemas and live `/docs`.
* **Zero-glue interoperability:** Enables browser apps, remote services, and OpenAPI-only clients (including older **Open WebUI** integrations) to invoke local stdio MCP tools cleanly.
* **Multi-server multiplexing:** Aggregates several MCP servers behind one HTTP listener using Claude Desktop-compatible `--config` JSON files.
* **Header forwarding for remote MCPs:** Passes upstream bearer tokens via `--header '{"Authorization": "Bearer token"}'` when fronting authenticated SSE or Streamable HTTP servers.
* **Non-root container packaging:** Publishes `ghcr.io/open-webui/mcpo:main` running as a non-root user with `--api-key` gating.
* **Why Sharbh supersedes it:** Pure-Rust `srx-mcp` inside `srxd` handles stdio, Streamable HTTP, and optional OpenAPI bridging natively with zero Python `3.11+` shim overhead, backed by `Cedar` policy gates and `ByoProxyInjected` auth.

```mermaid
flowchart LR
    Mcp["MCP Server (stdio / SSE / Streamable HTTP)"] --> Proxy["mcpo v0.0.23 (Python 3.11+)"]
    Proxy --> Auth["--api-key / --header / OAuth"]
    Auth --> Api["OpenAPI HTTP Endpoints + /docs"]
    Api --> Clients["Open WebUI / Browser / REST Clients"]
```

---

## Release Notes and Feature Evolution

* **`v0.0.23` (`2026-12-18`, pushed `2026-12-18`, `4,449` stars, `520` forks, `MIT`):** Lean, low-backlog (`15` open issues) MCP-to-OpenAPI proxy adding Streamable HTTP support, Claude Desktop `--config` multiplexing, `OAUTH_GUIDE.md`, and non-root Docker images.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `src/`, `Dockerfile`, `LICENSE`, `OAUTH_GUIDE.md`, `SECURITY.md`, `CHANGELOG.md`, `pyproject.toml`, and `uv.lock`.
* **Core flags:** `--port`, `--host`, `--api-key`, `--server-type` (`sse`, `streamable-http`), `--header`, and `--config`.

---

## Developer Workflow Analysis

1. **Launch proxy:** Operator runs `uvx mcpo --port 8000 --api-key ... -- <mcp_server_command>` or starts the non-root Docker image.
2. **Verify OpenAPI docs:** Engineer opens `http://localhost:8000/docs` to test auto-generated tool endpoints interactively.
3. **Multiplex servers:** Team supplies `--config /path/to/config.json` to front multiple stdio or remote MCP servers from one process.
4. **Attach client:** Browser app or Open WebUI connects to the OpenAPI base URL using the configured API key or OAuth flow.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python `3.11+` HTTP proxy wrapping spawned stdio MCP subprocesses).
* **GitHub traction:** `4,449` stars, `520` forks, and `15` open issues on `open-webui/mcpo` (`MIT`), release `v0.0.23`.

---

## Security Posture, CVEs, and User Pain Points

* **Stdio-to-HTTP privilege bridge:** Exposing a local stdio MCP server (which often has host filesystem or shell access) over `--host 0.0.0.0` or Docker instantly turns a local tool into a network-reachable attack surface.
* **CLI-arg secret exposure:** Examples pass `--api-key "top-secret"` and `--header '{"Authorization": ...}'` on the command line, making secrets visible in `ps` output and shell history.
* **CVEs and advisories:** Verify auth enforcement and CORS/SSRF boundaries before exposing `mcpo` beyond `127.0.0.1`; always review `OAUTH_GUIDE.md` and `SECURITY.md`.
* **User pain points:** Early `v0.0.x` maturity (`v0.0.23`); Python `3.11+` runtime required just to proxy MCP; CLI-flag secret handling; Open WebUI now supports native Streamable HTTP directly, narrowing `mcpo`'s role.

---

## SWOT Analysis

* **Strengths:** Tiny, crisp, `MIT`-licensed utility (`4,449` stars, `15` open issues, `v0.0.23`), localhost-safe default (`127.0.0.1`), Streamable HTTP support, and Claude Desktop `--config` reuse.
* **Weaknesses:** Exposes secrets via CLI `--api-key`/`--header` args, adds a Python `3.11+` proxy hop, and turns local stdio tools into HTTP servers without per-tool `Cedar` policy checks.
* **Opportunities:** Validates keeping a small optional OpenAPI adapter and `/docs` introspection inside Sharbh's native `srx-mcp` gateway.
* **Threats:** Native Streamable HTTP support across MCP clients (including Open WebUI itself) erodes demand for standalone stdio-to-OpenAPI Python shims.

---

## Competitive Positioning and TCO

| Dimension | mcpo (`v0.0.23`) | Sharbh `srx-mcp` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python `3.11+` / `uvx` / Docker | Pure-Rust embedded gateway (`srxd`) |
| Transports | stdio, SSE, Streamable HTTP -> OpenAPI | Native stdio, Streamable HTTP, optional OpenAPI |
| Authorization | Single static `--api-key` / OAuth guide | Fine-grained `Cedar` per-tool policy |
| Secret custody | CLI args (`--api-key`, `--header`) | OS keyring + `ByoProxyInjected` |
| Subprocess isolation | Bare spawned stdio process | OS-level `srx-sandbox` / `WASI 0.3` |

* **Operational TCO:** Building MCP routing directly into `srxd` eliminates Python proxy sidecars, prevents CLI-arg secret leaks, and adds unified `Cedar` auditing across every tool call.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Open WebUI operator:** Wants legacy stdio MCP servers accessible as OpenAPI HTTP tool endpoints with interactive `/docs`.
* **Platform engineer:** Wants one config file (`--config`) multiplexing multiple remote SSE/Streamable HTTP and local MCP servers.
* **Security team:** Wants per-tool authorization, sandboxed stdio subprocesses, and OS-keyring credentials instead of `--api-key` CLI flags.
* **Switching costs:** Low; `mcpo` speaks standard MCP and OpenAPI schemas that migrate cleanly into `srx-mcp`.

---

## STRIDE Threat Model

| Category | Risk in mcpo (`v0.0.23`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Missing `--api-key` lets anonymous LAN clients call tools | Fail-closed local IPC + mandatory auth |
| **Tampering** | Unsanitized HTTP JSON reaches stdio subprocess | Strict typed schema validation (`llguidance`/serde) |
| **Repudiation** | Proxy access log omits per-tool parameter hash | Persist tool receipts in `srx-audit.db` |
| **Information Disclosure** | `--api-key` / `--header` visible via `ps` / history | Inject headers via `ByoProxyInjected` keyring |
| **Denial of Service** | Slow stdio tool blocks proxy concurrency | Per-tool timeouts and bounded concurrency |
| **Elevation of Privilege** | Network client invokes host-level stdio MCP tool | Isolate subprocesses inside `srx-sandbox` + `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `--host 0.0.0.0` exposes unguarded stdio MCP | Remote host compromise | Critical | Bind/auth policy check | Default `127.0.0.1` + require auth & sandbox |
| Secret passed via `--api-key` or `--header` | Local process/history leak | High | Config lint | Load credentials strictly from OS keyring |
| Stdio subprocess hangs indefinitely | Proxy request stall | Medium | Per-call timeout | Kill and restart bounded worker in `srxd` |
| Downstream OpenAPI client ignores auth errors | Silent tool failures | Low | Contract test | Return structured HTTP/MCP error codes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open WebUI operators, self-hosted AI platform engineers, and REST client developers bridging local stdio MCP servers into HTTP OpenAPI tools. |
| **Positioning & Messaging** | Markets a lean MCP-to-OpenAPI HTTP proxy with auto-generated `/docs`, Claude Desktop `--config` multiplexing, and `127.0.0.1` safe defaults. |
| **Distribution & Acquisition Channels** | Distributed via `open-webui/mcpo` (`4,449` stars, `520` forks, `v0.0.23`), `uvx mcpo`, `pip install mcpo`, and Docker `ghcr.io/open-webui/mcpo:main`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source utility (`$0`). Commercial hosting, enterprise support, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve PLG install directly alongside Open WebUI deployments using existing Claude Desktop JSON server configs. |
| **Ecosystem, Partnerships & Moats** | Anchored tightly to the Open WebUI community and standard MCP/OpenAPI specs; thin moat as native Streamable HTTP spreads. |
| **Retention, Expansion & Risks** | CLI-arg secret leaks (`--api-key`, `--header`), Python `3.11+` sidecar weight, and native Streamable HTTP client support threaten retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target platform and security teams exposing host stdio MCP tools over `--host 0.0.0.0` or passing `--api-key` and `--header` secrets on the command line.
* **Migration & proof-of-value motion:** Migrate Claude Desktop `--config` entries into native pure-Rust `srx-mcp` inside `srxd` with `ByoProxyInjected` keyring auth, `srx-sandbox`, and per-tool `Cedar` policies under `MIT` core (`ADR-0007`).
* **Counter-messaging:** Replace Python `3.11+` proxy shims and single global API keys with zero-sidecar Streamable HTTP routing and cryptographic `srx-audit.db` tool receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes mcpo Effective Today

* Solves the stdio-to-HTTP gap cleanly (`4,449` stars, `MIT`, `15` open issues, `v0.0.23`) with auto-generated OpenAPI `/docs`, Claude Desktop `--config` reuse, `127.0.0.1` defaults, and non-root containers.

### How Sharbh Outperforms or Uses It

* **Native pure-Rust `srx-mcp` gateway:** Serves stdio, Streamable HTTP, and optional OpenAPI introspection directly from `srxd` with zero Python `3.11+` proxy hop.
* **Keyring-only auth:** Eliminates CLI-argument secret leakage (`--api-key`, `--header`) by storing tokens in the OS keyring via `ByoProxyInjected`.
* **Sandboxed per-tool authorization:** Wraps every spawned MCP tool behind `srx-sandbox` and per-call `Cedar` policy evaluation rather than a single global API key.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python `3.11+` runtime sidecars solely to bridge MCP transports.
* Passing API keys and Authorization headers directly as process CLI arguments.
* Network-exposing bare host stdio MCP servers without per-tool sandboxing.

---

## Primary Sources

* [open-webui/mcpo Repository (MIT)](https://github.com/open-webui/mcpo)
* [Open WebUI MCP-to-OpenAPI Docs](https://docs.openwebui.com/features/plugin/tools/openapi-servers/mcp)

---

## Cross-References

* [Open WebUI Dossier](../open-webui/README.md)
* [FastMCP Dossier](../fastmcp/README.md)
* [MCP Inspector Dossier](../mcp-inspector/README.md)
* [MLflow Dossier](../mlflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
