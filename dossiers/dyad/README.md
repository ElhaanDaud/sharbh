# Dyad

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [dyad-sh/dyad](https://github.com/dyad-sh/dyad) (`dyad.sh`)
* **Access & License:** Split: **Apache-2.0** outside `src/pro/`; **FSL-1.1-Apache-2.0** inside `src/pro/` *(GitHub API returns `NOASSERTION`; `CLA.md` required)*
* **Language / Stack:** **TypeScript** local desktop AI app builder (`src/pro/`, `benchmarks/`, `.storybook/`, `biome.json`, `components.json`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Dyad** (`dyad-sh/dyad`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dyad-sh/dyad` | SPDX `NOASSERTION` | release `v1.26.0` | stars `22,650` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop app-builder focus; no standalone CLI workbench documented in the root README. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full | Ships downloadable local desktop installers for macOS and Windows (`dyad.sh/#download`). |
| **IDE** | Partial | Local app-builder workspace with file editing and previews; not a general systems IDE. |
| **Web** | None | Positioned as a local alternative to hosted web builders (`v0`, `Lovable`, `Bolt`, `Replit`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Split licensing boundary:** Root `LICENSE` declares `Apache-2.0` outside `src/pro/`, while `src/pro/LICENSE` places Pro modules under `FSL-1.1-Apache-2.0`.
* **Contributor Agreement:** Ships a root `CLA.md` alongside `CONTRIBUTING.md`, `PRODUCT.md`, and `SECURITY.md`.
* **Multi-agent repo hints:** Contains `.agents/`, `.claude/`, `.cursor/`, `.cursorignore`, `AGENTS.md`, and `CLAUDE.md`.
* **Tooling config:** Uses `biome.json`, `.oxlintrc.json`, `.oxfmtrc.json`, `.storybook/`, and `benchmarks/`.

---

## Core Concepts and Technical Mechanisms

* **Local-first desktop runtime:** Runs `TypeScript` desktop installers on `macOS` and `Windows` (`dyad.sh/#download`) as an offline alternative to `v0`, `Lovable`, `Replit`, and `Bolt`.
* **React and Next.js generation:** Scaffolds local `React` and `Next.js` web applications with a local file editor and live preview panel.
* **Zero-signup BYO-key routing:** Connects directly to `OpenAI`, `Anthropic`, `Gemini`, `DeepSeek`, `Qwen`, and local `Ollama` without mandatory cloud account lock-in.
* **UI component registry:** Organizes reusable interface primitives and design previews through `components.json` and `.storybook/` workspace configurations.
* **Open-core monorepo split:** Places core application code under root `LICENSE` (`Apache-2.0`) and isolates Pro modules inside `src/pro/` under `src/pro/LICENSE` (`FSL-1.1-Apache-2.0`).
* **License metadata ambiguity:** Triggers GitHub API `NOASSERTION` status because `FSL-1.1-Apache-2.0` inside `src/pro/` overrides the permissive root license expectation.
* **Contributor governance files:** Requires external contributors to sign `CLA.md` alongside policies in `CONTRIBUTING.md`, `PRODUCT.md`, `SECURITY.md`, and `NOTICE`.
* **Lint and format pipeline:** Standardizes code quality checks across the workspace with `biome.json`, `.eslintrc.json`, `.oxlintrc.json`, and `.oxfmtrc.json`.
* **Local env and benchmark harness:** Configures local runtime variables in `.env.example` and tracks generation evaluations inside the `benchmarks/` directory.
* **Multi-agent repo hints:** Ships assistant instructions across `.agents/`, `.claude/`, `.cursor/`, `.cursorignore`, `AGENTS.md`, and `CLAUDE.md`.
* **Disqualification boundary:** Excludes `dyad-sh/dyad` (`v1.26.0`) from Sharbh code, prompt, template, and schema reuse due to `FSL-1.1-Apache-2.0`.

```mermaid
flowchart LR
    User["macOS / Windows Developer"] --> App["Dyad Local App Builder (TypeScript)"]
    App --> Keys["BYO Keys: OpenAI / Anthropic / Gemini / Ollama"]
    App --> Core["Core App Code (Apache-2.0)"]
    App --> Pro["src/pro/ Modules (FSL-1.1-Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v1.26.0` (`2026-12-14`, pushed `2026-12-20`, `22,650` stars, `2,882` forks, split `Apache-2.0` / `FSL-1.1-Apache-2.0`):** Rapidly growing desktop app builder created `2025-04-11`, targeting React/Next.js app generation with local execution, BYO API keys, and fair-source Pro modules.

---

## Application Settings, Keybindings, and Configuration Schema

* **Environment template:** Includes root `.env.example` for local development configuration.
* **Quality and UI configs:** Ships `biome.json`, `.eslintrc.json`, `.oxlintrc.json`, `components.json`, and `.storybook/`.
* **Governance files:** Maintains `LICENSE`, `NOTICE`, `CLA.md`, `CONTRIBUTING.md`, `PRODUCT.md`, and `SECURITY.md`.

---

## Developer Workflow Analysis

1. **Download installer:** Engineer downloads the macOS or Windows desktop installer from `dyad.sh/#download` with no sign-up required.
2. **Supply API keys:** Operator configures personal API keys (OpenAI, Anthropic, Gemini, DeepSeek, Qwen) or points to local Ollama.
3. **Generate local app:** Developer builds React/Next.js web applications locally with zero hosted cloud lock-in.
4. **Sharbh clean-room stance:** Sharbh does not copy code or prompts from `dyad`; Sharbh builds independent `MIT` local app-building inside `srx-design`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript desktop app-builder runtime; repository includes a `benchmarks/` directory).
* **GitHub traction:** `22,650` stars, `2,882` forks, and `438` open issues on `dyad-sh/dyad` (split `Apache-2.0` / `FSL-1.1-Apache-2.0`), release `v1.26.0`.

---

## Security Posture, CVEs, and User Pain Points

* **License contamination risk:** GitHub API returns `NOASSERTION` because `src/pro/` uses `FSL-1.1-Apache-2.0`, creating audit traps if consumers assume the whole repo is `Apache-2.0`.
* **BYO credential custody:** Local desktop app builders running untrusted JS/TS tooling require OS-keyring custody (`ByoProxyInjected`) rather than plaintext `.env` storage.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `438` open issues; macOS/Windows desktop focus (Linux not highlighted in README download bullets); fair-source Pro feature gate.

---

## Architectural Trade-offs and Limitations

* **Open-core fair-source split:** Mixing `Apache-2.0` and `FSL-1.1-Apache-2.0` inside one repository complicates clean-room verification and commercial redistribution.
* **Frontend web-builder niche:** Focuses on React/Next.js app scaffolding rather than polyglot systems development, `SCIP`/`LSP` graphs, or `Refinery` merge queues.
* **TypeScript desktop shell:** Higher memory footprint and narrower OS reach than Sharbh's pure-Rust, six-surface architecture.

---

## SWOT Analysis

* **Strengths:** Fast adoption (`22,650` stars since April 2025), zero-signup local-first UX, broad BYO-key model support (including Ollama), and active `v1.26.0` releases.
* **Weaknesses:** Excluded `FSL-1.1-Apache-2.0` license in `src/pro/`, root `CLA.md`, `438` open issues, and macOS/Windows-centric positioning.
* **Opportunities:** Validates Sharbh's zero-signup, BYO-key, local-first app-building posture while keeping `100%` clean-room `MIT` licensing across every module.
* **Threats:** Fair-source license boundaries push enterprise security teams toward strictly permissive `MIT` pure-Rust alternatives.

---

## Competitive Positioning and TCO

| Dimension | Dyad (`v1.26.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | Split `Apache-2.0` + `FSL-1.1-Apache-2.0` | Uniform clean-room `MIT` core |
| Runtime stack | TypeScript desktop app | Pure-Rust `srx` / `srxd` |
| Platform reach | macOS / Windows focus | Linux, macOS, Windows, Web, Mobile |
| Secret custody | Local BYO keys | OS keyring + `ByoProxyInjected` |
| OS sandbox | Desktop app boundary | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Multi-agent VCS | Local app builder | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Disqualifying `dyad` avoids `FSL-1.1` legal review overhead while keeping Sharbh focused on uniform `MIT` local-first app creation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend engineer:** Wants a zero-signup local app builder with BYO API keys instead of metered cloud builders like `v0` or `Lovable`.
* **Compliance operator:** Needs unambiguous `MIT` licensing without hidden `FSL-1.1-Apache-2.0` subdirectories inside one monorepo.
* **Product team:** Needs cross-OS local previews backed by CoW worktrees, OS sandboxing, and repository-aware design tokens.
* **Switching costs:** Low for generated React/Next.js repos; high legal risk if adopting `src/pro/` fair-source modules directly.

---

## STRIDE Threat Model

| Category | Risk in Dyad (`v1.26.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | `NOASSERTION` hides `FSL-1.1` terms in `src/pro/` | Automated root and nested `LICENSE` audit |
| **Tampering** | Generated web apps execute arbitrary npm scripts | CoW worktrees and default-deny sandboxing |
| **Repudiation** | Unlogged local key edits hide request provenance | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | BYO API keys exposed to local JS dependencies | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded agent build loops spike API spend | Hard token and budget circuit breakers in `srxd` |
| **Elevation of Privilege** | Desktop app runs generated build scripts on host | `Landlock`/`Seatbelt`/`Cedar` process isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Consumer reuses `src/pro/` under `Apache-2.0` assumption | `FSL-1.1` license breach | Critical | Nested `LICENSE` scan | Disqualify entire repo in `dossiers/` |
| Plaintext BYO key leaked by generated script | Provider bill spike or key theft | High | Secret scanner | Keep keys inside OS keyring proxy |
| Generated app breaks existing repo structure | Manual rollback work | Medium | CoW diff preview | Isolate generation inside CoW worktrees |
| Heavy backlog (`438` open issues) slows fixes | Unresolved regressions | Medium | Issue ratio check | Maintain lean pure-Rust workspace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets frontend React and Next.js builders and solo makers who want a local desktop alternative to metered cloud builders like `v0`, `Lovable`, `Bolt`, and `Replit`. |
| **Positioning & Messaging** | Positions Dyad (`v1.26.0`, `dyad.sh`) as a zero-signup, BYO-key local AI app builder with `Apache-2.0` core code and `src/pro/` Pro extensions. |
| **Distribution & Acquisition Channels** | Acquires users rapidly via GitHub (`dyad-sh/dyad`, `22,650` stars, `2,882` forks since `2025-04-11`) and direct macOS and Windows installers (`dyad.sh/#download`). |
| **Pricing, Packaging & Monetization** | Uses an open-core split: free `Apache-2.0` base outside `src/pro/` plus commercial fair-source `FSL-1.1-Apache-2.0` Pro modules (`Undisclosed` revenue and exact Pro fees). |
| **Sales Motion & Adoption Loop** | Removes signup friction with instant local BYO keys (OpenAI, Anthropic, Gemini, DeepSeek, Qwen, Ollama), then upsells Pro modules inside `src/pro/`. |
| **Ecosystem, Partnerships & Moats** | Relies on React/Next.js templates, `components.json` / `.storybook/` tools, `benchmarks/`, and multi-agent repo hints (`AGENTS.md`, `CLAUDE.md`, `.cursor/`) rather than OS isolation moats. |
| **Retention, Expansion & Risks** | Risks legal friction from `FSL-1.1-Apache-2.0` inside `src/pro/` (`NOASSERTION`), `CLA.md` contributor drag, `438` open issues, and macOS/Windows desktop limits. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Displace split `Apache-2.0` / `FSL-1.1-Apache-2.0` repos (`NOASSERTION`) so security and legal teams eliminate nested fair-source license traps and `CLA.md` hurdles.
* **Migration to `MIT` Rust crates:** Move zero-signup BYO-key local app builders onto `srx` and `srx-design` with `ByoProxyInjected` keyring custody, CoW worktrees (`ADR-0005`), and `Landlock`/`Seatbelt`/`Cedar` build jails (`ADR-0007`).
* **Auditability and governance counter-messaging:** Guarantee uniform clean-room `MIT` code across Linux, macOS, Windows, Web, and Mobile alongside append-only `srx-audit.db` wave receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes Dyad Effective Today

* Proves strong developer demand (`22,650` stars in 20 months) for a zero-signup, BYO-key local desktop alternative to hosted builders like `v0`, `Lovable`, `Bolt`, and `Replit`.

### How Sharbh Outperforms or Uses It

* **Unambiguous `MIT` licensing:** Ships every core app-building and design capability inside Sharbh under uniform clean-room `MIT` with zero `FSL-1.1` carve-outs.
* **Cross-OS pure-Rust runtime:** Extends zero-signup local app generation across Linux, macOS, Windows, Web, and Mobile inside `srx` and `srx-design`.
* **Sandboxed BYO-key custody:** Isolates API keys via `ByoProxyInjected` and sandboxes generated npm/build commands under `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Mixed `Apache-2.0` and excluded `FSL-1.1-Apache-2.0` licensing inside one repository.
* Contributor license agreement (`CLA.md`) friction for open-source contributors.
* macOS/Windows-centric TypeScript desktop shell lacking native multi-agent CoW worktrees.

---

## Primary Sources

* [dyad-sh/dyad Repository (Apache-2.0 / FSL-1.1-Apache-2.0)](https://github.com/dyad-sh/dyad)
* [Dyad Official Site (dyad.sh)](https://dyad.sh)
* [dyad-sh/dyad Releases](https://github.com/dyad-sh/dyad/releases)

---

## Cross-References

* [screenshot-to-code Dossier](../screenshot-to-code/README.md)
* [Bolt.diy Dossier](../bolt-diy/README.md)
* [OpenDesign Dossier](../opendesign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
