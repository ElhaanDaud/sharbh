# Storybook `@storybook/addon-mcp`

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [storybookjs/mcp](https://github.com/storybookjs/mcp) | [storybookjs/storybook](https://github.com/storybookjs/storybook) | [Storybook MCP Docs](https://storybook.js.org/docs/ai/mcp/overview)
* **Access & License:** Open-source, **MIT** (`@storybook/addon-mcp`, `@storybook/mcp`, `storybookjs/mcp`, `storybookjs/storybook`)
* **Language / Stack:** TypeScript / JavaScript running inside Storybook's Vite dev server, exposing HTTP MCP at `http://localhost:6006/mcp` (configurable path)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Storybook `@storybook/addon-mcp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repos `storybookjs/mcp` + `storybookjs/storybook` (`@storybook/addon-mcp`) | SPDX `MIT` | endpoint `localhost:6006/mcp` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Started as part of the Storybook Node.js/Vite dev-server CLI (`storybook dev`). |
| **TUI** | None | No terminal workbench UI ships. |
| **Desktop GUI** | None | Browser-based component workbench only. |
| **IDE** | Indirect | Coding agents (Claude Code, Cursor, VS Code) consume `http://localhost:6006/mcp`. |
| **Web** | Full | Primary Storybook UI plus live HTTP MCP endpoint served from the same dev server. |
| **Mobile** | None | Views rendered mobile viewports inside browsers only. |
| **Tablet** | None | Same responsive browser preview only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Compact manifest tools (`docs-list`, `docs-show`):** Returns structured component manifests, props, and usage docs instead of raw source dumps or scraped DOM trees.
* **Module-graph discovery (`stories-find-by-component`, `stories-changed`):** Queries Vite's live dependency graph to select only stories impacted by recent component edits.
* **Preview and verification tools (`stories-preview`, `test-run`):** Returns direct story URLs and executes targeted Vitest component checks plus accessibility (`a11y`) assertions.
* **Configurable HTTP mount:** Serves MCP at `http://localhost:6006/mcp` by default with customizable route paths.

---

## Core Concepts and Technical Mechanisms

* **Component catalog grounding:** Prevents coding agents from hallucinating duplicate UI primitives by querying real documented team components via `docs-list` and `docs-show`.
* **Incremental Vite graph targeting:** Avoids slow full-suite visual or test runs by mapping changed files directly to affected stories through Vite's module graph.
* **Self-verification feedback loop:** Combines `stories-preview` links with automated `test-run` Vitest and `a11y` results inside the agent's edit loop.
* **Permissive local-first standard:** Ships under `MIT` with zero mandatory cloud service, working identically on macOS and Linux.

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

## Empirical Metrics and Benchmarks

* **Prompt token reduction:** Structured manifests (`docs-show`) cut prompt size relative to dumping full frontend component trees (`Unmeasured` exact ratio inside Sharbh CI).
* **Targeted test speedup:** Incremental `stories-changed` + `test-run` runs faster than full Storybook suites on small diffs (`Unmeasured`).
* **Dev-server memory footprint:** Node.js/Vite plus optional Playwright/Chromium browser binaries consume significant RAM outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified in `@storybook/addon-mcp`:** Standard Node.js/npm supply-chain risks apply to project dependency trees.
* **Loopback dev-server lifecycle fragility:** If Vite crashes or restarts during package installs, MCP requests fail until re-indexing finishes.
* **Unverified headless browser dependencies:** Exact Playwright or Chromium binary versions required for browser-mode Vitest checks vary by project setup.
* **External process supervision:** Unmanaged background dev servers can leak ports and RAM across parallel worktrees without lease management.

---

## Architectural Trade-offs and Limitations

* **Node.js and Vite requirement:** Adds external runtime dependencies unsuitable for embedding inside Sharbh's pure-Rust binary.
* **Web UI scope only:** Applies exclusively to Storybook-enabled frontend repositories.
* **In-memory graph volatility:** Vite's live module graph stays transient rather than persisting as an immutable repository index (`srx-index`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` license and local-first HTTP MCP endpoint (`localhost:6006/mcp`) with full macOS and Linux parity.
* Uses Vite's real module graph to target impacted stories and run Vitest + `a11y` checks without brittle regex heuristics.
* Compact component manifests cut prompt token waste dramatically.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects to `http://localhost:6006/mcp` strictly in Storybook-enabled frontend repos, keeping Node.js, Vite, and browser test binaries outside `srxd` (`ADR-0001`, `ADR-0006`, `FF-UI-003`).
* **Policy-scoped loopback calls:** Routes MCP tool traffic through `Cedar`, `AgentPolicyGate`, and the host egress proxy restricted to loopback by default (`ADR-0004`, `ADR-0007`).
* **Unified `VerificationEnvelope`:** Attaches story preview URLs and `test-run` Vitest/`a11y` pass/fail records alongside Rust `cargo-nextest` results, with zero idle cost on non-web repos (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed Node.js, Vite, or headless Chromium runtimes inside Sharbh's core `MIT` binary.
* Never treat a transient dev-server module graph as the repository's system of record.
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
