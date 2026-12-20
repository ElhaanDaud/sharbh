# Playwright MCP (`microsoft/playwright-mcp`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | [Playwright Docs](https://playwright.dev)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Node.js** + Microsoft Playwright (Chromium, Firefox, WebKit) MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Playwright MCP** (`microsoft/playwright-mcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/playwright-mcp` | SPDX `Apache-2.0` | release `v0.0.88` | stars `41,252` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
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
