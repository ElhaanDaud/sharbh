# Browser-Use (`browser-use/browser-use`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [browser-use/browser-use](https://github.com/browser-use/browser-use) | [Browser Use Docs](https://docs.browser-use.com)
* **Access & License:** Open-source, **`MIT`** (hosted Browser Use Cloud offering is commercial SaaS)
* **Language / Stack:** **Python** + Playwright / CDP + vision-language models (local or cloud stealth browsers)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Browser-Use** (`browser-use/browser-use`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `browser-use/browser-use` | SPDX `MIT` | release `1.0.12` | stars `123,942` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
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
