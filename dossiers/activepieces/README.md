# Activepieces

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [activepieces/activepieces](https://github.com/activepieces/activepieces) *(`activepieces.com`)*
* **Access & License:** Split: **`MIT Expat`** + **`packages/ee/` & `packages/server/api/src/app/ee` proprietary Enterprise license** *(GitHub SPDX `NOASSERTION`)*
* **Language / Stack:** **TypeScript** workflow automation monorepo (`280+` / `~400` npm "pieces" exposed as MCP servers, `Dockerfile`, `Dockerfile.worker`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Activepieces** (`activepieces/activepieces`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `activepieces/activepieces` | SPDX `NOASSERTION` | release `0.95.0` | stars `26,233` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local piece development and worker scripts inside TypeScript/npm monorepo. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Browser-served automation builder only. |
| **IDE** | Partial | Exposes community pieces as MCP servers consumable by Claude Desktop, Cursor, and Windsurf. |
| **Web** | Full | No-code visual flow builder with Chat Interface and Form triggers (`activepieces.com`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Misleading README green badge vs. root `LICENSE`:** README displays an `MIT` badge, while GitHub SPDX reports `NOASSERTION` because root `LICENSE` explicitly carves out `packages/ee/` and `packages/server/api/src/app/ee` under a separate proprietary `packages/ee/LICENSE`.
* **Automatic piece-to-MCP exposure:** Every TypeScript npm piece (`280+` cited in README, `~400` in GitHub description) is exposed automatically as an MCP server for external AI IDEs.
* **Human-in-the-loop primitives:** Models delays and approval pauses directly as composable pieces alongside chat and form input triggers.
* **Worker and agent repo layout:** Ships `Dockerfile`, `Dockerfile.worker`, `.mcp.json`, `.zap`, `.agents`, `.claude`, `.cursor`, `AGENTS.md`, and `CLAUDE.md`.

---

## Core Concepts and Technical Mechanisms

* **Type-safe TypeScript piece packages:** Activepieces packages each SaaS connector as a typed `TypeScript` `npm` module with local hot reload (`npmjs.com`).
* **Unified `MCP` server exposure:** The runtime converts enabled connectors into `MCP` endpoints for Claude Desktop, Cursor, and Windsurf clients.
* **Human-in-the-loop pause primitives:** Flows model approval waits and timed delays as composable pieces alongside Chat and Form triggers.
* **Split control and worker containers:** `Dockerfile` runs the control plane while `Dockerfile.worker` executes isolated background step workers.
* **Monorepo environment and registry config:** Local development uses `.env.dev`, `.env.example`, `.devcontainer/`, and `.verdaccio/` for private package checks.
* **Agent and MCP workspace manifests:** Repository automation ships `.mcp.json`, `.zap/`, `.agents/`, `.claude/`, `.cursor/`, `AGENTS.md`, and `CLAUDE.md`.
* **Quality and spellcheck tooling:** Repository CI checks text rules through `.typos.toml` across `TypeScript` and documentation paths.
* **Enterprise carve-out directories:** Proprietary governance and custom brand modules live in `packages/ee/` and `packages/server/api/src/app/ee` under `packages/ee/LICENSE`.
* **Root license mismatch:** README shows an `MIT` badge, but root `LICENSE` declares `NOASSERTION` SPDX due to proprietary `packages/ee/` exclusions.
* **Community npm supply-chain surface:** Roughly 60% of 280 to 400 connectors come from community `npm` packages loaded in `Node.js` workers.
* **Clean-room Sharbh replacement target:** Sharbh builds pure-Rust `srx-mcp` and `srx-orch` under uniform `MIT` and avoids `Node.js` `MIT Expat` splits.
* **Policy-gated plugin isolation:** Sharbh runs extensions inside `WASI 0.3` `srx-sandbox` boundaries with `Cedar` rules, `ByoProxyInjected` secrets, and `srx-audit.db` receipts (`ADR-0007`).
* **Why Sharbh disqualifies it:** Non-uniform `MIT Expat` plus proprietary `packages/ee/` directories violate `AGENTS.md` Section 1; Sharbh prohibits code, template, or runtime linkage.

```mermaid
flowchart LR
    Pieces["TypeScript npm Pieces (280-400)"] --> Mcp["Auto-Exposed MCP Servers"]
    Mcp --> Ides["Claude Desktop / Cursor / Windsurf"]
    Pieces --> Flow["Activepieces 0.95.0 (MIT + EE Split)"]
    Flow --> Worker["Dockerfile.worker + Chat/Form Triggers"]
```

---

## Release Notes and Feature Evolution

* **`0.95.0` (`2026-12-14`, pushed `2026-12-21`, `26,233` stars, `4,715` forks, `NOASSERTION` split license):** Active Zapier/`n8n` alternative scaling its TypeScript npm piece-to-MCP catalog (`~400` MCP servers), human-in-the-loop approval pieces, and split `MIT`/`EE` monorepo.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `Dockerfile`, `Dockerfile.worker`, `.mcp.json`, `.env.dev`, `.env.example`, `.devcontainer/`, `.verdaccio/`, `.zap/`, `.agents/`, `.claude/`, `.cursor/`, `.typos.toml`, `AGENTS.md`, and `CLAUDE.md`.
* **License carve-out paths:** `packages/ee/` and `packages/server/api/src/app/ee` governed by `packages/ee/LICENSE`.

---

## Developer Workflow Analysis

1. **Author or install piece:** Developer writes a typed TypeScript npm package with local hot reloading or enables community pieces from `npmjs.com`.
2. **Expose as MCP server:** Platform automatically serves enabled pieces as MCP endpoints for AI coding assistants.
3. **Wire flow and approvals:** Team builds no-code flows combining Chat/Form triggers, AI pieces, and human-in-the-loop approval steps.
4. **Self-host or deploy:** Operator launches `Dockerfile` + `Dockerfile.worker` in Docker or a network-gapped environment.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Node.js/TypeScript server + worker container stack; excluded from runtime adoption).
* **GitHub traction:** `26,233` stars, `4,715` forks, and `1,009` open issues on `activepieces/activepieces` (`NOASSERTION` split license), release `0.95.0`.

---

## Security Posture, CVEs, and User Pain Points

* **License-badge ambiguity:** README displays a green `MIT` badge while root `LICENSE` carves out `packages/ee/` under a proprietary enterprise license — a classic compliance trap for naive scrapers.
* **Massive npm piece supply chain:** Loading hundreds of community-contributed npm packages (`60%` community-authored) widens Node.js dependency and execution-sandbox attack surfaces.
* **CVEs and advisories:** Always verify `activepieces` worker isolation and auth advisories in NVD before running untrusted community pieces in production.
* **User pain points:** `1,009` open issues; split `MIT`/`EE` monorepo boundary; heavy TypeScript/Node/Docker stack for local agent workflows.

---

## SWOT Analysis

* **Strengths:** Smart piece-to-MCP unification (`26,233` stars, `0.95.0`), strong TypeScript DX with hot reload, `~400` MCP-exposed integrations, and human-in-the-loop primitives.
* **Weaknesses:** Split proprietary `packages/ee/` license carve-out behind an `MIT` README badge, `1,009` open issues, and broad community npm supply chain.
* **Opportunities:** Validates designing Sharbh's `srx-mcp` so every typed first-party tool automatically becomes an auditable, policy-gated MCP server endpoint.
* **Threats:** Uniform `MIT`/`Apache-2.0` pure-Rust MCP ecosystems remove both Node.js dependency bloat and enterprise-directory licensing hazards.

---

## Competitive Positioning and TCO

| Dimension | Activepieces (`0.95.0`) | Sharbh `srx-mcp` + `srx-orch` Target |
| --- | --- | --- |
| Primary license | Split: `MIT Expat` + `packages/ee/` proprietary | Uniform clean-room **`MIT`** core |
| Runtime stack | TypeScript / Node.js / npm + Docker | Pure-Rust static binary (`srx`) |
| Extension model | Community npm pieces (`280–400`) | Audited Rust crates + `WASI 0.3` plugins |
| MCP exposure | Automatic piece-to-MCP server | First-party `srx-mcp` with `Cedar` gates |
| Secret custody | `.env` / platform DB credentials | OS keyring + `ByoProxyInjected` |
| Worker isolation | `Dockerfile.worker` container | Sub-ms OS `srx-sandbox` / `Tier1MicroVm` |

* **Operational TCO:** Uniform `MIT` core licensing and `WASI`/Rust sandboxing eliminate both proprietary-EE legal audits and sprawling npm runtime patch cycles.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Automation engineer:** Wants one typed plugin format that works inside both visual workflows and external MCP-compatible IDEs.
* **Ops / business team:** Wants self-hosted Zapier-style approval flows with chat and form triggers inside a private network.
* **Compliance / security reviewer:** Wants unambiguous single-license SPDX status and strict isolation around community-contributed connectors.
* **Switching costs:** Low for MCP consumers because MCP is an open wire protocol; high for organizations tied to proprietary `packages/ee/` features.

---

## STRIDE Threat Model

| Category | Risk in Activepieces (`0.95.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Malicious community npm piece mimics official tool | Enforce signed plugins + `WASI 0.3` capabilities |
| **Tampering** | Proprietary `packages/ee/` code copied into `MIT` repo | Strict `Disqualified` license gate |
| **Repudiation** | Unlogged MCP invocation across external clients | Record every call and receipt in `srx-audit.db` |
| **Information Disclosure** | Community piece reads `.env` or sibling tokens | Inject scoped secrets via `ByoProxyInjected` |
| **Denial of Service** | Runaway flow loop or npm worker leak exhausts RAM | Cap steps, memory, and CPU inside `srx-sandbox` |
| **Elevation of Privilege** | Arbitrary JS piece escapes worker container | Isolate plugins in capability-less `WASI 0.3` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Developer copies `packages/ee/` file under `MIT` badge | License violation | Critical | Clean-room + SPDX audit | Mark `Disqualified`; verify root `LICENSE` always |
| Compromised community npm piece steals creds | Supply-chain breach | Critical | Package hash + sandbox | Prefer `WASI 0.3` capability-scoped plugins |
| Flow loops without approval gate | Unintended external writes | High | Policy gate | Require `Cedar` approval for side effects |
| Heavy Node/Docker stack degrades laptop | Poor local UX | Medium | RSS benchmark | Ship pure-Rust static binary (`srx`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Ops teams, automation engineers, and AI builders who want self-hosted Zapier/`n8n` flows plus MCP-exposed SaaS connectors. |
| **Positioning & Messaging** | Open-ecosystem TypeScript workflow builder (`0.95.0`) that turns `280+` (`~400`) npm pieces into MCP servers for Claude Desktop, Cursor, and Windsurf. |
| **Distribution & Acquisition Channels** | GitHub (`activepieces/activepieces`, `26,233` stars, `4,715` forks), `activepieces.com` cloud/docs, `npmjs.com` hot-reload piece registry, and `Dockerfile`/`Dockerfile.worker` images. |
| **Pricing, Packaging & Monetization** | Open-core split: `MIT Expat` community core alongside proprietary Enterprise features (`packages/ee/`, `packages/server/api/src/app/ee`, `Undisclosed` paid EE pricing; GitHub SPDX `NOASSERTION`). |
| **Sales Motion & Adoption Loop** | Free self-hosted Docker or `activepieces.com` start, rapid community piece creation (`60%` community-built), MCP IDE attach, and paid `packages/ee/` governance upgrades. |
| **Ecosystem, Partnerships & Moats** | Large TypeScript connector catalog (`~400` pieces) and automatic piece-to-MCP exposure create connector gravity across external AI IDEs. |
| **Retention, Expansion & Risks** | Embedded approval flows and npm pieces create stickiness; misleading `MIT` badge vs `packages/ee/` carve-out, `1,009` open issues, Node/Docker footprint, and npm supply-chain exposure slow regulated buyers. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Target compliance reviewers and developers burned by `NOASSERTION` `MIT`/`packages/ee/` license splits and community npm credential exposure.
* **Migration to `MIT` pure-Rust crates:** Rebuild typed tool-to-MCP exposure inside `MIT` `srx-mcp` and `srx-orch`. Run extensions as capability-scoped `WASI 0.3` plugins in `srx-sandbox` with `ByoProxyInjected` secrets and `Cedar` gates (`ADR-0007`).
* **Auditability & governance messaging:** Contrast Sharbh's uniform `MIT` single-binary footprint and signed `srx-audit.db` tool receipts against Docker/Node sprawl and proprietary `ee/` directories.

---

## How Sharbh Surpasses or Uses This

### What Makes Activepieces Effective Today

* Proved the power of turning one typed plugin framework (`26,233` stars, `0.95.0`) into `280–400` automatically exposed MCP servers with built-in human-in-the-loop approval primitives.

### How Sharbh Outperforms or Uses It

* **Strict `Disqualified` boundary:** Excludes Activepieces from code, prompt, template, schema, and runtime linkage because its monorepo splits `MIT Expat` code with proprietary `packages/ee/` files.
* **Clean-room `MIT` MCP unification:** Carries the "one tool definition, automatic MCP exposure" pattern into pure-Rust `srx-mcp` backed by `WASI 0.3` capability sandboxes and `Cedar` policies.
* **Zero npm supply-chain risk:** Eliminates hundreds of community Node.js packages from Sharbh's core runtime.

### Structural Weaknesses Sharbh Refuses to Inherit

* Split proprietary `packages/ee/` directories hidden behind an `MIT` README badge.
* Massive community npm dependency surface with ambient credential exposure.
* Heavy TypeScript/Node.js + multi-Dockerfile footprint for local automation.

---

## Primary Sources

* [activepieces/activepieces Repository (Split MIT / Proprietary EE)](https://github.com/activepieces/activepieces)
* [Activepieces Root `LICENSE`](https://github.com/activepieces/activepieces/blob/main/LICENSE)
* [Activepieces Releases](https://github.com/activepieces/activepieces/releases)
* [Activepieces Official Documentation](https://www.activepieces.com/docs)

---

## Cross-References

* [n8n Dossier](../n8n/README.md)
* [AutoGPT Dossier](../autogpt/README.md)
* [Langflow Dossier](../langflow/README.md)
* [Dify Dossier](../dify/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
