# Kodo IDE (`Kodo-IDE/Kodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [Kodo-IDE/Kodo](https://github.com/Kodo-IDE/Kodo) (docs: [kodo-ide.github.io](https://kodo-ide.github.io/))
* **Access & License:** Open-source **`GNU GPL-3.0`** copyleft (previously mislabeled proprietary and misattributed to `ikamensh/kodo`; excluded under Sharbh's `MIT` license boundary)
* **Language / Stack:** **`.NET` / C#** desktop coding client
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodo IDE** (`Kodo-IDE/Kodo`, distinct from `MIT` Python `ikamensh/kodo` orchestrator and `OpenKodo/openkodo` desktop IDE)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kodo-IDE/Kodo` | SPDX `GPL-3.0` | release `v2.4.3b` | stars `23` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-oriented IDE package; no headless multi-agent daemon CLI. |
| **TUI** | None | No native terminal UI client. |
| **Desktop GUI** | Full | `.NET` desktop IDE application (`Kodo-IDE/Kodo`). |
| **IDE** | Full | Standalone desktop coding environment (`GPL-3.0`). |
| **Web** | Partial | Static documentation hosted at `kodo-ide.github.io`; no browser IDE. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Disambiguation rule:** Always separate `Kodo-IDE/Kodo` (`.NET`, `GPL-3.0`) from `ikamensh/kodo` (`Python`, `MIT`, tracked in [Kodo dossier](../kodo/README.md)) and `OpenKodo/openkodo` (tracked in [OpenKodo dossier](../openkodo/README.md)).
* **Source verification:** Direct GitHub API star and release telemetry awaits next online `srx-dossier refresh`; this snapshot records curated web verification only without fabricated counts.

---

## Core Concepts & Technical Mechanisms

Kodo IDE (`Kodo-IDE/Kodo`) is a **GNU `GPL-3.0`** FOSS desktop coding client built on **`.NET`**. It is completely distinct from both the `MIT` Python multi-agent orchestrator `ikamensh/kodo` and the `OpenKodo/openkodo` desktop IDE.

* **Correction of Wave-1 misattribution:** Earlier catalog metadata wrongly attached `ikamensh/kodo` (`MIT`, `0.5.1`, `140` stars) to this dossier; live verification resolved the real repository to `Kodo-IDE/Kodo` (`GPL-3.0`).
* **`.NET` desktop application model:** Targets desktop developers working inside the `.NET` `CLR` runtime (`C#`) rather than native pure-Rust binaries or Unix-socket daemons.
* **Standalone graphical IDE shell:** Bundles editor UI, workspace controls, and desktop window chrome in one graphical package.
* **Strict copyleft boundary (`GPL-3.0`):** Ships under `GNU GPL-3.0`, granting end-user source freedoms while barring embedding or code copying into `MIT`-licensed workspaces.
* **No Unix-socket control daemon:** Lacks a headless `<50 MB` resident control plane separating UI surfaces from `PTY` survival and sandboxed agent execution.
* **No `Cedar` or `Landlock` integration:** Does not expose `Z3`-analyzable policy authorization or kernel-level filesystem sandboxing for autonomous coding agents.
* **No Task DAG or CoW worktree engine:** Does not provide transactional `SQLite` lease claiming, `APFS`/`FICLONE` CoW worktrees, or blind oracle verification.
* **Name-collision ecosystem:** Shares the "Kodo" name with `ikamensh/kodo` (`Python` orchestrator) and `OpenKodo/openkodo` (separate desktop IDE), requiring strict slug disambiguation.
* **Documentation site:** Publishes project pages and documentation at `https://kodo-ide.github.io/`.
* **Static desktop distribution:** Targets local desktop installs rather than five-surface (`CLI`, `TUI`, `Desktop`, `Web`, `Mobile`) `P2P` synchronization.

```mermaid
flowchart LR
    User["Desktop Developer"] --> App["Kodo IDE Desktop (.NET / C#, GPL-3.0)"]
    App --> CLR[".NET CLR Runtime"]
    App --> UI["Desktop Editor Window"]
    Note1["Distinct: ikamensh/kodo (MIT Python)"] -. "Not Related" .-> App
    Note2["Distinct: OpenKodo/openkodo"] -. "Not Related" .-> App
```

---

## Release Notes and Feature Evolution

* **Catalog correction (verified `2026-12-20`):** Cleared erroneous Wave-1 `ikamensh/kodo` (`MIT`, `0.5.1`, `140` stars) attribution and confirmed `Kodo-IDE/Kodo` (`GPL-3.0`, `.NET`).
* **Online telemetry pending:** Star count and release tags await live GitHub API refresh without inventing placeholder metrics.
* **Sharbh intake status:** Permanently `Disqualified` under Sharbh's `MIT` license allowlist.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Surface | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.NET` `CLR` runtime | Host | Required desktop execution environment | Pure-Rust static binary (`srx` / `srxd`) |
| Desktop IDE window | UI | Standalone graphical coding shell | Native `srx-ui` + `Ratatui` TUI |
| `GPL-3.0` license | Compliance | Strong copyleft terms | Excluded; `MIT` core only |
| Docs site (`kodo-ide.github.io`) | Web | Static project documentation | In-repo STE-100 Markdown specs |
| Slug disambiguation | Catalog | Separate from `ikamensh/kodo` & `OpenKodo` | Distinct `dossiers/<slug>/` entries |

---

## Developer Workflow Analysis

1. **Install:** Desktop user installs the `Kodo-IDE/Kodo` `.NET` package and reads documentation on `kodo-ide.github.io`.
2. **Edit locally:** Developer works inside the standalone graphical desktop window without a headless daemon or SSH TUI.
3. **Compliance check:** Auditors distinguish `Kodo-IDE/Kodo` (`GPL-3.0`) from `ikamensh/kodo` (`MIT`) and `OpenKodo/openkodo` before touching dependencies.
4. **Sharbh approach:** Provides unified editing (`ropey` + `tree-sitter`), crash-isolated PTYs (`srx-pty`), CoW worktree DAGs (`srx-kernel`), and native UI (`srx-ui`) in pure `MIT` Rust.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, cold-start latency, or large-repo indexing benchmarks against pure-Rust editors (`Unmeasured` `.NET` desktop overhead).
* **API telemetry note:** Star count and latest tag are omitted pending direct `Kodo-IDE/Kodo` GitHub API sync (previous `140` stars / `0.5.1` values belonged to `ikamensh/kodo` and were removed).
* **License class:** Confirmed `GNU GPL-3.0` copyleft (`0` permissive crates linkable into Sharbh's `Apache-2.0` core).

---

## Security Posture, CVEs, and User Pain Points

* **`GPL-3.0` copyleft incompatibility:** Blocks linking, bundling, or copying code into Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Incompatible `.NET` runtime stack (pain point):** Introduces `CLR` runtime dependencies misaligned with Sharbh's pure-Rust macOS/Linux target and `<50 MB` idle daemon budget.
* **Frequent catalog name collisions (pain point):** Easily confused with `ikamensh/kodo` and `OpenKodo/openkodo` during automated scraping and dependency audits.
* **Missing agentic safety stack:** Lacks `srx-oracle` blind verification, `Cedar` policy authorization, and OS-level `Landlock`/microVM sandboxing.
* **Desktop-only surface lock-in:** Offers no headless SSH TUI, mobile approval client, or collaborative P2P daemon.
* **CVEs and advisories:** No specific NVD CVE disclosures verified via curated web snapshot (`Unmeasured` pending online GitHub API sync).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | FOSS `.NET` desktop coding environment (`GPL-3.0`) with dedicated docs at `kodo-ide.github.io`; end-user source freedoms. |
| **Weaknesses** | `GPL-3.0` copyleft incompatible with Sharbh `MIT`; `.NET` `CLR` runtime overhead; no headless daemon, TUI, mobile, or agent sandboxing. |
| **Opportunities** | Maintaining accurate catalog disambiguation across `Kodo-IDE/Kodo`, `ikamensh/kodo`, and `OpenKodo/openkodo` during audits. |
| **Threats** | Accidental `GPL-3.0` contamination or misattribution if automated scrapers merge identically named "Kodo" repositories. |

### Strategic Takeaways

* **SO:** Keep all core ADE components inside pure-Rust `MIT` crates (`srx-editor`, `srx-pty`, `srx-kernel`, `srx-ui`).
* **WO:** Maintain strict repo-URL disambiguation across colliding names (`Kodo-IDE/Kodo` vs `ikamensh/kodo` vs `OpenKodo/openkodo`).
* **ST:** Enforce `cargo-deny` and license-review gates so zero `GPL-3.0` code enters Sharbh (`ADR-0001`, `ADR-0006`).
* **WT:** Never record unverified star counts or release tags from a sibling repository onto a mismatched dossier.

---

## Competitive Positioning and TCO

| Dimension | `Kodo IDE` (`GPL-3.0`) | `ikamensh/kodo` (`MIT`) | `Sharbh` (`srx` ADE) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `GPL-3.0` (excluded) | `MIT` Python orchestrator | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `.NET` `CLR` desktop app | Python runtime | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Local desktop install | Local CLI/orchestrator | Full `AirgapLocal` default | Multi-surface |
| **Surface Coverage** | Desktop GUI only | CLI orchestrator | `CLI`/`TUI`/`Desktop`/`Web`/`Mobile` | 5-surface sync |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **`.NET` Desktop Dev** | Edit code in a FOSS `.NET` IDE. | Desktop-only; no headless agent plane. | Low for standard repo files. | Native pure-Rust multi-surface ADE. |
| **Compliance Lead** | Prevent `GPL-3.0` copyleft leakage. | Name collisions blur license audits. | Zero; excluded from Cargo graph. | Exact repo-verified `cargo-deny` gates. |
| **Remote / SSH Dev** | Drive agents across terminal + mobile. | No TUI, SSH daemon, or mobile client. | Low; no proprietary format lock-in. | Headless `srxd` + `iroh` P2P sync. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Scraper confuses `Kodo-IDE/Kodo` with `ikamensh/kodo`. | Curated URL verification. | Automated GitHub repo-ID pinning. |
| **Tampering** | Copied `GPL-3.0` snippet contaminates `MIT` repo. | Explicit `Disqualified` status. | Pre-commit license & provenance review. |
| **Repudiation** | Disputed audit attribution on name collision. | Corrected Wave-1 snapshot. | Signed `srx-audit.db` / commit history. |
| **Information Disclosure** | Unsandboxed IDE extension reads host creds. | None documented. | `srx-sandbox` + host egress proxy. |
| **Denial of Service** | Heavy `.NET` desktop shell freezes on large repos. | Standard OS limits. | Zero-GC `ropey` + `srx-index` LRU caps. |
| **Elevation of Privilege** | Future agent plugin runs unconstrained shell. | Desktop-only scope. | Fail-closed `Cedar` + `Landlock`/`Seatbelt`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`GPL-3.0` code enters `MIT` workspace** | Critical | Low | License compliance breach | `cargo-deny` / audit | Reject PR; enforce clean-room boundary. |
| **Wrong repo telemetry merged on collision** | Medium | High | Misleading audit decisions | Manual URL check | Pin exact GitHub org/repo slug per dossier. |
| **Missing headless daemon / SSH path** | Medium | High | No remote or mobile workflow | Feature audit | Separate `srxd` daemon from UI clients. |
| **`.NET` `CLR` install friction on Linux/macOS** | Low | Medium | Extra runtime dependency | Setup error | Single static pure-Rust `srx` binary. |
| **Stale telemetry awaiting API sync** | Low | Medium | Unverified star/tag counts | `curated-web` note | Refresh via online `srx-dossier refresh`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Desktop developers in `.NET` and `C#` environments who prefer a standalone `GPL-3.0` FOSS graphical editor over proprietary IDEs. |
| **Positioning & Messaging** | Presents a free, copyleft `.NET` desktop coding environment (`Kodo-IDE/Kodo`) with project documentation published at `kodo-ide.github.io`. |
| **Distribution & Acquisition Channels** | Direct GitHub releases (`Kodo-IDE/Kodo`, `v2.4.3b`, `23` stars) and static project pages at `kodo-ide.github.io`; frequently confused with `ikamensh/kodo`. |
| **Pricing, Packaging & Monetization** | `$0` `GNU GPL-3.0` open-source distribution with no disclosed commercial cloud, team seat, or enterprise pricing model (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Pure desktop download and local `.NET` `CLR` installation without a headless CLI daemon, SSH TUI, or hosted SaaS onboarding funnel. |
| **Ecosystem, Partnerships & Moats** | Relies on `.NET` desktop ecosystem and `GPL-3.0` source freedoms; no multi-agent orchestrator, `MCP`, or cloud control plane moat observed. |
| **Retention, Expansion & Risks** | Small community (`23` stars), `.NET` `CLR` dependency overhead (`Unmeasured` RSS), desktop-only lock-in, and `GPL-3.0` incompatibility block commercial `MIT` integration. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Eliminate `GNU GPL-3.0` copyleft risk, `.NET` `CLR` runtime overhead, and `Kodo-IDE/Kodo` versus `ikamensh/kodo` audit confusion from commercial and `MIT` toolchains.
* **Migration path to `MIT` pure-Rust crates:** Replace desktop-only windows with pure-Rust `srx-editor` (`ropey` + `tree-sitter`) and crash-isolated `srx-pty`. Run `srx-kernel` CoW worktrees and native `srx-ui` plus `Ratatui` TUI (`ADR-0001`, `ADR-0002`, `ADR-0004`, `FF-ORC-001`).
* **Auditability and governance counter-messaging:** Guarantee clean `MIT` compliance via `cargo-deny` license gates, exact repo-ID pinning, `Cedar` + `Landlock`/`Seatbelt` confinement, and signed `srx-audit.db` histories (`ADR-0005` to `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Offers a FOSS `.NET` desktop coding environment (`GPL-3.0`) for developers preferring that ecosystem.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes `Kodo-IDE/Kodo` strictly from its `MIT` workspace, Cargo graph, and interop list due to `GPL-3.0` copyleft terms and its `.NET` runtime stack (`ADR-0001`, `ADR-0006`).
* **Clean-room pure-Rust ADE:** Delivers unified editing (`ropey` + `tree-sitter`), crash-isolated PTYs (`srx-pty`), multi-agent worktree DAGs (`srx-kernel`), and native UI (`srx-ui`) in pure Rust under `MIT` (`ADR-0002`, `ADR-0004`, `FF-ORC-001`).
* **Accurate catalog hygiene:** Clears the accidental `ikamensh/kodo` misattribution so downstream audits trace the right upstream repo and license (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft contamination inside an `MIT` core ADE.
* Heavy `.NET` desktop runtime requirements disconnected from Unix-socket control planes and `Cedar`/`Landlock` sandboxing.
* Misattributed repo snapshots across similarly named projects.

---

## Primary Sources

* [Kodo-IDE/Kodo GitHub repository](https://github.com/Kodo-IDE/Kodo)
* [Kodo IDE official documentation site](https://kodo-ide.github.io/)
* [GNU GPL-3.0 license specification](https://www.gnu.org/licenses/gpl-3.0.html)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Kodo Dossier (`ikamensh/kodo`)](../kodo/README.md)
* [OpenKodo Dossier](../openkodo/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
