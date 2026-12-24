# Snyk Agentic Security (`snyk/cli` / Evo / Snyk Studio)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [snyk/cli](https://github.com/snyk/cli) | [Snyk Evo Agentic AppSec](https://snyk.io)
* **Access & License:** **Proprietary** commercial SaaS, CLI, IDE plugins, and MCP hooks (contributor + credit pricing; `snyk/cli` GitHub SPDX reports `NOASSERTION`)
* **Language / Stack:** Proprietary cloud analysis engines, Go/TypeScript CLI (`snyk`), IDE plugins, and MCP governance interceptors (AI-BOM, tool-call policy)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Snyk Agentic Security** (Evo / Snyk Studio / Agent Fix)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snyk/cli` | SPDX `NOASSERTION` | release `v1.1310.0` | stars `5,729` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `snyk test`, `snyk code test`, `snyk container`, and `snyk iac` emit JSON and `SARIF 2.1.0` reports. |
| **TUI** | None | Linear terminal output only. |
| **Desktop GUI** | None | No standalone desktop app ships outside IDE extensions. |
| **IDE** | Full | `Snyk Studio` plugins hook into VS Code, JetBrains, Cursor, and Windsurf with `Agent Fix` hints. |
| **Web** | Full | Enterprise SaaS portal tracks `AI-BOM`s, `MCP` governance policies, reachability, and compliance. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **`Snyk Evo` Agentic AppSec:** Targets AI-generated code and agent factories with `MCP` server inventory, `AI-BOM` tracking, and runtime tool-call guardrails.
* **`Snyk Studio` / `Agent Fix`:** Returns remediation prompts back to IDE coding agents when SAST or SCA checks fail.
* **Standard `SARIF 2.1.0` output:** `snyk code test --sarif` writes portable finding bundles consumed by `srx-verify` local triage.
* **License hygiene (`NOASSERTION`):** Do not treat `snyk/cli` as permissive OSS despite public GitHub hosting.

---

## Core Concepts and Technical Mechanisms

`Snyk Agentic Security` (`snyk/cli` `v1.1310.0`, `Proprietary` / `NOASSERTION`) pairs commercial cloud `SAST`, `SCA`, container, and `IaC` scanners with `Evo` `MCP` governance and `SARIF 2.1.0` export.

* **Multi-layer scanning:** Correlates proprietary vulnerability databases across `AST`, `SCA`, container layers, and `Terraform`/`Kubernetes` `IaC`.
* **Reachability analysis:** Filters noisy transitive alerts by checking whether vulnerable functions are reachable in app paths.
* **`AI-BOM` inventory:** Catalogs models, `MCP` servers, and skill packs to surface shadow AI tooling inside enterprises.
* **`MCP` supply-chain checks:** Inspects installed `MCP` server configs for excessive permissions or untrusted endpoints.
* **Runtime tool-call policies:** Screens agent tool calls against enterprise governance rules inside `Snyk Evo`.
* **`Agent Fix` loops:** Feeds structured remediation guidance back into IDE coding agents when checks fail.
* **Portable `SARIF 2.1.0` export:** `snyk code test --sarif` delivers standard findings compatible with `srx-verify`.
* **Cloud upload model:** Sends repository archives or `AST` graphs to vendor servers for analysis.
* **Seat and credit pricing:** Commercial tiers cap monthly scan volumes by active contributor seats and credits.
* **Non-OSS `NOASSERTION` wall:** Blocks bundling, embedding, or forking `snyk/cli` inside Sharbh's `Apache-2.0` core.

```mermaid
flowchart LR
    Repo["Repo + Lockfiles + MCP Config"] --> Cli["snyk CLI (Proprietary, v1.1310.0)"]
    Cli --> Cloud["Snyk Cloud / Evo Engine"]
    Cloud --> AiBom["AI-BOM + MCP Governance Policy"]
    Cloud --> Sarif["SARIF 2.1.0 Findings"]
    Sarif --> Triage["srx-verify Local Triage (UntrustedExternal)"]
