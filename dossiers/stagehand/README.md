# Stagehand (`browserbase/stagehand`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [browserbase/stagehand](https://github.com/browserbase/stagehand) | [Stagehand Docs](https://www.stagehand.dev)
* **Access & License:** SDK **`MIT`**; optional Browserbase cloud **Proprietary** SaaS
* **Language / Stack:** **TypeScript** (primary; Python, Go, Java, Rust SDK ecosystem) + Playwright-style browser API (`act`, `extract`, `observe`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stagehand** (`browserbase/stagehand`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `browserbase/stagehand` | SPDX `MIT` | release `@browserbasehq/stagehand@4.5.0` | stars `26,376` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library SDK executed inside Node.js/Python/CI test scripts and runners. |
| **TUI** | None | No terminal ADE ships. |
| **Desktop GUI** | None | Drives headless or Browserbase-hosted Chromium windows. |
| **IDE** | Indirect | Written and debugged inside standard IDEs and CI test harnesses. |
| **Web** | Full | Primary automation target plus Browserbase Cloud dashboard for replay videos and logs. |
| **Mobile** | None | Desktop/responsive web viewport testing only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **AI-native Playwright primitives (`act`, `extract`, `observe`):** Combines high-level natural-language actions and schema-validated extraction directly atop deterministic Playwright-style page APIs.
* **v4 / v4.5 locator upgrades:** Adds `getByRole()`, `getByText()`, locator chaining, and cost-saving model routing so deterministic selectors run free before calling an LLM.
* **Multi-language SDKs:** Expanded beyond TypeScript to Python, Go, Java, and Rust clients targeting Stagehand/Browserbase APIs.
* **Self-hosted local mode:** Runs locally over Chromium/Playwright without mandatory Browserbase cloud subscriptions.

---

## Core Concepts and Technical Mechanisms

* **Hybrid deterministic + AI automation:** Lets engineers mix exact Playwright locators (`getByRole`, `getByText`) with resilient AI `act()`/`observe()` fallback when UI markup shifts.
* **Schema-validated extraction (`extract()`):** Uses Zod/JSON Schema definitions to return typed structured records cleanly from web pages.
* **Action caching / cost control:** Reuses observed element mappings across repeated runs to minimize recurring LLM inference calls.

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

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `26,376` GitHub stars (`browserbase/stagehand`, release `@browserbasehq/stagehand@4.5.0`, pushed `2026-12-20`).
* **Cost/latency savings of deterministic locators:** Running `getByRole`/`getByText` directly avoids LLM calls per step (`Unmeasured` exact ratio inside Sharbh CI).
* **External runtime footprint:** Node.js + Chromium consumes hundreds of MB outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via web content:** `observe()` and `extract()` feed untrusted DOM text straight into LLMs — must stay tagged `UntrustedExternal`.
* **Optional cloud data custody:** Routing sessions through Browserbase Cloud transmits target URLs, DOM snapshots, and cookies to a proprietary SaaS host.
* **Large npm + Chromium stack:** External dependencies sit outside Sharbh's curated `Cargo.lock`.
* **Cookie/profile safety:** Always isolate automated browser profiles away from personal logins.

---

## Architectural Trade-offs and Limitations

* **External JS/browser runtime:** Heavy for embedding inside a single-binary `MIT` Rust daemon.
* **Cloud upsell boundary:** Session replay videos, proxies, and scaled stealth fleets sit behind paid Browserbase tiers.
* **Web-only scope:** Targets browser QA flows rather than native desktop/mobile/CLI testing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean hybrid model combining deterministic Playwright locators (`getByRole`, `getByText`) with `act()`, `extract()`, and `observe()` under an `MIT` SDK.
* Active v4.5 release velocity and multi-language SDK expansion.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Invokes user-configured Stagehand scripts locally inside isolated profiles behind `Cedar` policies and `srx-sandbox` — zero proprietary Browserbase dependency (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-QA-001`).
* **Resource Lease Broker + `UntrustedExternal`:** Caps parallel headless browsers and treats extracted DOM payloads as untrusted inputs (`ADR-0003`, `ADR-0005`, `ADR-0007`).
* **Unified `VerificationEnvelope`:** Attaches pass/fail E2E outputs alongside Rust `cargo-nextest` results bound to `ChangeId` (`ADR-0002`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make proprietary Browserbase cloud hosting mandatory for local QA tests.
* Never bundle Node.js or Chromium inside Sharbh's core `MIT` daemon binary.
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
