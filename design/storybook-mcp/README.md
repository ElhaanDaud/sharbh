# Storybook @storybook/addon-mcp

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **MIT** (`@storybook/addon-mcp`, `@storybook/mcp`, `storybookjs/mcp`, `storybookjs/storybook`)
* **Language / Stack:** TypeScript/JavaScript inside Storybook's Vite-based dev server, exposing HTTP MCP at `http://localhost:6006/mcp` (path configurable)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Storybook `@storybook/addon-mcp`**

---

## Core Concepts & Technical Mechanisms

Storybook's official MCP addon turns a running local component workbench into a structured query and verification endpoint for frontend coding agents.

* **Component Manifests & Docs:** Exposes `docs-list` and `docs-show` tools returning structured component manifests, props, and documentation rather than forcing agents to scrape rendered DOM or source files.
* **Module-Graph-Aware Discovery:** Uses Vite's module graph to resolve impacted stories via `stories-find-by-component` and `stories-changed`, avoiding full-suite runs on small edits.
* **Live Preview URLs:** Returns direct story URLs via `stories-preview` for visual checks and human review.
* **Self-Verification Loops:** Exposes `test-run` to execute Vitest component checks and accessibility (a11y) assertions directly against affected stories.

---

## Architectural Trade-offs & Limitations

* **Node.js & Vite Runtime Requirement:** Depends on an active Node.js/Vite Storybook dev server running locally on port `6006`, which adds external runtime weight outside a pure-Rust ADE.
* **Web-Stack Scope:** Applies solely to web UI component stacks supported by Storybook.
* **Unverified Browser Binary Dependency:** Exact Playwright or headless Chromium binary requirements for browser-mode Vitest and visual checks were not independently confirmed in the December 2026 research record.
* **Dev-Server Lifecycle Coupling:** If the Storybook server crashes or restarts during dependency changes, MCP calls fail until the server finishes re-indexing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` license and local-first HTTP MCP endpoint (`localhost:6006/mcp`) working identically on macOS and Linux.
* Uses Vite's live module graph to map component edits to affected stories (`stories-changed`) and runs targeted Vitest + a11y checks (`test-run`) without brittle grep heuristics.
* Serves compact component manifests (`docs-show`) that lower prompt token usage compared to dumping entire frontend source trees.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects to `http://localhost:6006/mcp` over standard HTTP MCP when working in a Storybook-enabled frontend workspace — keeping Node.js, Vite, and browser test binaries strictly outside `ade-daemon`.
* **Policy-scoped verification calls:** Tool calls route behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy (restricting traffic to loopback unless explicitly configured otherwise).
* **Unified diff & `VerificationEnvelope` integration:** Story preview URLs and Vitest/a11y `test-run` pass/fail results attach directly to Sharbh's diff review and `VerificationEnvelope` alongside Rust `cargo-nextest` checks.
* **Zero idle cost for non-web repos:** Pure-Rust, backend, or embedded repositories pay zero memory, startup, or dependency penalty.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Node.js/Vite runtimes or managing heavy headless browser binaries inside Sharbh's core `MIT OR Apache-2.0` binary.
* Treating a dev server's in-memory module graph as the sole system of record when `ade-vcs` and `VerificationEnvelope` govern repository state.
* Allowing unmonitored agent calls to spawn arbitrary background dev servers without Resource Lease Broker supervision.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
