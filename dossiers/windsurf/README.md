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
* **Mid-stream Cascade recovery (pain point):** Complex multi-file loops lack seamless transactional rollback when an agent drifts mid-task, sometimes forcing full task restarts.

---

## Architectural Trade-offs and Limitations

* **Closed-source vertical lock-in:** Co-designing `SWE-1.5` + Cerebras + Cascade optimizes vendor speed at the cost of zero self-hosting, zero source audits, and vendor lock-in.
* **Electron runtime tax:** Inherits Chromium + Node memory overhead and continuous `Code - OSS` rebase cost.
* **No local multi-worktree DAG or blind oracle:** Parallel background autonomy pushes users toward paid cloud Devin seats rather than local CoW worktrees and `srx-oracle`.
* **Weak transactional rollback:** Mid-loop recovery lags two-phase checkpoint systems.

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
