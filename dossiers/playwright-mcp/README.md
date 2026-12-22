# Playwright MCP (`microsoft/playwright-mcp`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | [Playwright Docs](https://playwright.dev)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Node.js** + Microsoft Playwright (Chromium, Firefox, WebKit) MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Playwright MCP** (`microsoft/playwright-mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/playwright-mcp` | SPDX `Apache-2.0` | release `v0.0.88` | stars `41,293` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs via `npx @playwright/mcp` over `stdio` or HTTP MCP transports. |
| **TUI** | None | Headless protocol server only. |
| **Desktop GUI** | Indirect | Spawns isolated headed or headless Chromium, Firefox, or WebKit windows. |
| **IDE** | Full | First-class integration with VS Code, Cursor, Claude Code, Windsurf, and Copilot. |
| **Web** | Full | Cross-browser E2E testing, form checks, navigation, and accessibility-tree inspection. |
| **Mobile** | Indirect | Supports mobile viewport/device emulation profiles inside Playwright. |
| **Tablet** | Indirect | Same responsive viewport emulation profiles. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Accessibility-tree-first interaction:** Operates on structured accessibility snapshots with stable element refs instead of brittle raw screenshot pixel coordinates, cutting token cost and vision-model dependency.
* **Cross-browser driver parity:** Launches **Chromium, Firefox, and WebKit** identically through one Playwright backend.
* **Clean isolated profile default:** Spins fresh ephemeral browser profiles per session unless explicitly pointed at a persistent profile or cloud CDP endpoint.
* **Tool-overlap discipline:** Avoid loading alongside `chrome-devtools-mcp` simultaneously to prevent duplicate click/navigate/screenshot schemas in LLM prompts.

---

## Core Concepts and Technical Mechanisms

* **Deterministic structured refs:** Returns compact accessibility-tree YAML/JSON nodes mapped to unique IDs (`ref=e14`) so even text-only LLMs click buttons and fill forms accurately.
* **Cross-browser verification:** Catches WebKit/Safari and Firefox CSS/JS regressions that Chromium-only DevTools bridges miss.
* **Zero-vision-model option:** Executes end-to-end user journeys rapidly on non-vision local coding models using accessibility snapshots alone.
* **NPX launch interface:** Starts `@playwright/mcp` over `stdio` or standalone HTTP/SSE (`--port`, e.g. `8931`).
* **Engine selector flag:** Switches among `chrome`, `firefox`, `webkit`, and `msedge` via `--browser`.
* **Headless ephemeral defaults:** Pairs `--headless` and `--isolated` to discard temporary browser profiles on exit.
* **Persistent profile hazard:** Allows opt-in `--user-data-dir <path>` cookies/logins, which Sharbh disables by default.
* **No Chrome perf overlap:** Leaves Core Web Vitals and flame-graph tracing to `chrome-devtools-mcp` without stacking duplicate schemas.
* **Lease-gated `srx-verify` fit:** Normalizes E2E pass/fail output into `VerificationEnvelope` under `ResourceLeaseBroker` (`ADR-0001`–`ADR-0008`, `FF-QA-001`).

```mermaid
flowchart LR
    Agent["srx-agent / IDE Agent"] --> Policy["Cedar Policy + Isolated Profile"]
    Policy --> Mcp["@playwright/mcp (Node.js, Apache-2.0)"]
    Mcp --> Pw["Playwright Driver"]
    Pw --> Cr["Chromium"]
    Pw --> Ff["Firefox"]
    Pw --> Wk["WebKit"]
    Pw --> Snap["Accessibility Tree Snapshot + Refs"]
    Snap --> Agent
```

---

## Release Notes and Feature Evolution

