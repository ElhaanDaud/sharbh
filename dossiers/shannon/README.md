# Shannon (`KeygraphHQ/shannon`)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [KeygraphHQ/shannon](https://github.com/KeygraphHQ/shannon)
* **Access & License:** Open-source core **AGPL-3.0** (strong network copyleft); Keygraph Pro/Enterprise proprietary
* **Language / Stack:** TypeScript / Node.js CLI (`@keygraph/shannon`), Docker sandbox workers, Playwright browser automation, Pi-based multi-agent swarm
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Shannon** (`KeygraphHQ/shannon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `KeygraphHQ/shannon` | SPDX `AGPL-3.0` | release `v3.7.0` | stars `55,003` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **Verified snapshot (`v3.7.0`, pushed `2026-12-18`):** Upstream maintains `54,929` GitHub stars under strong copyleft `AGPL-3.0` (commercial Pro/Enterprise tiers proprietary).
* **Proof-gated reporting (`v3.7.0`):** Enforces the "no exploit, no report" rule so final reports include only validated PoC exploits.
* **White-box plus active pipeline:** Mounts target repositories read-only inside Docker while Playwright and HTTP workers test live staging apps.
* **Multi-agent swarm separation:** Splits recon, code path tracing, exploitation, and deduplication across specialized Pi-based agents (`shannon-run`).
* **Structured deliverables:** Compiles `PDF`, `Markdown`, `JSON`, and `SARIF 2.1.0` reports (`shannon-report`) with GitHub Actions and GitLab CI/CD components.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `npx @keygraph/shannon@latest` | CLI runner | Launches Docker worker containers for interactive or CI scans. | Runs strictly as an isolated user-installed subprocess inside `srx-sandbox`. |
| `--read-only` repo mount | Container | Prevents exploitation workers from altering local source files. | Preserves read-only mount inside Tier 1/2 `srx-sandbox` isolation. |
| `config.yaml` / profile flags | Auth & scope | Declares staging URL allowlists, login flows, and `MFA`/`TOTP` secrets. | Scoped to explicit loopback staging egress allowlists only. |
| `shannon-run` / `shannon-report` | Workspace | Checkpoints resumable scan state and emits final deliverables. | Sharbh ingests only the emitted `SARIF 2.1.0` report artifact. |
| `BYOK` provider env | LLM routing | Targets `Anthropic`, `OpenAI`, `xAI`, `AWS Bedrock`, or local servers. | Credential-injecting host egress proxy guards provider keys. |

---

## Developer Workflow Analysis

1. **Configure staging scope:** The operator writes rules-of-engagement allowlists, auth sequences, and optional `TOTP` profiles for an isolated staging app.
2. **Execute active scan:** The developer runs `@keygraph/shannon` in Docker with a read-only source mount so recon and exploit agents verify candidate flaws.
3. **Deduplicate and export:** Shannon reconciles parallel findings tagged with `CWE`/`OWASP` metadata and emits `PDF`, `Markdown`, `JSON`, and `SARIF 2.1.0`.
4. **Consume safely in Sharbh:** Sharbh keeps zero `AGPL-3.0` code inside core, ingests only `SARIF 2.1.0`, and runs routine static checks natively in `srx-verify`.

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

## SWOT Analysis

* **Strengths:** Massive adoption (`54,929` stars at `v3.7.0`), proof-by-exploitation noise suppression, authenticated Playwright `TOTP` testing, and `SARIF 2.1.0` output.
* **Weaknesses:** Strong copyleft `AGPL-3.0` blocks core linkage, heavy Node/Docker/Playwright stack, destructive exploit risks on live systems, and logic-flaw blind spots.
* **Opportunities:** Gives security teams an optional staging pentest target whose `SARIF 2.1.0` findings load cleanly into Sharbh triage panes.
* **Threats:** Misconfigured target allowlists can damage production databases, and `AGPL-3.0` prompt or code copying contaminates `MIT` releases.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Stolen `MFA`/`TOTP` session profiles mimic authorized staging users. | Inject test secrets ephemerally inside isolated `srx-sandbox` runs. |
| Tampering | Active payloads mutate database state or logs on reachable targets. | Restrict outbound egress strictly to allowlisted loopback staging hosts. |
| Repudiation | External container logs can detach from commit or task provenance. | Store ingested `SARIF 2.1.0` hashes and run metadata in `srx-audit.db`. |
| Information Disclosure | `BYOK` LLM calls transmit source routes and snippets to cloud APIs. | Enforce egress allowlists and explicit offline modes for sensitive repos. |
| Denial of Service | Unthrottled exploit swarms exhaust target CPU, tokens, or Docker RAM. | Run under `srx-kernel` resource limits and bounded CI schedules. |
| Elevation of Privilege | Compromised Playwright/Docker worker escapes into host directories. | Execute inside Tier 1/2 `srx-sandbox` with read-only repo mounts. |

---

## Competitive Positioning and TCO

| Capability / Dimension | Shannon (`v3.7.0`) | Static SAST Scanners | Sharbh Native (`srx-verify` + `Interop`) |
| --- | --- | --- | --- |
| License | `AGPL-3.0` (Pro proprietary) | Mixed OSS / commercial | Core `MIT` (`Interop` subprocess only) |
| Runtime stack | Node.js + Docker + Playwright | Fast AST / binary CLI | Pure-Rust `srx-verify` + optional `SARIF` |
| False-positive rate | Low on exploitable web bugs | Higher noise without PoCs | Tier-0 AST checks + PoC-gated oracle |
| Footprint / RAM | Heavy Docker + Chromium RAM | Low local footprint | `<50 MB` idle `srxd`; zero bundled Docker |
| Air-gap / offline mode | Possible with local OpenAI endpoint | Fully offline | Fully offline native static verification |
| Operating cost / TCO | High token + container CI cost | Low routine scan cost | Low daily cost; optional staging runs |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AppSec engineer:** Needs proof-verified web exploit reports in `SARIF 2.1.0` without drowning in unverified static SAST alerts.
* **CI/CD platform team:** Needs ephemeral staging pentests integrated safely into GitHub Actions or GitLab CI/CD without touching production.
* **Open-source maintainer:** Needs routine security checks inside an `MIT` workspace without triggering `AGPL-3.0` compliance obligations.
* **Switching friction and migration:** Consuming `SARIF 2.1.0` artifacts lets teams adopt Sharbh triage with zero migration away from existing Shannon CI jobs.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Production data corruption | Target allowlist points at live service | Outage or corrupted production records | Critical | Allowlist loopback staging endpoints only inside `srx-sandbox`. |
| `AGPL-3.0` contamination | Copying upstream code, prompts, or images | License violation for `MIT` releases | Critical | Enforce strict subprocess-only `Interop`; ingest `SARIF 2.1.0` output only. |
| Missed logic vulnerability | Exploit blocked by rate limit or timing | False negative skips real security flaw | High | Pair optional staging scans with native `srx-verify` AST and oracle checks. |
| Runaway scan token spend | Multi-agent exploitation retries loop | Large unexpected LLM API invoice | Medium | Bound CI execution windows and provider budgets externally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec engineers, CI/CD platform teams, and SaaS security leads seeking exploit-verified web and API pentesting (`55,003` stars). |
| **Positioning & Messaging** | Autonomous white-box plus black-box AI pentester (`v3.7.0`) enforcing a "no exploit, no report" rule to cut static `SAST` noise. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`KeygraphHQ/shannon`), npm CLI (`npx @keygraph/shannon@latest`), GitHub Actions, and GitLab CI/CD components. |
| **Pricing, Packaging & Monetization** | Dual-tier open-core: `AGPL-3.0` CLI (`$0` plus `BYOK` LLM spend) paired with proprietary Keygraph Pro and Enterprise tiers (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Developer-led `npx` staging runs produce `PDF`, `Markdown`, `JSON`, and `SARIF 2.1.0` reports, funneling teams toward hosted dashboards. |
| **Ecosystem, Partnerships & Moats** | Combines read-only repo mounts, `Playwright` `TOTP`/`MFA` flows, multi-provider `BYOK` routing, and `shannon-run` resumable workspaces. |
| **Retention, Expansion & Risks** | Strong `AGPL-3.0` copyleft blocks vendor embedding, while active exploit traffic, Node/Docker weight, and token burn limit daily local scans. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run user-installed `@keygraph/shannon` strictly out-of-process inside Tier 1/2 `srx-sandbox` (`ADR-0007`, `ADR-0008`) against allowlisted loopback staging hosts, ingesting only `SARIF 2.1.0`.
* **Zero-lock-in land-and-expand path:** Record ingested `SARIF 2.1.0` hashes in `srx-audit.db` and guard `BYOK` keys in the host egress proxy. Run daily offline static checks natively in `srx-verify` (`ast-grep-core`) and `srx-oracle`.
* **Boundary messaging:** Quarantine all `AGPL-3.0` code, prompts, and container images outside `MIT` `srxd` (`<50 MB`) so teams add staging pentests only when needed.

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
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [MicroVM ADR](../../adr/0008-microvm.md)
* [Verify Specification](../../specs/verify.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)
