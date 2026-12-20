# Nightmail

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [anomalyco/nightmail](https://github.com/anomalyco/nightmail)
* **Access & License:** Open-source, **`MIT`** (disqualified strictly on **ADE scope**, not licensing)
* **Language / Stack:** **TypeScript** full-stack email platform (dashboard, SDKs, **MCP server**, **IMAP/SMTP** gateways, `Docker` / `Cloudflare Workers` / `Pulumi`, `OIDC`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Nightmail** (`anomalyco/nightmail`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/nightmail` | SPDX `MIT` | release `v0.6.1` | stars `288` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Nightmail (`anomalyco/nightmail`, `v0.6.1`) is an `MIT`-licensed **TypeScript** email client, mail infrastructure stack, and agent-accessible MCP server by Anomaly—explicitly designed to be configured and deployed via coding agents (`"email, finally fixed"`).

* **Agent-first deployment UX:** Designed so cloning the repo and prompting an AI agent bootstraps either `Docker` self-hosted or `Cloudflare Workers` deployments automatically.
* **Complete email stack:** Ships backend APIs, web dashboard UI, client SDKs, built-in **MCP server**, and native **`IMAP`/`SMTP`** access gateways.
* **Infrastructure-as-code options:** Supports `Cloudflare Workers` and `Pulumi`-driven cloud provisioning alongside self-hosted `Docker` setups.
* **`OIDC` authentication:** Secures dashboard and mailbox access using standard OpenID Connect identity providers.
* **Data-processor privacy posture:** Explicitly treats mailbox contents under a processor boundary rather than training foundation models on user mail.
* **Automated sender-score screening:** Applies abuse prevention and sender reputation checks on incoming messages.
* **MCP agent mail bridge:** Lets external agents search, draft, and triage email programmatically over MCP.
* **Clean `MIT` license:** Disqualified strictly due to domain/scope mismatch rather than license restrictions.
* **Broad `anomalyco` sweep origin:** Surfaced alongside ADE-adjacent `anomalyco` repos (`opencode`, `rune`, `psychoscript`, `openauth`, `wrath`).
* **Unrelated to core ADE tracks:** Email clients, SMTP relays, and MIME/HTML mail renderers fall completely outside software editing, terminals, VCS, and verification.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Setup / IaC | Agent-guided bootstrap scripts over `Docker` or `Pulumi`. |
| TUI | Not shipped | Web dashboard and IMAP/SMTP clients. |
| Desktop GUI | Not shipped | Uses web dashboard or standard IMAP/SMTP desktop mail apps. |
| IDE | MCP target | Exposes mail tools externally to agents via built-in MCP server. |
| Web | Primary | TypeScript web mail dashboard (`OIDC`-authenticated). |
| Mobile | Standard IMAP | Connects via external mobile mail apps over IMAP/SMTP. |
| Tablet | Standard IMAP | Same IMAP/SMTP access path. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Deployment modes:** Switches between self-hosted `Docker` stacks and `Cloudflare Workers` + `Pulumi` IaC targets with `OIDC` auth variables.
* **Protocols exposed:** Native `IMAP`, `SMTP`, REST API, SDKs, and MCP endpoints.
* **Domain boundary:** Sits completely outside Sharbh's 16 software-engineering ADE tracks.

---

## Architecture

```mermaid
flowchart LR
    Agent["External Coding Agent (MCP)"] --> MCP["Nightmail MCP Server (TypeScript v0.6.1)"]
    User["Human User (Browser / Mail App)"] --> UI["Web Dashboard (OIDC) / IMAP / SMTP"]
    MCP --> Core["Backend API + Sender Screening"]
    UI --> Core
    Core --> Infra["Docker Self-Hosted or Cloudflare Workers / Pulumi"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.6.1` holds `288` GitHub stars with active commits pushed `2026-12-20`.
* **Measured ADE benchmarks:** Not applicable—email throughput, SMTP deliverability, and MIME parsing benchmarks sit outside ADE scope (`unmeasured` Sharbh baseline).
* **Protocol surface:** Exposes `4` primary interfaces (`Web/OIDC`, `SDK/REST`, `IMAP/SMTP`, `MCP`).

---

## Architectural Trade-offs, Security & User Pain Points

* **High unrelated attack surface:** Pulling HTML mail renderers, arbitrary attachment parsers, and `IMAP`/`SMTP` credential handling into an ADE explodes security risk.
* **Severe indirect prompt-injection risk:** Untrusted inbound email bodies fed to coding agents via MCP represent a top-tier prompt-injection and data-exfiltration vector.
* **TypeScript + Cloudflare/Pulumi stack mismatch:** Orthogonal to Sharbh's pure-Rust `<50 MB` local-first daemon (`srxd`).
* **Scope dilution:** Maintaining email infrastructure diverts focus from Sharbh's 16 core developer tracks.
* **Operational mail complexity:** Self-hosted `SMTP`/`IMAP` introduces SPF/DKIM/DMARC deliverability and spam-screening burdens unrelated to coding.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT` TypeScript email reference demonstrating agent-assisted `Docker`/`Pulumi` setup, `OIDC` auth, sender screening, and MCP exposure inside its own domain.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes Nightmail from its architecture, Cargo graph, release archives, and roadmap strictly on **scope** (zero email client code).
* **Focused developer inbox:** Sharbh's collaboration inbox tracks agent status (`OSC 7501`), Refinery review queues, `Cedar` approval prompts, and encrypted `iroh` offline peer mailboxes—without implementing `IMAP`/`SMTP`.
* **Strict taint barrier:** Any user-configured external email MCP server runs out-of-process with lowest `TrustRank` so inbound mail can never invoke privileged workspace tools.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding HTML mail renderers, attachment parsers, or `IMAP`/`SMTP` servers inside a pure-Rust ADE.
* Diluting engineering focus outside the 16 developer ADE tracks.

---

## Primary Sources

* [anomalyco/nightmail GitHub repository](https://github.com/anomalyco/nightmail)
* [Nightmail official website](https://nightmail.dev)
* [Nightmail v0.6.1 releases](https://github.com/anomalyco/nightmail/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
