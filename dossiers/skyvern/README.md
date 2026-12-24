# Skyvern (`Skyvern-AI/skyvern`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Skyvern-AI/skyvern](https://github.com/Skyvern-AI/skyvern) | [Skyvern Official Site](https://www.skyvern.com)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong network copyleft — incompatible with Sharbh's `Apache-2.0` core and Cargo allowlist)
* **Language / Stack:** **Python** + Playwright + vision LLMs + PostgreSQL/database backend
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Skyvern** (`Skyvern-AI/skyvern`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Skyvern-AI/skyvern` | SPDX `AGPL-3.0` | release `v1.0.59` | stars `23,733` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python CLI (`skyvern run`) launches workflow servers and Playwright runners. |
| **TUI** | None | Browser-driven visual workflow builder rather than a terminal UI. |
| **Desktop GUI** | None | Web dashboard plus headless/headed Chromium instances only. |
| **IDE** | Indirect | Triggered over REST APIs or MCP from coding agents. |
| **Web** | Full | Primary Skyvern Cloud / self-hosted workflow studio with replay videos and step logs. |
| **Mobile** | None | Targets desktop web portals and responsive web flows. |
| **Tablet** | None | Same web-only automation scope. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Vision-first resilience:** Pairs Playwright DOM extraction with vision LLM reasoning so workflows survive CSS selector renames, dynamic layouts, and redesigned web portals.
* **Persistent workflow artifacts:** Stores execution traces, screenshots, video replays, and downloaded files inside PostgreSQL/object-store backends.
* **Anti-bot / CAPTCHA posture note:** Commercial cloud tiers target enterprise portal automation; Sharbh strictly forbids solving or bypassing CAPTCHAs or bot checks in any clean-room tool.
* **Copyleft license barrier:** **`AGPL-3.0`** network copyleft blocks code reuse, vendoring, or prompt copying inside `MIT` Sharbh.

---

## Core Concepts and Technical Mechanisms

* **Multi-pass agent loop:** Splits web tasks across `planner`, `actor`, and `validator` vision LLM passes inside `skyvern/forge/agent.py`.
* **Visual DOM grounding:** Combines `Playwright` `DOM` snapshots with box-annotated screenshots so flows survive `CSS` selector or `XPath` changes.
* **Core package layout (`skyvern/forge/`):** Houses the `FastAPI` server routes, prompt templates, and browser execution loops in `Python`.
* **Workflow block engine:** Chains `Browser Task`, `Login`, `Extraction`, `Go to URL`, `Loop`, `Conditional`, and `Wait` blocks into multi-step graphs.
* **Document and integration blocks:** Adds `File Download`, `File Parser`, `PDF Fill`, and `HTTP Request` steps for end-to-end portal automation.
* **Typed schema extraction:** Validates scraped form and table payloads against `Pydantic` models and `JSON Schema` contracts before API return.
* **CLI server launchers:** Boots the backend API with `skyvern run server` or starts both backend and web studio with `skyvern run all`.
* **REST and MCP triggers:** Exposes workflow execution endpoints over `REST` and connects coding agents through `MCP`.
* **Persistent trace storage:** Writes step screenshots, `DOM` snapshots, downloaded files, and `WebM` replay videos into `PostgreSQL` and object stores.
* **Stateful browser profiles:** Reuses `Chromium` session cookies and portal auth state across scheduled or multi-step runs.
* **Copyleft license boundary:** Ships under `AGPL-3.0` (`v1.0.59`), which blocks direct code, prompt, or template reuse inside `MIT` Sharbh.

```mermaid
flowchart LR
    Goal["Web Workflow Goal + Schema"] --> Plan["Skyvern Planner (Python, AGPL-3.0)"]
    Plan --> Pw["Playwright / Chromium Session"]
    Pw --> Vis["Screenshot + DOM to Vision LLM"]
    Vis --> Act["Click / Type / Download Action"]
    Act --> Pw
    Pw --> Db["Postgres + Trace Replay Videos"]
```

---

## Release Notes and Evolution

* **Release snapshot (`v1.0.59`, pushed `2026-12-20`):** `Skyvern-AI/skyvern` (`23,720` stars, `AGPL-3.0`) runs Python + `FastAPI` + `Playwright` + `PostgreSQL` vision-LLM browser workflows.
* **Vision-first workflow architecture:** Splits navigation into `planner`, `actor`, and `validator` passes with bounding-box screenshots, `Pydantic`/JSON Schema extraction, and WebM replay artifacts.
* **Copyleft boundary:** Strong network copyleft (`AGPL-3.0`) keeps Skyvern strictly excluded from Sharbh code, prompts, and templates.
* **Release-history note:** Detailed per-tag changelog entries before `v1.0.59` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Component / Mode | Scope | Behavior | Sharbh Mapping (`srx-verify`) |
| --- | --- | --- | --- |
| `skyvern run server` | CLI launcher | Starts `FastAPI` + `Playwright` server | Lazy `srx-drive` / `srx-verify` |
| `planner` / `actor` / `validator` | Agent loop | Vision LLM bounding-box passes | CDP/AX-tree first, vision fallback |
| JSON Schema / `Pydantic` | Output spec | Validates extracted form/table data | Typed `srx-verify` result schema |
| `PostgreSQL` + object store | State backend | Traces, screenshots, WebM replays | Embedded SQLite + local CAS |
| Browser profiles | Session state | Holds cookies and portal auth | Clean sandboxed profile + HITL gate |
| `AGPL-3.0` license | Compliance | Network copyleft restriction | Strictly excluded; clean-room `MIT` |

* **Compliance note:** Sharbh refuses to automate CAPTCHA solving or anti-bot bypass mechanisms in any clean-room tool.

---

## Developer Workflow Analysis

1. **Launch self-hosted server:** An operator runs `skyvern run server` backed by `FastAPI`, `Playwright`, Chromium, and `PostgreSQL`.
2. **Submit workflow goal:** A caller supplies a target URL, task goal, and output JSON Schema / `Pydantic` contract.
3. **Navigate visually:** The `planner`, `actor`, and `validator` loop captures annotated screenshots and DOM views to execute clicks and inputs.
4. **Extract structured output:** Scraped form or table records validate against the supplied schema before API return.
5. **Inspect replays:** Engineers review step screenshots, DOM snapshots, and WebM replay videos to triage flaky portal runs.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `23,720` GitHub stars (`Skyvern-AI/skyvern`, release `v1.0.59`, pushed `2026-12-20`).
* **Latency and token cost vs. CDP/accessibility:** Sending screenshots + vision LLM calls every click costs substantially more tokens and seconds than structured accessibility-tree/CDP commands (`Unmeasured` exact ratio inside Sharbh CI).
* **Heavy runtime footprint:** Python + Playwright + Chromium + database stack consumes gigabytes of RAM outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` network copyleft exclusion:** Linking, bundling, or copying Skyvern code or prompts compromises Sharbh's permissive `MIT` core license.
* **Indirect prompt injection via web content:** Malicious DOM text or hidden images hijack vision-driven browser agents into exfiltrating cookies or submitting unintended forms.
* **Credential & cookie blast radius:** Automating authenticated portals risks exposing session tokens unless confined inside isolated browser profiles with human confirmation gates.
* **High operational stack weight:** Requires Python, Chromium, and external DB backends unsuitable for lightweight local ADE installs.

---

## Architectural Trade-offs and Limitations

* **Incompatible license:** Quarantined strictly from Sharbh code, templates, and prompts.
* **Vision-heavy cost/speed tax:** Slower and costlier than accessibility-tree-first CDP automation for ordinary developer QA tasks.
* **No unified ADE integration:** Disconnected from local worktree diffs, `ChangeId` provenance, and `srx-verify` blind holdouts.

---

## SWOT Analysis

* **Strengths:** Layout-resilient visual grounding, schema-validated JSON extraction, full WebM replay traces, and `23,720` GitHub stars (`v1.0.59`).
* **Weaknesses:** Strong `AGPL-3.0` network copyleft exclusion, heavy Python + Chromium + `PostgreSQL` stack, and high screenshot/vision token cost.
* **Opportunities:** Motivates Sharbh's accessibility-tree-first CDP runner with local vision fallback only when DOM trees fail (`FF-QA-001`).
* **Threats:** Malicious DOM text or hidden images can trigger indirect prompt injection against authenticated browser profiles.

---

## Competitive Positioning and TCO

| Dimension | Skyvern (`v1.0.59`) | Sharbh `srx-verify` Target |
| --- | --- | --- |
| Primary license | `AGPL-3.0` (excluded) | Clean-room `MIT` core |
| Navigation mode | Vision-LLM screenshot first | CDP / accessibility tree first |
| Runtime stack | Python + `FastAPI` + Chromium + DB | Native Rust + optional `MIT` `Interop` |
| Token cost per click | High (repeated screenshots) | Low (structured AX/DOM refs) |
| Offline / local footprint | Multi-GB stack + DB | Lazy profile on demand |
| Bot/CAPTCHA policy | Commercial portal positioning | Hard stop for human completion |

* **Compliance and token TCO:** Accessibility-first `MIT` automation avoids `AGPL-3.0` obligations while cutting per-step vision token spend.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **QA automation engineer:** Wants resilient browser verification that survives minor CSS selector renames with replay artifacts.
* **Compliance officer:** Wants strict `MIT` licensing with zero `AGPL-3.0` code and mandatory human pauses for logins or CAPTCHAs.
* **ADE builder:** Wants fast, low-token CDP checks tied to local worktree diffs and `srx-oracle` holdouts.
* **Switching costs:** Low for greenfield ADE QA; teams drop `AGPL-3.0` Skyvern servers and use `playwright-mcp`, `chrome-devtools-mcp`, or `browser-use` optionally.

---

## STRIDE Threat Model

| Category | Risk in Skyvern (`v1.0.59`) | Mitigation in Sharbh (`srx-verify`) |
| --- | --- | --- |
| **Spoofing** | Fake web portal mimics authenticated target | Explicit origin allowlist + HITL login gate |
| **Tampering** | Hidden DOM/image text hijacks vision agent | Tag all web content low `TrustRank` |
| **Repudiation** | Unaudited automated form submissions | Log step traces and approvals in `srx-audit.db` |
| **Information Disclosure** | Shared cookies leak across automated runs | Clean isolated ephemeral browser profiles |
| **Denial of Service** | Vision loop spins on dynamic page reloads | Step budgets + persistent circuit breakers |
| **Elevation of Privilege** | Portal automation executes unauthorized buy/send | Mandatory human confirmation on sensitive actions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` code contamination | Core `MIT` license violation | High | CI license scanner | Strict clean-room quarantine; zero copy |
| Indirect prompt injection | Data exfiltration or wrong submit | High | `TrustRank` / egress alert | Untrusted data boundary + HITL gates |
| Vision token cost spike | Budget exhaustion on simple QA | Medium | Token meter threshold | CDP / AX-tree first; vision only on fallback |
| CAPTCHA or login gate | Workflow blocks or violates policy | Medium | Challenge detection | Pause immediately for human completion |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, back-office operations teams, and portal workflow builders needing layout-resilient web automation (`23,733` stars). |
| **Positioning & Messaging** | Vision-LLM browser agent (`v1.0.59`) replacing brittle XPath selectors with `planner`/`actor`/`validator` screenshot reasoning and WebM replay debugging. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`Skyvern-AI/skyvern`), self-hosted `skyvern run server` (`FastAPI` + `Playwright` + `PostgreSQL`), and `skyvern.com` Cloud. |
| **Pricing, Packaging & Monetization** | Open-core `AGPL-3.0` server (`$0` plus vision-LLM API spend) paired with commercial Skyvern Cloud tiers; exact SaaS pricing and ARR remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-hosted `Playwright` + `Pydantic` JSON extraction proves layout resilience quickly, then operational complexity pulls teams toward Skyvern Cloud. |
| **Ecosystem, Partnerships & Moats** | Bounding-box visual grounding, `Pydantic`/JSON Schema validation, and step-by-step DOM plus WebM traces create strong portal-automation stickiness. |
| **Retention, Expansion & Risks** | Strong `AGPL-3.0` copyleft exclusion, high vision-token cost per click, multi-GB Python/Chromium/DB weight, and DOM prompt injection block ADE adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win engineering and compliance teams blocked by `AGPL-3.0` network copyleft, multi-GB Python/Chromium/`PostgreSQL` infrastructure, and expensive screenshot-first vision loops.
* **Migration and proof-of-value motion:** Shift browser QA onto clean-room `MIT` `srx-verify` and `srx-drive` (`FF-QA-001`, `ADR-0001`, `ADR-0006`). Use fast CDP and accessibility trees first, isolate profiles with `TrustRank` guards, and log `srx-audit.db` receipts (`ADR-0007`).
* **Counter-messaging:** Accessibility-first `MIT` QA with optional permissive `Interop` (`browser-use`, `playwright-mcp`, `chrome-devtools-mcp`) and mandatory human stops for logins or CAPTCHAs beats `AGPL-3.0` vision bloat.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Resilient layout-independent web navigation pairing Playwright with visual grounding and schema-validated extraction.
* Full replay videos and step logs simplify debugging failed multi-step portal flows.

### How Sharbh Outperforms or Uses This

* **Clean-room `MIT` accessibility-first QA (`srx-verify`):** Uses structured CDP / accessibility trees first (fast, low-token), escalating to local vision grounding only when DOM trees fail — zero `AGPL-3.0` code (`ADR-0001`, `ADR-0006`, `FF-QA-001`).
* **Isolated profiles + `TrustRank` + HITL gates:** Confines browser automation to clean sandboxed profiles, tags all web content as untrusted data, and halts for human confirmation on logins, payments, or CAPTCHAs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Optional permissive `Interop`:** Pairs cleanly with `MIT` `browser-use`, `Apache-2.0` `playwright-mcp`, or `BSD-3-Clause` `chrome-devtools-mcp` when developers opt in (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link, vendor, or copy `AGPL-3.0` source code or prompts from Skyvern.
* Never automate CAPTCHA solving or anti-bot bypass mechanisms.
* Never run vision-first full-screenshot loops where structured CDP/accessibility trees already work.

---

## Primary Sources

* [Skyvern-AI/skyvern Repository (`AGPL-3.0`, Excluded)](https://github.com/Skyvern-AI/skyvern)
* [Skyvern-AI/skyvern releases (`v1.0.59`)](https://github.com/Skyvern-AI/skyvern/releases)
* [Skyvern Official Site](https://www.skyvern.com)
* [Playwright MCP Dossier](../playwright-mcp/README.md)

---

## Cross-References

* [Browser-Use Dossier](../browser-use/README.md)
* [Playwright MCP Dossier](../playwright-mcp/README.md)
* [Chrome DevTools MCP Dossier](../chrome-devtools-mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
