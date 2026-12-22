# PearAI

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [trypear/pearai-master](https://github.com/trypear/pearai-master)
* **Access & License:** **Mixed OSS + commercial** (reverted Sept 2024 "Pear Enterprise License" violation; `pearai-submodule` `Apache-2.0`; `pearai-app` `MIT`/`Apache-2.0` inheritance with documented README vs. `LICENSE` inconsistencies; hosted `PearAI Server` commercial/credit-billed)
* **Language / Stack:** TypeScript, Electron VS Code fork (`pearai-app`) embedding a forked Continue layer (`pearai-submodule`) plus bundled extensions (e.g., Roo Code)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **PearAI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trypear/pearai-master` | release `v1.8.9` | stars `771` | pushed `2026-06-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Inherited standard VS Code CLI wrapper flags from `Code - OSS`. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Full | Electron VS Code fork (`pearai-app`) for macOS, Windows, and Linux. |
| **IDE** | Full | Full `Code - OSS` fork with bundled `pearai-submodule` and Roo Code integrations. |
| **Web** | Partial | Commercial `PearAI Server` billing/account portal; no native cloud IDE workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Build & submodule workflow:** Builds require syncing `pearai-app` and `pearai-submodule` inside `trypear/pearai-master` rather than one monolithic workspace.
* **Inherited VS Code flags:** Supports standard `Code - OSS` runtime switches (`--disable-extensions`, `--user-data-dir`) without unique agent sandboxing flags.
* **Community wrappers:** Minimal independent wrapper ecosystem beyond small fork mirrors and issue-tracker scripts.

---

## Core Concepts & Technical Mechanisms

PearAI bundles existing open-source AI editor components—`Code - OSS`, a forked `Continue.dev` submodule (`pearai-submodule`), and third-party agent extensions—inside one Electron desktop shell paired with an optional credit-billed router (`PearAI Server`).

* **Multi-repo submodule layout:** Coordinates `trypear/pearai-master`, `pearai-app` (`VS Code` fork), and `pearai-submodule` (forked `Continue` core) as separate `Git` repositories.
* **Electron `Code - OSS` shell:** Inherits VS Code's full `TypeScript`/`Electron` desktop editor, extension host, terminal panel, and workspace UI.
* **Forked `Continue` chat/edit layer:** Embeds Continue's `Apache-2.0` chat, inline edit, and context-provider stack inside the editor sidebar.
* **`Roo Code` / extension bundling:** Later releases (including `v1.8.9`) integrate third-party agentic extensions such as `Roo Code` and memory helpers alongside the forked sidebar.
* **Optional hosted router (`PearAI Server`):** Offers subscription and credit-billed proxying across frontier models beside `BYOK` configuration.
* **September 2024 license incident:** Applied a custom proprietary `Pear Enterprise License` over `Apache-2.0` `Continue` derivatives before reverting after public backlash.
* **Branding mass-replacement fork:** Early commits replaced upstream `Continue` identifiers with `PearAI` branding, sparking attribution and originality criticism.
* **Zero-config installer UX:** Targets developers wanting `VS Code` plus pre-wired AI chat, inline edit, and memory in one download.
* **Delayed release cadence:** Snapshot shows `v1.8.9` and last push `2026-06-19`, trailing faster-moving upstream forks.
* **No original compiler or runtime core:** Contributes packaging and `SaaS` billing glue rather than a new editor buffer, terminal engine, or agent verifier.

```mermaid
flowchart LR
    User["Developer"] --> Master["trypear/pearai-master"]
    Master --> App["pearai-app (Electron VS Code Fork)"]
    Master --> Sub["pearai-submodule (Continue Apache-2.0 Fork)"]
    App --> Ext["Bundled Extensions (Roo Code / Memory)"]
    Sub --> Server["PearAI Server (Commercial Credit Router) or BYOK"]
```

---

## Release Notes and Feature Evolution

* **September 2024 license controversy:** Applied and subsequently reverted the custom "Pear Enterprise License" over forked `Apache-2.0` `Continue` code.
* **`v1.8.9` (pushed `2026-06-19`, `771` stars):** Bundled `pearai-app`, `pearai-submodule`, and third-party extensions such as `Roo Code` with optional `PearAI Server` billing.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to past license governance violations, README/`LICENSE` drift, and heavy Electron derivative bloat.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Repo Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `pearai-app` | IDE fork | Electron `Code - OSS` shell | Pure-Rust `ropey` + `srx-ui` |
| `pearai-submodule` | AI layer | Forked `Continue` chat/edit sidebar | First-party `srx-agent` |
| `PearAI Server` | Routing | Commercial credit-billed proxy | Direct `BYOK` + local `srx-llm` |
| `Roo Code` bundle | Extensions | Pre-packaged third-party extension | Built-in `MIT` agent loop |
| `--disable-extensions` | CLI | Inherited `Code - OSS` switch | Clean single-binary `srx` |

---

## Developer Workflow Analysis

1. **Install bundle:** Developer downloads PearAI expecting `VS Code` plus pre-configured chat, inline edits, and `Roo Code`.
2. **Choose billing:** User signs into commercial `PearAI Server` credits or enters `BYOK` provider keys.
3. **Maintain fork:** Contributors sync multiple submodules (`pearai-master`, `pearai-app`, `pearai-submodule`) while tracking upstream VS Code and Continue updates.
4. **Sharbh approach:** Ships one native pure-Rust `MIT` binary owning editor buffers (`ropey`), syntax (`tree-sitter`), terminals (`alacritty_terminal`), agents (`srx-agent`), and `BYOK` routing (`srx-llm`).

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, startup-latency, or typing-latency benchmarks against upstream VS Code or native Rust editors (`Unmeasured` runtime overhead).
* **Repository baseline:** `trypear/pearai-master` holds `771` GitHub stars, release `v1.8.9`, and last push `2026-06-19`.
* **Structural cost:** Inherits Electron + Node.js multi-process memory overhead from `Code - OSS` plus duplicate extension-host memory for bundled AI tools.

---

## Security Posture, CVEs, and User Pain Points

* **Severe licensing-governance precedent:** Applying a custom proprietary "Pear Enterprise License" over `Apache-2.0` Continue code in September 2024 destroyed community trust.
* **Inconsistent repo license metadata (pain point):** Auditors noted mismatches between repository README claims, submodule licenses, and root `LICENSE` files.
* **Thin derivative value (pain point):** Wraps upstream VS Code, Continue, and Roo Code with minimal architectural innovation, forcing constant rebase maintenance.
* **Intermediary SaaS dependency:** Hosted `PearAI Server` adds credit-metering overhead and an extra network hop for non-BYOK users.
* **Heavy Electron baseline:** Multi-process Chromium and extension-host memory usage conflicts with Sharbh's low-RSS pure-Rust target.
* **CVEs and advisories:** Inherits `Code - OSS`/`Electron`/extension CVE surface; last push `2026-06-19` lags upstream Chromium patch cadence.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple single-installer UX combining editor, chat, inline edits, and `BYOK`/routed models. |
| **Weaknesses** | September 2024 license-violation history; README/`LICENSE` drift; lagging push cadence (`2026-06-19`, `771` stars); heavy derivative `Electron` stack. |
| **Opportunities** | Delivering zero-config single-binary AI editor ergonomics in clean-room `MIT` Rust with automated `cargo-deny` SPDX enforcement. |
| **Threats** | License compliance risk from relabeled upstream code and delayed security patches across multi-repo submodules. |

### Strategic Takeaways

* **SO:** Ship zero-config editing (`ropey`), syntax (`tree-sitter`), terminals (`alacritty_terminal`), agents (`srx-agent`), and `BYOK` (`srx-llm`) in one `MIT` Rust binary (`FF-EDT-001`).
* **WO:** Automate exact SPDX and SBOM verification via `cargo-deny` so README and `LICENSE` metadata never drift.
* **ST:** Exclude PearAI code, submodules, and `PearAI Server` strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Never route local-first coding traffic through an intermediary credit-billed SaaS proxy.

---

## Competitive Positioning and TCO

| Dimension | `PearAI` (Fork) | Upstream `VS Code` + `Continue` | `Sharbh` (`srx` ADE) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Mixed OSS + `PearAI Server` | Permissive OSS + `BYOK` | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | `Electron` + duplicate ext hosts | `Electron` + ext host | `<50 MB` local `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | `BYOK` / local manual setup | Local endpoints supported | Full `AirgapLocal` default | Local-first |
| **Governance Risk** | High (2024 license incident) | Established upstream | Automated `cargo-deny` CI | Zero drift |
| **Sharbh Status** | **Disqualified** | Separate dossiers | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Zero-Config Dev** | Install one AI-ready editor quickly. | Heavy fork lags upstream (`2026-06-19`). | Low; standard repo files & keys. | One fast native `srx` binary. |
| **Compliance Lead** | Audit exact upstream license terms. | README vs `LICENSE` inconsistencies. | Zero; excluded from Cargo graph. | `cargo-deny` + signed SBOM. |
| **Privacy-First Dev** | Send prompts straight to model/local. | `PearAI Server` adds billing proxy hop. | Low; switch to direct `BYOK`. | Direct `srx-llm` + `AirgapLocal`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rebranded fork hides true upstream origin. | Manual auditor checks. | Automated SBOM + `cargo-deny` checks. |
| **Tampering** | Ambiguous custom license alters repo rights. | Reverted Sept 2024. | Immutable `MIT` core + license CI gate. |
| **Repudiation** | Disputed credit billing on `PearAI Server`. | SaaS portal logs. | Direct local `srx-llm` + `srx-audit.db`. |
| **Information Disclosure** | Prompts transit intermediary credit proxy. | Optional `BYOK` mode. | Direct endpoint / `AirgapLocal` default. |
| **Denial of Service** | Duplicate extension hosts stall laptop RAM. | Manual disable flags. | Zero-Electron pure-Rust `srx-editor`. |
| **Elevation of Privilege** | Lagging `Code - OSS` fork misses Chromium fix. | Periodic manual rebase. | Zero-Chromium native desktop stack. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **License governance / attribution breach** | Critical | Medium | Legal and trust fallout | SPDX audit | Never reuse code; enforce `cargo-deny`. |
| **Stale `Chromium`/`Electron` CVE window** | High | High | Renderer/host compromise | Last push `2026-06-19` | Eliminate Electron fork entirely. |
| **Intermediary SaaS proxy outage** | Medium | Medium | Non-BYOK users blocked | HTTP `5xx` | Direct `BYOK` + local model routing. |
| **Multi-submodule rebase drift** | Medium | High | Broken builds / stale fixes | CI failure | Own compact first-party Rust core. |
| **Extension-host memory thrash** | Medium | High | Sluggish editor UX | High idle RSS | Native `ropey` + `tree-sitter` editor. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers who want a single AI editor installer without manual chat or agent wiring. Enterprise security and legal buyers reject it over license governance history and stale `Chromium` patches. |
| **Positioning & Messaging** | Positions as a zero-config `VS Code` bundle that packs chat, inline edits, memory helpers, and `Roo Code` into one desktop download. Messaging emphasizes instant setup over original editor or compiler tech. |
| **Distribution & Acquisition Channels** | Relies on GitHub (`trypear/pearai-master`, `771` stars at `v1.8.9`), word-of-mouth referrals, and web downloads. Backlash from the September 2024 license incident hurt organic open-source developer trust. |
| **Pricing, Packaging & Monetization** | Pairs free `BYOK` local installation with a commercial subscription and credit-billed proxy (`PearAI Server`) for frontier models. Exact credit tiers, subscriber counts, and revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download: install the `Code - OSS` bundle, then configure `BYOK` keys or buy `PearAI Server` credits. Expansion stalls behind slow upstream rebase velocity (`2026-06-19` last push). |
| **Ecosystem, Partnerships & Moats** | Bundles third-party tools (`Continue` fork in `pearai-submodule`, `Roo Code`) instead of native AST or agent engines. It lacks a durable technical moat against upstream `VS Code` or active forks. |
| **Retention, Expansion & Risks** | Standard files and `BYOK` keys keep switch friction very low. Top risks include license compliance disputes, stale `Electron` CVEs, multi-submodule drift, and `PearAI Server` proxy outages. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Remove legal, attribution, and stale-`Chromium` CVE exposure from the multi-repo PearAI fork (`2026-06-19` push, September 2024 license incident). Exclude all PearAI code and `PearAI Server` (`ADR-0001`, `ADR-0006`).
* **Migration path to `MIT` pure-Rust crates:** Move users onto one clean-room `MIT` `srx` binary with `ropey` buffers (`FF-EDT-001`), `tree-sitter` syntax, and `alacritty_terminal`. Pair `srx-agent` with direct `BYOK` or local `srx-llm` routing (`ADR-0002`, `ADR-0004`).
* **Auditability & governance counter-messaging:** Every Sharbh crate passes automated `cargo-deny` license checks and signed SBOM verification (`ADR-0005`, `ADR-0007`, `ADR-0008`). This eliminates README-versus-`LICENSE` drift and credit-billed SaaS proxies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Confirms developer appetite for a single installer combining editor, chat, inline edits, and optional BYOK or routed model access.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh strictly excludes PearAI code, submodules, and hosted services from its `MIT` workspace due to past license violations and derivative Electron bloat (`ADR-0001`, `ADR-0006`).
* **Clean-room pure-Rust ADE:** Sharbh implements editing (`ropey`), syntax (`tree-sitter`), terminals (`alacritty_terminal`), agents (`srx-agent`), and BYOK routing (`srx-llm`) from first principles in Rust (`ADR-0002`, `ADR-0004`, `FF-EDT-001`).
* **Automated license compliance:** `cargo-deny` and SBOM verification enforce exact allowlisted licenses on every crate with zero manual README drift (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Relabeling upstream open-source projects behind ambiguous or non-OSI custom license terms.
* Shipping heavyweight Electron forks that bundle multiple redundant third-party extensions.
* Routing local-first coding traffic through an intermediary credit-billed SaaS proxy.

---

## Primary Sources

* [trypear/pearai-master GitHub repository](https://github.com/trypear/pearai-master)
* [PearAI releases page](https://github.com/trypear/pearai-master/releases)
* [TechCrunch coverage of September 2024 PearAI license controversy](https://techcrunch.com/2024/09/30/yc-backed-pearai-apologizes-for-forking-open-source-project-and-changing-the-license/)
* [Hacker News discussion on PearAI licensing and Continue fork](https://news.ycombinator.com)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
