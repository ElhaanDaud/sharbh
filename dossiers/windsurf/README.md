# Windsurf (Devin Desktop / Cognition)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [windsurf.com](https://windsurf.com) (redirects to [devin.ai](https://devin.ai); rebranded **Devin Desktop** June 2026 after Cognition AI acquisition)
* **Access & License:** **Proprietary / Closed-Source** (commercial subscription tiers: Free, Pro `$20`, Teams `$40/user`, Max `$200`, Enterprise)
* **Language / Stack:** TypeScript, **Electron** fork of `Code - OSS`; proprietary **Cascade** / *Devin Local* harness + **SWE-1.5** model served on **Cerebras**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `REBRANDED (Devin Desktop Jun 2026)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Integrates with Devin/local terminal sessions inside the desktop IDE. |
| **TUI** | None | Electron GUI-first editor. |
| **Desktop GUI** | Native (Electron) | macOS, Linux, and Windows `Code - OSS` fork rebranded OTA to *Devin Desktop* in June 2026. |
| **IDE** | Full | Primary IDE surface with VS Code extension support, Supercomplete, and Cascade flows. |
| **Web** | Companion | Cloud Devin sessions pair with desktop workflows via `devin.ai`. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **OTA brand migration:** June 2026 over-the-air update renamed *Windsurf* to *Devin Desktop* and redirected `windsurf.com` to `devin.ai`, preserving user settings, extensions, and rules.
* **Agent-model co-design (`SWE-1.5`):** Trained end-to-end with reinforcement learning directly inside the Cascade execution harness and served at zero-quota consumption on Pro plans.
* **Corporate lineage (July 2025):** Following OpenAI's `$3B` offer and Google DeepMind's `$2.4B` reverse-acquihire of original Codeium founders, Cognition AI acquired the Windsurf product, IP, and team (`~$250M`).

---

## Core Concepts and Technical Mechanisms

* **Cascade flow-based agent (`Devin Local`):** Tightly couples editor signals (open tabs, LSP/compiler diagnostics, recent cursor navigation) with multi-file editing, terminal commands, and persistent multi-day project memory.
* **Co-designed `SWE-1.5` model:** Trained via end-to-end RL on real software-engineering tasks inside the exact Cascade tool harness rather than bolted onto a generic chat API.
* **Ultra-fast Cerebras serving:** Serves `SWE-1.5` on Cerebras inference hardware at up to `950 tokens/s` for paid plans, cutting the latency gap between deep reasoning turns and instant autocomplete.
* **Supercomplete:** Predicts multi-line edits and cursor jumps beyond single-line ghost text using local navigation and edit context.
* **Tiered quota pricing:** Shifted to hybrid daily/weekly quotas (`Free $0`, `Pro $20` with zero-quota `SWE-1.5`, `Teams $40/seat`, `Max $200`, `Enterprise $60+/seat` with SOC 2/HIPAA/RBAC).
* **Rules and activation schema:** Loads legacy `.windsurfrules`, `.windsurf/rules/`, and `.devin/rules/` across `Always On`, `Manual`, `Model Decision`, and `Glob` pattern modes.
* **Autonomous command execution:** `Turbo Mode` runs terminal commands without per-command clicks, bounded by allowlists and denylists alongside `MCP` integrations.
* **Multi-pane and cloud continuation:** Supports parallel `Cascade` panes, Git worktrees, browser testing, voice commands, **Tab to Jump**, and `devin.ai` cloud sessions.
* **Corporate lineage and OTA migration:** June 2026 OTA renamed *Windsurf* to `Devin Desktop` (`~$250M` Cognition deal after Google's `$2.4B` reverse-acquihire and OpenAI's `$3B` bid).

```mermaid
flowchart LR
    Editor["Devin Desktop / Windsurf (Electron)"] --> Signals["Local Signals (Tabs, Diagnostics, Nav)"]
    Signals --> Cascade["Cascade / Devin Local Harness"]
    Cascade --> Swe["SWE-1.5 on Cerebras (950 tok/s)"]
    Cascade --> Ext["3rd-Party Frontier Models (Claude / GPT)"]
    Cascade --> Cloud["Devin Cloud Sessions (devin.ai)"]
