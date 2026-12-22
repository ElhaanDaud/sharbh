# Nightmail

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [anomalyco/nightmail](https://github.com/anomalyco/nightmail)
* **Access & License:** Open-source, **`MIT`** (disqualified strictly on **ADE scope**, not licensing)
* **Language / Stack:** **TypeScript** full-stack email platform (dashboard, SDKs, **MCP server**, **IMAP/SMTP** gateways, `Docker` / `Cloudflare Workers` / `Pulumi`, `OIDC`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Nightmail** (`anomalyco/nightmail`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/nightmail` | SPDX `MIT` | release `v0.6.1` | stars `297` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Agent-guided bootstrap scripts over `Docker` or `Pulumi` IaC. |
| **TUI** | None | Web dashboard and standard `IMAP`/`SMTP` clients only. |
| **Desktop GUI** | None | Uses browser dashboard or standard desktop mail apps over `IMAP`/`SMTP`. |
| **IDE** | Partial | Exposes mail tools externally to agents via built-in `MCP` server. |
| **Web** | Full | TypeScript web mail dashboard (`OIDC`-authenticated). |
| **Mobile** | Partial | Connects via external mobile mail apps over `IMAP`/`SMTP`. |
| **Tablet** | Partial | Same external `IMAP`/`SMTP` access path. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deployment modes:** Switches between self-hosted `Docker` stacks and `Cloudflare Workers` + `Pulumi` IaC targets with `OIDC` auth variables.
* **Protocols exposed:** Native `IMAP`, `SMTP`, REST API, TypeScript SDKs, and `MCP` endpoints.
* **Domain boundary:** Sits completely outside Sharbh's 16 software-engineering ADE tracks.

---

## Core Concepts & Technical Mechanisms

Nightmail (`anomalyco/nightmail`, `v0.6.1`) is an `MIT`-licensed **TypeScript** email client, mail infrastructure stack, and agent-accessible `MCP` server by Anomaly designed for agent-guided setup.

* **Agent-first deployment UX:** Clones the repo and prompts an AI agent to bootstrap `Docker` self-hosted or `Cloudflare Workers` deployments.
* **Complete email stack:** Ships backend APIs, web dashboard UI, client SDKs, built-in `MCP` server, and native `IMAP`/`SMTP` gateways.
* **Infrastructure-as-code options:** Supports `Cloudflare Workers` and `Pulumi` cloud provisioning alongside self-hosted `Docker` setups.
* **`OIDC` authentication:** Secures dashboard and mailbox access with standard OpenID Connect identity providers.
* **Data-processor privacy posture:** Treats mailbox contents under a processor boundary rather than training foundation models on user mail.
* **Automated sender-score screening:** Applies abuse prevention and sender reputation checks on incoming messages.
* **`MCP` agent mail bridge:** Lets external agents search, draft, and triage email programmatically over `MCP`.
* **Clean `MIT` license:** Disqualified strictly due to domain and scope mismatch rather than license restrictions.
* **Broad `anomalyco` sweep origin:** Surfaced alongside ADE-adjacent `anomalyco` repos (`opencode`, `rune`, `psychoscript`, `openauth`, `wrath`).
* **Unrelated to core ADE tracks:** Email clients, `SMTP` relays, and MIME/HTML mail renderers fall outside software editing, terminals, VCS, and verification.

```mermaid
flowchart LR
    Agent["External Coding Agent (MCP)"] --> MCP["Nightmail MCP Server (TypeScript v0.6.1)"]
    User["Human User (Browser / Mail App)"] --> UI["Web Dashboard (OIDC) / IMAP / SMTP"]
    MCP --> Core["Backend API + Sender Screening"]
    UI --> Core
    Core --> Infra["Docker Self-Hosted or Cloudflare Workers / Pulumi"]
```

---

## Release Notes and Feature Evolution

* **`v0.6.1` (verified `2026-12-20`, `288` stars):** Active `MIT` TypeScript release pushed `2026-12-20` exposing web dashboard, SDKs, `IMAP`/`SMTP`, and `MCP` interfaces.
* **IaC coverage:** Combines self-hosted `Docker` deployment with `Cloudflare Workers` and `Pulumi` automation.
* **Sharbh intake status:** Excluded on ADE scope only; zero email server or MIME rendering code enters Sharbh.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Interface | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `Docker` deployment | Infra | Self-hosted mail stack containers | Out of scope (no mail server in `srxd`) |
| `Cloudflare Workers` / `Pulumi` | Infra | Managed edge mail provisioning | Out of scope |
| `OIDC` auth variables | Auth | Protects dashboard and mailbox routes | Sharbh uses local key/peer identity (`iroh`) |
| `IMAP` / `SMTP` gateways | Protocol | Standard mail client access | Replaced by `OSC 7501` + peer inbox |
| `MCP` endpoint | Agent | Programmatic search, draft, triage | Out-of-process external `MCP` with low `TrustRank` |
| Sender-score screening | Abuse | Incoming reputation checks | Taint boundary on inbound untrusted text |

---

## Developer Workflow Analysis

1. **Bootstrap:** Operator clones `anomalyco/nightmail` and prompts an agent to deploy `Docker` or `Cloudflare Workers` + `Pulumi`.
2. **Identity setup:** Operator configures `OIDC` provider settings and mailbox credentials for web and `IMAP`/`SMTP` clients.
3. **Agent connection:** External coding agent connects to the Nightmail `MCP` server to search, draft, or triage email.
4. **Sharbh approach:** Keeps email servers outside `srxd`; routes developer notifications through `OSC 7501` status events, Refinery queues, and encrypted `iroh` peer mailboxes.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v0.6.1` holds `288` GitHub stars with active commits pushed `2026-12-20`.
* **Measured ADE benchmarks:** Email throughput, `SMTP` deliverability, and MIME parsing fall outside ADE scope (`Unmeasured` Sharbh baseline).
* **Protocol surface:** Exposes `4` primary interfaces (`Web/OIDC`, `SDK/REST`, `IMAP/SMTP`, `MCP`).

---

## Security Posture, CVEs, and User Pain Points

* **High unrelated attack surface:** Pulling HTML mail renderers, attachment parsers, and `IMAP`/`SMTP` credential handling into an ADE widens security exposure.
* **Severe indirect prompt-injection risk:** Untrusted inbound email bodies sent to coding agents via `MCP` create a primary prompt-injection and data-exfiltration path.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `anomalyco/nightmail` `v0.6.1` as of `2026-12-20`.
* **TypeScript + cloud stack mismatch (pain point):** Orthogonal to Sharbh's pure-Rust `<50 MB` local-first daemon (`srxd`).
* **Operational mail burden (pain point):** Self-hosted `SMTP`/`IMAP` adds SPF/DKIM/DMARC deliverability and spam-screening maintenance unrelated to coding.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` license (`v0.6.1`, `288` stars, active `2026-12-20`); complete email stack (`OIDC`, SDKs, `IMAP`/`SMTP`, `MCP`); agent-guided `Docker`/`Pulumi` setup. |
| **Weaknesses** | Completely outside software-engineering ADE tracks; TypeScript/`Cloudflare`/`Pulumi` runtime stack; heavy `IMAP`/`SMTP` deliverability maintenance. |
| **Opportunities** | Studying agent-assisted bootstrap UX and strict taint isolation for any user-attached external email `MCP` server. |
| **Threats** | Indirect prompt injection and secret exfiltration if untrusted email bodies reach privileged coding-agent tools. |

### Strategic Takeaways

* **SO:** Keep developer inbox features inside `srxd` focused on `OSC 7501` agent status, Refinery queues, and `iroh` peer messaging.
* **WO:** Treat user-supplied external mail `MCP` servers strictly as out-of-process, lowest-`TrustRank` integrations gated by `Cedar`.
* **ST:** Exclude HTML mail renderers, MIME attachment parsers, and `SMTP`/`IMAP` relays from Sharbh's Cargo graph.
* **WT:** Do not dilute pure-Rust ADE engineering focus with non-coding infrastructure products.

---

## Competitive Positioning and TCO

| Dimension | `Nightmail` (`v0.6.1`) | External Mail + `MCP` | `Sharbh` Developer Inbox | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS + infra cost) | SaaS / host mail cost | `MIT` core (`$0`) | Zero mail infra |
| **Idle Footprint** | TypeScript + `Docker`/`Workers` | External service | Embedded in `<50 MB` `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Self-hostable `Docker` mail | Depends on vendor | Full `AirgapLocal` `iroh` | Local-first |
| **ADE Scope Fit** | Email platform (out of scope) | External optional `MCP` | Agent status + review inbox | Core 16 tracks |
| **Sharbh Status** | **Disqualified** (scope) | Optional low-trust `MCP` | Built-in default | Strict boundary |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Self-Hosted Mail Operator** | Run `OIDC`-secured mail with agent setup. | SPF/DKIM/DMARC and spam defense overhead. | High mailbox/DNS migration; outside ADE. | Use Nightmail standalone, outside Sharbh. |
| **ADE Engineer** | Track agent progress, reviews, and approvals. | General email noise mixes with code events. | Low; separate channels cleanly. | `OSC 7501` + Refinery + `Cedar` inbox. |
| **Security Lead** | Prevent email-borne prompt injection in agents. | Raw email bodies fed directly to tool loops. | Zero; fail-closed default. | Lowest `TrustRank` + `Cedar` isolation. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged sender triggers agent action via `MCP`. | Sender-score screening. | Strict untrusted `TrustRank` in `srxd`. |
| **Tampering** | Malicious HTML/MIME payload corrupts parser. | Separate web/mail stack. | Exclude mail parsers from Sharbh. |
| **Repudiation** | Disputed email draft or send by agent. | Mail logs and `OIDC` auth. | `Cedar` approval + signed audit receipts. |
| **Information Disclosure** | Prompt injection exfiltrates repo secrets via `SMTP`. | Processor privacy boundary. | Egress block + `srx-redact` before `MCP`. |
| **Denial of Service** | Spam flood overwhelms agent `MCP` inbox. | Automated abuse screening. | Broker rate limits on external `MCP`. |
| **Elevation of Privilege** | Inbound email invokes privileged workspace tool. | None in mail layer alone. | Fail-closed `Cedar` + taint tracking. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Indirect prompt injection via inbound mail** | Critical | High | Secret leak or unintended tool call | Taint policy block | Deny privileged tools; require human sign-off. |
| **Mail parser vuln inside ADE process** | Critical | Medium | Host compromise | Security audit | Never link MIME/HTML parsers into `srxd`. |
| **`SMTP` deliverability / blocklist failure** | Medium | High | Outbound mail dropped | Bounce logs | Keep email infra outside ADE responsibility. |
| **Scope drift into mail client upkeep** | Medium | Medium | Slowed ADE roadmap | Track review | Maintain strict `Disqualified` boundary. |
| **Stale `MCP` mail auth token** | Low | Medium | External mail tool fails | Auth error | Isolate failure out-of-process from `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Self-hosted email operators and AI workflow builders who want an agent-bootstrapped mail stack with `OIDC` webmail and an `MCP` server. |
| **Positioning & Messaging** | Markets an `MIT` TypeScript email platform (`v0.6.1`, `297` stars) combining webmail, `IMAP`/`SMTP` gateways, SDKs, sender screening, and `MCP` triage. |
| **Distribution & Acquisition Channels** | Distributes via `anomalyco/nightmail` on GitHub (`nightmail.dev`), agent-guided `Docker` setup, `Cloudflare Workers` plus `Pulumi` IaC, and `anomalyco` ecosystem links. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source code at zero license fee plus user-paid `Docker` or `Cloudflare Workers` hosting; commercial monetization stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses agent-assisted bootstrap: clone `anomalyco/nightmail`, prompt an AI agent to provision `Docker` or `Pulumi` IaC, configure `OIDC`, and attach `MCP`. |
| **Ecosystem, Partnerships & Moats** | Connects to external coding agents over `MCP`, standard mail apps over `IMAP`/`SMTP`, and `anomalyco` adjacent repos (`opencode`, `openauth`). |
| **Retention, Expansion & Risks** | Faces high `SPF`/`DKIM`/`DMARC` maintenance burden, inbound email prompt-injection risk over `MCP`, and zero fit with software-engineering ADE tracks. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Maintain strict `Disqualified` scope isolation so MIME parsers, HTML mail renderers, and `IMAP`/`SMTP` credential risk never enter Sharbh's Cargo graph.
* **Migration path to `MIT` Rust crates:** Route developer notifications, review queues, and peer handoffs into `MIT` `<50 MB` `srxd`, `OSC 7501` events, `Refinery` inboxes, and `AirgapLocal` `iroh` messaging. Isolate any external mail `MCP` behind `Cedar`, `srx-redact`, and lowest `TrustRank`.
* **Auditability & governance counter-messaging:** General mail stacks feed untrusted email bodies into tool loops. Sharbh treats developer approvals as signed `Cedar` inbox events with zero `SMTP` infrastructure overhead.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT` TypeScript email reference showing agent-assisted `Docker`/`Pulumi` setup, `OIDC` auth, sender screening, and `MCP` exposure inside its own domain.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes Nightmail from its architecture, Cargo graph, release archives, and roadmap strictly on **scope** (zero email client code).
* **Focused developer inbox:** Sharbh tracks agent status (`OSC 7501`), Refinery review queues, `Cedar` approval prompts, and encrypted `iroh` offline peer mailboxes without `IMAP`/`SMTP`.
* **Strict taint barrier:** Any user-configured external email `MCP` server runs out-of-process with lowest `TrustRank` so inbound mail cannot invoke privileged workspace tools.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding HTML mail renderers, attachment parsers, or `IMAP`/`SMTP` servers inside a pure-Rust ADE.
* Diluting engineering focus outside the 16 developer ADE tracks.

---

## Primary Sources

* [anomalyco/nightmail GitHub repository](https://github.com/anomalyco/nightmail)
* [Nightmail official website](https://nightmail.dev)
* [Nightmail v0.6.1 releases](https://github.com/anomalyco/nightmail/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
