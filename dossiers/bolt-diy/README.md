# Bolt.diy

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [stackblitz-labs/bolt.diy](https://github.com/stackblitz-labs/bolt.diy)
* **Access & License:** **Mixed / Commercial Runtime Trap** — app repo **`MIT`** (`stackblitz-labs/bolt.diy`); core runtime `@webcontainer/api` **Proprietary** (free only for personal/PoC/OSS; commercial/production requires StackBlitz license agreement)
* **Language / Stack:** **TypeScript**, `Remix`, `Vite`, `Tailwind CSS`, `Nano Stores` + `Zustand`, **Vercel AI SDK** (`22+` providers), `CodeMirror`/`Monaco`, `@xterm/xterm`, **WebContainers** (`WASM`), optional `Electron`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Bolt.diy** (`stackblitz-labs/bolt.diy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stackblitz-labs/bolt.diy` | SPDX `MIT` | release `v1.0.3` | stars `20,221` | pushed `2026-12-04` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Bolt.diy (`stackblitz-labs/bolt.diy`, `v1.0.3`) is the open-source counterpart to commercial Bolt.new—running Node.js full-stack web apps directly inside browser tabs over StackBlitz **WebContainers (`WASM` + `SharedArrayBuffer`)**.

* **In-browser Node.js via WebContainers:** Boots a virtual filesystem, executes `npm` installs, runs dev servers, and renders live previews inside browser tabs with zero remote VM provisioning.
* **Multi-provider routing (`22+`):** Uses the **Vercel AI SDK** to swap per prompt across `Anthropic`, `OpenAI`, `Google Gemini`, `DeepSeek`, `Groq`, `Mistral`, `xAI`, `Ollama`, and `LM Studio`.
* **Agentic workspace control:** Grants the LLM tool access over virtual project files, package managers, `@xterm/xterm` terminal output, and live preview error logs.
* **Modern web frontend stack:** Combines `Remix`, `Vite`, `Tailwind CSS`, `Nano Stores`, `Zustand`, and `CodeMirror`/`Monaco` editors.
* **Built-in deployment & DB hooks:** Wires `Supabase` database integration, Git/GitHub sync, MCP connections, and one-click deploys to `Netlify`, `Vercel`, and `GitHub Pages`.
* **Optional Electron desktop wrapper:** Packages the Remix/WebContainer app for local desktop usage via Electron builds.
* **Docker self-hosting option:** Ships Docker configs for serving the browser IDE app locally or on internal hosts.
* **COOP/COEP browser requirements:** Relies on `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers to unlock `SharedArrayBuffer` for WebContainers.
* **Proprietary `@webcontainer/api` dependency:** Despite the `MIT` app repo badge, commercial or production distribution requires a separate StackBlitz proprietary agreement.
* **JS/TS web-app scope ceiling:** Limited strictly to WASM-compatible Node.js workloads rather than native compiled systems languages.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Self-host only | `pnpm` / Docker scripts start the Remix web app. |
| TUI | Not shipped | Browser/GUI focused. |
| Desktop GUI | Optional Electron | Optional Electron packaging wrapping the Remix web app. |
| IDE | Primary (browser) | Browser IDE built over `CodeMirror`/`Monaco` and `@xterm/xterm`. |
| Web | Primary | Full-stack browser AI IDE powered by `@webcontainer/api` (`WASM`). |
| Mobile | Not practical | Desktop browser required for `SharedArrayBuffer`/WebContainers ergonomics. |
| Tablet | Partial (browser) | Limited by browser memory and keyboard ergonomics. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Provider keys:** Reads `.env.local` keys for `22+` providers (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OLLAMA_API_BASE_URL`, `LMSTUDIO_API_BASE_URL`).
* **Browser security headers:** Requires `COOP` (`same-origin`) and `COEP` (`require-corp`) to enable `SharedArrayBuffer`.
* **Commercial license gate:** `@webcontainer/api` enforces proprietary StackBlitz terms outside personal/PoC/open-source contexts.

---

## Architecture

```mermaid
flowchart LR
    User["Developer Browser Tab (COOP / COEP)"] --> UI["Remix + Vite + CodeMirror + xterm.js"]
    UI --> SDK["Vercel AI SDK (22+ Providers / Ollama)"]
    UI --> WC["Proprietary @webcontainer/api (WASM Node.js)"]
    WC --> VFS["Virtual FS + npm + Live Preview"]
    UI --> Deploy["Supabase / GitHub / Netlify / Vercel"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v1.0.3` holds `20,221` GitHub stars with commits pushed `2026-12-04`.
* **Provider count:** Integrates `22+` LLM providers (cloud and local `Ollama`/`LM Studio`) via Vercel AI SDK.
* **Measured native parity:** Browser WASM sandbox cannot execute `rustc`, `Cargo`, Docker, or native Postgres (`0` native systems-toolchain support; desktop Electron idle-RSS `unmeasured` vs. `<50 MB` `srxd`).

---

## Architectural Trade-offs, Security & User Pain Points

* **Commercial `@webcontainer/api` license trap:** `MIT` badge on `stackblitz-labs/bolt.diy` hides proprietary commercial restrictions inside `@webcontainer/api`.
* **WASM-only execution ceiling:** Cannot run `rustc`, `Cargo`, `Docker`, `Postgres`, `Xcode`, `Metal`, or arbitrary native Linux/macOS binaries.
* **Browser memory & tab crashes:** Large `node_modules` installs inside `SharedArrayBuffer` heaps destabilize browser tabs rapidly.
* **Redundant web/Electron runtime:** `Remix`/`Vite`/`CodeMirror`/`@xterm/xterm`/Electron duplicates editor, terminal, and daemon planes unnecessarily.
* **Client-side API-key risk:** Misconfigured local/hosted deployments risk exposing BYO provider keys inside browser storage or unauthenticated endpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Zero-VM-provision live preview UX for JS/TS web apps paired with wide multi-provider BYOK routing (`22+` providers).

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes both `bolt.diy` and proprietary `@webcontainer/api` from its `MIT` workspace and installers.
* **Full native OS toolchains:** Executes `rustc`, Node.js, Python, Docker/OCI, and Postgres/Dolt inside real OS sandboxes (`Landlock`/`seccompiler`, `Firecracker`, `apple/containerization`).
* **Open preview + `60+` providers:** Connects live app previews via open MCP/Playwright/CDP while routing cloud and local models cleanly through `srx-llm`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hiding proprietary `@webcontainer/api` commercial clauses beneath an `MIT` app repository.
* Restricting developers to WASM-only browser sandboxes unable to compile native software.

---

## Primary Sources

* [stackblitz-labs/bolt.diy GitHub repository](https://github.com/stackblitz-labs/bolt.diy)
* [bolt.diy official documentation](https://stackblitz-labs.github.io/bolt.diy/)
* [StackBlitz WebContainers licensing overview](https://webcontainers.io)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