```

---

## Release Notes and Feature Evolution

* **Wave 1–3 Foundations:** Introduced **Cascade Memories**, automated terminal commands, **Model Context Protocol (`MCP`)** support, **Tab to Jump** navigation, and **Turbo Mode**.
* **Waves 11–13+ (2025–2026):** Added browser testing integration, voice commands, multi-pane parallel Cascade sessions, and Git worktree isolation.
* **Cognition Rebrand (June 2026):** OTA update renamed *Windsurf* to **Devin Desktop**, redirected `windsurf.com` to `devin.ai`, preserved user settings/rules, and evolved Cascade into `Devin Local` and outcome-driven `Devin Bots`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Rules hierarchy:** Supports legacy `.windsurfrules` plus `.windsurf/rules/` and `.devin/rules/` directories managed in `Settings -> AI Rules`.
* **Rule activation modes:** `Always On`, `Manual`, `Model Decision`, and `Glob` pattern triggers.
* **Turbo Mode & command filtering:** Toggles autonomous terminal execution without per-command clicks, bounded by user-configured allowlists and denylists.
* **Quota & plan tiers:** `Free` (`$0`), `Pro` (`$20`, zero-quota `SWE-1.5`), `Teams` (`$40/seat`), `Max` (`$200`), and `Enterprise` (`$60+/seat` with SOC 2/HIPAA/RBAC).

---

## Developer Workflow Analysis

1. **High-speed edit loop:** Developer navigates via **Tab to Jump** and accepts multi-line **Supercomplete** suggestions powered by `SWE-1.5` (`950 tok/s`).
2. **Rule-guided Cascade task:** Developer triggers Cascade (`Devin Local`) with `Always On` and `Glob` rules automatically injected into context.
3. **Turbo test iteration:** Under **Turbo Mode**, Cascade executes allowlisted build and test commands continuously without breaking flow.
4. **Parallel worktree expansion:** Developer runs multi-pane parallel Cascade sessions or escalates long tasks to `devin.ai` cloud sessions.
5. **Memory retention:** Cascade stores project conventions as Memories across multi-day workstreams.

---

## Empirical Metrics and Benchmarks

* **Inference throughput:** Cognition reports `SWE-1.5` served on Cerebras reaches up to `950 tokens/s` on paid plans (`~6x–13x` faster than comparable cloud frontier models at launch).
* **Acquisition valuation:** `~$250M` Cognition asset/IP deal following Google DeepMind's `$2.4B` licensing/talent deal (July 2025).
* **Idle RSS and startup:** Exact idle RSS is `Unmeasured` inside Sharbh's harness (Electron + Chromium + Node extension host baseline vs. `<50 MB` `srxd`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Closed Electron/`Code - OSS` desktop app; commands execute on the host unless routed through cloud Devin sandboxes. Free tier lacks enterprise SOC 2 compliance guarantees.
* **CVEs and advisories:** Inherits standard upstream Electron/`Code - OSS` advisories patched via OTA updates. No single catastrophic RCE CVE unique to `SWE-1.5` dominated public NVD listings as of `2026-12-20`, though closed source blocks independent auditing.
* **Corporate churn anxiety (pain point):** Rapid succession of OpenAI bid, Google reverse-acquihire, Cognition buyout, and June 2026 rebrand to *Devin Desktop* created enterprise roadmap uncertainty.
* **Free-tier privacy boundary (pain point):** SOC 2 and strict enterprise privacy controls are gated behind paid Pro/Enterprise plans.
* **Mid-stream Cascade recovery (pain point):** Complex multi-file loops lack transactional rollback when an agent drifts mid-task, sometimes forcing full task restarts.

---

## Architectural Trade-offs and Limitations

* **Closed-source vertical lock-in:** Co-designing `SWE-1.5` + Cerebras + Cascade optimizes vendor speed at the cost of zero self-hosting, zero source audits, and vendor lock-in.
* **Electron runtime tax:** Inherits Chromium + Node memory overhead and continuous `Code - OSS` rebase cost.
* **No local multi-worktree DAG or blind oracle:** Parallel background autonomy pushes users toward paid cloud Devin seats rather than local CoW worktrees and `srx-oracle`.
* **Weak transactional rollback:** Mid-loop recovery lags two-phase checkpoint systems.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Co-designed `SWE-1.5` RL model served on Cerebras at up to `950 tokens/s` (zero-quota on `Pro $20`); tight editor-signal coupling (`Cascade` / `Devin Local`, `Supercomplete`, `Tab to Jump`); mature `MCP`, `Glob` rule modes, browser testing, and multi-pane parallel sessions; preserves settings through OTA migration. |
| **Weaknesses** | Closed-source Electron/`Code - OSS` fork (`Unmeasured` high idle RAM); corporate churn (OpenAI `$3B` bid, Google `$2.4B` reverse-acquihire, Cognition `~$250M` buyout, June 2026 rebrand to `Devin Desktop`); SOC 2 and strict privacy gated behind paid plans; weak mid-stream transactional rollback; no local blind oracle. |
| **Opportunities** | Enterprise expansion bundling `Devin Desktop` with hosted `Devin Cloud` and `Devin Bots`; fast-inference UX expectations opening demand for sub-`300 ms` local routing and hybrid cloud speed tiers. |
| **Threats** | Enterprises resisting vendor volatility and closed vertical lock-in; fierce rivalry from Cursor (`Graphite`), Claude Code, and Codex CLI; open-source `MIT` alternatives offering un-gated `AirgapLocal` privacy on every tier. |

### Strategic Takeaways

* **SO:** Match `Cascade`'s tight editor-signal coupling and fast-inference feedback loop using `srx-editor` + `srx-llm` over local weights or BYOK fast APIs.
* **WO:** Ship `HolisticCheckpoint` two-phase rollback so mid-stream agent drift recovers cleanly without full task restarts.
* **ST:** Deliver `AirgapLocal` privacy, OS confinement, and `Cedar` policies to every free local user with zero Enterprise seat gating.
* **WT:** Protect Sharbh from corporate acquisition or rebrand churn with an open `MIT` core and clean trait boundaries.

---

## Competitive Positioning and TCO

| Dimension | Windsurf / Devin Desktop | Direct Category Rivals (`Cursor`, `Zed`, `VS Code`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Free $0`, `Pro $20`, `Teams $40/seat`, `Max $200`, `Enterprise $60+/seat` | Cursor/VS Code commercial tiers (`Undisclosed`); Zed OSS + hosted AI | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Electron + Chromium + Node fork) | Cursor Electron (`Unmeasured`); Zed `176 MiB` / `228 MiB` RSS | `<50 MB` `srxd` + `<=250 MiB` `srx-ui` target |
| **Offline / Air-Gap** | Cloud-coupled `SWE-1.5` / `Devin Cloud` | Cursor cloud-coupled; Zed local editor works offline | `AirgapLocal` default + local weights |
| **Extensibility** | VS Code extensions, `MCP`, `.windsurf/rules/`, `.devin/rules/` | VS Code extensions or Zed WASM extensions | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Proprietary; SOC 2/HIPAA/RBAC gated to Enterprise | Cursor proprietary; Zed `GPL`/`AGPL` components | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Velocity-Focused Engineer** | Iterate quickly with `950 tok/s` `SWE-1.5` completions and `Turbo Mode` tests. | Weak mid-stream rollback forces restarting drifted tasks; Electron RAM bloat. | `.windsurf/rules/`, `Cascade Memories`, and zero-quota `Pro $20` habit. | Fast BYOK/local `srx-llm` + atomic `HolisticCheckpoint` rollback. |
| **Enterprise Procurement Lead** | Standardize an AI IDE with stable roadmap and compliance guarantees. | Acquisition churn and June 2026 rebrand; SOC 2 gated to `$60+/seat` Enterprise. | Existing `Teams`/`Enterprise` seats and `devin.ai` cloud integration. | Open `MIT` core, zero vendor-lock-in churn, free default `AirgapLocal` security. |
| **Async Task Operator** | Split work across parallel panes and hand off long tasks to cloud agents. | Local worktrees push users toward paid `devin.ai` cloud seats. | `Devin Bots` workflows and cloud session history. | Local CoW worktrees + `Refinery` merge queue + optional `srx-cluster` burst. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Spoofed `MCP` server or redirected cloud endpoint during OTA update. | Signed OTA updates and Enterprise RBAC (`$60+/seat`). | Closed-source binary prevents independent signature/endpoint audit. |
| **Tampering** | Malicious repo rules (`.windsurfrules`, `.devin/rules/`) steer `Turbo Mode` commands. | Allowlist/denylist filters on `Turbo Mode` terminal execution. | Local commands execute with ambient host user privileges. |
| **Repudiation** | Autonomous `Turbo Mode` actions run without local tamper-evident audit log. | Enterprise audit features gated to paid plans. | Free/individual tiers lack local hash-chained audit (`srx-audit.db`). |
| **Information Disclosure** | Source code or context sent to Cerebras / `devin.ai` cloud inference. | SOC 2 / HIPAA options on Enterprise tier. | Free tier lacks enterprise privacy guarantees; cloud-coupled flow. |
| **Denial of Service** | Quota exhaustion or runaway `Turbo Mode` loop stalls local IDE. | Hybrid daily/weekly quotas (`Free`/`Pro`/`Teams`/`Max`). | Electron memory growth and no local `5`-breaker SQLite ledger. |
| **Elevation of Privilege** | Allowlisted command bypassed to run arbitrary host actions. | Interactive prompts when `Turbo Mode` is off; cloud Devin sandboxes. | Desktop commands lack kernel `Landlock`/`Seatbelt`/microVM isolation. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Mid-stream `Cascade` drift** | High | Medium | Partial multi-file workspace edits | Diff inspection / failing tests | Often requires manual revert or task restart (weak rollback). |
| **Corporate rebrand / roadmap pivot** | Medium | High | Enterprise procurement and docs | OTA update / domain redirect | Migrate rules/settings or evaluate OSS alternatives. |
| **`Turbo Mode` destructive command** | Critical | Low | Host workspace or user files | Allowlist/denylist filter | Manual Git restore; no built-in OS sandbox rollback. |
| **Cerebras / `devin.ai` cloud outage** | High | Low | `SWE-1.5` and `Devin Cloud` workflows | API timeout / error banner | Switch to 3rd-party frontier API or offline manual editing. |
| **Hybrid quota exhaustion** | Medium | Medium | Paid/free daily/weekly usage cap | Quota meter warning | Wait for reset or upgrade plan tier. |
| **Electron / `Code - OSS` CVE** | High | Low | Desktop host security | Vendor OTA advisory | Install OTA update promptly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Velocity-focused engineers, async task operators, and enterprise procurement teams seek fast agentic completions and cloud handoff. Individual buyers select Free or Pro; enterprise IT buys Teams, Max, or compliance-backed Enterprise seats. |
| **Positioning & Messaging** | Rebranded OTA to **Devin Desktop** in June 2026, it positions around co-designed `SWE-1.5` served on Cerebras at up to `950 tokens/s`. Messaging ties tight `Cascade` / `Devin Local` editor signals to outcome-driven `Devin Bots`. |
| **Distribution & Acquisition Channels** | Distribution runs through `devin.ai` (redirected from `windsurf.com`), OTA updates to `Code - OSS` installs, and VS Code parity. Enterprise sales use Cognition AI's `devin.ai` customer base (`~$250M` buyout). |
| **Pricing, Packaging & Monetization** | Uses hybrid daily and weekly quotas: Free `\$0`, Pro `\$20` (zero-quota `SWE-1.5`), Teams `\$40/seat`, Max `\$200`, and Enterprise `\$60+/seat` with SOC 2, HIPAA, and RBAC. Cloud continuation funnels paid usage to `devin.ai`. |
| **Sales Motion & Adoption Loop** | Self-serve signup starts on Free or zero-quota `SWE-1.5` Pro (`\$20`), converting users via `Tab to Jump`, `Supercomplete`, and `Turbo Mode`. Teams expand into parallel `Cascade` panes, `devin.ai` cloud sessions, and Enterprise compliance tiers. |
| **Ecosystem, Partnerships & Moats** | Core moats are end-to-end RL co-design of `SWE-1.5` inside `Cascade`, Cerebras fast-inference serving, and persistent `Cascade Memories`. Settings survival through the June 2026 OTA rebrand keeps switching friction modest for incumbents. |
| **Retention, Expansion & Risks** | Zero-quota `SWE-1.5` and `.windsurf/rules/` or `.devin/rules/` retain speed-focused users. Risks include M&A churn (OpenAI `\$3B` bid, Google `\$2.4B` deal, Cognition buyout), gated SOC 2, and weak rollback. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target buyers fatigued by M&A and June 2026 rebrand churn or Enterprise-gated SOC 2 privacy. Also engage engineers losing work to drifted `Cascade` loops.
* **Migration and proof-of-value:** Import `.windsurf/rules/` and `.devin/rules/` into `srx-editor` with fast BYOK or local `srx-llm` backends. Prove two-phase `HolisticCheckpoint` rollback across `srx-store`, `srx-vcs`, and `srx-sandbox` (`ADR-0002`, `ADR-0007`).
* **Counter-messaging:** Keep `AirgapLocal` privacy, `Cedar` policy gates, and `srx-audit.db` free on every tier under an acquisition-proof `MIT` core without single-vendor harness lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes Windsurf / Devin Desktop Effective Today

