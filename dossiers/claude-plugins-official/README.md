# Claude Plugins Official

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [anthropics/claude-plugins-official](https://github.com/anthropics/claude-plugins-official) | [Claude Plugins Docs](https://code.claude.com/docs/en/plugins)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Markdown / JSON / Python** plugin manifests (`.claude-plugin/plugin.json`, `.mcp.json`, `agents/`, `plugins/`, `external_plugins/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Claude Plugins Official** (`anthropics/claude-plugins-official`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/claude-plugins-official` | SPDX `Apache-2.0` | stars `50,338` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs via `/plugin install <name>@claude-plugins-official` inside Claude Code CLI. |
| **TUI** | Partial | Interactive browsing via `/plugin > Discover` in the terminal UI. |
| **Desktop GUI** | Partial | Third-party submissions are served across Claude products from `claude.ai/directory/manage`. |
| **IDE** | Partial | Plugins extend Claude Code sessions used inside editor integrations. |
| **Web** | Partial | Marketplace directory management moved to hosted `claude.ai/directory/manage`. |
| **Mobile** | None | Not a standalone mobile app. |
| **Tablet** | None | Not a standalone tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Immutable slug policy:** Plugin folder names cannot change silently; UI label updates use `displayName`, and unavoidable renames require a `renames` entry in `.claude-plugin/marketplace.json`.
* **Governance transition:** Repository checks cover Anthropic's own `/plugins` folder; third-party plugin submissions moved off GitHub to `claude.ai/directory/manage`.
* **Legacy external directory:** Top-level `external_plugins/` remains during transition while `.claude-plugin/marketplace.json` shrinks to Anthropic-maintained plugins.

---

## Core Concepts and Technical Mechanisms

* **Canonical plugin anatomy:** Standardizes each package around `.claude-plugin/plugin.json` for required metadata, optional `.mcp.json` server lists, and optional `agents/` specs.
* **Marketplace registry ledger:** Indexes Anthropic-owned entries inside `.claude-plugin/marketplace.json` under the permissive `Apache-2.0` catalog license.
* **Auto-migrating rename ledger:** Maps legacy identifiers inside the top-level `renames` field of `.claude-plugin/marketplace.json` so upgrades keep existing installs intact.
* **Decoupled display vs slug identity:** Keeps plugin folder slugs immutable for lockfiles while `displayName` updates human-facing labels.
* **Anthropic-owned plugin directory:** Retains first-party packages inside `plugins/` in Git while third-party review shifts off GitHub.
* **Legacy external transition folder:** Preserves `external_plugins/` temporarily while third-party entries migrate out of Git into `claude.ai/directory/manage`.
* **Slash-command installation flow:** Installs official entries inside Claude Code via `/plugin install` with the `@claude-plugins-official` scope.
* **Interactive discovery surface:** Browses catalog listings inside the terminal UI through `/plugin > Discover` or the hosted directory portal.
* **MCP subprocess attachment:** Attaches `stdio` or remote `MCP` tool servers declared in `.mcp.json` directly into the active session.
* **Subagent prompt packaging:** Bundles reusable subagent specifications inside `agents/` alongside the plugin manifest.
* **Rolling branch distribution:** Publishes updates directly on `main` without tagged SemVer releases or cryptographic lockfile digests.
* **Sharbh Interop boundary:** Imports compatible manifests read-only into `SKILL.md`, `srx-mcp`, or `WASI 0.3` packages guarded by `Cedar`, `srx-sandbox`, `ByoProxyInjected`, and `srx-audit.db` (`ADR-0007`).

```mermaid
flowchart LR
    Repo["claude-plugins-official (Apache-2.0)"] --> Core["plugins/ (Anthropic-Owned)"]
    Repo --> Ext["external_plugins/ (Phasing Out)"]
    Portal["claude.ai/directory/manage (3rd-Party Portal)"] --> Clients["Claude Products"]
    Core --> Pkg[".claude-plugin/plugin.json + .mcp.json + agents/"]
    Pkg --> Market[".claude-plugin/marketplace.json (renames map)"]
    Market --> Install["/plugin install @claude-plugins-official"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-12-18`, no GitHub release tag, `50,337` stars, `5,383` forks, `Apache-2.0`):** Active official plugin catalog shifting third-party submissions to `claude.ai/directory/manage` and narrowing `.claude-plugin/marketplace.json` to Anthropic's internal `/plugins` while introducing immutable plugin names plus `renames` migration entries.

---

## Application Settings, Keybindings, and Configuration Schema

