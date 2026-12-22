# Chrome DevTools MCP (`ChromeDevTools/chrome-devtools-mcp`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp) | [Chrome DevTools Docs](https://developer.chrome.com/docs/devtools)
* **Access & License:** Open-source, **`BSD-3-Clause`** *(verified via GitHub SPDX API; earlier notes listed `Apache-2.0` — both lie inside Sharbh's allowlist)*
* **Language / Stack:** **Node.js** + Puppeteer + Chrome DevTools Protocol (`CDP`) MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chrome DevTools MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ChromeDevTools/chrome-devtools-mcp` | SPDX `BSD-3-Clause` | release `chrome-devtools-mcp-v1.17.0` | stars `64,031` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launched over `stdio` MCP (`npx chrome-devtools-mcp`) by coding agents and IDEs. |
| **TUI** | None | Headless protocol bridge only. |
| **Desktop GUI** | Indirect | Attaches directly to a live desktop Google Chrome instance via CDP debugging port. |
| **IDE** | Full | First-class integration with Claude Code, Cursor, VS Code, Windsurf, and Copilot. |
| **Web** | Full | Inspects live web applications, Core Web Vitals, network payloads, and console traces. |
| **Mobile** | Indirect | Supports remote Chrome DevTools debugging over USB/port-forward for mobile web pages. |
| **Tablet** | None | Not a standalone authoring surface. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Live session attachment (`--autoConnect`):** Connects directly to an existing running Chrome instance for deep runtime troubleshooting (requires strict user consent to avoid exposing active cookies/tabs).
* **Deep DevTools telemetry:** Exposes console logs with source-mapped stack traces, full network request/response inspection, performance traces, Core Web Vitals (`LCP`, `CLS`, `INP`), and memory snapshots.
* **Tool-overlap hazard:** Enabling both `chrome-devtools-mcp` and `playwright-mcp` simultaneously duplicates generic click/hover/screenshot tools and confuses LLM tool selection — load only the diagnostic server when tracing/profiling.
* **SPDX correction:** GitHub API reports **`BSD-3-Clause`** (updated from older `Apache-2.0` dossier text).

---

## Core Concepts and Technical Mechanisms

* **CDP-backed observability bridge:** Exposes real Chrome engine internals to coding agents instead of blind DOM scraping or screenshot guessing.
* **Performance & network root-cause analysis:** Lets agents record real flame-graph performance traces, inspect failed HTTP status/CORS headers, and verify source-mapped JS exceptions directly.
* **Official Google Chrome team stewardship:** Stays aligned tightly with Chromium DevTools Protocol updates (`v1.17.0`, `63,979` stars).
* **Disposable isolation flag (`--isolated`):** Launches a temp `user-data` dir wiped on exit (mandatory default in `FF-QA-002`).
* **Headless CI mode (`--headless`):** Runs `Chrome` without a visible GUI window for background QA traces.
* **Manual debug URL (`--browserUrl`):** Connects via `--remote-debugging-port` inside sandboxed loopback sessions.
* **Live attach hazard (`--autoConnect`):** Targets `Chrome 144+` active profiles (`chrome://inspect/#remote-debugging`); denied by default via `Cedar`.
* **Core Web Vitals telemetry:** Captures `LCP`, `CLS`, `INP`, source-mapped console stacks, and HTTP/`CORS` payloads.
* **No schema overlap:** Loaded only for profiling/network traces without stacking redundant click tools beside `playwright-mcp`.

```mermaid
flowchart LR
    Agent["srx-agent / IDE Agent"] --> Policy["Cedar Policy (Trace/Debug Mode Only)"]
    Policy --> Mcp["chrome-devtools-mcp (Node.js, BSD-3-Clause)"]
    Mcp --> Pup["Puppeteer + CDP"]
    Pup --> Chrome["Isolated Chrome Debug Profile"]
    Chrome --> Tele["Console + Network + CWV + Perf Traces"]
    Tele --> Env["VerificationEnvelope"]
```

---

## Release Notes and Feature Evolution

* **`chrome-devtools-mcp-v1.17.0` (`pushed 2026-12-18`, `63,979` stars, `BSD-3-Clause`):** Official Google Chrome team Puppeteer/CDP MCP bridge exposing source-mapped console traces, network payloads, Core Web Vitals (`LCP`, `CLS`, `INP`), performance flame graphs, and Chrome `144+` `--autoConnect`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Config | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Headless mode** | `--headless` | `false` (GUI window by default) | CI / background QA runs |
| **Profile isolation** | `--isolated` | `false` (disposable temp user-data dir wiped on exit) | Mandatory default in `FF-QA-002` |
| **Manual CDP URL** | `--browserUrl` / `-u` | Connects to `--remote-debugging-port` (incompatible with `--executablePath`) | Sandboxed debug port only |
| **Live session attach** | `--autoConnect` | Attaches to Chrome `144+` (`chrome://inspect/#remote-debugging`); incompatible with `--executablePath` | Denied by default via `Cedar` |
| **MCP wiring** | `args: ["-y", "chrome-devtools-mcp@latest", "--headless", "--isolated"]` | Pinned version recommended over `@latest` | Pinned opt-in `Interop` server |

---

## Developer Workflow Analysis

1. **Launch isolated Chrome:** Developer enables `chrome-devtools-mcp` on demand with `--headless --isolated` (never personal `--autoConnect` by default).
2. **Reproduce and trace:** Agent records CDP network requests, Core Web Vitals (`LCP`, `CLS`, `INP`), and performance traces.
3. **Inspect source maps:** Agent reads source-mapped JS console exceptions and failed HTTP or CORS payloads.
4. **Emit evidence:** Findings enter `VerificationEnvelope` tagged `UntrustedExternal`, keeping `playwright-mcp` click schemas unloaded to avoid overlap.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `63,979` GitHub stars (`ChromeDevTools/chrome-devtools-mcp`, release `chrome-devtools-mcp-v1.17.0`, pushed `2026-12-18`).
* **Tool-context overhead:** Running alongside `playwright-mcp` duplicates overlapping action tools and bloats prompt schemas (`Unmeasured` exact token overhead).
* **Memory footprint:** Node.js + Puppeteer + live Chrome process consume significant RAM outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Live browser debugging exposure (`--autoConnect`):** Attaching CDP to a user's primary Chrome profile exposes all open tabs, auth cookies, localStorage tokens, and passwords to any prompt-injected agent.
* **Indirect prompt injection via console/network:** Malicious HTTP response bodies or page logs injected into agent context carry `UntrustedExternal` risk.
* **Chromium-only coverage:** Does not test Firefox or WebKit cross-browser rendering parity (`playwright-mcp` covers those).
* **Node.js runtime dependency:** External npm server sits outside Sharbh's pure-Rust binary.

---

## Architectural Trade-offs and Limitations

* **Single browser engine:** Limited strictly to Chromium/Chrome targets.
* **Diagnostic specialist (not E2E suite):** Best for live debugging, perf traces, and network analysis rather than cross-browser CI test matrices.
* **External process lifecycle:** Requires managing Node.js and Chromium debug ports cleanly outside `srxd`.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Official Google Chrome team `BSD-3-Clause` MCP server (`v1.17.0`, `63,979` stars), source-mapped console logs, network/`CORS` payloads, Core Web Vitals (`LCP`, `CLS`, `INP`), and perf flame graphs. |
| **Weaknesses** | Chromium-only coverage (no Firefox/WebKit), external Node.js + Puppeteer + Chrome RAM footprint, and `--autoConnect` personal-profile risk. |
| **Opportunities** | Load on demand strictly with `--headless --isolated` (`FF-QA-002`) behind `Cedar` policies, tagging findings `UntrustedExternal` inside `VerificationEnvelope`. |
| **Threats** | Stacking beside `playwright-mcp` bloats prompt schemas with duplicate click tools; malicious HTTP logs or response bodies carry indirect prompt-injection risk. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`chrome-devtools-mcp` (`v1.17.0`)** | `BSD-3-Clause` (`$0` OSS) | Deep Chrome profiling, Core Web Vitals, network payloads, and source maps. | Chromium-only; heavy Node.js + Chrome RAM outside `srxd`. |
| **`playwright-mcp`** | Permissive OSS (`$0` software) | Cross-browser E2E automation (`Chromium`, `Firefox`, `WebKit`). | Lighter profiling depth than native CDP DevTools traces. |
| **`browser-use`** | `MIT` core (`$0` OSS) | Exploratory vision-driven browser journeys. | Non-deterministic loops vs. CDP assertions. |

* **Operational TCO:** Software is free (`BSD-3-Clause`); pin exact versions instead of `@latest`. Exact token overlap vs. `playwright-mcp` and peak RAM remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend Performance Engineer Persona:** Records flame graphs, `LCP`/`CLS`/`INP` Core Web Vitals, and memory snapshots over `CDP`.
* **Debugging Developer:** Inspects source-mapped JS exceptions and failed HTTP/`CORS` headers without leaving the coding agent.
* **Security-Focused CI Operator:** Launches pinned `--headless --isolated` runs behind `Cedar` without exposing personal Chrome cookies.
* **Switching costs:** Low for standard `stdio` MCP configs; minimal friction switching between `chrome-devtools-mcp` (tracing) and `playwright-mcp` (cross-browser E2E).

---

## STRIDE Threat Model

| Threat | Mechanism in `chrome-devtools-mcp` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Malicious debug target answers on an unisolated `--browserUrl` port. | Launch dedicated sandboxed debug ports only (`ADR-0001`, `ADR-0006`). |
| **Tampering** | Indirect prompt injection in HTTP responses or console logs steers tool calls. | Tag all browser telemetry `UntrustedExternal` (`ADR-0007`). |
| **Repudiation** | Ephemeral unpinned `@latest` runs hide which version produced a trace. | Pin exact server versions and bind evidence to `ChangeId` (`ADR-0008`). |
| **Information Disclosure** | `--autoConnect` attaches to primary Chrome tabs, cookies, and `localStorage`. | Deny `--autoConnect` by default via `Cedar`; enforce `--isolated` (`FF-QA-002`). |
| **Denial of Service** | Node.js + Puppeteer + Chrome + duplicate MCP schemas exhaust RAM and tokens. | Load strictly on demand for tracing tasks outside `srxd` (`ADR-0002`, `ADR-0005`). |
| **Elevation of Privilege** | Compromised web page exploits unpatched browser/CDP bridge hooks. | Confine browser processes in disposable sandbox dirs with zero credential mounts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Personal cookie leak via `--autoConnect`** | High | Medium | `Cedar` flag policy deny | Block `--autoConnect` by default; require `--isolated` (`FF-QA-002`). |
| **Tool confusion beside `playwright-mcp`** | Low | High | Duplicate schema warning | Load only one browser MCP server per task profile. |
| **Non-Chrome regression missed (Safari/Firefox)** | Medium | Medium | Browser matrix gap | Run `playwright-mcp` for cross-browser E2E checks. |
| **Unpinned `npx @latest` supply-chain drift** | Medium | Medium | Version-pin check | Pin explicit release version in user-global config. |
| **Indirect injection via console/network log** | High | Medium | `UntrustedExternal` tag | Restrict tainted telemetry from driving privileged actions. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend performance engineers, web debugging developers, and AI coding-agent users diagnosing `LCP`/`CLS`/`INP` Core Web Vitals, `CORS` failures, and JS exceptions. |
| **Positioning & Messaging** | The official Google Chrome DevTools team offers a `BSD-3-Clause` MCP bridge exposing live `CDP` flame graphs, network payloads, and source-mapped console stacks instead of screenshots. |
| **Distribution & Acquisition Channels** | npm (`npx chrome-devtools-mcp`), `ChromeDevTools/chrome-devtools-mcp` GitHub (`64,031` stars, `v1.17.0`), Chrome Developer docs, and IDE MCP registries. |
| **Pricing, Packaging & Monetization** | Free open-source `BSD-3-Clause` MCP server (`$0` software cost) maintained by Google Chrome engineers with zero paid tiers. |
| **Sales Motion & Adoption Loop** | Developers wire `chrome-devtools-mcp` into `Claude Code`, `Cursor`, or `VS Code` over `stdio` MCP, test live pages, and inspect `--autoConnect` or `--headless` traces. |
| **Ecosystem, Partnerships & Moats** | First-party Chromium DevTools Protocol parity (`Chrome 144+`) and official Google Chrome team stewardship give it unmatched diagnostic depth on Chromium. |
| **Retention, Expansion & Risks** | `--autoConnect` risks leaking personal Chrome cookies. Chromium-only scope misses Safari/Firefox (`playwright-mcp`), and stacking alongside `playwright-mcp` bloats prompt tool schemas. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Load pinned `chrome-devtools-mcp` strictly on demand (`Interop`) for Chromium `CDP` profiling, `LCP`/`CLS`/`INP` vitals, and network traces without bundling Node.js, Puppeteer, or Chrome inside `MIT` `srxd` (`ADR-0002`, `ADR-0005`).
* **Zero-lock-in land-and-expand path:** Enforce `--headless --isolated` temp profiles (`FF-QA-002`) and deny `--autoConnect` by default via `Cedar` (`ADR-0001`, `ADR-0006`). Keep `playwright-mcp` unloaded during trace sessions and bind evidence in `VerificationEnvelope` to `ChangeId` (`ADR-0008`).
* **Boundary messaging:** Keep `chrome-devtools-mcp` a disposable diagnostic plugin rather than a persistent daemon or cross-browser suite, tagging all HTTP and console payloads as `UntrustedExternal` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Deepest official DevTools telemetry (source-mapped console traces, network payloads, Core Web Vitals, performance profiles) over standard MCP.
* Permissive `BSD-3-Clause` license backed directly by the Google Chrome DevTools team.

### How Sharbh Outperforms or Uses It

* **Optional profile-isolated `Interop` only:** Launches strictly on demand against a clean isolated Chrome debug profile (never personal `--autoConnect` by default) behind `Cedar` policies (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-QA-002`).
* **Zero duplicate tool bloat:** Sharbh loads `chrome-devtools-mcp` strictly for profiling/network-trace tasks instead of stacking redundant click tools beside `playwright-mcp` (`ADR-0002`, `ADR-0005`).
* **`UntrustedExternal` tagging + `VerificationEnvelope`:** Captures console/network/CWV findings as untrusted evidence bound to `ChangeId` (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never enable `--autoConnect` against a user's personal authenticated Chrome profile by default.
* Never load duplicate browser MCP tool schemas simultaneously into agent context windows.
* Never bundle Node.js, Puppeteer, or Chromium inside Sharbh's core `MIT` daemon.

---

## Primary Sources

* [ChromeDevTools/chrome-devtools-mcp Repository (`BSD-3-Clause`)](https://github.com/ChromeDevTools/chrome-devtools-mcp)
* [Chrome DevTools Documentation](https://developer.chrome.com/docs/devtools)
* [Playwright MCP Dossier](../playwright-mcp/README.md)

---

## Cross-References

* [Playwright MCP Dossier](../playwright-mcp/README.md)
* [Browser-Use Dossier](../browser-use/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