* Proves high-speed agent inference (`950 tokens/s` on Cerebras) changes developer workflow from passive waiting to tight interactive loops.
* Shows tight coupling between editor signals (diagnostics, open tabs, navigation) and tool harnesses improves patch relevance.

### How Sharbh Outperforms or Uses It

* **Local-first open `MIT` ADE (`srx-editor` + `srx-llm`):** Avoids acquisition/rebrand churn and vendor lock-in completely while delivering sub-300 ms local inference routing (`mistral.rs`, `llama-server`, `mlx-lm`) or fast remote APIs (`Cerebras`/`Groq`/BYOK) with zero mandatory SaaS account.
* **Two-phase `HolisticCheckpoint` (`srx-store` + `srx-vcs`):** Solves Cascade's mid-stream recovery gap by atomically rewinding files, chat history, and DB branch state together (`ADR-0002`, `ADR-0007`).
* **Zero-tier-gated security (`srx-policy` + `srx-sandbox`):** Ships `AirgapLocal` privacy, `Cedar` fail-closed policies, and OS confinement to *every* free local user — never gating safety behind Enterprise seats. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary Electron IDE susceptible to sudden corporate acquisitions and forced rebrands.
* Gating baseline privacy and security isolation behind paid Pro/Enterprise plans.
* Tight lock-in to one closed harness + hosted fast-inference endpoint.

---

## Primary Sources

* [Windsurf / Devin Desktop](https://devin.ai)
* [Cognition Blog — SWE-1.5 Announcement](https://cognition.ai/blog)
* [VentureBeat — Cognition Acquires Windsurf](https://venturebeat.com)
* [DevOps.com — Windsurf Acquisition Timeline](https://devops.com)

---

## Cross-References

* [Devin Dossier](../devin/README.md)
* [Cursor Dossier](../cursor/README.md)
* [Google Antigravity Dossier](../google-antigravity/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
