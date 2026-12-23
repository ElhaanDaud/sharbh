# MCP Inspector

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [modelcontextprotocol/inspector](https://github.com/modelcontextprotocol/inspector)
* **Access & License:** Open-source, **Apache-2.0** *(transitioning from MIT; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** **TypeScript / Node.js** (`^22.23.4 || ^24.22.1 || >=26.12.1`) — Web (Vite/React/Mantine), CLI, TUI (Ink), and experimental `mcpdo` daemon (`clients/`, `core/`, `specification/`, `test-servers/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **MCP Inspector** (`modelcontextprotocol/inspector`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `modelcontextprotocol/inspector` | SPDX `NOASSERTION` | release `2.20.0` | stars `11,534` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `--cli` mode plus experimental `mcpdo` persistent connection CLI backed by a local daemon. |
| **TUI** | Full | Ships `--tui` interactive terminal UI built with Ink. |
| **Desktop GUI** | None | Browser-based Vite/React/Mantine app rather than a native desktop binary. |
| **IDE** | None | Standalone developer inspection tool. |
| **Web** | Full | Default mode (`npx @modelcontextprotocol/inspector`) runs a Vite + React + Mantine SPA with Node backend. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Four-in-one package:** `@modelcontextprotocol/inspector` exposes Web (default), `--cli`, `--tui`, and the separate `mcpdo` binary (`npx -p @modelcontextprotocol/inspector mcpdo --help`).
* **Plaintext secret fallback warning:** Uses OS keychain when available, **but falls back to unencrypted `~/.mcp-inspector/secrets.json`** on Linux without libsecret/Secret Service, headless/SSH sessions, Termux, or containers unless configured otherwise.
* **v2 branch architecture:** Active v2 development targets `v2/main` merged into `main` at releases; legacy v1 lives on `v1/main` (`@v1-latest`).
* **Strict Node engine requirement:** Demands patched Node `^22.23.4 || ^24.22.1 || >=26.12.1`; not an npm workspace (each `clients/*` keeps its own `node_modules`).

---

## Core Concepts and Technical Mechanisms

* **Deterministic `MCP` server debugger:** Tests tools, resources, prompts, OAuth flows, and transports against live `MCP` servers.
* **Four-surface package layout:** Exposes the default Web SPA, `--cli` automation mode, Ink `--tui`, and the persistent `mcpdo` daemon CLI from `@modelcontextprotocol/inspector`.
* **Shared `@inspector/core` alias:** Resolves shared runtime dependencies from `core/` while each surface under `clients/` keeps an isolated dependency tree.
* **Isolated client directories:** Separates presentation and CLI stacks across `clients/web/`, `clients/cli/`, `clients/tui/`, and `clients/mcpdo/` without an npm workspace.
* **Split `--config` and `--catalog` flags:** Separates local server launch definitions from catalog entries in the `v2/main` release line.
* **Legacy `v1` release branch:** Keeps v1 maintenance on `v1/main` under the `@v1-latest` dist-tag while active work targets `v2/main` and `main`.
* **Persistent `mcpdo` daemon CLI:** Maintains live server connections in a background daemon so `npx -p @modelcontextprotocol/inspector mcpdo --help` serves repeated calls.
* **Plaintext secret fallback path:** Uses the OS keychain via `libsecret` when available and writes unencrypted tokens and `env:` pairs to `~/.mcp-inspector/secrets.json` when absent.
* **Strict patched Node floor:** Requires Node `^22.23.4 || ^24.22.1 || >=26.12.1` and enforces static checks via `eslint.config.js`, `knip.jsonc`, `tsconfig.base.json`, and `vitest.shared.mts`.
* **OAuth metadata validation:** Checks OAuth resource and authorization endpoints under `RFC 8707` and `RFC 9728` across `stdio` and remote transports.
* **Built-in conformance assets:** Bundles protocol schemas, fixtures, agent skills, and migration guides inside `specification/`, `test-servers/`, `skills/`, `docs/secret-storage.md`, and `docs/v1-to-v2-migration.md`.

```mermaid
flowchart LR
    Pkg["@modelcontextprotocol/inspector (Node 22/24/26)"] --> Web["Web SPA (Vite + React + Mantine)"]
    Pkg --> Cli["--cli (CI / Automation)"]
    Pkg --> Tui["--tui (Ink)"]
    Pkg --> Do["mcpdo (Experimental Daemon CLI)"]
    Web --> Key["OS Keychain or Plaintext secrets.json Fallback"]
```

---

## Release Notes and Feature Evolution

* **`2.20.0` (`2026-12-18`, pushed `2026-12-21`, `11,534` stars, `1,623` forks, `Apache-2.0` transitioning from `MIT`):** Mature v2 line splitting `--config` vs `--catalog`, shipping Web/CLI/TUI/`mcpdo`, strict patched Node engine floors, and explicit secret-storage fallback warnings.

---

## Application Settings, Keybindings, and Configuration Schema

* **Secret storage:** Stores OAuth tokens, client secrets, and stdio `env:` values in OS keychain or fallback `~/.mcp-inspector/secrets.json`.
* **Project structure:** Splits code across `core/`, `clients/web/`, `clients/cli/`, `clients/tui/`, `clients/mcpdo/`, `specification/`, and `test-servers/`.
* **Static analysis:** Uses `eslint.config.js`, `knip.jsonc`, `tsconfig.base.json`, and `vitest.shared.mts`.

---

## Developer Workflow Analysis

1. **Launch Web inspector:** Engineer runs `npx @modelcontextprotocol/inspector` to open the Vite/React debugging UI.
2. **Run deterministic CI checks:** Operator runs `npx @modelcontextprotocol/inspector --cli` for scriptable automation and agent feedback loops.
3. **Debug interactively in terminal:** Developer runs `--tui` (Ink) or connects once with `mcpdo` to issue repeated commands via its local daemon.
4. **Harden headless secret storage:** Operator checks `docs/secret-storage.md` to avoid unencrypted `~/.mcp-inspector/secrets.json` in SSH or container sessions.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Node.js runtime plus Vite/React/Ink UI stack exceeds static Rust binary baseline).
* **GitHub traction:** `11,534` stars, `1,623` forks, and `14` open issues on `modelcontextprotocol/inspector` (`Apache-2.0` transitioning from `MIT`), release `2.20.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Silent plaintext fallback risk:** On headless Linux, SSH, Termux, and containers without Secret Service, Inspector falls back to unencrypted `~/.mcp-inspector/secrets.json`.
* **Large Node dependency surface:** Combining Vite, React, Mantine, Ink, and Node backend expands transitive npm supply-chain exposure.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21` (note v2 pins patched Node `^22.23.4 || ^24.22.1 || >=26.12.1`).
* **User pain points:** Separate `node_modules` per client (not an npm workspace), v1-to-v2 flag migration churn, and Node version requirements.

---

## Architectural Trade-offs and Limitations

* **Node/npm runtime weight vs static Rust:** Running `npx` with patched Node 22/24/26 plus Vite/React/Ink is far heavier than embedding `MCP` inspection inside `srx mcp`.
* **Fail-open secret fallback:** Falling back to unencrypted JSON files violates Sharbh's fail-closed `ADR-0007` security posture.
* **Standalone debugger vs integrated ADE:** Lacks unified `Cedar` grant testing, `srx-audit.db` wave receipts, and native CoW worktree isolation.

---

## SWOT Analysis

* **Strengths:** Official deterministic `MCP` debugger (`11,534` stars, `2.20.0`), multi-mode Web/CLI/TUI/`mcpdo` UX, low open-issue count (`14`), and transparent secret-storage docs.
* **Weaknesses:** Unencrypted `secrets.json` fallback in headless environments, heavy Node/Vite/React/Ink runtime, and separate per-client `node_modules` trees.
* **Opportunities:** Validates embedding a persistent `mcpdo`-style session CLI, scriptable CI mode, and interactive TUI inspector directly inside `srx mcp`.
* **Threats:** Native single-binary Rust `MCP` tooling removes Node version pinning and plaintext secret fallback risks entirely.

---

## Competitive Positioning and TCO

| Dimension | MCP Inspector (`2.20.0`) | Sharbh `srx mcp` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` (from `MIT`) | Clean-room `MIT` core |
| Runtime stack | Node `22/24/26` + Vite/React/Ink | Static Rust `srx` / `srxd` |
| Headless secret fallback | Unencrypted `secrets.json` | Fail-closed OS keyring / in-memory only |
| Persistent connection CLI | Experimental `mcpdo` daemon | Native `srxd` IPC daemon |
| Policy testing | Protocol inspection only | Integrated `Cedar` grant dry-run |
| Audit trail | Local UI state | Append-only `srx-audit.db` receipts |

* **Operational TCO:** Building `MCP` inspection directly into `srx mcp` eliminates patched Node runtime drift and closes the headless plaintext secret fallback.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **MCP server engineer:** Wants deterministic CLI/TUI/Web inspection of tools, resources, prompts, and OAuth flows during server development.
* **CI operator:** Wants a scriptable command-line `MCP` check that fails fast on schema errors without spinning up a browser.
* **Security team:** Needs fail-closed secret handling in headless SSH and container sessions with zero unencrypted JSON token files.
* **Switching costs:** Low; `--config` and `--catalog` server definitions translate directly into `.srx/` `MCP` server entries.

---

## STRIDE Threat Model

| Category | Risk in MCP Inspector (`2.20.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured OAuth client hits untrusted endpoint | Strict `RFC 8707`/`RFC 9728` metadata checks |
| **Tampering** | Compromised npm package alters local `mcpdo` daemon | Pure-Rust static binary + `cargo deny` |
| **Repudiation** | Ad-hoc manual test calls lack signed audit history | Append-only `srx-audit.db` `MCP` call receipts |
| **Information Disclosure** | Headless fallback writes plaintext `secrets.json` | Fail-closed keyring or encrypted memory-only vault |
| **Denial of Service** | Stuck stdio server hangs inspection session | Hard per-call timeouts and cancel signals in `srxd` |
| **Elevation of Privilege** | Test stdio server executes with full host user env | `Landlock`/`Seatbelt`/`Cedar` sandboxed test mode |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Headless Linux lacks Secret Service | Plaintext OAuth tokens written to disk | Critical | Keyring probe | Fail closed or keep ephemeral in-memory only |
| Unpatched local Node version | Incompatible runtime or CVEs | Medium | Engine check | Ship zero-Node static Rust `srx` binary |
| Untrusted stdio server reads env secrets | Credential leak during inspection | High | Env allowlist check | Strip ambient env; inject scoped creds via proxy |
| Schema drift between `v1` and `v2` flags | Broken CI automation scripts | Low | Contract test | Pin deterministic `srx mcp` CLI flags |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `MCP` server developers, QA engineers, and CI operators who inspect tools, resources, prompts, and OAuth flows across live servers. |
| **Positioning & Messaging** | Official deterministic `MCP` debugger (`modelcontextprotocol/inspector`) that unites Web SPA, `--cli`, `--tui`, and `mcpdo` daemon modes in one package. |
| **Distribution & Acquisition Channels** | Official Model Context Protocol GitHub (`11,534` stars, `1,623` forks, `2.20.0`), `npx @modelcontextprotocol/inspector`, `modelcontextprotocol.io` docs, and `skills/`. |
| **Pricing, Packaging & Monetization** | Free open-source developer tool (`Apache-2.0` transition from `MIT`, GitHub SPDX `NOASSERTION`). Commercial tier is absent (`Undisclosed` project budget). |
| **Sales Motion & Adoption Loop** | Zero-setup `npx` launch opens the Vite/React/Mantine Web UI. Developers then adopt `--cli` for CI checks and `mcpdo` for persistent sessions. |
| **Ecosystem, Partnerships & Moats** | Official protocol stewardship, shared `specification/` and `test-servers/` conformance assets, and a low backlog (`14` open issues). |
| **Retention, Expansion & Risks** | Retention weakens on strict Node floors (`^22.23.4`, `^24.22.1`, `>=26.12.1`), non-workspace per-client `node_modules`, and plaintext `~/.mcp-inspector/secrets.json` fallback. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target SSH, container, and headless Linux CI teams hit by Node version mismatches or fail-open `~/.mcp-inspector/secrets.json` credential leaks.
* **Migration and proof-of-value:** Import `--config` and `--catalog` server entries into `.srx/`. Run `srx mcp` inside `srxd` with OS keyring custody, `ByoProxyInjected` auth, `Cedar` dry-runs, and `srx-audit.db` receipts (`ADR-0007`).
* **Counter-messaging:** Ship one static `MIT` Rust binary that inspects `MCP` schemas and `Cedar` grants together with zero Node runtime and zero plaintext token files.

---

## How Sharbh Surpasses or Uses This

### What Makes MCP Inspector Effective Today

* Sets the gold standard (`11,534` stars, `2.20.0`) for deterministic `MCP` server testing across Web, `--cli`, `--tui`, and the persistent `mcpdo` connection daemon while documenting headless secret-storage caveats honestly.

### How Sharbh Outperforms or Uses It

* **Zero-Node static binary:** Replaces Vite/React/Mantine/Ink and strict Node version floors with fast native `srx mcp` inspection commands backed by `srxd`.
* **Fail-closed secret custody:** Eliminates unencrypted `~/.mcp-inspector/secrets.json` fallbacks on SSH, Termux, and containers (`ADR-0007`).
* **Policy-aware testing:** Tests `MCP` schemas alongside `Cedar` grant policies, `ByoProxyInjected` auth, and `srx-audit.db` receipts in one tool.

### Structural Weaknesses Sharbh Refuses to Inherit

* Fail-open unencrypted JSON secret fallback in headless environments.
* Heavy Node.js, Vite, React, Mantine, and Ink runtime dependencies.
* Separate non-workspace `node_modules` installs across four client surfaces.

---

## Primary Sources

* [modelcontextprotocol/inspector Repository (Apache-2.0 / MIT transition)](https://github.com/modelcontextprotocol/inspector)
* [MCP Inspector Documentation](https://modelcontextprotocol.io/docs/2026-07-28/tools/inspector)
* [modelcontextprotocol/inspector Releases (`2.20.0`)](https://github.com/modelcontextprotocol/inspector/releases)
* [modelcontextprotocol/inspector Issues](https://github.com/modelcontextprotocol/inspector/issues)

---

## Cross-References

* [MCP Protocol Dossier](../mcp/README.md)
* [GitHub MCP Server Dossier](../github-mcp-server/README.md)
* [Official MCP Registry Dossier](../official-mcp-registry/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
