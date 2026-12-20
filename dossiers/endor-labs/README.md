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

## Core Concepts & Technical Mechanisms

Endor Labs applies program call-graph analysis to Software Composition Analysis (**SCA**) so teams fix exploitable vulnerabilities first. It pairs reachability analysis with dependency lifecycle rules, a package firewall, and the **AURI** agent harness.

* **Function-level reachability SCA:** Traces call graphs from first-party entry points into direct and transitive packages. Cuts non-reachable CVE noise by roughly 95 percent in typical enterprise scans.
* **Upgrade impact analysis:** Checks which dependency bumps break call sites before teams open upgrade PRs.
* **Package Firewall:** Sits between developer hosts and public registries to block malware, typosquats, and policy violations at install time.
* **AURI MCP Server:** Runs via `endorctl` or `npx` over `stdio` so AI agents check dependency risk, secrets, and reachability inside IDEs.
* **Multi-ecosystem coverage:** Supports Java, Python, JavaScript, TypeScript, Go, Rust, C#, and container layers.

```mermaid
flowchart LR
    Code["First-Party Entry Points"] --> Index["srx-index SCIP Call Graph"]
    Deps["Direct and Transitive Lockfiles"] --> Index
    Index --> Cone["Reverse-Reachability Cone"]
    Cone --> R["Reachable"]
    Cone --> U["ProvenUnreachable"]
    Cone --> D["DynamicUnknown (FFI, Macro, Reflection)"]
```

---

## Surface Audit

| Surface | Availability | Notes |
| :--- | :--- | :--- |
| `CLI` | Yes | `endorctl` runs local and CI reachability scans, secret checks, and SAST/SCA inventories. |
| `TUI` | No | Endor Labs provides no native full-screen interactive terminal interface. |
| `Desktop GUI` | No | Endor Labs ships no standalone native desktop client. |
| `IDE` | Yes | Extensions and **AURI** MCP server integrate with VS Code, Cursor, Windsurf, Claude Code, and IntelliJ. |
| `Web` | Yes | Primary SaaS console displays reachability graphs, policy gates, package firewall rules, and reports. |
| `Mobile` | No | Endor Labs offers no native mobile app. |
| `Tablet` | No | Endor Labs offers no native tablet app. |
| `TV` | No | Endor Labs offers no native TV client. |

---

## Empirical Metrics and Benchmarks

* **False-positive filtering claim:** Public product reporting cites `90-95%` SCA noise reduction through function-level and container reachability analysis (`Unmeasured` independently inside Sharbh CI).
* **Local vs. cloud graph latency:** Call-graph computation inside `endorctl` adds scan overhead versus lightweight lockfile checks (`Unmeasured`).
* **Compliance adoption:** Targeted at regulated environments requiring reachability evidence (for example FedRAMP internet-reachability guidance).
* **Full-stack coverage:** Extends call-graph checks across first-party code, OSS dependencies (`Cargo`, `npm`, `PyPI`, `Maven`, `Go`), and container OS packages (`apk`, `deb`, `rpm`).

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud analysis engine:** Reachability graphs, policy evaluations, and **AURI** MCP depend on Endor Labs SaaS tenants and commercial contracts.
* **Uncertainty representation hazard:** Static reachability misses dynamic dispatch, reflection, or runtime loaders; presenting `unreachable` without explicit uncertainty risks hiding real CVEs.
* **Go CLI binary boundary:** Proprietary `endorctl` binary cannot embed inside `MIT` Sharbh packages.
* **Airgap constraint:** Full tenant workflows fail offline without enterprise cloud access.
* **CI token scope:** Running `endorctl scan` in pipelines requires scoped read/upload tokens isolated outside sandboxed agent shells.

---

## Architectural Trade-offs & Limitations

* **Closed cloud dependency:** Call-graph storage, policy evaluation, **AURI** context, and threat intelligence require a commercial tenant.
* **Dynamic-dispatch blind spots:** Static call graphs lose precision across reflection, FFI boundaries, procedural macros, plugin loaders, and runtime eval.
* **False-negative risk:** Binary labels (`reachable` vs `unreachable`) can hide live exploits when opaque dynamic paths break static analysis.
* **Enterprise cost and weight:** Full SaaS rollout adds vendor setup, cloud sync delays, and per-developer fees.
* **Separate local index:** External `endorctl` scans rebuild graphs outside the IDE symbol index and duplicate CPU and RAM work.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Cuts CVE alert noise by roughly 95 percent via function-level call-graph reachability instead of flat lockfile checks.
* Combines upgrade impact checks, a **Package Firewall**, and the **AURI** MCP server in one developer flow.
* Delivers dependency risk context to AI code agents inside editors over `stdio` MCP.

### How Sharbh Outperforms or Uses It
* **First-party `SCIP` reverse-reachability cones inside `srx-index`:**
  * Reuses the current workspace `SCIP` symbol and call index to compute reverse-reachability cones with zero duplicate parses.
  * Runs locally in pure Rust with offline advisory caches and zero SaaS seat fees.
* **Honest 3-state verdict model:**
  * Labels each vulnerable symbol strictly as `Reachable`, `ProvenUnreachable`, or `DynamicUnknown`.
  * Marks FFI calls, proc-macros, reflection, dynamic traits, and unresolved function pointers as `DynamicUnknown`, never `ProvenUnreachable`.
* **Integrated `AgentPolicyGate` decisions:**
  * Blocks installs of `Reachable` critical CVEs automatically under deny-wins `Cedar` rules.
  * Routes `DynamicUnknown` findings to scoped review receipts so teams see real uncertainty instead of silent drops.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never hides opaque FFI, macro, or reflection call paths behind a false `Unreachable` label.
* Never duplicates symbol index work across a separate proprietary CLI daemon and the core ADE index.
* Never requires a cloud SaaS tenant for local call-graph reachability checks.
* Never presents CVE triage to agents without explicit uncertainty state.

---

## Primary Sources

* [Endor Labs Official Site](https://www.endorlabs.com)
* [Endor Labs Full-Stack Reachability Docs](https://docs.endorlabs.com)
* [OSV-Scanner Dossier](../osv-scanner/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