* **Required manifest:** `<plugin>/.claude-plugin/plugin.json` declares plugin metadata and immutable identifier.
* **Optional MCP file:** `<plugin>/.mcp.json` attaches stdio or remote MCP tool definitions scoped to the plugin.
* **Optional agent specs:** `<plugin>/agents/` stores reusable subagent prompt definitions.
* **Marketplace registry:** `.claude-plugin/marketplace.json` lists official entries plus `renames` mappings for legacy install upgrades.
* **No unified version pin:** Repository publishes rolling commits on `main` without SemVer release tags.

---

## Developer Workflow Analysis

1. **Discover plugin:** Developer browses `/plugin > Discover` or searches `claude.ai/directory/manage`.
2. **Install official plugin:** Developer executes `/plugin install <plugin-name>@claude-plugins-official`.
3. **Load manifest and MCP:** Runtime reads `.claude-plugin/plugin.json`, attaches `.mcp.json` servers, and registers `agents/` definitions.
4. **Upgrade across renames:** Marketplace `renames` map transparently migrates legacy plugin slugs on update.

---

## Empirical Metrics and Benchmarks

* **Adoption scale:** `50,337` stars and `5,383` forks on `anthropics/claude-plugins-official` (`Apache-2.0`), with `1,391` open issues.
* **Runtime footprint:** Catalog metadata only; actual overhead depends on each installed MCP server or subprocess plugin.

---

## Security Posture, CVEs, and User Pain Points

* **Centralized review drift:** Moving third-party plugins to `claude.ai/directory/manage` reduces public GitHub audit transparency for external code and `.mcp.json` commands.
* **Unpinned rolling `main`:** Lack of tagged SemVer releases hinders deterministic pinning and supply-chain attestation.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,391` open issues reflect submission bottlenecks and transition confusion between GitHub PRs and the hosted directory portal.

---

## Architectural Trade-offs and Limitations

* **Vendor-scoped format:** Ties plugin packaging tightly to `.claude-plugin/` filenames and Claude Code slash commands rather than open `WASI` components.
* **No runtime capability sandbox:** `.mcp.json` launches arbitrary external commands unless the host harness applies OS sandboxing and policy gates.
* **Centralized portal lock-in:** Third-party marketplace visibility depends on a proprietary vendor review portal.

---

## SWOT Analysis

* **Strengths:** Massive ecosystem gravity (`50,337` stars), clean minimal directory layout (`plugin.json`, `.mcp.json`, `agents/`), immutable slug discipline, and `renames` migration map (`Apache-2.0`).
* **Weaknesses:** Zero GitHub release tags, centralized hosted third-party submission portal, `1,391` open issues, and no built-in cryptographic signing or `WASI` sandbox.
* **Opportunities:** Sharbh can offer a read-only `Interop` manifest importer that maps `.claude-plugin` metadata into CAS-pinned, `Cedar`-gated Sharbh extensions (`ADR-0007`).
* **Threats:** Vendor marketplace lock-in and unreviewed third-party `.mcp.json` entries create supply-chain exposure if loaded without fail-closed policy.

---

## Competitive Positioning and TCO

| Dimension | Claude Plugins Official (`main`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Distribution model | Hosted portal + GitHub `main` | Signed `WASI 0.3` / OCI / Git CAS pins |
| Rename handling | Top-level `renames` map | Immutable CAS digest + alias ledger |
| Execution sandbox | Host MCP subprocesses | Default-deny `Cedar` + `Landlock`/`Seatbelt` |
| Release pinning | No SemVer release tags | SSH-signed SemVer + lockfile digests |
| Cross-vendor scope | Claude products only | Open `MCP`, `ACP`, `AGENT` interop |

* **Operational TCO:** Pinning exact digests and enforcing `Cedar` policies cuts supply-chain triage and broken-upgrade incidents.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Plugin operator:** Wants one-command discovery and reliable updates that survive upstream plugin renames.
* **Plugin engineer:** Wants clear minimal packaging rules (`plugin.json`, `.mcp.json`, `agents/`) and immutable IDs.
* **Enterprise security team:** Wants signed, pinned, auditable plugin artifacts instead of rolling `main` branches.
* **Switching costs:** Low; `.mcp.json` and Markdown agent definitions convert cleanly to Sharbh `SKILL.md` and `srx-mcp` manifests.

---

## STRIDE Threat Model

| Category | Risk in Claude Plugins Official | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Lookalike plugin names or silent renames | Cryptographic publisher signing + immutable IDs |
| **Tampering** | Rolling `main` commits mutate installed tools | CAS SHA-256 lockfiles + `sigstore` verification |
| **Repudiation** | Missing public review log on hosted portal | Local `srx-audit.db` install receipts |
| **Information Disclosure** | `.mcp.json` subprocess reads host env vars | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded plugin MCP server spawns | Per-plugin resource and timeout caps |
| **Elevation of Privilege** | Arbitrary shell commands inside `.mcp.json` | Fail-closed `Cedar` approval + OS sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Plugin renamed without migration map | Broken team configs | Low | Missing plugin ID error | Support immutable IDs + `renames` ledger |
| Untrusted `.mcp.json` runs arbitrary code | Workstation compromise | High | Unsigned manifest warning | Default-deny external MCP until approved |
| Upstream repo moves plugins to portal | Broken GitHub automation | Medium | Missing folder / 404 check | Pin local mirror / lockfile digests |
| Unpinned `main` update breaks tool schema | Silent agent failures | Medium | Schema diff gate | Require SemVer/digest pinning in lockfile |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Claude Code users and third-party tool vendors who distribute, discover, and install `.claude-plugin` and `.mcp.json` packages. |
| **Positioning & Messaging** | Official curated registry pairs clean plugin anatomy (`plugin.json`, `.mcp.json`, `agents/`) with immutable slugs and safe `renames` upgrades. |
| **Distribution & Acquisition Channels** | High-gravity GitHub repo (`50,338` stars, `Apache-2.0`), `/plugin > Discover` TUI, and hosted `claude.ai/directory/manage`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` catalog (`$0`) designed to drive ecosystem stickiness across paid Claude plans (`Undisclosed` portal fees). |
| **Sales Motion & Adoption Loop** | Developers run `/plugin install <name>@claude-plugins-official`, load `.mcp.json` servers instantly, and adopt partner integrations. |
| **Ecosystem, Partnerships & Moats** | `50K+` star brand authority, centralized portal curation, and `marketplace.json` `renames` map anchor extensions to Claude products. |
| **Retention, Expansion & Risks** | Auto-migrated renames retain installs; untagged rolling `main` commits, `1,391` open issues, and opaque portal reviews hurt trust. |

