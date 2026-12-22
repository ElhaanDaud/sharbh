# Storybook `@storybook/addon-mcp`

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [storybookjs/mcp](https://github.com/storybookjs/mcp) | [storybookjs/storybook](https://github.com/storybookjs/storybook) | [Storybook MCP Docs](https://storybook.js.org/docs/ai/mcp/overview)
* **Access & License:** Open-source, **MIT** (`@storybook/addon-mcp`, `@storybook/mcp`, `storybookjs/mcp` now `ARCHIVED` on GitHub, `storybookjs/storybook` active)
* **Language / Stack:** TypeScript / JavaScript running inside Storybook's Vite dev server, exposing HTTP MCP at `http://localhost:6006/mcp` (configurable path)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Storybook `@storybook/addon-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `storybookjs/mcp` | SPDX `MIT` | release `@storybook/addon-mcp@0.7.0` | stars `272` | pushed `2026-09-07` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs inside the `Storybook` `Node.js`/`Vite` dev-server CLI (`storybook dev`). |
| **TUI** | None | No terminal workbench UI ships. |
| **Desktop GUI** | None | Browser-based component workbench only. |
| **IDE** | Indirect | Agents (`Claude Code`, `Cursor`, `VS Code`) call `http://localhost:6006/mcp`. |
| **Web** | Full | Primary `Storybook` UI plus live `HTTP` `MCP` endpoint on the same server. |
| **Mobile** | None | Views mobile viewports inside browsers only. |
| **Tablet** | None | Same responsive browser preview only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Compact manifest tools (`docs-list`, `docs-show`):** Returns structured component manifests, props, and usage docs instead of raw source dumps.
* **Module-graph queries (`stories-find-by-component`, `stories-changed`):** Queries `Vite`'s live graph to pick only stories affected by edits.
* **Preview and test tools (`stories-preview`, `test-run`):** Returns story URLs and runs targeted `Vitest` plus `a11y` checks.
* **Configurable HTTP mount:** Serves `MCP` at `http://localhost:6006/mcp` by default with custom route paths.

---

## Core Concepts and Technical Mechanisms

`@storybook/addon-mcp` (`MIT`, `storybookjs/mcp`) embeds a local-first `HTTP` `MCP` endpoint (`http://localhost:6006/mcp`) inside `Storybook`'s `Vite` dev server for manifest discovery, impacted-story targeting, and `Vitest` + `a11y` checks.

* **Component catalog grounding:** `docs-list` and `docs-show` expose real props and docs so agents stop inventing duplicate primitives.
* **Incremental `Vite` graph:** `stories-changed` and `stories-find-by-component` map edited files to impacted stories fast.
* **Self-verify loop (`test-run`):** Runs targeted `Vitest` component tests and accessibility (`a11y`) assertions inside agent turns.
* **Direct preview links:** `stories-preview` returns loopback URLs for quick visual spot-checks.
* **Local-first `HTTP` `MCP`:** Mounts at `http://localhost:6006/mcp` with zero cloud account required.
* **Cross-platform `MIT`:** Works identically on `macOS` and `Linux` under permissive `MIT` terms.
* **Compact prompt tokens:** Structured manifests replace raw component-tree dumps and DOM scraping.
* **Browser-mode `Vitest` link:** Pairs headless `Playwright`/`Chromium` checks when configured per repo.
* **Transient graph volatility:** `Vite` holds its dependency graph in RAM rather than persisting in `srx-index`.
* **Dev-server lifecycle risk:** Crashes or restarts on `npm` installs drop `MCP` until re-indexing finishes.

```mermaid
flowchart LR
    Agent["srx-agent"] --> Gate["Cedar Policy + Loopback Egress"]
    Gate --> Mcp["http://localhost:6006/mcp (@storybook/addon-mcp)"]
    Mcp --> Docs["docs-list / docs-show (Manifests)"]
    Mcp --> Graph["Vite Module Graph (stories-changed)"]
    Mcp --> Test["test-run (Vitest + a11y)"]
    Mcp --> Prev["stories-preview URLs"]
    Test --> Env["VerificationEnvelope"]
```

---

## Release Notes and Feature Evolution

* **First-party `addon-mcp` launch (`MIT`):** Consolidated `storybookjs/mcp` tooling inside `storybook dev` at `localhost:6006/mcp`.
* **Standalone repo archived (`2026-12-21` check):** GitHub marks `storybookjs/mcp` (`@storybook/addon-mcp@0.7.0`, `272` stars, last pushed `2026-09-07`) as `ARCHIVED`; active development continues under `storybookjs/storybook`.
* **Targeted `test-run` + `a11y` loop:** Paired `Vite` `stories-changed` filtering with `Vitest` and accessibility checks.
* **Sharbh intake status (verified `2026-12-20`):** Optional loopback **`Interop`** for `Storybook`-enabled web repos only.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Tool | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `http://localhost:6006/mcp` | Dev server | Default `HTTP` `MCP` mount | Loopback-scoped `srx-mcp` |
| `docs-list` / `docs-show` | `MCP` tool | Compact component manifests | Token-lean lookup |
| `stories-changed` | `MCP` tool | `Vite` graph diff selector | Cuts full-suite runtime |
| `test-run` (`Vitest` + `a11y`) | `MCP` tool | Runs targeted UI/a11y checks | Linked to `VerificationEnvelope` |
| Lease Broker slot | Sharbh | Tracks dev-server port/RAM | Prevents orphan Vite procs |

---

## Developer Workflow Analysis

1. **Start only in web repos:** Non-web repos pay zero `Node.js`/`Vite` cost.
2. **Scope loopback via `Cedar`:** `AgentPolicyGate` restricts `http://localhost:6006/mcp` to loopback only.
3. **Read manifests first:** Agent calls `docs-list`/`docs-show` before creating new UI primitives.
4. **Test impacted stories:** Call `stories-changed` + `test-run` to check `Vitest` and `a11y` fast.
5. **Attach `VerificationEnvelope`:** Pair story URLs and UI test results beside `cargo-nextest`.

---

## Empirical Metrics and Benchmarks

* **Prompt token reduction:** Structured `docs-show` manifests cut prompt size vs. dumping full component trees (`Unmeasured` exact ratio inside Sharbh CI).
* **Targeted test speedup:** Incremental `stories-changed` + `test-run` skips unaffected stories on small diffs (`Unmeasured`).
* **Dev-server RAM footprint:** `Node.js`/`Vite` plus optional `Playwright`/`Chromium` spend significant RAM outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **CVEs and advisories:** No specific NVD CVE identifier is verified in `@storybook/addon-mcp` as of `2026-12-20`; standard `npm` supply-chain risks apply.
* **Dev-server fragility:** `Vite` crashes or restarts during installs drop `MCP` until re-index completes.
* **Headless browser drift:** Required `Playwright`/`Chromium` versions vary per repo config.
* **Unmanaged background servers:** Orphan `storybook dev` processes leak ports and RAM across parallel worktrees without Lease Broker tracking.
* **Web-only scope:** Applies solely to `Storybook`-enabled frontend repos.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT` local-first `HTTP` `MCP`; real `Vite` graph targeting; `Vitest` + `a11y` checks; compact manifests. |
| **Weaknesses** | `Node.js`/`Vite`/`Chromium` RAM weight; transient graph; dev-server restart drops; web-only scope. |
| **Opportunities** | Attach `localhost:6006/mcp` inside web repos and merge `a11y` results into `VerificationEnvelope` (`FF-UI-003`). |
| **Threats** | Orphan `Vite` servers leaking RAM/ports across parallel worktrees and `npm` supply-chain compromises. |

### Strategic Takeaways

* **SO:** Connect to `http://localhost:6006/mcp` strictly in `Storybook`-enabled frontend repos (`FF-UI-003`).
* **WO:** Keep `Node.js`, `Vite`, and `Chromium` completely outside `srxd` (`ADR-0001`, `ADR-0006`).
* **ST:** Track dev servers inside the Resource Lease Broker and restrict egress to loopback via `Cedar` (`ADR-0004`, `ADR-0007`).
* **WT:** Never treat a transient `Vite` graph as the repo's persistent `srx-index` (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Storybook MCP` (`MIT` `Interop`) | `Figma MCP` (`Proprietary`) | `Sharbh srx-verify` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS) | Paid `Dev`/`Full` seat | `MIT` core (`$0`) | Zero seat fee |
| **Idle Footprint** | `Node.js` + `Vite` (+ `Chromium`) | Heavy app or cloud | Zero on non-web repos | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline local dev server | Blocked (cloud system) | Full `AirgapLocal` | Local-first |
| **Test Verification** | Targeted `Vitest` + `a11y` | Design metadata only | Unified envelope | Deterministic UI |
| **Sharbh Status** | Optional loopback `Interop` | Optional RO `Interop` | Aggregates results | Lease-managed |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Engineer** | Reuse real UI components safely. | Agents invent duplicate buttons. | Zero; enable `addon-mcp`. | `docs-show` grounding. |
| **QA / `a11y` Eng** | Run fast targeted UI tests. | Full story suites run slow. | Zero; `stories-changed`. | `VerificationEnvelope`. |
| **Parallel Worktree Dev** | Keep port `6006` clean. | Orphan `Vite` procs collide. | Low; Lease Broker tracking. | Reaped cleanly on stop. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong process binds port `6006`. | Loopback binding default. | Track spawned PID in Lease Broker. |
| **Tampering** | Compromised `npm` addon alters tests. | Lockfile pinning. | Verify `npm` digests in CI. |
| **Repudiation** | Disputed `a11y` pass result. | `Vitest` output logs. | Record verdict in `VerificationEnvelope`. |
| **Information Disclosure** | Dev server binds beyond loopback. | Localhost default route. | Enforce loopback-only `Cedar` rule. |
| **Denial of Service** | Parallel `Vite` servers drain RAM. | Lease Broker limits. | Reap idle dev servers automatically. |
| **Elevation of Privilege** | Malicious story script runs locally. | Browser sandbox / worker. | Run `test-run` inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Orphan `Vite` port/RAM leak** | Medium | High | Port `6006` collision / RAM | Lease Broker check | Kill stale PID on worktree close. |
| **`Vite` crash drops `MCP`** | Low | High | Failed tool call mid-turn | HTTP error check | Restart dev server and re-index. |
| **Browser version mismatch** | Medium | Medium | `Vitest` browser test fails | Startup check | Pin `Playwright`/`Chromium` version. |
| **Non-web repo bloated** | Low | Low | Wasted disk/RAM | Repo opt-in gate | Enable only when `Storybook` exists. |
| **`npm` supply-chain defect** | High | Low | Compromised dev host | Lockfile audit + sandbox | Run isolated inside `srx-sandbox`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend design-system engineers, React/Web UI teams, and `a11y` QA owners who run Storybook component catalogs. |
| **Positioning & Messaging** | Stops coding agents from inventing duplicate UI components via `docs-list`, `docs-show`, `Vite` `stories-changed` selection, and `Vitest` `test-run` loops. |
| **Distribution & Acquisition Channels** | `@storybook/addon-mcp` (`v0.7.0`, `MIT`), `storybook dev` (`http://localhost:6006/mcp`), and consolidation from archived `storybookjs/mcp` (`272` stars) into `storybookjs/storybook`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source addon bundled inside Storybook's local `Vite` dev server with zero cloud SaaS tier. |
| **Sales Motion & Adoption Loop** | Zero-cost `npm` install inside Storybook repos connects `Claude Code`, `Cursor`, and `VS Code` over loopback `HTTP` `MCP`. |
| **Ecosystem, Partnerships & Moats** | Deep `Vite` module-graph awareness, built-in `Vitest` plus `a11y` assertions, and tight integration with Storybook's frontend ecosystem. |
| **Retention, Expansion & Risks** | Archived standalone repo (`2026-09-07`), transient RAM-only `Vite` graph drops on `npm` restarts, orphan port `6006` leaks, and web-only scope limit retention. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Attach `http://localhost:6006/mcp` as an optional loopback `Interop` exclusively inside `Storybook`-enabled web repositories (`FF-UI-003`, `ADR-0001`).
* **Zero-lock-in land-and-expand path:** Gate loopback calls via `AgentPolicyGate` and `Cedar` (`ADR-0004`, `ADR-0007`), and track dev-server PIDs inside Sharbh's Resource Lease Broker. Isolate `test-run` in `srx-sandbox` and merge `Vitest` plus `a11y` verdicts into `VerificationEnvelope` alongside `srx-index` (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Boundary messaging:** Keep `Node.js`, `Vite`, and `Chromium` out of `srxd` (`ADR-0006`, `ADR-0008`) so non-web workspaces pay zero RAM or startup cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` license and local-first `HTTP` `MCP` endpoint (`localhost:6006/mcp`) with `macOS`/`Linux` parity.
* Uses `Vite`'s real module graph to target impacted stories and run `Vitest` + `a11y` checks.
* Compact component manifests cut prompt token waste sharply.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects to `http://localhost:6006/mcp` strictly in `Storybook` repos, keeping `Node.js`, `Vite`, and browser binaries outside `srxd` (`ADR-0001`, `ADR-0006`, `FF-UI-003`).
* **Policy-scoped loopback calls:** Routes `MCP` traffic through `Cedar`, `AgentPolicyGate`, and the host egress proxy restricted to loopback (`ADR-0004`, `ADR-0007`).
* **Unified `VerificationEnvelope`:** Attaches story preview URLs and `Vitest`/`a11y` verdicts beside `cargo-nextest` with zero idle cost on non-web repos (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed `Node.js`, `Vite`, or headless `Chromium` inside Sharbh's core `MIT` binary.
* Never treat a transient dev-server graph as the repo's system of record.
* Never spawn unmanaged background dev servers outside the Resource Lease Broker.

---

## Primary Sources

* [storybookjs/mcp Repository (`MIT`)](https://github.com/storybookjs/mcp)
* [storybookjs/storybook Repository (`MIT`)](https://github.com/storybookjs/storybook)
* [Storybook MCP Addon Documentation](https://storybook.js.org/docs/ai/mcp/overview)

---

## Cross-References

* [Figma MCP Dossier](../figma-mcp/README.md)
* [Builder.io Dossier](../builder-io/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
