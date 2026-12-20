# Shannon (`KeygraphHQ/shannon`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [KeygraphHQ/shannon](https://github.com/KeygraphHQ/shannon)
* **Access & License:** Open-source core **AGPL-3.0** (strong network copyleft); Keygraph Pro/Enterprise proprietary
* **Language / Stack:** TypeScript / Node.js CLI (`@keygraph/shannon`), Docker sandbox workers, Playwright browser automation, Pi-based multi-agent swarm
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Shannon** (`KeygraphHQ/shannon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `KeygraphHQ/shannon` | SPDX `AGPL-3.0` | release `v3.7.0` | stars `54,929` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Shannon (`v3.7.0`) is an autonomous white-box AI penetration-testing framework for web applications and APIs. It combines source-code review with active browser and HTTP exploitation against a live staging target.

* **"No exploit, no report" rule (`v3.7.0`):** Excludes unverified static findings from final reports unless an exploitation agent executes a working proof-of-concept exploit against the running target.
* **White-box plus black-box pipeline:** Mounts the target repository read-only inside Docker (`--read-only` mount) so agents map routes, trust boundaries, and data sinks while sending active requests to the running service.
* **Multi-agent swarm architecture:** Separates work across specialized recon agents, code-analysis path-tracing agents, and active exploitation agents orchestrated by a Pi-based multi-agent framework (`shannon-run`).
* **Browser automation (`Playwright`):** Navigates single-page apps, handles login forms, manages session cookies, and executes client-side PoCs for `XSS`, `CSRF`, auth bypass, `IDOR`, `SSRF`, and `SQLi` checks.
* **Authenticated testing and `TOTP`:** Accepts session profiles, multi-step login sequences, `MFA`/`TOTP` secrets, and strict rules-of-engagement allowlists (`config.yaml` / profile flags).
* **Finding reconciliation and deduplication:** Merges duplicate candidate findings produced across parallel agent stages into clean consolidated tickets with severity tags (`CWE` / `OWASP`).
* **`BYOK` LLM provider routing:** Supports `Anthropic`, `OpenAI`, `xAI`, `AWS Bedrock`, and local OpenAI-compatible endpoints without tying scans to one vendor.
* **Resumable workspaces (`shannon-run`):** Persists scan state inside `shannon-run` workspaces so paused or interrupted assessments resume without repeating completed recon stages.
* **Structured report formats:** Emits `PDF`, `Markdown`, `JSON`, and **`SARIF 2.1.0`** outputs (`shannon-report`) ready for GitHub Code Scanning and ADE triage panes.
* **CI/CD pipeline components:** Ships `GitHub Actions` and `GitLab CI/CD` integrations for automated staging scans and `SARIF` uploads.
* **Target scope isolation:** Restricts HTTP and `Playwright` workers to allowlisted staging URLs to prevent accidental traffic against production hosts.
* **Critical `AGPL-3.0` boundary:** Strong network copyleft bars copying code, prompts, or linking modules into Sharbh's `MIT` repository.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Primary interactive CLI invoked via `npx @keygraph/shannon@latest` driving Docker runner containers. |
| TUI | Partial | Interactive setup prompts and scan progress logs; no full-screen multiplexer UI. |
| Desktop GUI | None | No first-party desktop app; outputs PDF/Markdown/HTML/SARIF reports. |
| IDE | Partial | SARIF 2.1.0 output integrates with GitHub Code Scanning and SARIF IDE viewers. |
| Web | None | Commercial Keygraph Pro/Enterprise offers hosted dashboards outside the open-source CLI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Docker mount discipline:** Repos mount read-only inside ephemeral runner containers so exploitation payloads cannot corrupt local source trees.
* **Workspace resume state:** Long scans checkpoint intermediate recon and code-analysis logs under `shannon-run` and compile final deliverables under `shannon-report`.
* **Rules of engagement config:** Configuration profiles specify target URL allowlists, auth/TOTP credentials, and excluded destructive routes; running against production risks data loss.
* **CI/CD wrappers:** Official GitHub Actions and GitLab CI/CD components automate ephemeral preview-environment scanning and SARIF upload.

---

## Architecture

```mermaid
flowchart LR
  CLI["CLI / CI Trigger (@keygraph/shannon)"] --> Box["Docker Execution Sandbox (Repo Read-Only)"]
  Box --> Recon["Recon and Attack Surface Agents"]
  Box --> Code["Code Analysis and Sink-Tracing Agents"]
  Recon --> Exploit["Exploitation Agents (Playwright / HTTP)"]
  Code --> Exploit
  Exploit --> Target["Staging Web App / API (Loopback or Allowlisted)"]
  Exploit --> Dedup["Reconciliation and Deduplication"]
  Dedup --> Report["PDF / Markdown / JSON / SARIF 2.1.0"]
```

* Separating read-only source analysis from active exploit execution keeps static false positives out of the final SARIF report.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `54,929` GitHub stars, release `v3.7.0`, pushed `2026-12-18`, license `AGPL-3.0`.
* **Benchmark note:** No independent third-party benchmark comparing Shannon `v3.7.0` detection recall or cost-per-finding is stored inside Sharbh; public README claims should be evaluated against isolated staging fixtures.
* **Operational cost:** Active multi-agent exploitation drives significant LLM token usage and Docker/Playwright RAM overhead compared to static AST scanners.

---

## Architectural Trade-offs, Security & User Pain Points

* **`AGPL-3.0` strong copyleft:** Prevents vendoring, copying prompts/templates, or bundling binaries into Sharbh's `MIT` release archives (Section 17.2).
* **Destructive active payloads:** Because Shannon writes real exploit payloads, pointing it at production databases or live SaaS endpoints can corrupt data or trigger outages.
* **Heavy runtime stack:** Requires Node.js, Docker, Playwright/Chromium, and external LLM API keys.
* **False-negative blind spot:** The "no exploit, no report" rule eliminates false positives, but complex logic flaws or exploits blocked by timing/rate limits can be silently dropped.
* **Commercial split:** Advanced team dashboards and enterprise workflows live behind proprietary Keygraph Pro/Enterprise tiers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enforces proof-by-exploitation to suppress noisy false-positive SAST alerts before triage.
* Combines white-box source mapping with Playwright-driven authenticated runtime testing and TOTP handling.
* Emits standard `SARIF 2.1.0` reports compatible with GitHub Code Scanning and CI pipelines.

### How Sharbh Outperforms or Uses It
* **Strict external subprocess `Interop` only:** Runs user-installed Shannon strictly inside an isolated Tier 1/2 `srx-sandbox` with allowlisted loopback staging egress. Sharbh ingests only the emitted `SARIF 2.1.0` artifact.
* **Zero `AGPL-3.0` contamination:** Zero Shannon source code, prompts, templates, or container images enter Sharbh's `MIT` workspace or release bundles.
* **Clean-room native verification:** Everyday repository security review, Tier 0 structural checks (`ast-grep-core`), and PoC-gated verification run natively in `MIT`/`Apache-2.0` `srx-verify` and `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `AGPL-3.0` code, prompt, or binary linkage in Sharbh core.
* No active pentest traffic permitted outside explicit `srx-sandbox` target allowlists.
* No mandatory Docker/Playwright/Node.js stack for routine static security checks.

---

## Primary Sources

* [KeygraphHQ/shannon GitHub repository](https://github.com/KeygraphHQ/shannon)
* [KeygraphHQ/shannon releases (v3.7.0)](https://github.com/KeygraphHQ/shannon/releases)
* [SARIF 2.1.0 OASIS specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