* **`v0.0.88` (`pushed 2026-12-17`, `41,252` stars, `Apache-2.0`):** Matured accessibility-tree-first browser automation (`ref=e14`) across Chromium, Firefox, and WebKit with ephemeral `--isolated` profiles and standalone HTTP/SSE server mode (`--port`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Option | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Launch command** | `npx @playwright/mcp@latest` | Runs over `stdio` or HTTP/SSE MCP | Optional out-of-process `Interop` |
| **Browser engine** | `--browser <chrome\|firefox\|webkit\|msedge>` | Defaults to `chrome` | Cross-browser E2E matrix |
| **Headless & isolation** | `--headless`, `--isolated` | Off-screen browser; ephemeral memory profile discarded on exit | Fail-closed QA sandbox |
| **Persistent profile** | `--user-data-dir <path>` | Preserves logins/cookies (opt-in risk) | Disabled by default |
| **Server port** | `--port <port>` (for example `8931`) | Standalone HTTP/SSE server transport | Leased local QA port |

---

## Developer Workflow Analysis

1. **Isolated launch:** Host starts `@playwright/mcp --headless --isolated` behind `Cedar` (avoiding co-loading `chrome-devtools-mcp`).
2. **Structured snapshot:** Agent reads compact accessibility-tree nodes mapped to stable element refs (`ref=e14`) with zero vision model required.
3. **Cross-browser checks:** Agent clicks buttons and fills forms identically across Chromium, Firefox, and WebKit.
4. **Verification recording:** Pass/fail E2E results flow into `VerificationEnvelope` bound to the active `ChangeId`, while page text stays tagged `UntrustedExternal`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `41,252` GitHub stars (`microsoft/playwright-mcp`, release `v0.0.88`, pushed `2026-12-17`).
* **Token efficiency vs. screenshots:** Accessibility-tree snapshots use dramatically fewer tokens than base64 PNG screenshots per step (`Unmeasured` exact ratio inside Sharbh CI).
* **Browser memory footprint:** Spawning headless Chromium/Firefox/WebKit processes requires hundreds of MB to GB outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Indirect prompt injection via page text:** Accessibility snapshots pass raw untrusted website text straight into LLM context — must stay tagged `UntrustedExternal`.
* **Persistent profile exposure:** Opting out of ephemeral profiles risks exposing active logins and cookies to prompt-injected tool calls.
* **External Node.js + browser binaries:** Large browser downloads and npm dependencies sit outside Sharbh's pure-Rust binary.
* **No deep DevTools perf traces:** Lacks Chrome-specific Core Web Vitals and flame-graph profiling (`chrome-devtools-mcp` handles those).

---

## Architectural Trade-offs and Limitations

* **Pre-1.0 release numbering (`v0.0.88`):** Tool names and snapshot formats still iterate rapidly.
* **External Node.js stack:** Adds subprocess startup and memory overhead outside `srxd`.
* **Unbounded parallel browsers:** Concurrent worktrees spawning multiple browsers exhaust laptop RAM rapidly without Resource Lease Broker gating.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Official Microsoft `Apache-2.0` MCP server (`v0.0.88`, `41,252` stars), accessibility-tree refs (`ref=e14`) with zero vision-model dependency, and `Chromium`/`Firefox`/`WebKit` parity. |
| **Weaknesses** | Pre-1.0 churn (`v0.0.88`), external Node.js + multi-hundred-MB browser binaries, no deep Chrome perf traces, and parallel RAM spikes without lease caps. |
| **Opportunities** | Adopt as Sharbh's preferred optional E2E `Interop` (`FF-QA-001`) with ephemeral `--isolated` profiles gated by `Cedar` and `ResourceLeaseBroker`. |
| **Threats** | Accessibility snapshots pass untrusted page text verbatim (prompt-injection risk); `--user-data-dir` exposes personal cookies if enabled carelessly. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`playwright-mcp` (`v0.0.88`)** | `Apache-2.0` (`$0` OSS) | Cross-browser (`Chromium`, `Firefox`, `WebKit`) E2E with compact `ref=e14` trees. | External Node.js + browser binaries; pre-1.0 API churn. |
| **`chrome-devtools-mcp`** | `BSD-3-Clause` (`$0` OSS) | Deep Chrome profiling, Core Web Vitals, and source maps. | Chromium-only; avoid co-loading duplicate action tools. |
| **`browser-use`** | `MIT` core (`$0` OSS) | Exploratory vision-driven autonomous web loops. | Non-deterministic vs. Playwright accessibility specs. |

* **Operational TCO:** Software is free (`Apache-2.0`). Exact token savings vs. PNG screenshots and peak multi-browser RAM remain `Unmeasured` inside Sharbh CI.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **E2E QA Engineer Persona:** Drives `Chromium`, `Firefox`, and `WebKit` tests identically over compact accessibility-tree refs without vision-model fees.
* **Local-Model Developer:** Runs browser verification using non-vision local coding models via `--headless --isolated`.
* **Parallel Worktree Operator:** Relies on `ResourceLeaseBroker` to cap concurrent browser instances so 16 GB laptops avoid OOM kills.
* **Switching costs:** Low for standard `stdio`/HTTP MCP configs; pin exact package versions to absorb pre-1.0 snapshot format changes cleanly.

---

## STRIDE Threat Model

| Threat | Mechanism in `playwright-mcp` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target site mimics app origin inside automated E2E runs. | Bind test targets explicitly and isolate leased `--port` listeners (`ADR-0001`). |
| **Tampering** | Indirect prompt injection inside page accessibility text steers clicks. | Tag all snapshot content `UntrustedExternal` (`ADR-0007`). |
| **Repudiation** | Unversioned `@latest` runs obscure which driver produced a pass. | Pin package versions and bind `VerificationEnvelope` results to `ChangeId` (`ADR-0008`). |
| **Information Disclosure** | Opting into `--user-data-dir` exposes personal cookies and logins. | Disable persistent profiles by default; enforce `--isolated` (`FF-QA-001`). |
| **Denial of Service** | Parallel worktrees spawning multiple browsers exhaust 16 GB laptop RAM. | Cap concurrent headless browsers via `ResourceLeaseBroker` (`ADR-0003`, `ADR-0005`). |
| **Elevation of Privilege** | Compromised web engine exploits host IPC outside sandbox limits. | Confine browser runs inside `srx-sandbox` and `Cedar` policies (`ADR-0004`, `ADR-0006`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **16 GB laptop OOM from parallel browsers** | High | High | `ResourceLeaseBroker` cap hit | Limit concurrent browser leases across worktrees (`ADR-0003`). |
| **Prompt injection via accessibility snapshot** | High | High | `UntrustedExternal` policy check | Block tainted text from driving privileged tool actions. |
| **Cookie leak from `--user-data-dir` reuse** | High | Low | `Cedar` flag deny | Force ephemeral `--isolated` profiles by default (`FF-QA-001`). |
| **Duplicate tool bloat beside DevTools MCP** | Low | High | Schema-overlap check | Load `playwright-mcp` for E2E and `chrome-devtools-mcp` for traces. |
| **Pre-1.0 tool-name churn breaks scripts** | Medium | Medium | MCP schema validation error | Pin exact package versions instead of `@latest`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | QA automation engineers, IDE coding-agent users, and local-model developers who run deterministic E2E browser checks across `Chromium`, `Firefox`, and `WebKit`. |
| **Positioning & Messaging** | Official Microsoft `Apache-2.0` MCP bridge (`v0.0.88`) that replaces brittle pixel screenshots with compact `ref=e14` accessibility-tree snapshots. |
| **Distribution & Acquisition Channels** | Massive GitHub pull (`41,293` stars on `microsoft/playwright-mcp`), `npx @playwright/mcp` npm distribution, and built-in VS Code, Cursor, Claude Code, and Windsurf guides. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` Node.js CLI and MCP package; acts as a Microsoft ecosystem adoption funnel for Playwright and VS Code with `Undisclosed` direct revenue. |
| **Sales Motion & Adoption Loop** | Zero-friction `npx` `stdio` or `--port 8931` HTTP setup inside IDE configs; text-only LLMs adopt `ref=e14` trees without vision-model fees. |
| **Ecosystem, Partnerships & Moats** | Backed by Microsoft's Playwright team; unifies `Chromium`, `Firefox`, `WebKit`, and `msedge` drivers under one open schema. |
| **Retention, Expansion & Risks** | Pre-1.0 schema churn (`v0.0.88`), parallel browser OOM spikes on 16 GB laptops, and `--user-data-dir` cookie leaks push teams toward `ResourceLeaseBroker` caps. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Connect `microsoft/playwright-mcp` strictly as an optional out-of-process `Interop` E2E runner (`FF-QA-001`) behind `Cedar`, `srx-sandbox`, and `UntrustedExternal` tags (`ADR-0001`, `ADR-0004`, `ADR-0007`).
* **Zero-lock-in path:** Normalize Playwright pass/fail outputs into `VerificationEnvelope` alongside `cargo-nextest` checks bound to `ChangeId` under `ResourceLeaseBroker` caps (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).
* **Boundary messaging:** Keep Node.js and multi-hundred-MB browser binaries external to Sharbh's `MIT` binary, and keep `--isolated` ephemeral profiles on by default.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean accessibility-tree-first design enabling fast, deterministic cross-browser automation (Chromium, Firefox, WebKit) with zero vision model required.
* Permissive `Apache-2.0` licensing backed by Microsoft's Playwright team.

### How Sharbh Outperforms or Uses It

* **Preferred optional E2E `Interop` target:** Connects out-of-process with clean ephemeral profiles behind `Cedar` policies and `srx-sandbox`, reserving `chrome-devtools-mcp` strictly for profiling traces (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-QA-001`).
* **Resource Lease Broker gating:** Limits concurrent headless browser processes across parallel worktrees so 16 GB laptops never OOM (`ADR-0003`, `ADR-0005`).
* **`UntrustedExternal` + `VerificationEnvelope`:** Normalizes pass/fail E2E assertions alongside Rust `cargo-nextest` checks bound to `ChangeId` (`ADR-0002`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never bundle Node.js or multi-hundred-MB browser binaries inside Sharbh's core `MIT` installer.
* Never mount personal authenticated cookies into automated QA sessions by default.
* Never stack duplicate Playwright and DevTools action schemas simultaneously in agent prompts.

---

## Primary Sources

* [microsoft/playwright-mcp Repository (`Apache-2.0`)](https://github.com/microsoft/playwright-mcp)
* [Playwright Official Documentation](https://playwright.dev)
* [Chrome DevTools MCP Dossier](../chrome-devtools-mcp/README.md)

---

## Cross-References

* [Chrome DevTools MCP Dossier](../chrome-devtools-mcp/README.md)
* [Browser-Use Dossier](../browser-use/README.md)
* [Storybook MCP Dossier](../storybook-mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
