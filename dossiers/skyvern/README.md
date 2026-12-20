# Skyvern (`Skyvern-AI/skyvern`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Skyvern-AI/skyvern](https://github.com/Skyvern-AI/skyvern) | [Skyvern Official Site](https://www.skyvern.com)
* **Access & License:** Open-source, **`AGPL-3.0`** (strong network copyleft — incompatible with Sharbh's `MIT` core and Cargo allowlist)
* **Language / Stack:** **Python** + Playwright + vision LLMs + PostgreSQL/database backend
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Skyvern** (`Skyvern-AI/skyvern`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Skyvern-AI/skyvern` | SPDX `AGPL-3.0` | release `v1.0.59` | stars `23,720` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

* **Multi-agent browser workflow loop:** Decomposes form filling, portal navigation, and document retrieval into `planner`, `actor`, and `validator` vision LLM passes.
* **Visual grounding over brittle XPath:** Reads rendered page screenshots with bounding-box annotations to adapt dynamically when DOM IDs or CSS selectors change.
* **Structured JSON output extraction:** Validates scraped form/table outputs against user-supplied JSON Schema / `Pydantic` definitions before returning results.
* **Self-hosted server API:** Exposes REST endpoints (`skyvern run server`) backed by `FastAPI`, `Playwright`, and `PostgreSQL` task state.
* **Retry & artifact capture:** Saves step-by-step screenshots, DOM snapshots, and WebM video replays for debugging flaky portal runs.

```mermaid
flowchart LR
    Goal["Web Workflow Goal + Schema"] --> Plan["Skyvern Planner (Python, AGPL-3.0)"]
    Plan --> Pw["Playwright / Chromium Session"]
    Pw --> Vis["Screenshot + DOM -> Vision LLM"]
    Vis --> Act["Click / Type / Download Action"]
    Act --> Pw
    Pw --> Db["Postgres + Trace Replay Videos"]
```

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