```

---

## Release Notes and Feature Evolution

* **`Snyk Evo` + `Snyk Studio` expansion:** Added `AI-BOM` tracking, `MCP` server governance, and IDE `Agent Fix` prompts atop core `SAST`/`SCA`.
* **`v1.1310.0` (`5,727` stars, pushed `2026-12-18`):** Active `NOASSERTION` / proprietary CLI release emitting `JSON` and `SARIF 2.1.0`.
* **Sharbh intake status (verified `2026-12-20`):** Optional `SARIF 2.1.0` **`Interop`** only; baseline local scanning runs free OSS tools.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `snyk code test --sarif` | CLI cmd | Emits `SARIF 2.1.0` bundle | Imported into `srx-verify` |
| `snyk test` / `iac` | CLI cmd | Cloud `SCA`/`IaC` scan | Optional enterprise CI |
| `SNYK_TOKEN` | Secret | Authenticates SaaS scans | Sealed in host proxy |
| `TrustRank::UntrustedExternal` | Sharbh | Tags external `SARIF` text | Blocks prompt injection |
| OSS baseline | Sharbh | `rustsec`, `osv-scanner`, `ast-grep` | Zero-egress local default |

---

## Developer Workflow Analysis

1. **Run free local baseline first:** `srx-verify` runs `rustsec-cargo-audit`, `osv-scanner`, `sigstore`, and `ast-grep-core` offline in `<200 ms`.
2. **Optional enterprise `Snyk` scan:** Contracted teams run `snyk code test --sarif` externally in CI.
3. **Import `SARIF` safely:** `srx-verify` parses `SARIF 2.1.0` tagged `TrustRank::UntrustedExternal`.
4. **Verify remediation:** Agents apply fixes inside isolated worktrees and re-run deterministic local gates.
5. **Govern `MCP` locally:** `srxd` tracks installed `MCP` servers, `SPDX` licenses, and `Cedar` rules with zero cloud account.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `5,727` GitHub stars (`snyk/cli`, release `v1.1310.0`, pushed `2026-12-18`).
* **Offline vs. cloud latency:** Cloud `SAST`/`SCA` round-trips take seconds to minutes versus `<200 ms` local `osv-scanner`/`rustsec`/`ast-grep-core` checks (`Unmeasured`).
* **Commercial pricing:** Contributor-seat and credit-based enterprise pricing (`snyk.io/plans`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory cloud source upload:** `Snyk Code` and `Evo` transmit repo archives or `AST` graphs to vendor servers.
* **Closed `NOASSERTION` licensing:** Cannot bundle, embed, or fork `snyk/cli` inside Sharbh's `Apache-2.0` core.
* **Seat/credit rate limits:** Lower tiers cap monthly scans aggressively on busy CI pipelines.
* **External alert injection risk:** Imported `SARIF` strings must stay tagged `TrustRank::UntrustedExternal` before reaching agents.
* **Air-gap incompatibility:** Fails completely inside `AirgapLocal` offline repos.
* **CVEs and advisories:** Proprietary closed CLI (`NOASSERTION`); no specific NVD CVE identifier is verified for `v1.1310.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong enterprise `AI-BOM` / `MCP` governance vision; mature `SCA` DB; reachability filtering; portable `SARIF 2.1.0` output. |
| **Weaknesses** | Closed `NOASSERTION` / proprietary SaaS; cloud source uploads; seat/credit limits; fails offline/`AirgapLocal`. |
| **Opportunities** | Ingest external `Snyk` `SARIF 2.1.0` cleanly inside `srx-verify` while delivering zero-cost local `MCP`/`SBOM` governance (`FF-VRF-003`). |
| **Threats** | Prompt-injected `SARIF` text steering agent edits and accidental source uploads from proprietary default scans. |

### Strategic Takeaways

