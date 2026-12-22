# Bolt.diy

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [stackblitz-labs/bolt.diy](https://github.com/stackblitz-labs/bolt.diy)
* **Access & License:** **Mixed / Commercial Runtime Trap** — app repo **`MIT`** (`stackblitz-labs/bolt.diy`); core runtime `@webcontainer/api` **Proprietary** (free only for personal/PoC/OSS; commercial/production requires StackBlitz license agreement)
* **Language / Stack:** **TypeScript**, `Remix`, `Vite`, `Tailwind CSS`, `Nano Stores` + `Zustand`, **Vercel AI SDK** (`22+` providers), `CodeMirror`/`Monaco`, `@xterm/xterm`, **WebContainers** (`WASM`), optional `Electron`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Bolt.diy** (`stackblitz-labs/bolt.diy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stackblitz-labs/bolt.diy` | SPDX `MIT` | release `v1.0.3` | stars `20,230` | pushed `2026-12-04` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Self-host only | `pnpm` / Docker scripts start the `Remix` web app. |
| **TUI** | Not shipped | Browser/GUI focused. |
| **Desktop GUI** | Optional Electron | Optional Electron packaging wrapping the `Remix` web app. |
| **IDE** | Primary (browser) | Browser IDE built over `CodeMirror`/`Monaco` and `@xterm/xterm`. |
| **Web** | Primary | Full-stack browser AI IDE powered by `@webcontainer/api` (`WASM`). |
| **Mobile** | Not practical | Desktop browser required for `SharedArrayBuffer`/WebContainers ergonomics. |
| **Tablet** | Partial (browser) | Limited by browser memory and keyboard ergonomics. |
| **TV** | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Provider keys:** Reads `.env.local` keys for `22+` providers (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OLLAMA_API_BASE_URL`, `LMSTUDIO_API_BASE_URL`).
* **Browser security headers:** Requires `COOP` (`same-origin`) and `COEP` (`require-corp`) to enable `SharedArrayBuffer`.
* **Commercial license gate:** `@webcontainer/api` enforces proprietary StackBlitz terms outside personal/PoC/open-source contexts.

---

## Core Concepts & Technical Mechanisms

Bolt.diy (`stackblitz-labs/bolt.diy`, `v1.0.3`, `20,221` stars) runs Node.js web apps directly in browser tabs via StackBlitz WebContainers (`WASM` + `SharedArrayBuffer`). Despite an `MIT` app repo, its core `@webcontainer/api` runtime carries proprietary commercial licensing terms.

* **In-browser Node.js via WebContainers:** Boots a virtual FS, `npm` installs, dev servers, and live previews inside tabs with zero VM provisioning.
* **Multi-provider routing (`22+`):** Uses Vercel AI SDK across `Anthropic`, `OpenAI`, `Google Gemini`, `DeepSeek`, `Groq`, `Mistral`, `xAI`, `Ollama`, and `LM Studio`.
* **Agentic workspace control:** Grants the LLM tool access to virtual files, package managers, `@xterm/xterm` output, and live preview errors.
* **Web frontend stack:** Combines `Remix`, `Vite`, `Tailwind CSS`, `Nano Stores`, `Zustand`, and `CodeMirror`/`Monaco`.
* **Built-in deploy & DB hooks:** Wires `Supabase`, Git/GitHub sync, `MCP`, and one-click deploys to `Netlify`, `Vercel`, and `GitHub Pages`.
* **Optional Electron wrapper:** Packages the `Remix`/WebContainer app as a local desktop binary via Electron.
* **Docker self-hosting:** Provides Docker configs for running the web app locally or internally.
* **`COOP`/`COEP` header requirement:** Demands strict `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers for `SharedArrayBuffer`.
* **Proprietary `@webcontainer/api` trap:** Commercial or production use requires a separate StackBlitz license agreement beneath the `MIT` badge.
* **WASM-only toolchain ceiling:** Cannot execute `rustc`, `Cargo`, `Docker`, `Postgres`, `Xcode`, or native Linux/macOS binaries.

```mermaid
flowchart LR
    User["Developer Browser Tab (COOP / COEP)"] --> UI["Remix + Vite + CodeMirror + xterm.js"]
    UI --> SDK["Vercel AI SDK (22+ Providers / Ollama)"]
    UI --> WC["Proprietary @webcontainer/api (WASM Node.js)"]
    WC --> VFS["Virtual FS + npm + Live Preview"]
    UI --> Deploy["Supabase / GitHub / Netlify / Vercel"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.3` (verified `2026-12-20`, `20,221` stars):** Popular `MIT`-badged community release pushed `2026-12-04` supporting `22+` LLM providers.
* **Commercial dependency persistence:** Core execution continues to depend on proprietary `@webcontainer/api` binaries.
* **Integration growth:** Expanded local model support (`Ollama`, `LM Studio`), `MCP`, `Supabase`, and deploy adapters.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env Var | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ANTHROPIC_API_KEY` / `OPENAI_API_KEY` | `.env.local` | Provider credentials | `srx-proxy --broker` + OS keyring |
| `OLLAMA_API_BASE_URL` / `LMSTUDIO_API_BASE_URL` | `.env.local` | Local model endpoints | Native `srx-llm` + `mistral.rs` |
| `COOP` / `COEP` | HTTP headers | Enables `SharedArrayBuffer` | Native OS sandbox (no browser hack) |
| `@webcontainer/api` | Runtime | Proprietary `WASM` Node.js | Excluded; native `Landlock`/`Firecracker` |
| `CodeMirror`/`Monaco` + `@xterm/xterm` | UI | Browser IDE + terminal | Pure-Rust `srx-editor` + `srx-pty` |
| Deploy hooks | Integrations | `Supabase`/`Netlify`/`Vercel` | Optional `MCP` / CLI `Interop` |

---

## Developer Workflow Analysis

1. **Boot browser IDE:** Developer launches the `Remix` app locally (`pnpm`/Docker) or Electron wrapper with `COOP`/`COEP` headers enabled.
2. **Select model & prompt:** Developer supplies `.env.local` keys across `22+` providers (or `Ollama`) and prompts the LLM to scaffold a JS/TS web app.
3. **Preview & deploy:** WebContainers run `npm` and live previews inside the browser tab before deploying to `Netlify`, `Vercel`, or `GitHub Pages`.
4. **Sharbh approach:** Executes real native toolchains (`rustc`, Node.js, Python, Docker/OCI, Postgres/Dolt) inside OS sandboxes (`Landlock`/`seccompiler`, `Firecracker`, `apple/containerization`), connects live previews via open `MCP`/Playwright/CDP, and routes `60+` providers through `srx-llm`.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v1.0.3` holds `20,221` GitHub stars with commits pushed `2026-12-04`.
* **Provider count:** Integrates `22+` LLM providers (cloud and local `Ollama`/`LM Studio`) via Vercel AI SDK.
* **Measured native parity:** Browser `WASM` sandbox cannot execute `rustc`, `Cargo`, Docker, or native Postgres (`0` native systems-toolchain support; desktop Electron idle-RSS `Unmeasured` vs. `<50 MB` `srxd`).

---

## Security Posture, CVEs, and User Pain Points

* **Commercial license trap (pain point):** `MIT` badge on `stackblitz-labs/bolt.diy` masks proprietary `@webcontainer/api` commercial terms.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `stackblitz-labs/bolt.diy` `v1.0.3` as of `2026-12-20`.
* **Client-side API-key risk (pain point):** Misconfigured deployments risk exposing BYO provider keys in browser storage or unauthenticated routes.
* **Browser heap crashes (pain point):** Large `node_modules` installs inside `SharedArrayBuffer` heaps destabilize tabs quickly.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-VM-provision live preview UX for JS/TS web apps (`20,221` stars, `v1.0.3`); wide `22+` BYOK provider routing incl. `Ollama`/`LM Studio`. |
| **Weaknesses** | Proprietary `@webcontainer/api` commercial license trap; cannot run `rustc`/`Cargo`/Docker/Postgres; heavy `Remix`/Electron/`CodeMirror` bloat; tab RAM crashes. |
| **Opportunities** | Pairing fast live-preview UX (via open `MCP`/CDP) and `60+` provider routing (`srx-llm`) with real native OS sandboxes (`Landlock`, `Firecracker`). |
| **Threats** | Legal exposure if teams mistake the `MIT` repo badge for full commercial freedom; browser security shifts tightening `SharedArrayBuffer`. |

### Strategic Takeaways

* **SO:** Run real native toolchains (`rustc`, Node.js, Python, Docker, Postgres) inside `srx-sandbox` instead of `WASM`-only browser shims.
* **WO:** Keep `60+` provider routing inside pure-Rust `srx-llm` with OS-keyring brokered keys (`srx-proxy --broker`).
* **ST:** Audit transitive commercial runtime licenses explicitly—never trust top-level GitHub `MIT` badges blindly.
* **WT:** Never bundle `@webcontainer/api` or `Remix`/Electron clones into Sharbh installers.

---

## Competitive Positioning and TCO

| Dimension | `Bolt.diy` (`v1.0.3`) | `Firebase Studio` (EOL) | `Sharbh` (`srxd` + `srx-sandbox`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` app + **Prop. runtime** | `Proprietary` (EOL) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Browser `WASM` / Electron | Cloud Linux VM | `<15 MB` `srxd` + native UI | Low native RSS |
| **Offline / Air-Gap** | Needs `npm` + `Ollama` | `0%` offline | Full `AirgapLocal` default | Native toolchains |
| **Systems Toolchains** | `0` (`rustc`/Docker blocked) | Cloud Linux VM | Full native OS + microVM | Polyglot parity |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Full-Stack Web Dev** | Prototype web apps with fast live preview. | Tab crashes & `COOP`/`COEP` setup. | Low; standard JS/TS repos. | Native runtime + `MCP`/CDP preview. |
| **Commercial Legal Lead** | Verify true commercial freedom on OSS picks. | Hidden StackBlitz `@webcontainer/api` terms. | Zero; zero code reused. | Audited `MIT` + `cargo-deny`. |
| **Systems / Rust Dev** | Edit, compile, and test native binaries. | `WASM` cannot run `rustc`/`Cargo`/Postgres. | Zero; native OS sandboxes. | Full `srx-sandbox` toolchains. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious app page steals `SharedArrayBuffer` data. | `COOP`/`COEP` isolation headers. | Native OS sandbox removes browser-tab risk. |
| **Tampering** | Compromised `npm` script alters virtual FS. | Browser tab sandbox. | `Cedar` + CoW worktree isolation. |
| **Repudiation** | Disputed commercial deployment violating API terms. | License docs only. | Exclude proprietary runtimes completely. |
| **Information Disclosure** | BYO API keys leak via browser storage / unauth route. | `.env.local` server config. | Hold all keys inside `srx-proxy --broker`. |
| **Denial of Service** | Giant `node_modules` crashes browser tab heap. | Browser tab limits. | Native FS + `srxd` Broker RAM caps. |
| **Elevation of Privilege** | Electron wrapper IPC exposes host filesystem. | Optional desktop packaging. | Zero Electron; hardened native `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Commercial use breaches `@webcontainer/api`** | Critical | Medium | Legal liability despite `MIT` badge | License audit | Exclude proprietary runtime entirely. |
| **Browser tab OOM during `npm install`** | Medium | High | Lost preview session | Tab crash | Native OS toolchains + CoW caches. |
| **Missing `COOP`/`COEP` breaks runtime** | Low | High | App fails to boot | Console error | Native runtime needs no browser headers. |
| **API key leaked inside browser bundle** | Critical | Low | Account quota theft | Secret scan | Keep keys strictly in `srx-proxy --broker`. |
| **Project needs `rustc` or Postgres** | High | High | Hard `WASM` dead-end | Tool missing | Native `Landlock`/`Firecracker` backends. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | JavaScript and TypeScript web developers, indie prototypers, and AI app tinkerers seeking self-hosted browser AI coding across `22+` BYOK LLM providers. |
| **Positioning & Messaging** | Open-source (`MIT`-badged app repo) community alternative to hosted AI app builders offering zero-VM browser previews (`@webcontainer/api`) and `Ollama`/`LM Studio` local models. |
| **Distribution & Acquisition Channels** | Viral GitHub repository (`stackblitz-labs/bolt.diy`, `20,230` stars, `v1.0.3`), `pnpm`/Docker self-hosting scripts, optional `Electron` packages, and `Vercel`/`Netlify`/`Supabase` community tutorials. |
| **Pricing, Packaging & Monetization** | App code is `MIT` (`$0`), yet `@webcontainer/api` is **Proprietary** StackBlitz software. Commercial or production use requires a paid StackBlitz license agreement. |
| **Sales Motion & Adoption Loop** | Developers clone `bolt.diy`, supply `.env.local` keys across `22+` providers, boot `Remix` previews, and hit StackBlitz commercial walls on production rollout. |
| **Ecosystem, Partnerships & Moats** | Tight StackBlitz `WebContainers` (`COOP`/`COEP`) integration, `Vercel AI SDK` multi-provider adapters, and one-click `Supabase`, `Netlify`, `Vercel`, and `GitHub Pages` deploy hooks. |
| **Retention, Expansion & Risks** | Proprietary `@webcontainer/api` terms surprise teams trusting the `MIT` badge. `WASM` blocks `rustc`/`Cargo`/`Docker`/`Postgres`, and `node_modules` installs crash browser tab heaps. |

### Sharbh Counter-GTM Playbook

* Disqualify `bolt.diy` and `@webcontainer/api` immediately. Eliminate StackBlitz commercial license traps hidden beneath top-level `MIT` repository badges (`cargo-deny` verified).
* Migrate JS/TS web prototypers onto pure-Rust `srxd` (`<50 MB`), `srx-editor`, `srx-pty`, and `srx-llm` (`60+` providers). Trade `WASM` ceilings for `Landlock`/`seccompiler`, `Firecracker`, and `apple/containerization` OS sandboxes plus open `MCP`/Playwright/CDP previews.
* Lead governance pitches with zero proprietary runtime gates. Keep keys in `srx-proxy --broker` instead of browser `.env.local` storage under `AirgapLocal` native polyglot builds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Zero-VM-provision live preview UX for JS/TS web apps paired with wide multi-provider BYOK routing (`22+` providers).

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes both `bolt.diy` and proprietary `@webcontainer/api` from its `MIT` workspace and installers.
* **Full native OS toolchains:** Executes `rustc`, Node.js, Python, Docker/OCI, and Postgres/Dolt inside real OS sandboxes (`Landlock`/`seccompiler`, `Firecracker`, `apple/containerization`).
* **Open preview + `60+` providers:** Connects live app previews via open `MCP`/Playwright/CDP while routing cloud and local models cleanly through `srx-llm`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hiding proprietary `@webcontainer/api` commercial clauses beneath an `MIT` app repository.
* Restricting developers to `WASM`-only browser sandboxes unable to compile native software.

---

## Primary Sources

* [stackblitz-labs/bolt.diy GitHub repository](https://github.com/stackblitz-labs/bolt.diy)
* [bolt.diy official documentation](https://stackblitz-labs.github.io/bolt.diy/)
* [StackBlitz WebContainers licensing overview](https://webcontainers.io)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
