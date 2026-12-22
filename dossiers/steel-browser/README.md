# Steel Browser

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** [steel-dev/steel-browser](https://github.com/steel-dev/steel-browser)
* **Access & License:** Open-source, **Apache-2.0** (self-hosted server; optional commercial Steel Cloud sits outside OSS scope)
* **Language / Stack:** **TypeScript / Node.js** API server, **Docker**, headless **Chromium** over **CDP**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`steel-browser`** (`steel-dev/steel-browser`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `steel-dev/steel-browser` | SPDX `Apache-2.0` | release `v0.5.7-beta` | stars `8,132` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Docker container managed through REST endpoints and TypeScript/Python SDKs. |
| **TUI** | None | No native terminal UI exists. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No code editor or LSP client exists. |
| **Web** | Full | Exposes a live debug viewer UI at `/ui` to inspect active browser sessions. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **CDP WebSocket endpoint:** Returns `session.websocketUrl` so Playwright or Puppeteer attach without custom drivers.
* **Quick-action REST routes:** Ships `/v1/scrape`, `/v1/screenshot`, and `/v1/pdf` (plus Markdown/text extraction) for single-call agent tasks.
* **Session file exchange:** Exposes `/v1/sessions/{id}/files` for uploads and downloads across container boundaries.
* **Proxy and fingerprint controls:** Accepts `proxyUrl`, custom user agents, and tracker/ad-block options per session.

---

## Core Concepts & Technical Mechanisms

Steel Browser (`steel-dev/steel-browser`) is an `Apache-2.0` self-hosted browser API server (`8,128` stars) packaging Docker, Node.js, and headless Chromium behind REST and Chrome DevTools Protocol (`CDP`) endpoints. It adds session persistence, quick-action extractors, and a `/ui` live viewer.

* **Session-isolated Chromium:** `POST /v1/sessions` creates isolated browser contexts with separate cookies, storage, cache, and viewports.
* **Standard `CDP` WebSocket:** Exposes `session.websocketUrl` for direct Playwright and Puppeteer attachment.
* **Session persistence:** Preserves browser state across multi-step agent tasks inside scoped sessions.
* **Quick-action extractors:** Offers `/v1/scrape`, `/v1/screenshot`, and `/v1/pdf` (plus Markdown and text outputs) without bespoke scripting.
* **Session file transfer:** Moves uploads and downloads through `/v1/sessions/{id}/files` instead of shared host directories.
* **Outbound proxy options:** Configures `proxyUrl`, proxy rotation, custom user agents, and ad-block flags per session.
* **Live debug viewer (`/ui`):** Streams real-time browser state so developers watch and audit active agent actions.
* **OSS vs cloud split:** Self-hosted server stays `Apache-2.0`, while managed commercial cloud features sit outside the repository.
* **Heavy container RSS:** Each Dockerized Chromium instance uses large memory and CPU relative to native Rust processes.
* **No Rust engine replacement:** Sharbh treats Chromium automation as an external `Interop` target rather than rebuilding a browser engine.

```mermaid
flowchart LR
    Agent["Agent / srx-browser"] --> REST["POST /v1/sessions (Node.js API)"]
    REST --> Chrome["Docker Headless Chromium (CDP)"]
    Agent --> WS["session.websocketUrl (Playwright / CDP)"]
    WS --> Chrome
    REST --> Quick["/v1/scrape /screenshot /pdf /files"]
    Chrome --> UI["Live Debug Viewer (/ui)"]
```

---

## Release Notes and Feature Evolution

* **`v0.5.7-beta` (verified `2026-12-20`, `8,128` stars):** Active beta `Apache-2.0` release with REST sessions, `CDP` WebSocket access, quick actions, and `/ui`.
* **Active cadence:** Pushed `2026-12-19` with regular beta refinements.
* **SDK ecosystem:** Supported alongside official TypeScript and Python client libraries.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Endpoint | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `POST /v1/sessions` | REST API | Creates isolated Chromium session | Optional `srx-browser` `Interop` call |
| `session.websocketUrl` | CDP | Playwright / Puppeteer WebSocket | Policy-gated automation channel |
| `/v1/scrape` / `/pdf` | Quick action | Returns Markdown, text, or PDF | Tagged `TrustRank::UntrustedExternal` |
| `/v1/screenshot` | Quick action | Captures rendered page bitmap | Embedded preview in `srx-ui` |
| `/v1/sessions/{id}/files` | File API | Uploads and downloads session files | `Cedar` path and size limits |
| `proxyUrl` | Network | Per-session outbound proxy config | `srx-policy` egress allowlist |
| `/ui` | Web UI | Live browser debug viewer | Rendered inside `srx-ui` pane |

---

## Developer Workflow Analysis

1. **Container startup:** Operator launches the self-hosted Steel Browser Docker image locally or on an internal host.
2. **Session allocation:** Agent calls `POST /v1/sessions` and receives `session.websocketUrl` for CDP control or hits `/v1/scrape` directly.
3. **Human inspection:** Developer opens `/ui` to observe browser state, handle login prompts, or pause stuck steps.
4. **Sharbh upgrade:** `srx-browser` connects optionally to Steel Browser under `Cedar` URL, file, and lifetime rules without running Chromium inside `srxd`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `8,128` GitHub stars on `steel-dev/steel-browser`, release `v0.5.7-beta`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Memory per session:** Exact resident RAM per active Dockerized Chromium instance remains `Unmeasured`.
* **Session startup latency:** Cold boot time for `POST /v1/sessions` remains `Unmeasured`.
* **Scrape throughput:** Concurrent session density per host core remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Clear boundary rule:** Sharbh never invokes automated CAPTCHA solvers, stealth evasion, or anti-bot bypass APIs; humans complete gated challenges directly.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `steel-dev/steel-browser` `v0.5.7-beta` as of `2026-12-20`; host operators must track upstream Chromium and Node.js advisories continuously.
* **Heavy container footprint (pain point):** Running Docker plus Chromium consumes substantial RAM and CPU compared with native Rust daemons.
* **Dual patch surface (pain point):** Teams must update both Node.js API dependencies and headless Chromium builds promptly.
* **Unscoped file transfer risk (pain point):** `/v1/sessions/{id}/files` requires strict size, type, and path limits to avoid disk exhaustion or untrusted binary drops.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`8,128` stars, `v0.5.7-beta`); `Apache-2.0` self-hosted server; standard `CDP` WebSocket; quick-action `/v1/scrape`, `/v1/screenshot`, `/v1/pdf`; live `/ui` viewer. |
| **Weaknesses** | Heavy Docker and Chromium footprint; Node.js plus Chromium patch burden; beta release stability; commercial cloud features diverge from OSS repo. |
| **Opportunities** | Giving Sharbh agents optional full-Chromium QA and screenshot capture while keeping `srxd` lightweight and pure Rust. |
| **Threats** | High-impact Chromium zero-day vulnerabilities; legal and policy risk if operators enable anti-bot bypass features. |

### Strategic Takeaways

* **SO:** Connect `srx-browser` to self-hosted Steel Browser as an optional `Interop` worker when real Chromium rendering is required.
* **WO:** Enforce `Cedar` URL allowlists, file size caps, and session TTLs around every REST and file endpoint.
* **ST:** Prohibit automated CAPTCHA solvers and anti-bot bypass paths across all Sharbh configs and defaults.
* **WT:** Never embed Node.js or headless Chromium processes inside the core `<50 MB` `srxd` daemon.

---

## Competitive Positioning and TCO

| Dimension | `Steel Browser` (`v0.5.7-beta`) | Local Playwright CLI | `srx-browser` Adapter | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License** | `Apache-2.0` OSS server | `Apache-2.0` | `MIT` adapter | Zero cloud lock-in |
| **Footprint** | Docker + Node + Chromium | Node + Chromium | External optional process | `<50 MB` core `srxd` |
| **Live Debug View** | Built-in `/ui` | Trace viewer | Embedded inside `srx-ui` | Human takeover ready |
| **Anti-Bot Rule** | Commercial add-ons exist | Standard CDP | Strictly human-handled | No bypass automation |
| **Policy Gate** | App-level options | None built in | `srx-policy` `Cedar` rules | Default-deny egress |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **QA Automation Engineer** | Capture screenshots, PDFs, and DOM checks in clean browsers. | High local Docker RAM and manual Chromium updates. | Low; standard `CDP` WebSocket. | Optional `srx-browser` worker + live preview. |
| **Web Researcher Agent** | Extract Markdown or text from JS-rendered pages safely. | Raw HTML carries prompt-injection and bloat risks. | Low; REST endpoints map cleanly. | `TrustRank::UntrustedExternal` + `srx-ctx`. |
| **Security Operator** | Keep headless browsers isolated from core ADE creds. | Shared file endpoints risk accidental binary drops. | Zero; external container boundary. | `Cedar`-scoped mounts, URLs, and TTLs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious webpage imitates trusted login or prompt. | Isolated browser session context. | Label fetched output `UntrustedExternal`; human login only. |
| **Tampering** | Compromised page injects hostile content via `/v1/scrape`. | Read-only extraction path. | Sanitize and taint-tag before LLM ingestion. |
| **Repudiation** | Unclear which URL or upload ran during agent session. | Live `/ui` observation. | Log session URLs and file hashes in `srx-audit.db`. |
| **Information Disclosure** | Browser accesses internal localhost or cloud metadata IPs. | Configurable `proxyUrl` / container network. | Block RFC1918 and `169.254.169.254` by default. |
| **Denial of Service** | Heavy tabs or large downloads exhaust host RAM/disk. | Separate Docker container. | Enforce `Cedar` file caps, tab limits, and TTL cleanup. |
| **Elevation of Privilege** | Chromium renderer bug escapes into container or host. | Container sandboxing. | Keep Chromium patched and drop container capabilities. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Orphan Chromium session consumes RAM** | Medium | High | Host memory pressure | Lease TTL monitor | Reap expired sessions via `srxd` Broker. |
| **Chromium hits CAPTCHA or login gate** | Low | High | Agent task pauses | Page state alert | Pause cleanly and notify human to act in `/ui`. |
| **SSRF hits internal metadata IP** | Critical | Low | Host/cloud credential leak | Egress firewall rule | Fail-closed block on loopback and link-local IPs. |
| **Large upload fills `/files` volume** | Medium | Medium | Container disk full | Size quota check | Reject oversized transfers before writing. |
| **Unpatched Chromium CVE disclosed** | High | Medium | Browser escape risk | Advisory scan | Pull patched image digest; isolate outside `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI web-agent developers, QA automation engineers, and scraping teams that need session-isolated headless `Chromium` over `CDP`. |
| **Positioning & Messaging** | Markets an open-source, self-hosted browser API (`v0.5.7-beta`) with quick-action `/v1/scrape`, `/v1/screenshot`, `/v1/pdf` routes and a live `/ui` debug viewer. |
| **Distribution & Acquisition Channels** | `steel-dev/steel-browser` (`8,132` stars, `Apache-2.0`), Docker images, `CDP` WebSocket endpoints, and official TypeScript and Python SDKs. |
| **Pricing, Packaging & Monetization** | Self-hosted Docker server stays `$0` `Apache-2.0`; managed *Steel Cloud* and commercial anti-bot add-ons sit outside the repo (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Self-serve Docker container startup (`POST /v1/sessions`) and Playwright/Puppeteer `CDP` attachment funnel workloads toward commercial *Steel Cloud*. |
| **Ecosystem, Partnerships & Moats** | `8,132`-star OSS adoption, drop-in `session.websocketUrl` compatibility, session persistence, and real-time `/ui` human observation. |
| **Retention, Expansion & Risks** | Heavy Docker and `Chromium` RSS (`Unmeasured` RAM per session), dual Node.js plus browser patch burden, SSRF risks, and anti-bot policy exposure limit core fit. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect `srx-browser` to self-hosted `steel-browser` strictly as an optional external `Interop` worker when tasks demand real `Chromium` rendering (`ADR-0001`).
* **Zero-lock-in land-and-expand path:** Gate `POST /v1/sessions`, `/v1/scrape`, and `/v1/sessions/{id}/files` via `srx-policy` `Cedar` rules and tag extracted text `TrustRank::UntrustedExternal` inside `srx-ctx`. Log actions in `srx-audit.db` and render `/ui` inside `srx-ui` for direct human CAPTCHA or login handoff.
* **Boundary messaging:** Keep Docker, Node.js, headless `Chromium`, and commercial anti-bot bypasses completely outside `<50 MB` `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes Steel Browser Effective Today

* Provides clean, session-isolated headless Chromium instances with standard `CDP` WebSocket URLs (`8,128` stars).
* Includes a built-in `/ui` live viewer and single-call `/v1/scrape`, `/v1/screenshot`, `/v1/pdf`, and `/v1/sessions/{id}/files` routes.
* Releases the self-hosted API server under permissive `Apache-2.0` licensing.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` worker (`srx-browser`):** Connects to self-hosted Steel Browser sessions only when real Chromium automation is required, keeping `srxd` lightweight and pure Rust (`ADR-0001`).
* **Strict `Cedar` network and file gates:** `srx-policy` restricts outbound URLs, blocks loopback/metadata SSRF, and enforces size and TTL limits on every session.
* **No bypass automation and live human handoff:** Never invokes automated CAPTCHA solvers or anti-bot bypasses; surfaces live previews inside `srx-ui` across Desktop GUI, Web, and Tablet so humans handle gated pages directly.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded Docker and Chromium RSS overhead inside the core `srxd` daemon.
* Dependence on commercial cloud proxies or anti-bot bypass APIs.
* Unscoped session file endpoints without `Cedar` path, type, and size caps.

---

## Primary Sources

* [steel-dev/steel-browser GitHub repository](https://github.com/steel-dev/steel-browser)
* [Steel Browser Releases (`v0.5.7-beta`)](https://github.com/steel-dev/steel-browser/releases)
* [Chrome DevTools Protocol Documentation](https://chromedevtools.github.io/devtools-protocol/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
