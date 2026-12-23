# screenshot-to-code

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [abi/screenshot-to-code](https://github.com/abi/screenshot-to-code) *(hosted app at `screenshottocode.com` operated independently by evolvAI LLC)*
* **Access & License:** Open-source, **MIT** *(hosted SaaS at screenshottocode.com operated separately by evolvAI LLC)*
* **Language / Stack:** **Python** FastAPI backend + **React / Vite** TypeScript frontend + **Playwright** Chromium preview (`backend/`, `frontend/`, `docker-compose.yml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **screenshot-to-code** (`abi/screenshot-to-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `abi/screenshot-to-code` | SPDX `MIT` | stars `81,880` | pushed `2026-11-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | No standalone terminal workflow; runs as FastAPI backend and Vite frontend. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | Browser-based local server or Docker Compose stack. |
| **IDE** | None | No native IDE plugin documented in the root README. |
| **Web** | Full | Ships a React/Vite web interface and hosted SaaS at `screenshottocode.com`. |
| **Mobile** | None | Generates Ionic plus Tailwind output, with no native mobile client. |
| **Tablet** | None | No dedicated tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Provider API keys in `.env`:** Reads `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, and `REPLICATE_API_KEY` from `backend/.env`.
* **Required multimedia key roles:** `GEMINI_API_KEY` powers real asset extraction and video-to-prototype mode; `REPLICATE_API_KEY` unlocks `edit_images` and `remove_backgrounds`.
* **Playwright Chromium preview:** Backend setup installs Chromium (`poetry run playwright install --with-deps chromium` on Linux) for screenshot preview verification.
* **Community Ollama workaround:** Root README points local-model users to an issue thread and notes lower output quality than frontier vision models.

---

## Core Concepts and Technical Mechanisms

* **Split web architecture:** Pairs a `Python` `FastAPI` server in `backend/` with a `TypeScript` `React` and `Vite` client in `frontend/`.
* **Visual-to-code synthesis:** Converts uploaded screenshots, UI mockups, `Figma` exports, and screen recordings into frontend layout code.
* **Six target output stacks:** Generates `HTML + Tailwind`, `HTML + CSS`, `React + Tailwind`, `Vue + Tailwind`, `Bootstrap`, and `Ionic + Tailwind`.
* **Multi-variant comparison:** Queries multiple vision LLMs in parallel when `backend/.env` holds keys for more than one provider.
* **Frontier model routing:** Supports `OpenAI` (`GPT-5.5`, `5.4 Mini`), `Anthropic` (`Claude Opus 4.6`, `4.8`), and `Gemini` (`Gemini 3 Flash`, `3.1 Pro Preview`).
* **Video-to-prototype pipeline:** Uses `GEMINI_API_KEY` to convert recorded website walkthroughs into interactive frontend prototypes.
* **Asset extraction and editing:** Pairs `Gemini` logo extraction with `Replicate` (`z-image-turbo`) handlers for `edit_images` and `remove_backgrounds`.
* **Browser preview verification:** Installs headless `Chromium` via `Playwright` (`poetry run playwright install --with-deps chromium`) to verify rendered screenshots.
* **Plaintext environment secrets:** Loads `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, and `REPLICATE_API_KEY` directly from `backend/.env`.
* **Containerized local deployment:** Bundles backend and frontend services in `docker-compose.yml` alongside root `package.json` and `Poetry` manifests.
* **Repository quality harness:** Tracks regression suites and design notes across `Evaluation.md`, `TESTING.md`, `QA.md`, `Troubleshooting.md`, and `design-docs/`.
* **Local model fallback:** Documents community `Ollama` routing in repository issues, though output trails frontier cloud vision models.

```mermaid
flowchart LR
    In["Screenshot / Figma / Recording"] --> Api["FastAPI Backend (Python)"]
    Api --> Llms["OpenAI / Anthropic / Gemini / Replicate"]
    Llms --> Out["HTML / React / Vue / Bootstrap / Ionic"]
    Out --> Prev["React Vite UI + Playwright Preview"]
```

---

## Release Notes and Feature Evolution

* **Continuous main branch (`pushed 2026-11-15`, `81,880` stars, `10,010` forks, `MIT`, no tagged GitHub releases):** Evolved from screenshot-to-HTML conversion into multi-provider comparison across Gemini 3 Flash/3.1 Pro Preview, GPT-5.5/5.4 Mini, Claude Opus 4.6/4.8, Replicate `z-image-turbo`, and screen-recording prototyping.

---

## Application Settings, Keybindings, and Configuration Schema

* **Backend environment:** Stores provider credentials inside `backend/.env` and runs via Poetry.
* **Frontend runtime:** Ships a root `package.json` plus React/Vite web app inside `frontend/`.
* **Container setup:** Includes `docker-compose.yml` for reproducible local backend and frontend startup.
* **Repo workflow docs:** Maintains `Evaluation.md`, `TESTING.md`, `QA.md`, `Troubleshooting.md`, and `design-docs/`.

---

## Developer Workflow Analysis

1. **Configure keys:** Engineer adds at least one of `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, or `GEMINI_API_KEY` (plus `REPLICATE_API_KEY` for image edits) in `backend/.env`.
2. **Install runtime dependencies:** Operator installs Python backend packages via Poetry, installs Playwright Chromium, and starts the Vite frontend.
3. **Upload design input:** Developer drops a screenshot, Figma export, mockup, or website screen recording into the web app.
4. **Compare and export variants:** User compares generated variants across models and copies target stack code (`HTML`, `React`, `Vue`, `Bootstrap`, or `Ionic`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python FastAPI plus React/Vite plus headless Chromium incur substantial baseline RAM).
* **GitHub traction:** `81,880` stars, `10,010` forks, and `153` open issues on `abi/screenshot-to-code` (`MIT`).

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext `.env` secret handling:** Requires up to four high-privilege API keys inside `backend/.env` with no OS-keyring proxy layer.
* **Hosted SaaS separation:** The hosted service at `screenshottocode.com` runs separately under evolvAI LLC, outside the open-source MIT repository.
* **Un-sandboxed preview browser:** Playwright Chromium renders LLM-generated HTML/JS locally; untrusted model output requires strict process isolation.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Heavy multi-runtime local setup (Poetry, Node, Chromium), no tagged releases for reproducible upgrades, and weak local-model support via Ollama.

---

## Architectural Trade-offs and Limitations

* **One-shot UI generation vs repo-aware ADE:** Produces standalone UI snippets instead of editing design-system tokens, `DESIGN.md` rules, and multi-file component graphs.
* **Multi-runtime footprint:** Combines Python FastAPI, Node/Vite, and Chromium for a single-purpose web utility.
* **No native Rust/GPU canvas:** Depends on browser DOM preview rather than Sharbh's native `Taffy` layout and GPU preview pipeline.

---

## SWOT Analysis

* **Strengths:** Massive open-source adoption (`81,880` stars, `MIT`), multi-model variant comparison, asset extraction, screen-recording mode, and six popular frontend targets.
* **Weaknesses:** No tagged GitHub releases, plaintext `.env` API keys, heavy Python/Node/Playwright setup, and limited repo-context awareness.
* **Opportunities:** Validates integrating visual-to-code capture, multi-variant comparison, and asset extraction directly inside Sharbh's Domain C workspace.
* **Threats:** Repo-aware design-to-code tools (`OpenDesign`, `DESIGN.md`, `Onlook`) produce cleaner token-aligned edits than isolated screenshot generators.

---

## Competitive Positioning and TCO

| Dimension | screenshot-to-code (`MIT`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` (separate SaaS by evolvAI LLC) | Clean-room `MIT` core |
| Runtime stack | Python FastAPI + Vite + Playwright | Native Rust `srx` / `srxd` |
| Design context | Single screenshot or video | Repo tokens, `DESIGN.md`, AST, CoW worktrees |
| Secret storage | Plaintext `backend/.env` | OS keyring + `ByoProxyInjected` |
| Preview isolation | Local Playwright Chromium | Sandboxed preview worker (`ADR-0007`) |
| Release stability | Rolling `main` (no tags) | Signed SemVer releases |

* **Operational TCO:** Embedding design-to-code inside `srx` removes Poetry, Vite, Playwright setup overhead and stops copy-paste drift from repository design tokens.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend engineer:** Wants fast visual-to-code drafts from mockups or screen recordings in React, Vue, or Tailwind.
* **Product operator:** Wants side-by-side model variants to pick accurate layouts without manual HTML scaffolding.
* **Design-system team:** Needs generated UI code aligned with repository tokens, component libraries, and `DESIGN.md` constraints.
* **Switching costs:** Low; generated HTML/React/Vue snippets export cleanly into standard repositories managed by `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in screenshot-to-code | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Uploaded asset URLs or third-party hosted redirects mislead users | Local-first capture with explicit provenance tags |
| **Tampering** | Generated JS executes unsafe DOM operations in preview | Default-deny preview sandbox and CSP rules |
| **Repudiation** | Rolling `main` and unlogged variant edits hide source model | Signed SemVer builds and `srx-audit.db` receipts |
| **Information Disclosure** | Four API keys reside in plaintext `backend/.env` | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Parallel multi-model video/image calls spike API cost | Per-session token and cost circuit breakers in `srxd` |
| **Elevation of Privilege** | Compromised Playwright dependency runs with host user rights | `Landlock`/`Seatbelt` isolation around preview workers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Missing `GEMINI_API_KEY` or `REPLICATE_API_KEY` | Video mode and image editing fail | Medium | Startup capability probe | Clear per-feature provider readiness check |
| Plaintext `.env` committed to Git | Multi-provider API key leak | High | Pre-commit secret scanner | Reject plaintext secrets; use OS keyring |
| Generated UI ignores repo design tokens | Heavy manual rewrite after export | Medium | Token-lint check (`DESIGN.md`) | Inject repo CSS/token index during synthesis |
| No release tags on upstream `main` | Unpredictable breaking upgrades | Low | Version pin check | Ship signed SemVer releases in Sharbh |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend developers, solo builders, and product operators drafting React, Vue, Tailwind, Bootstrap, or Ionic screens from mockups (`81,880` stars). |
| **Positioning & Messaging** | Instant visual-to-code conversion turning screenshots, Figma exports, and screen recordings into multi-model UI variants with image asset extraction. |
| **Distribution & Acquisition Channels** | Viral `MIT` GitHub repository (`abi/screenshot-to-code`, `10,010` forks), Docker Compose local stack, and independent hosted SaaS at `screenshottocode.com`. |
| **Pricing, Packaging & Monetization** | Self-hosted code stays `MIT` (`$0` plus BYOK OpenAI, Anthropic, Gemini, and Replicate keys); evolvAI LLC operates `screenshottocode.com` with `Undisclosed` SaaS pricing. |
| **Sales Motion & Adoption Loop** | Product-led GitHub clone or `screenshottocode.com` trial draws developers via side-by-side LLM output comparison across six frontend frameworks. |
| **Ecosystem, Partnerships & Moats** | Multi-provider LLM routing (`Gemini`, `GPT`, `Claude`, Replicate `z-image-turbo`) plus Playwright Chromium preview builds broad visual prototyping reach. |
| **Retention, Expansion & Risks** | Heavy Poetry, Vite, and Chromium setup, plaintext `backend/.env` keys, no tagged GitHub releases, and weak repo-token awareness drive post-draft churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win frontend teams frustrated by Poetry, Node, and Playwright installs, plaintext `backend/.env` keys, and isolated HTML snippets disconnected from `DESIGN.md`.
* **Migration and proof-of-value motion:** Run visual capture inside `srx` and `srxd`, protect provider keys via `ByoProxyInjected`, isolate previews under `ADR-0007`, and log variant receipts in `srx-audit.db`.
* **Counter-messaging:** Single-binary `MIT` synthesis wired to repo ASTs, `DESIGN.md` tokens, and native `Taffy` previews delivers production diffs instead of un-versioned prototype snippets.

---

## How Sharbh Surpasses or Uses This

### What Makes screenshot-to-code Effective Today

* Proves massive developer demand (`81,880` stars) for visual-to-code workflows combining screenshots, video walkthroughs, asset extraction, and side-by-side LLM variant comparison.

### How Sharbh Outperforms or Uses It

* **Repo-aware synthesis:** Connects visual capture directly to repository ASTs, component libraries, and `DESIGN.md` tokens inside native Rust panes.
* **Single-binary ergonomics:** Eliminates Poetry, Vite, and manual Playwright setup by running design-to-code tasks inside `srx` and `srxd`.
* **Hardened credentials and previews:** Replaces plaintext `.env` keys with `ByoProxyInjected` keyring auth and sandboxes generated previews (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Isolated snippet generation disconnected from repository design systems.
* Heavy Python plus Node plus Playwright multi-runtime local install.
* Plaintext multi-provider `.env` credential files and rolling untagged releases.

---

## Primary Sources

* [abi/screenshot-to-code Repository (MIT)](https://github.com/abi/screenshot-to-code)
* [abi/screenshot-to-code README (MIT)](https://github.com/abi/screenshot-to-code/blob/main/README.md)
* [abi/screenshot-to-code Issues](https://github.com/abi/screenshot-to-code/issues)
* [screenshot-to-code Hosted App (screenshottocode.com)](https://screenshottocode.com)

---

## Cross-References

* [OpenDesign Dossier](../opendesign/README.md)
* [DESIGN.md Dossier](../design-md/README.md)
* [Onlook Dossier](../onlook/README.md)
* [Impeccable Dossier](../impeccable/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
