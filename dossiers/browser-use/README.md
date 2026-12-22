# Browser-Use (`browser-use/browser-use`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [browser-use/browser-use](https://github.com/browser-use/browser-use) | [Browser Use Docs](https://docs.browser-use.com)
* **Access & License:** Open-source, **`MIT`** (hosted Browser Use Cloud offering is commercial SaaS)
* **Language / Stack:** **Python** + Playwright / CDP + vision-language models (local or cloud stealth browsers)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Browser-Use** (`browser-use/browser-use`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `browser-use/browser-use` | SPDX `MIT` | release `1.0.12` | stars `124,022` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python CLI and script runners launch autonomous multi-step browser tasks locally or against cloud browsers. |
| **TUI** | None | Logs action steps to stdout rather than a full-screen TUI. |
| **Desktop GUI** | None | Drives headless or headed Chromium windows externally. |
| **IDE** | Indirect | Invoked from coding agents via Python scripts or MCP wrappers. |
| **Web** | Full | Hosted Browser Use Cloud dashboard runs parallel remote browser sessions and replay recordings. |
| **Mobile** | None | Desktop web automation scope only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Indexed DOM + visual grounding:** Annotates interactive DOM elements with numeric overlay badges combined with accessibility/DOM trees so LLMs select targets accurately with fewer coordinate errors.
* **Cloud stealth backend:** Optional Browser Use Cloud hosts remote browser sessions with proxies and replay logs; can also connect downstream `playwright-mcp` or `chrome-devtools-mcp` sessions.
* **Multi-provider model hooks:** Swaps across OpenAI, Anthropic, Google, and local OpenAI-compatible vision/text endpoints.
* **Massive open-source traction:** `123,942` GitHub stars (`release 1.0.12`, pushed `2026-12-16`).

---

## Core Concepts and Technical Mechanisms

* **Autonomous goal-to-action browser loop:** Accepts open-ended natural-language goals, reads current DOM/screenshot state, plans clicks/typing/tab switches, and self-corrects across multi-page journeys.
* **Hybrid DOM-badge + screenshot representation:** Cuts pixel hallucination by pairing structured element IDs with visual screenshots only when needed.
* **Session reuse over CDP:** Attaches cleanly to local Chromium instances or remote CDP endpoints via Playwright.
* **Cloud auth controls:** Reads `BROWSER_USE_API_KEY` for optional `Browser Use Cloud` and `bu-4.0` gateway sessions (denied under `AirgapLocal`).
* **Profile persistence:** Configures `BrowserProfile`, `profile`, and `cloud_profile_id` for reusable state; Sharbh forces disposable profiles (`FF-QA-001`).
* **Headless execution flag:** Defaults to `headless=True` (`--headless`) and isolated `user_data_dir` directories for CI QA.
* **CDP URL attachment:** Connects via `cdp_url` (`--remote-debugging-port=9222`), avoiding personal authenticated browser profiles.
* **Multi-provider vision hooks:** Swaps across `OpenAI`, `Anthropic`, `Google`, and local OpenAI-compatible vision endpoints.
* **Human anti-bot boundary:** Never invokes stealth or CAPTCHA bypass features; pauses gated pages for direct human interaction.
* **Untrusted web taint:** Marks `DOM` and screenshot text `UntrustedExternal` before `srx-verify` and `AgentPolicyGate` evaluation.

```mermaid
flowchart LR
    Goal["QA / Web Verification Goal"] --> Py["browser-use (Python, MIT, 1.0.12)"]
    Py --> Cdp["Playwright / CDP Bridge"]
    Cdp --> Browser["Isolated Chromium Profile (Local / Cloud)"]
    Browser --> State["Indexed DOM + Optional Screenshot"]
    State --> Py
```

---

## Release Notes and Feature Evolution

* **`1.0.12` (`pushed 2026-12-16`, `123,942` stars, `MIT` core plus commercial Browser Use Cloud):** Unites indexed DOM overlay badges with optional screenshots, `BrowserProfile` local/cloud session state, and Playwright/CDP attachment across local Chromium and hosted browsers.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Env / Parameter | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Cloud authentication** | `BROWSER_USE_API_KEY`, `browser-use login` | Required for Browser Use Cloud and `bu-4.0` gateway | Denied under `AirgapLocal`; opt-in `Interop` |
| **Profile state** | `BrowserProfile`, `profile`, `cloud_profile_id` | Persists cookies and logins across runs | Isolated disposable profile (`FF-QA-001`) |
| **Headless mode** | `headless=True`, `--headless` | Runs Chromium without a visible GUI window | Default for CI and background QA |
| **User data dir** | `user_data_dir`, `--user-data-dir` | Custom directory for cache and session data | Ephemeral sandbox directory |
| **Attach via CDP** | `cdp_url` (`--remote-debugging-port=9222`) | Drives an already-running Chromium window | Never attach personal profiles by default |

---

## Developer Workflow Analysis

1. **Configure isolation:** Developer sets `--headless` and a disposable `user_data_dir` (avoiding personal browser profiles).
2. **Submit QA goal:** Developer gives an open-ended navigation or verification goal over Python or CLI runner.
3. **Act on indexed DOM:** Agent alternates between numeric DOM badges and screenshots over Playwright/CDP to click and type accurately.
4. **Gate auth and evidence:** Runner pauses for logins or CAPTCHAs, tags page text `UntrustedExternal`, and feeds findings into `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release velocity:** `123,942` GitHub stars (`browser-use/browser-use`, release `1.0.12`, pushed `2026-12-16`).
* **External runtime weight:** Python + Playwright + Chromium requires substantial RAM outside Sharbh's `<50 MB` pure-Rust daemon (`Unmeasured` exact peak RSS inside Sharbh CI).
* **Task reliability & cost:** Multi-step autonomous accuracy varies heavily by site complexity and model (`Unmeasured` independently in Sharbh harnesses).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via DOM/web:** Untrusted web pages inject hidden text steering browser agents to exfiltrate local session cookies or perform unintended actions.
* **Authenticated profile risk:** Attaching to live day-to-day browser cookies exposes personal logins, banking tabs, and enterprise SSO sessions.
* **Python + Chromium supply chain:** Large external dependency footprint sits outside Sharbh's pure-Rust `Cargo.lock`.
* **Anti-bot/CAPTCHA boundary:** Sharbh never invokes cloud anti-bot or CAPTCHA bypass features; gated pages pause for direct human interaction.

---

## Architectural Trade-offs and Limitations

* **Python runtime dependency:** Cannot embed natively inside Sharbh's single-binary `MIT` Rust daemon.
* **Non-deterministic agent loop:** Slower and less repeatable than deterministic Playwright E2E specs for CI regression gates.
* **Missing IDE/VCS integration:** No native `ChangeId` provenance or Refinery merge-queue coupling.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `MIT` core (`1.0.12`, `123,942` stars), indexed DOM overlay badges + optional screenshots, multi-provider vision hooks, and Playwright/CDP attachment. |
| **Weaknesses** | Heavy Python + Playwright + Chromium footprint outside `<50 MB` Rust `srxd`, non-deterministic loops vs. Playwright E2E, and commercial `Browser Use Cloud` split. |
| **Opportunities** | Invoke user-installed `browser-use` strictly out-of-process in disposable sandbox profiles (`FF-QA-001`) while prioritizing deterministic Playwright/CDP assertions in `srx-verify`. |
| **Threats** | Indirect prompt injection from untrusted DOM text risks cookie theft; attaching personal authenticated browser profiles exposes SSO/banking sessions. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`browser-use` (`1.0.12`)** | `MIT` core + commercial Cloud SaaS (`Undisclosed` price in dossier) | Exploratory multi-step autonomous browser QA with vision models. | Non-deterministic loops and heavy Python/Chromium RAM. |
| **`Playwright` / `CDP` (direct)** | Permissive OSS (`$0` software) | Repeatable CI regression gates and traces inside `srx-verify`. | Requires deterministic specs rather than free-form prompts. |
| **Cloud Stealth Browsers** | Proprietary SaaS (`Undisclosed` price) | Hosted parallel replay sessions. | Denied under `AirgapLocal`; anti-bot bypass excluded by policy. |

* **Operational TCO:** Core library is free (`MIT`); cloud pricing and peak Python/Playwright/Chromium RSS remain `Undisclosed` or `Unmeasured` inside Sharbh CI.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **QA Automation Engineer Persona:** Uses indexed DOM badges and screenshots for exploratory web verification over `--headless` disposable profiles.
* **CI Maintainer:** Prefers deterministic Playwright/CDP assertions and `chrome-devtools-mcp` traces for repeatable merge gates.
* **Security-Conscious Developer:** Runs `browser-use` only as out-of-process `Interop` inside `srx-sandbox` with `UntrustedExternal` taint tags.
* **Switching costs:** Low for Playwright/CDP targets; moderate when converting exploratory agent goals into deterministic regression suites.

---

## STRIDE Threat Model

| Threat | Mechanism in `browser-use` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Phishing page mimics trusted login portal inside automated session. | Pause on login or CAPTCHA walls for direct human review (`ADR-0008`). |
| **Tampering** | Hidden DOM text injects prompts steering clicks or form submissions. | Tag all page text `UntrustedExternal` and gate actions via `AgentPolicyGate`. |
| **Repudiation** | Non-deterministic agent runs complicate reproducible bug evidence. | Prioritize deterministic Playwright/CDP traces inside `srx-verify`. |
| **Information Disclosure** | Attaching personal `cdp_url` profiles exposes cookies and enterprise SSO tokens. | Enforce disposable ephemeral `user_data_dir` profiles with zero credential mounts (`FF-QA-001`). |
| **Denial of Service** | Heavy Chromium + Python processes exhaust laptop RAM or stall in retry loops. | Isolate out-of-process with timeouts outside `<50 MB` `srxd` (`ADR-0001`). |
| **Elevation of Privilege** | Compromised web payload attempts local escape via unisolated browser hooks. | Run strictly inside `srx-sandbox` and `Cedar` policies (`ADR-0006`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Prompt injection via untrusted DOM content** | High | High | `UntrustedExternal` policy check | Deny credential mounts and gate actions through `AgentPolicyGate`. |
| **Personal session cookie exposure via `cdp_url`** | High | Medium | Profile-path policy check | Mandate disposable `--headless` ephemeral directories (`FF-QA-001`). |
| **Flaky non-deterministic CI test run** | Medium | High | Repeat-run variance | Prefer deterministic Playwright/CDP specs for CI merge gates. |
| **CAPTCHA / bot-check block on target site** | Low | Medium | Page challenge detection | Pause cleanly for human interaction; never invoke bypass tools. |
| **Python / Chromium RAM spike on local host** | Medium | Medium | OS RSS monitor | Keep outside core `srxd` and bound lifetime under `srx-sandbox`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, growth/ops builders, and AI agent developers automating open-ended multi-step web workflows across Python and vision-language models. |
| **Positioning & Messaging** | Leading open-source (`MIT`) Python browser-agent framework pairing numeric DOM overlay badges with screenshots over Playwright/CDP to cut coordinate errors on live sites. |
| **Distribution & Acquisition Channels** | Massive viral GitHub repo (`browser-use/browser-use`, `124,022` stars, `1.0.12`), PyPI Python installs, `docs.browser-use.com`, and `Browser Use Cloud` hosted onboarding (`browser-use login`). |
| **Pricing, Packaging & Monetization** | Open-core model: `MIT` local Python framework (`$0`) paired with commercial `Browser Use Cloud` SaaS (`BROWSER_USE_API_KEY`, `bu-4.0` gateway; exact pricing `Undisclosed` in dossier). |
| **Sales Motion & Adoption Loop** | Developers prototype local Playwright/CDP loops in Python (`--headless` or `cdp_url :9222`) and upgrade to `Browser Use Cloud` for hosted parallel profiles and replay logs. |
| **Ecosystem, Partnerships & Moats** | Dominant `124,022`-star community mindshare, multi-provider vision hooks (`OpenAI`, `Anthropic`, `Google`, local endpoints), and downstream `playwright-mcp` / `chrome-devtools-mcp` compatibility. |
| **Retention, Expansion & Risks** | Heavy Python + Chromium RAM footprint, non-deterministic agent loops vs. Playwright CI specs, indirect DOM prompt injection, and personal `cdp_url` cookie exposure risks. |

### Sharbh Counter-GTM Playbook

* Position user-installed `browser-use` as an optional out-of-process `Interop` runner for exploratory QA. Steer repeatable CI merge gates to deterministic Playwright/CDP and `chrome-devtools-mcp` (`ADR-0002`, `ADR-0007`, `FF-QA-001`).
* Run safely inside `srx-sandbox` with disposable `--headless` `user_data_dir` profiles and `UntrustedExternal` DOM tainting. Apply `AgentPolicyGate` + `Cedar` checks and human pauses on logins or CAPTCHAs (`ADR-0001`, `ADR-0006`, `ADR-0008`).
* Keep core boundaries firm: zero Python or Chromium ships inside `<50 MB` `MIT` `srxd`. `Browser Use Cloud` stays disabled under `AirgapLocal` (`ADR-0003`, `ADR-0004`, `ADR-0005`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` license and clean hybrid DOM-index + screenshot representation cutting coordinate errors.
* Rapid open-source velocity (`123,942` stars) with flexible local/CDP attachment.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Invokes user-installed `browser-use` strictly inside isolated browser profiles behind `srx-sandbox`, `Cedar` policies, and `AgentPolicyGate` — zero Python enters `srxd` (`ADR-0001`, `ADR-0006`, `FF-QA-001`).
* **Deterministic QA priority (`srx-verify`):** Prefers deterministic Playwright/CDP assertions and `chrome-devtools-mcp` traces for CI regression checks before open-ended agent loops (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Untrusted web taint + human gates:** Marks all browser text `UntrustedExternal`, denies credential mounts, and pauses cleanly for logins or CAPTCHAs (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundle Python or Chromium inside Sharbh's core `MIT` daemon binary.
* Never attach autonomous agents to personal authenticated browser profiles by default.
* Never bypass CAPTCHAs or bot checks automatically.

---

## Primary Sources

* [browser-use/browser-use Repository (`MIT`)](https://github.com/browser-use/browser-use)
* [Browser Use Documentation](https://docs.browser-use.com)
* [Playwright MCP Dossier](../playwright-mcp/README.md)

---

## Cross-References

* [Skyvern Dossier](../skyvern/README.md)
* [Playwright MCP Dossier](../playwright-mcp/README.md)
* [Chrome DevTools MCP Dossier](../chrome-devtools-mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
