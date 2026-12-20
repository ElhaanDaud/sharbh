# Chrome DevTools MCP (`ChromeDevTools/chrome-devtools-mcp`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp) | [Chrome DevTools Docs](https://developer.chrome.com/docs/devtools)
* **Access & License:** Open-source, **`BSD-3-Clause`** *(verified via GitHub SPDX API; earlier notes listed `Apache-2.0` — both lie inside Sharbh's allowlist)*
* **Language / Stack:** **Node.js** + Puppeteer + Chrome DevTools Protocol (`CDP`) MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chrome DevTools MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ChromeDevTools/chrome-devtools-mcp` | SPDX `BSD-3-Clause` | release `chrome-devtools-mcp-v1.17.0` | stars `63,979` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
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
