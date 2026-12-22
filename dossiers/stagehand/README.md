# Stagehand (`browserbase/stagehand`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [browserbase/stagehand](https://github.com/browserbase/stagehand) | [Stagehand Docs](https://www.stagehand.dev)
* **Access & License:** SDK **`MIT`**; optional Browserbase cloud **Proprietary** SaaS
* **Language / Stack:** **TypeScript** (primary; Python, Go, Java, Rust SDK ecosystem) + Playwright-style browser API (`act`, `extract`, `observe`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stagehand** (`browserbase/stagehand`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `browserbase/stagehand` | SPDX `MIT` | release `@browserbasehq/stagehand@4.5.0` | stars `26,385` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library SDK run inside `Node.js`/`Python`/CI test scripts and runners. |
| **TUI** | None | No terminal ADE ships. |
| **Desktop GUI** | None | Drives headless or Browserbase-hosted `Chromium` windows. |
| **IDE** | Indirect | Written and debugged inside standard IDEs and CI test harnesses. |
| **Web** | Full | Primary automation target plus `Browserbase Cloud` replay video and log dashboard. |
| **Mobile** | None | Desktop/responsive web viewport testing only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **AI-native Playwright primitives (`act`, `extract`, `observe`):** Pairs natural-language actions and schema-validated reads atop deterministic Playwright-style page APIs.
* **`v4` / `v4.5` locator upgrades:** Adds `getByRole()`, `getByText()`, chaining, and cost-saving routing so deterministic selectors run free before any LLM call.
* **Multi-language SDKs:** Expanded past `TypeScript` to `Python`, `Go`, `Java`, and `Rust` clients targeting Stagehand/Browserbase APIs.
* **Self-hosted local mode:** Runs locally over `Chromium`/`Playwright` without mandatory `Browserbase` cloud plans.

---

## Core Concepts and Technical Mechanisms

`Stagehand` (`@browserbasehq/stagehand@4.5.0`, `MIT` SDK) layers AI primitives (`act`, `extract`, `observe`) atop deterministic `Playwright`-style browser locators with optional `Browserbase` cloud hosting.

* **Hybrid deterministic + AI flow:** Mixes exact `Playwright` selectors (`getByRole`, `getByText`) with AI `act()`/`observe()` fallback when DOM markup shifts.
* **Schema-validated `extract()`:** Uses `Zod` or `JSON Schema` definitions to return typed structured records from web pages.
* **Action caching:** Reuses observed element mappings across repeated runs to cut recurring LLM token spend.
* **Free deterministic fast path (`v4.5`):** Executes `getByRole()` and `getByText()` locators at zero token cost before model fallback.
* **Locator chaining:** Composes scoped selectors cleanly to cut flaky matches inside complex SPAs.
* **Polyglot client SDKs:** Covers `TypeScript`, `Python`, `Go`, `Java`, and `Rust` callers over unified semantics.
* **Self-hosted local `Chromium`:** Runs local QA scripts without requiring `Browserbase` cloud accounts.
* **Optional `Browserbase Cloud`:** Offers paid replay videos, proxies, and managed stealth browser fleets.
* **DOM taint surface:** `observe()` and `extract()` feed untrusted page text straight into LLMs unless tagged `UntrustedExternal`.
* **Heavy external runtime:** `Node.js` + `Chromium` spend hundreds of MB outside Sharbh's `<50 MB` idle `srxd`.

```mermaid
flowchart LR
    Test["QA Script / srx-verify (Interop)"] --> Sdk["Stagehand v4.5.0 (MIT SDK)"]
    Sdk --> Det["Deterministic Locators (getByRole / getByText)"]
    Sdk --> Ai["AI Primitives (act / extract / observe)"]
    Det --> Browser["Local Chromium / Optional Browserbase Cloud"]
    Ai --> Browser
    Browser --> Out["Schema-Validated JSON + Assertions"]
```

---

## Release Notes and Feature Evolution

* **`v4` / `v4.5` deterministic-first pivot:** Added `getByRole()`, `getByText()`, locator chaining, and action-routing savings before calling LLMs.
* **`@browserbasehq/stagehand@4.5.0` (`26,376` stars, pushed `2026-12-20`):** Active `MIT` SDK release across `TS`, `Python`, `Go`, `Java`, and `Rust`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process browser QA **`Interop`** running inside isolated local profiles.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / API | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `getByRole` / `getByText` | SDK API | Zero-token deterministic locator | Preferred before AI calls |
| `act` / `extract` / `observe` | SDK API | AI fallback + schema extraction | Tagged `UntrustedExternal` |
| Local `Chromium` mode | Env/config | Runs offline with no cloud SaaS | Default under `AirgapLocal` |
| `Browserbase` API key | Secret | Enables paid cloud browser fleet | Never mandatory in Sharbh |
| Isolated browser profile | Sandbox | Keeps cookies off personal logins | Enforced by `srx-sandbox` |

---

## Developer Workflow Analysis

1. **Isolate browser profile:** `srx-sandbox` launches a fresh profile free of personal logins or cookies.
2. **Cap parallel browsers:** Resource Lease Broker limits concurrent headless `Chromium` instances on laptops.
3. **Prefer deterministic locators:** Tests run `getByRole()` / `getByText()` first before AI `act()` fallback.
4. **Taint extracted DOM text:** `observe()` and `extract()` outputs carry `UntrustedExternal` labels.
5. **Attach QA envelope:** `srx-verify` records E2E pass/fail verdicts beside `cargo-nextest` tied to `ChangeId`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `26,376` GitHub stars (`browserbase/stagehand`, `@browserbasehq/stagehand@4.5.0`, pushed `2026-12-20`).
* **Cost/latency savings of deterministic locators:** Running `getByRole`/`getByText` directly avoids per-step LLM calls (`Unmeasured` exact ratio inside Sharbh CI).
* **External runtime footprint:** `Node.js` + `Chromium` consumes hundreds of MB outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via DOM:** `observe()` and `extract()` pass untrusted web text straight into LLMs unless tagged `UntrustedExternal`.
* **Optional cloud custody:** `Browserbase Cloud` routes target URLs, DOM snapshots, and cookies through proprietary SaaS.
* **Large `npm` + `Chromium` stack:** External deps live outside Sharbh's curated `Cargo.lock`.
* **Cookie/profile bleed:** Shared profiles expose developer sessions to automated test scripts.
* **Web-only scope:** Covers browser flows rather than native desktop, mobile, or CLI testing.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `4.5.0` as of `2026-12-20`; DOM prompt injection and profile isolation dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Popular `MIT` SDK (`26,376` stars, `4.5.0`); hybrid `Playwright` + AI primitives; `Zod` extraction; polyglot SDKs; local self-host mode. |
| **Weaknesses** | Heavy `Node.js`/`Chromium` footprint; paid `Browserbase` cloud upsells; web-only scope; DOM injection exposure. |
| **Opportunities** | Attach local Stagehand E2E scripts via `srx-verify` with `VerificationEnvelope` bound to `ChangeId` (`FF-QA-001`). |
| **Threats** | Prompt-injected DOM text steering agent actions and personal cookie leakage in un-isolated browser profiles. |

### Strategic Takeaways

* **SO:** Run user-configured Stagehand scripts locally out-of-process behind `srx-verify` and `Cedar` (`FF-QA-001`).
* **WO:** Cap parallel `Chromium` instances with the Resource Lease Broker so laptops stay responsive (`ADR-0001`, `ADR-0003`).
* **ST:** Isolate profiles strictly and tag all `extract()`/`observe()` outputs `UntrustedExternal` (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `Node.js`/`Chromium` in `srxd` or mandate `Browserbase Cloud` for local QA (`ADR-0002`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Stagehand` (`MIT` `Interop`) | Plain `Playwright` (`Apache-2.0`) | `Browserbase Cloud` (SaaS) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` SDK (`$0` + LLM tokens) | `Apache-2.0` (`$0` OSS) | Commercial SaaS tiers | Zero forced SaaS |
| **Idle Footprint** | `Node.js` + `Chromium` on demand | `Chromium` on demand | Remote cloud browsers | Zero idle `srxd` |
| **Offline / Air-Gap** | Local `Chromium` works offline | Full offline local apps | Blocked (cloud host) | Local-first |
| **Resilience** | Deterministic + AI fallback | Exact locators only | Same SDK + stealth fleet | Cost-bounded |
| **Sharbh Status** | Optional local `Interop` | Companion dossier | Optional user BYO | Isolated profile |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **QA Engineer** | Keep E2E tests resilient and cheap. | Pure-AI step costs add up. | Zero; reuse `v4.5` SDK. | Deterministic-first `Interop`. |
| **Security Engineer** | Stop DOM prompt injection. | Web text steers LLM tools. | Low; taint-tag payloads. | `UntrustedExternal` + profile cap. |
| **Solo Developer** | Test web UIs without cloud fees. | Stealth SaaS requires billing. | Zero; run local `Chromium`. | Lease-capped local runner. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Phishing page mimics local test app. | Scoped test URLs. | Restrict egress in `srx-sandbox`. |
| **Tampering** | Hostile DOM injects prompt command. | `UntrustedExternal` tag. | Gate follow-up tool calls via `Cedar`. |
| **Repudiation** | Disputed E2E pass/fail result. | Action logs / replays. | Record outcome in `VerificationEnvelope`. |
| **Information Disclosure** | Script reads personal login cookies. | Isolated fresh profile. | Block host browser profile mounts. |
| **Denial of Service** | Many browsers drain laptop RAM. | Lease Broker concurrency cap. | Enforce per-run timeout and reap. |
| **Elevation of Privilege** | Compromised `Chromium` escapes host. | OS sandbox wrapper. | Run inside `srx-sandbox` boundaries. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **DOM prompt injection steers agent** | Critical | Medium | Unsafe tool/file action | `UntrustedExternal` gate | Require user approval on tainted action. |
| **Personal cookie/session leak** | Critical | Low | Account compromise | Profile path check | Use ephemeral clean profile always. |
| **Headless `Chromium` RAM spike** | High | High | Laptop swap / freeze | Lease Broker monitor | Cap concurrent browser workers. |
| **Cloud SaaS dependency offline** | Medium | Medium | Blocked QA run | Network check | Run local `Chromium` mode default. |
| **LLM cost spike from fallback loop** | Low | High | Token budget overrun | Step cost cap | Prefer `getByRole`/`getByText` first. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, frontend teams, and browser-agent builders who pair Playwright locators with AI resilience across TypeScript, Python, Go, Java, and Rust. |
| **Positioning & Messaging** | Frames Stagehand (`v4.5.0`) as deterministic-first browser automation (`getByRole`, `getByText`) with AI primitives (`act`, `extract`, `observe`) and `Zod` schemas. |
| **Distribution & Acquisition Channels** | `browserbase/stagehand` (`26,385` stars, `MIT`), `npm` (`@browserbasehq/stagehand@4.5.0`), polyglot SDKs, and `stagehand.dev` documentation. |
| **Pricing, Packaging & Monetization** | SDK stays free `MIT` for local `Chromium` runs; optional proprietary *Browserbase Cloud* monetizes stealth browser fleets, proxies, and replay videos (`Undisclosed` rates). |
| **Sales Motion & Adoption Loop** | Open-source local `Playwright` adoption funnels teams that hit local browser scaling or replay pain into paid *Browserbase Cloud* tiers. |
| **Ecosystem, Partnerships & Moats** | Massive `26,385`-star community, multi-language SDKs, action caching, and zero-token `v4.5` locator routing backed by Browserbase infrastructure. |
| **Retention, Expansion & Risks** | Indirect DOM prompt injection via `extract()`/`observe()`, personal cookie bleed in shared profiles, and heavy `Node.js` + `Chromium` RAM spikes hurt local reliability. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Invoke user-configured Stagehand scripts strictly as an optional out-of-process browser QA `Interop` under `srx-verify` (`FF-QA-001`, `ADR-0001`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Run local `Chromium` inside isolated `srx-sandbox` profiles capped by Sharbh's Resource Lease Broker. Tag DOM reads `UntrustedExternal` and record pass/fail verdicts inside `VerificationEnvelope` bound to `ChangeId` (`ADR-0002`, `ADR-0003`, `ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Boundary messaging:** Keep `Browserbase Cloud` optional and keep `Node.js` and `Chromium` out of Sharbh's core `MIT` `srxd` daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean hybrid model pairing deterministic `Playwright` locators (`getByRole`, `getByText`) with `act()`, `extract()`, and `observe()` under an `MIT` SDK.
* Active `v4.5` release velocity and multi-language SDK expansion.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Calls user-configured Stagehand scripts locally inside isolated profiles behind `Cedar` policies and `srx-sandbox` with zero proprietary `Browserbase` dependency (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-QA-001`).
* **Resource Lease Broker and `UntrustedExternal`:** Caps parallel headless browsers and treats extracted DOM payloads as untrusted inputs (`ADR-0003`, `ADR-0005`, `ADR-0007`).
* **Unified `VerificationEnvelope`:** Attaches pass/fail E2E outputs beside Rust `cargo-nextest` results bound to `ChangeId` (`ADR-0002`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make proprietary `Browserbase` cloud hosting mandatory for local QA tests.
* Never bundle `Node.js` or `Chromium` inside Sharbh's core `MIT` daemon binary.
* Never trust extracted DOM text without `TrustRank` taint protection.

---

## Primary Sources

* [browserbase/stagehand Repository (`MIT`)](https://github.com/browserbase/stagehand)
* [Stagehand Documentation](https://www.stagehand.dev)
* [Playwright MCP Dossier](../playwright-mcp/README.md)

---

## Cross-References

* [Playwright MCP Dossier](../playwright-mcp/README.md)
* [Browser-Use Dossier](../browser-use/README.md)
* [Chrome DevTools MCP Dossier](../chrome-devtools-mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