### Sharbh Counter-GTM Playbook

* Support a read-only importer for `.claude-plugin/plugin.json` and `.mcp.json` manifests as optional `Interop` without coupling to `claude.ai/directory/manage`.
* Compile imported extensions into CAS-pinned `SKILL.md` or `WASI 0.3` packages guarded by `Cedar`, `srx-sandbox`, and `ByoProxyInjected` (`ADR-0007`).
* Keep Anthropic's portal optional while Sharbh ships SSH-signed SemVer lockfiles, alias ledgers inside `.srx/`, and `srx-audit.db` receipts under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Claude Plugins Official Effective Today

* Sets the de facto plugin packaging baseline (`plugin.json`, `.mcp.json`, `agents/`) across a `50K+`-star ecosystem.
* Solves long-term maintenance cleanly through immutable plugin slugs, `displayName` separation, and a top-level `renames` auto-migration map.

### How Sharbh Outperforms or Uses It

* **Read-only `Interop` importer:** Parses compatible `.claude-plugin/plugin.json` and `.mcp.json` manifests as optional `Interop` inputs without coupling Sharbh to Anthropic's hosted directory portal.
* **Immutable CAS pinning and `WASI 0.3`:** Upgrades rolling `main` installs and un-sandboxed subprocesses into signed, digest-pinned extensions gated by `Cedar` and `srx-sandbox` (`ADR-0007`).
* **Adopts immutable slug + `renames` ergonomics:** Keeps Sharbh plugin IDs stable while offering automatic alias upgrades inside `.srx/`. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Closing third-party submission transparency inside a proprietary hosted portal.
* Installing rolling, untagged `main` plugin branches without cryptographic verification.
* Treating `.mcp.json` subprocess commands as trusted by default.

---

## Primary Sources

* [anthropics/claude-plugins-official Repository (Apache-2.0)](https://github.com/anthropics/claude-plugins-official)
* [Claude Plugins Official Issues](https://github.com/anthropics/claude-plugins-official/issues)
* [Claude Plugins Official README](https://github.com/anthropics/claude-plugins-official/blob/main/README.md)
* [Claude Code Plugins Documentation](https://code.claude.com/docs/en/plugins)
* [Claude Directory Portal](https://claude.ai/directory/manage)

---

## Cross-References

* [Skill Catalogs Cluster](../skill-catalogs/README.md)
* [Agent Skills Dossier](../agent-skills/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
