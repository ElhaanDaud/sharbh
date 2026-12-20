# Steel Browser

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** `https://github.com/steel-dev/steel-browser` (Docker image, TypeScript and Python SDKs)
* **Access & License:** **Apache-2.0** (self-hosted open-source server; optional commercial Steel Cloud exists separately)
* **Language / Stack:** **TypeScript / Node.js** API server, **Docker**, and headless **Chromium** over **CDP**
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `steel-dev/steel-browser` | SPDX `Apache-2.0` | release `v0.5.7-beta` | stars `8,128` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Docker service controlled through REST endpoints and SDKs. |
| **TUI** | None | No native terminal UI exists. |
| **Desktop GUI** | None | No native desktop app exists. |
| **IDE** | None | No editor or LSP client exists. |
| **Web** | Full | Exposes a live viewer UI at `/ui` to inspect active browser sessions. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Session-backed browsers:** `POST /v1/sessions` creates isolated Chromium instances with separate cookies, storage, cache, and viewports.
* **CDP WebSocket access:** Standard tools like Playwright and Puppeteer connect directly to `session.websocketUrl`.
* **Quick-action endpoints:** REST routes like `/v1/scrape`, `/v1/screenshot`, and `/v1/pdf` handle common tasks without boilerplate scripts.
* **Session file exchange:** Routes under `/v1/sessions/{id}/files` transfer uploads and downloads across the sandbox boundary.
* **Proxy and ad controls:** Session options configure outbound `proxyUrl`, custom user agents, and tracker block flags.
* **Live debug viewer:** Self-hosted servers expose `/ui` so developers observe active agent browser actions in real time.

---

## Architectural Trade-offs and Limitations

* **Heavy container footprint:** Each Chromium session inside Docker consumes high memory and CPU relative to native Rust processes.
* **Node.js and Chromium surface:** Operators maintain both a Node.js API server and frequent Chromium security updates.
* **Cloud divergence:** Commercial features like managed proxy pools and automated CAPTCHA solvers sit outside the open-source server.
* **No native Rust replacement goal:** Sharbh does not rebuild a full web browser engine from scratch.

---

## How Sharbh Surpasses or Uses This

### What Makes Steel Browser Effective Today

* Gives AI agents clean, session-isolated Chromium instances with standard `CDP` WebSocket endpoints.
* Includes a built-in `/ui` live viewer and REST routes for screenshots, PDFs, scrapes, and files.
* Releases the self-hosted server under permissive `Apache-2.0` terms.

### How Sharbh Uses It as Interop

* **Optional browser worker:** `srx-browser` connects to self-hosted Steel Browser sessions as an `Interop` target when agents need full Chromium automation.
* **Strict network policy:** `srx-policy` gates outbound URLs, file transfers, and session lifetimes through `Cedar` rules.
* **No CAPTCHA bypass:** Sharbh never invokes automated CAPTCHA solvers or anti-bot bypass features. Human users handle gated sites directly.
* **Embedded live view:** Sharbh renders session previews and approval prompts inside `srx-ui` across Desktop GUI, Web, and Tablet.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded Docker and Chromium RSS overhead inside the core `srxd` daemon.
* Mandatory dependence on commercial cloud proxies or anti-bot bypass APIs.
* Unscoped session file endpoints without `Cedar` path and size limits.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
