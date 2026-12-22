# Endor Labs

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Endor Labs](https://www.endorlabs.com)
* **Access & License:** **Proprietary** commercial SaaS + `endorctl` CLI + **AURI** MCP server
* **Language / Stack:** Closed cloud analysis engine, Go CLI binary (`endorctl`), call-graph analyzers, MCP server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Endor Labs** (`endorlabs.com`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `endorlabs.com` (`endorctl` + AURI MCP + Full-Stack Reachability) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Go `endorctl` binary runs `init`, `scan`, `api list`, reachability, secret, and SCA checks locally and in CI. |
| **TUI** | None | No native full-screen interactive terminal interface ships upstream. |
| **Desktop GUI** | None | No standalone native desktop client ships upstream. |
| **IDE** | Native | Extensions and local **AURI** MCP server connect Cursor, Claude, Augment, VS Code, and IntelliJ. |
| **Web** | Commercial | Primary SaaS console renders reachability graphs, Agent Governance dashboards, and compliance reports. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No native TV client. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local `AURI` MCP server:** Runs free locally via `endorctl` or `npx` over `stdio` so coding agents inspect vulnerability context and fixes inside IDEs.
* **Agent Governance dashboard (paid add-on):** Inventories active coding agents, models, MCP servers, skills, and hooks with allow/deny lists.
* **Package Firewall:** Sits in front of public registries (`npm`, `PyPI`, `Maven`, `Cargo`, `Go`) to block malware and typosquats at install time.
* **Full-stack reachability:** Paid Core/Pro tiers extend call graphs across first-party code, transitive dependencies, and container OS layers.

---

## Core Concepts & Technical Mechanisms

Endor Labs applies function-level call-graph analysis to Software Composition Analysis (SCA), paired with **AURI** MCP security context, Agent Governance, and a Package Firewall.

* **Function-level reachability SCA:** Traces call graphs from first-party entry points into direct and transitive packages to filter unreachable CVEs.
* **Full-stack reachability:** Connects first-party code, OSS dependencies (`Cargo`, `npm`, `PyPI`, `Maven`, `Go`), and container OS layers (`apk`, `deb`, `rpm`).
* **Upgrade impact analysis:** Checks which dependency version bumps break actual call sites before opening pull requests.
* **Package Firewall:** Intercepts installs to block malware, typosquats, and policy violations prior to workspace entry.
* **AURI local MCP server:** Exposes security findings, code graphs, and suggested remediations directly to coding assistants over `stdio` MCP.
* **Agent Governance inventory:** Catalogs coding agents, models, MCP servers, skills, and hooks across enterprise teams with allow/deny controls.
* **`endorctl` CLI workflow:** Runs `endorctl init`, `endorctl scan`, and `endorctl api list` locally or inside CI/CD pipelines.
* **Dynamic-dispatch blind spots:** Static call graphs lose precision across reflection, FFI boundaries, procedural macros, plugin loaders, and runtime eval.
* **Honest 3-state verdict contrast:** Sharbh replaces binary `reachable`/`unreachable` labels with explicit `Reachable`, `ProvenUnreachable`, and `DynamicUnknown`.
* **Zero duplicate parse cost:** Sharbh computes reverse-reachability cones directly atop its existing `srx-index` `SCIP` symbol graph.

```mermaid
flowchart LR
    Code["First-Party Entry Points"] --> Index["srx-index SCIP Call Graph (Local Rust)"]
    Deps["Direct + Transitive Lockfiles"] --> Index
    Index --> Cone["Reverse-Reachability Cone"]
    Cone --> R["Reachable (Cedar Deny-Wins Block)"]
    Cone --> U["ProvenUnreachable"]
    Cone --> D["DynamicUnknown (FFI / Macro / Reflection)"]
```

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, proprietary):** Actively expands **AURI** agentic SDLC security atop `endorctl` and full-stack reachability.
* **AURI for Developers (free local tier):** Opened local MCP server and IDE scans to individual developers without an upfront enterprise contract.
* **Agent Governance & Package Firewall add-ons:** Added visibility and allow/deny controls for coding agents, skills, hooks, and MCP servers.
* **Tiered enterprise packaging:** Paid Core and Pro tiers layer multi-repo context graphs, audit-ready evidence, and compliance reporting per contributor/year.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `endorctl init` | CLI setup | Initializes project scanning config | Zero-config `srx-index` `SCIP` graph |
| `endorctl scan` | CLI / CI | Runs reachability, secret, and SCA scans | `srx-verify` local pure-Rust checks |
| `endorctl api list` | CLI query | Queries tenant security inventory | `srx-audit.db` local SQLite ledger |
| `AURI` MCP (`stdio`) | IDE bridge | Serves findings/fixes to coding agents | Native `srx-mcp` + `srx-index` queries |
| Agent Governance rules | Paid SaaS | Allow/deny agents, models, skills, MCPs | Built-in `Cedar` `AgentPolicyGate` |
| Package Firewall | Proxy | Blocks risky packages at install time | Host egress proxy + `osv-scanner` gate |

---

## Developer Workflow Analysis

1. **Workspace index reuse:** Sharbh reuses the live `srx-index` `SCIP` call graph with zero duplicate repository parsing or cloud upload.
2. **Reverse-reachability cone:** `srx-index` walks callers from entry points against offline advisory caches (`RustSec` / `OSV`) to locate affected symbols.
3. **3-state classification:** Vulnerable symbols receive `Reachable`, `ProvenUnreachable`, or `DynamicUnknown` (for FFI, proc-macros, reflection, and unresolved pointers).
4. **Policy gate enforcement:** `AgentPolicyGate` (`Cedar` deny-wins) blocks `Reachable` critical CVEs and routes `DynamicUnknown` findings to operator review receipts.

---

## Empirical Metrics and Benchmarks

* **Noise-reduction claim:** Public product reporting cites `90–95%` SCA false-positive reduction via function-level and container reachability (`Unmeasured` independently inside Sharbh CI).
* **Pricing disclosure:** Free Developer tier for local AURI MCP; Core/Pro/Enterprise tiers quoted per code contributor/seat per year (`Undisclosed` fixed public list price).
* **Call-graph overhead:** Local `endorctl` scan latency versus `srx-index` incremental `SCIP` reachability remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud dependency:** Full-stack reachability, multi-repo graphs, and compliance evidence require commercial SaaS tenants and CI upload tokens.
* **CVEs and advisories:** Proprietary closed-source SaaS/CLI with no public source audit; no major public `endorctl` NVD CVEs disclosed as of `2026-12-20`.
* **False-negative risk (pain point):** Binary `unreachable` labels hide real exploits when FFI, procedural macros, reflection, or dynamic dispatch break static graphs.
* **Duplicate local indexing (pain point):** External `endorctl` rebuilds AST/call graphs independently of the IDE's own symbol index, burning extra CPU and RAM.
* **Airgap blocker (pain point):** Full enterprise workflows fail offline without cloud tenant reachability.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong function-level and full-stack reachability vision; free local **AURI** MCP developer wedge; Agent Governance + Package Firewall; broad multi-language support. |
| **Weaknesses** | Proprietary closed SaaS/CLI (`endorctl`) excluded from `MIT` Sharbh; per-contributor/year pricing (`Undisclosed`); static dynamic-dispatch blind spots; duplicates IDE indexing; cloud-dependent enterprise features. |
| **Opportunities** | Building honest 3-state `SCIP` reverse-reachability directly inside `srx-index` delivers lower noise offline at `$0` seat cost. |
| **Threats** | High enterprise mindshare linking reachability strictly with commercial SaaS; growing native IDE ecosystems adding built-in security graphs. |

### Strategic Takeaways

* **SO:** Reuse Sharbh's existing `srx-index` `SCIP` call graph for zero-cost local reverse-reachability cones paired with `Cedar` `AgentPolicyGate`.
* **WO:** Enforce the 3-state verdict model (`Reachable`, `ProvenUnreachable`, `DynamicUnknown`) so opaque dynamic paths never hide live CVEs.
* **ST:** Keep all local reachability and Agent Governance checks working offline under `AirgapLocal` with zero vendor seat fees.
* **WT:** Never embed proprietary `endorctl` or launch unpinned `npx` MCP wrappers inside Sharbh defaults.

---

## Competitive Positioning and TCO

| Dimension | `Endor Labs` (`AURI` + `endorctl`) | `Syft` / `Grype` | `srx-index` + `srx-verify` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Free local AURI; paid SaaS/seat | `Apache-2.0` + feed terms | `MIT` (`$0`) | `MIT` core, `$0` seat fees |
| **Idle Footprint** | Go CLI + SaaS backend | Go CLI + local DB | Reuses live `SCIP` index | Zero duplicate parser pass |
| **Offline / Air-Gap** | Blocked for full-stack SaaS | Offline with cached DB | Fully offline advisory cache | `AirgapLocal` default |
| **Extensibility** | `AURI` MCP + enterprise policies | SPDX / CycloneDX / VEX | `Cedar` + `MCP` + `SARIF` | Unified 3-state reachability |
| **Governance / Risk** | Closed vendor lock-in | Separate feed terms | Full source auditability | `DynamicUnknown` honesty |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AppSec Lead** | Fix exploitable CVEs first without chasing unreachable alerts. | Commercial per-seat pricing and SaaS data residency reviews. | High if tied to multi-repo SaaS compliance reports. | Local `$0` `srx-index` `SCIP` reachability + `srx-audit.db`. |
| **AI Agent Developer** | Check dependency risk before accepting agent upgrades. | Unpinned `npx` MCP launchers and cloud logins slow flow. | Low; standard `stdio` MCP boundary. | Built-in local reachability inside `AgentPolicyGate`. |
| **Regulated Engineer** | Prove why a flagged CVE is safe or needs review. | Binary `unreachable` labels break under FFI/macro audits. | Moderate; exporting custom evidence bundles. | Explicit `DynamicUnknown` state with review receipts. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unpinned `npx` launcher pulls spoofed MCP package. | Enterprise allowlists in Agent Governance. | Ecosystem docs still promote `npx` invocation. |
| **Tampering** | Malicious dependency sneaks past static reachability via FFI/macro. | Full-stack static graph + Package Firewall. | Binary labels obscure `DynamicUnknown` edges. |
| **Repudiation** | Reachability exemption applied in cloud UI with no local receipt. | Enterprise audit evidence (paid tier). | Needs local hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | `endorctl scan` uploads call-graph metadata to vendor cloud. | Scoped CI upload tokens. | Incompatible with strict `AirgapLocal` repos. |
| **Denial of Service** | Whole-program call-graph build exhausts CI RAM/time. | Cloud-offloaded analysis in paid tiers. | Local duplicate indexing wastes workstation CPU. |
| **Elevation of Privilege** | Compromised `endorctl` token grants tenant-wide read/write. | Scoped token configuration required. | Sandbox CI tokens outside agent shell envs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **False `Unreachable` over FFI / macro** | Critical | Medium | Live exploitable CVE silently ignored | `DynamicUnknown` audit check | Never collapse opaque edges into `ProvenUnreachable`. |
| **Cloud tenant outage breaks CI gate** | High | Low | Blocked PR merges / security checks | HTTP timeout / CI alert | Keep local offline `srx-index` reachability primary. |
| **Duplicate index CPU/RAM exhaustion** | Medium | High | Slow laptops and CI runners | Resource telemetry | Reuse live `SCIP` index inside `srx-index`. |
| **Leaked `endorctl` CI upload token** | Critical | Low | Tenant scan/graph exposure | Token-scope audit | Keep tokens out of worker envs via egress proxy. |
| **Seat-cost escalation across org** | Medium | High | Budget overrun blocking rollout | Procurement review | Default to `$0` `MIT` local reachability stack. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise AppSec leads, CISOs, and platform engineering teams that prioritize dependency risk reduction and AI coding-agent governance across large polyglot repositories. |
| **Positioning & Messaging** | Frames flat lockfile SCA as high-noise clutter and claims `90–95%` alert reduction via full-stack call-graph reachability (`Unmeasured` in Sharbh CI). |
| **Distribution & Acquisition Channels** | Acquires developers through free local `AURI` MCP (`endorctl` or `npx`) inside Cursor, Claude, VS Code, and IntelliJ, plus enterprise outbound sales. |
| **Pricing, Packaging & Monetization** | Offers a free Developer tier for local `AURI` MCP; Core, Pro, and Enterprise tiers charge per code contributor per year with `Undisclosed` list prices. |
| **Sales Motion & Adoption Loop** | Hybrid PLG-to-enterprise motion: developers run `endorctl scan` or `AURI` MCP locally, then security teams buy multi-repo SaaS compliance, Agent Governance, and Package Firewall. |
| **Ecosystem, Partnerships & Moats** | Covers `Cargo`, `npm`, `PyPI`, `Maven`, `Go`, and container OS layers (`apk`, `deb`, `rpm`), anchored by proprietary cloud call graphs and compliance dashboards. |
| **Retention, Expansion & Risks** | Multi-repo SaaS evidence creates lock-in, yet per-seat fees, mandatory cloud tenants, duplicate AST parsing, and FFI/macro blind spots stall adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target engineering organizations blocked by `Undisclosed` per-contributor SaaS fees, `AirgapLocal` cloud restrictions, or duplicate `endorctl` AST indexing overhead.
* **Migration & proof-of-value:** Replace `endorctl` and `npx` `AURI` wrappers with `srx-index` `SCIP` reverse-reachability cones over offline `RustSec` and `OSV` caches. Enforce `srx-verify`, `srx-audit.db`, and `Cedar` `AgentPolicyGate` rules.
* **Counter-messaging:** Ship honest three-state verdicts (`Reachable`, `ProvenUnreachable`, and `DynamicUnknown`) in a `$0` `MIT` core instead of binary cloud labels.

---

## How Sharbh Surpasses or Uses This

### What Makes Endor Labs Effective Today

* Cuts flat lockfile CVE noise sharply via function-level and full-stack reachability, paired with upgrade impact analysis, a Package Firewall, and the **AURI** `stdio` MCP server.

### How Sharbh Outperforms or Uses It

* **First-party `SCIP` reverse-reachability cones (`srx-index`):** Reuses the active workspace `SCIP` symbol/call graph locally in pure Rust with offline advisory caches, zero duplicate parses, and zero SaaS seat fees.
* **Honest 3-state verdict model:** Classifies every vulnerable symbol strictly as `Reachable`, `ProvenUnreachable`, or `DynamicUnknown` (marking FFI, proc-macros, reflection, dynamic traits, and unresolved pointers as `DynamicUnknown`).
* **Integrated `AgentPolicyGate` decisions:** Blocks `Reachable` critical CVEs via deny-wins `Cedar` rules and routes `DynamicUnknown` findings to scoped review receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never hides opaque FFI, macro, or reflection call paths behind a false `Unreachable` label.
* Never duplicates symbol index work across a separate proprietary CLI daemon and the core ADE index.
* Never requires a cloud SaaS tenant for local call-graph reachability checks.

---

## Primary Sources

* [Endor Labs Official Site](https://www.endorlabs.com)
* [Endor Labs Full-Stack Reachability & `endorctl` Docs](https://docs.endorlabs.com)
* [Endor Labs Pricing Overview](https://www.endorlabs.com/pricing)

---

## Cross-References

* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [Syft / Grype Dossier](../syft-grype/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