* **SO:** Import external `Snyk` `SARIF 2.1.0` reports into `srx-verify` tagged `TrustRank::UntrustedExternal` for contracted teams (`FF-VRF-003`).
* **WO:** Run free zero-egress `rustsec-cargo-audit`, `osv-scanner`, `sigstore`, and `ast-grep-core` locally first (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **ST:** Govern `MCP` servers, `SPDX` licenses, and `Cedar` policies inside `srxd` with zero cloud dependency (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **WT:** Never bundle `NOASSERTION` `snyk/cli` binaries or upload private source code by default (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Snyk Evo` (`Proprietary` `Interop`) | `osv-scanner` / `rustsec` | `Sharbh srx-verify` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Seat + credit commercial SaaS | `Apache-2.0` / `MIT` (`$0`) | `MIT` core (`$0`) | Zero forced SaaS |
| **Idle Footprint** | Cloud SaaS + external CLI | Fast local CLI | In-process `<200 ms` lane | Low idle RSS |
| **Offline / Air-Gap** | Blocked (cloud scan API) | Offline DB sync option | Full `AirgapLocal` default | Local-first |
| **Interchange Format** | `SARIF 2.1.0` + `JSON` | `SARIF` + `JSON` | Unified `SARIF` triage | Open standards |
| **Sharbh Status** | Optional `SARIF` `Interop` | Separate OSS dossiers | Built-in primary gate | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise AppSec** | Track `AI-BOM` and `MCP` risks. | Shadow tools bypass CI scans. | Zero; import `Snyk` `SARIF`. | Native `MCP` + `SPDX` ledger. |
| **Solo Developer** | Catch crate CVEs offline free. | Commercial credit caps hurt. | Zero; run `rustsec`/`osv`. | `<200 ms` zero-cost lane. |
| **Security Engineer** | Stop `SARIF` prompt injection. | Advisory strings carry text. | Low; taint-tag imports. | `UntrustedExternal` gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `SARIF` report hides real CVE. | CI artifact signature check. | Always run local `VerifyLane 0`. |
| **Tampering** | Crafted advisory message tricks agent. | `UntrustedExternal` tag. | Strip active instructions pre-prompt. |
| **Repudiation** | Disputed scan suppression decision. | Enterprise portal audit. | Record suppression in `VerificationEnvelope`. |
| **Information Disclosure** | Source archive sent to vendor cloud. | Enterprise contract terms. | Block cloud upload in `AirgapLocal`. |
| **Denial of Service** | Credit cap halts PR security checks. | Paid tier scaling. | Fallback to free local OSS scanners. |
| **Elevation of Privilege** | `SNYK_TOKEN` leaked in sandbox env. | Host secret store. | Seal token inside host egress proxy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unapproved cloud source upload** | High | Medium | Private IP egress | Egress policy block | Run offline OSS baseline instead. |
| **Credit cap stalls CI PR gate** | Medium | High | Blocked merge queue | CLI quota error | Fall back to `osv-scanner`/`rustsec`. |
| **Prompt injection in `SARIF` text** | High | Low | Unsafe `Agent Fix` edit | `UntrustedExternal` tag | Require deterministic test verify. |
| **`NOASSERTION` binary bundled** | Critical | Low | `MIT` compliance breach | Packaging audit CI | Keep strictly external `Interop`. |
| **Stale local offline vuln DB** | Medium | Medium | Missed new CVE | DB timestamp warning | Refresh DB on allowed LAN sync. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise AppSec directors, DevSecOps platform leads, and engineering managers who govern `AI-BOM` inventories and `MCP` tool policies across large orgs. |
| **Positioning & Messaging** | Frames `Snyk Evo` and `Snyk Studio` as an enterprise AppSec control plane that catches shadow AI tooling and feeds `Agent Fix` prompts into IDEs. |
| **Distribution & Acquisition Channels** | `snyk/cli` (`v1.1310.0`, `5,729` stars, `NOASSERTION`), `Snyk Studio` IDE plugins (`VS Code`, `JetBrains`, `Cursor`, `Windsurf`), and `snyk.io` enterprise web portal. |
| **Pricing, Packaging & Monetization** | Proprietary commercial SaaS priced by active contributor seats and scan credits; exact enterprise contract rates remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Freemium developer CLI and IDE plugin wedge (`snyk test`, `snyk code test`) that converts teams into enterprise `Evo` `AI-BOM` and compliance contracts. |
| **Ecosystem, Partnerships & Moats** | Proprietary vulnerability and reachability databases, broad IDE plugin distribution, and portable `SARIF 2.1.0` CI pipelines. |
| **Retention, Expansion & Risks** | Monthly credit caps stall busy CI queues, cloud source uploads break `AirgapLocal` requirements, and closed `NOASSERTION` licensing blocks `MIT` embedding. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support contracted enterprise teams via read-only `SARIF 2.1.0` `Interop` (`snyk code test --sarif`), and never bundle `NOASSERTION` `snyk/cli` binaries (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Ingest external `Snyk` `SARIF` bundles into `srx-verify` tagged `TrustRank::UntrustedExternal` (`FF-VRF-003`). Shift daily scans to Sharbh's free `<200 ms` local baseline (`rustsec-cargo-audit`, `osv-scanner`, `sigstore`, `ast-grep-core`) and `srxd` `MCP`/`SPDX` governance (`ADR-0002`, `ADR-0003`, `ADR-0007`).
* **Boundary messaging:** Keep Snyk as an optional CI feed while Sharbh provides zero-egress `AirgapLocal` checks, `VerificationEnvelope` records, and zero seat or credit limits.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong enterprise `MCP` governance vision (`AI-BOM`s, shadow-tool detection, runtime policy visibility) paired with mature `SARIF 2.1.0` interchange.
* Established enterprise `SCA` database and IDE fix loops.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` via `SARIF 2.1.0` only:** Contracted teams ingest external `Snyk` `SARIF` reports into `srx-verify` (`TrustRank::UntrustedExternal`) with zero `snyk/cli` bundled in core (`ADR-0001`, `ADR-0004`, `FF-VRF-003`).
* **Zero-egress pure-local OSS baseline:** Runs `rustsec-cargo-audit`, `osv-scanner` (`Apache-2.0`), `sigstore`, and `ast-grep-core` locally offline at zero seat cost (`ADR-0002`, `ADR-0005`, `ADR-0006`).
* **Native `MCP`/`SBOM` governance:** Tracks installed `MCP` servers, `SPDX` licenses, and `Cedar` tool-call policies inside `srxd` with no cloud account (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never upload private source code to a proprietary SaaS scanner by default.
* Never gate local dependency or `MCP` policy checks behind commercial credits.
* Never bundle `NOASSERTION` CLI binaries inside Sharbh's `MIT` installer.

---

## Primary Sources

* [snyk/cli Repository (`NOASSERTION`)](https://github.com/snyk/cli)
* [Snyk Official Site & Evo Agentic AppSec](https://snyk.io)
* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [RustSec Cargo Audit Dossier](../rustsec-cargo-audit/README.md)

---

## Cross-References

* [OSV-Scanner Dossier](../osv-scanner/README.md)
* [RustSec Cargo Audit Dossier](../rustsec-cargo-audit/README.md)
* [Enterprise AppSec CNAPP Dossier](../enterprise-appsec-cnapp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
