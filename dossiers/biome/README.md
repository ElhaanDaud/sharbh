# Biome

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [biomejs/biome](https://github.com/biomejs/biome) *(`biomejs.dev`)*
* **Access & License:** Open-source, **Dual `Apache-2.0 OR MIT`** (`LICENSE-APACHE`, `LICENSE-MIT`)
* **Language / Stack:** **Rust** web toolchain (`crates/`, formatter, linter, built-in LSP server, JS/TS/JSX/JSON/CSS)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Biome** (`biomejs/biome`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `biomejs/biome` | SPDX `Apache-2.0` | release `@biomejs/biome@2.6.11` | stars `26,444` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `biome` CLI (`@biomejs/biome`) providing formatting and linting across web projects. |
| **TUI** | None | Fast diagnostic terminal output; no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI and LSP daemon. |
| **IDE** | Full | Built-in LSP server plus VS Code Marketplace and **Open VSX** extensions. |
| **Web** | Partial | Documentation site at `biomejs.dev`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rome Tools lineage & dual license:** Carries dual `LICENSE-APACHE` and `LICENSE-MIT` retaining `Copyright (c) 2020-2023 Rome Tools` and `2023-present Biome Developers and Contributors`.
* **Built-in LSP & Open VSX:** Publishes both Visual Studio Marketplace and vendor-neutral **Open VSX** extensions talking to Biome's native Rust LSP server.
* **Plugin architecture (`plugins/`):** Monorepo includes `plugins/` alongside `crates/`, `packages/`, `e2e-tests/`, and `insta.yaml` snapshot tests.
* **Governance & agent files:** Ships `GOVERNANCE.md`, `RELEASES.md`, `CHANGELOG_v1.md`, `.biome.json`, `.coderabbit.yaml`, `.agents/`, and `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **Unified web toolchain:** Combines formatter and linter pipelines for `JavaScript`, `TypeScript`, `JSX`, `JSON`, and `CSS` inside one pure-Rust binary.
* **Single Rust CLI entrypoint:** Executes `biome` from `@biomejs/biome` to format and lint web repositories without Node-based Prettier or ESLint chains.
* **Built-in LSP daemon:** Serves live editor diagnostics and formatting actions over `LSP` directly from the native Rust binary.
* **Open VSX editor reach:** Distributes extensions on Visual Studio Marketplace and vendor-neutral `Open VSX` registries for non-proprietary IDEs.
* **Centralized project configuration:** Reads formatter rules, linter presets, and plugin entries from one `.biome.json` or `biome.json` manifest.
* **Declarative rule plugins:** Extends lint coverage through the `plugins/` workspace directory without recompiling core Rust crates.
* **Monorepo crate layout:** Separates core Rust `crates/` from Node distribution `packages/` under `Cargo.toml`, `Cargo.lock`, and `pnpm-workspace.yaml`.
* **Snapshot verification harness:** Locks diagnostic text and formatting stability via `insta.yaml` snapshot fixtures and `e2e-tests/` suites.
* **Repository build discipline:** Enforces workspace lints and task automation through `clippy.toml` and `justfile` definitions.
* **Project governance records:** Documents maintainer structure, release cadence, and migration history in `GOVERNANCE.md`, `RELEASES.md`, and `CHANGELOG_v1.md`.
* **Agent context instructions:** Ships repository guidance for coding agents inside `.agents/`, `AGENTS.md`, and `.coderabbit.yaml`.
* **Sharbh Interop boundary:** Invokes pinned `biome` optionally inside `srx-sandbox` on web repositories and records exit receipts in `srx-audit.db` (`ADR-0008`).

```mermaid
flowchart LR
    Web["Target Web Repo (JS / TS / JSX / JSON / CSS)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Bio["Biome v2.6.11 (CLI / LSP)"]
    Bio --> Rules["Formatter + Linter + plugins/"]
    Rules --> Out["Diagnostics and Formatted Diffs"]
```

---

## Release Notes and Feature Evolution

* **`@biomejs/biome@2.6.11` (`2026-12-12`, pushed `2026-12-21`, `26,444` stars, `1,422` forks, dual `Apache-2.0 OR MIT`):** Mature `2.x` web toolchain delivering fast JS/TS/JSX/JSON/CSS formatting and linting via CLI and LSP, Open VSX extensions, and `plugins/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `crates/`, `packages/`, `plugins/`, `e2e-tests/`, `Cargo.toml`, `Cargo.lock`, `pnpm-workspace.yaml`, `GOVERNANCE.md`, `clippy.toml`, `insta.yaml`, `justfile`, `.biome.json`, `.agents/`, and `AGENTS.md`.

---

## Developer Workflow Analysis

1. **Install CLI or extension:** Team adds `@biomejs/biome` via package manager/release binary and optionally installs the VS Code / Open VSX extension.
2. **Declare `.biome.json`:** Repo configures formatter style, linter rules, and optional plugins in one JSON file.
3. **Run in CI or editor:** Developers get live diagnostics via LSP while CI runs the identical Rust CLI binary.
4. **Verify agent patches:** Sharbh runs `biome` optionally inside `srx-sandbox` on web repositories before committing diffs.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (single Rust CLI/LSP binary).
* **GitHub traction:** `26,444` stars, `1,422` forks, and `593` open issues on `biomejs/biome` (dual `Apache-2.0 OR MIT`), release `@biomejs/biome@2.6.11`.

---

## Security Posture, CVEs, and User Pain Points

* **Plugin execution caution:** Extending lint rules via repository-supplied `plugins/` requires workspace sandboxing on untrusted clones.
* **LSP daemon scoping:** Running Biome's LSP server should confine file access strictly inside the active CoW worktree.
* **CVEs and advisories:** Track RustSec advisories for Biome binary releases and avoid unpinned `npm` installs on untrusted repos.
* **User pain points:** `593` open issues (healthy relative to `26,444` stars); web-only scope (JS/TS/JSX/JSON/CSS); overlapping adoption choice against `Oxc` (`oxlint`/`oxfmt`).

---

## SWOT Analysis

* **Strengths:** Mature `2.x` stability (`26,444` stars, dual `Apache-2.0 OR MIT`, `593` open issues), unified formatter + linter for JS/TS/JSX/JSON/CSS, built-in LSP, Open VSX support, and `GOVERNANCE.md`.
* **Weaknesses:** Web-only scope and competition from VoidZero-backed `Oxc` / `Rolldown` stack.
* **Opportunities:** Clean `Interop` formatter/linter option inside `srx-sandbox` complementing `Oxc` and `Ruff` across polyglot repos.
* **Threats:** `Oxc` (`oxlint`/`oxfmt`) gaining tighter Vite/`Rolldown` integration may split web toolchain adoption.

---

## Competitive Positioning and TCO

| Dimension | Biome (`2.6.11`) | Sharbh `srx-verify` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | Dual `Apache-2.0 OR MIT` | Clean-room `MIT` core |
| Runtime stack | Pure-Rust CLI + LSP | Pure-Rust verification host |
| Language scope | JS, TS, JSX, JSON, CSS | Rust/Shulni native + polyglot `Interop` |
| IDE reach | Built-in LSP + Open VSX / VS Code | Native LSP client inside `srx-editor` |
| Config file | Single `.biome.json` | Declarative `.srx/` + repo configs |
| Execution model | Standalone CLI / LSP | Optional `Interop` gate inside `srx-sandbox` |

* **Operational TCO:** Letting web repos invoke their existing pinned `biome` binary avoids duplicating Prettier/ESLint logic in Sharbh while keeping formatting consistent across PRs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack web engineer:** Wants one fast `2.x` Rust tool replacing Prettier + ESLint across JS, TS, JSX, JSON, and CSS.
* **Open-source IDE team:** Wants vendor-neutral **Open VSX** extensions backed by a native LSP server.
* **Sharbh platform operator:** Wants deterministic formatting and linting of web patches inside `srx-sandbox` using the repo's `.biome.json`.
* **Switching costs:** Low; `biome` uses standard JSON config and integrates strictly out-of-process with zero lock-in.

---

## STRIDE Threat Model

| Category | Risk in Biome (`2.6.11`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Repo `.biome.json` disables safety lint rules | Surface config overrides in diff review |
| **Tampering** | Untrusted `plugins/` alters check behavior | Review plugin sources and run inside `srx-sandbox` |
| **Repudiation** | Skipped format/lint step hides drift | Record version and exit code in `srx-audit.db` |
| **Information Disclosure** | LSP traverses outside workspace root | Scope paths strictly to CoW worktree |
| **Denial of Service** | Pathological CSS/TS file stalls daemon | Apply per-file timeout and memory caps |
| **Elevation of Privilege** | Unpinned npm wrapper runs host code | Prefer pinned binary inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Biome and `Oxc`/ESLint both active in repo | Conflicting format diffs | Low | Config detector | Run only the repo's primary configured tool |
| Untrusted plugin slows or hangs check | CI timeout | Medium | Step timeout | Enforce timeout and sandbox isolation |
| Missing `biome` binary offline | `Interop` skipped | Low | PATH probe | Surface install hint without blocking core `srx` |
| Major upgrade changes default style rules | Noisy repo-wide diff | Low | Version pin | Respect target repo's pinned `@biomejs/biome` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack web engineers, monorepo teams, and open-source IDE users replacing Prettier and ESLint on JS, TS, JSX, JSON, and CSS codebases. |
| **Positioning & Messaging** | Markets one mature `2.x` pure-Rust formatter and linter with a built-in LSP server and vendor-neutral **Open VSX** extensions. |
| **Distribution & Acquisition Channels** | Distributed via `biomejs/biome` (`26,444` stars, `1,422` forks, `@biomejs/biome@2.6.11`), npm packages, VS Code Marketplace, Open VSX, and `biomejs.dev`. |
| **Pricing, Packaging & Monetization** | Free dual-licensed `Apache-2.0 OR MIT` open-source toolchain; commercial support tiers and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption via single `.biome.json` migration and fast CI runs, expanding across teams through editor LSP parity and `plugins/`. |
| **Ecosystem, Partnerships & Moats** | Built on Rome Tools lineage with formal `GOVERNANCE.md`, Open VSX neutrality, and `insta.yaml` snapshot-tested rule stability. |
| **Retention, Expansion & Risks** | Web-only scope, `593` open issues, repository `plugins/` sandbox caution, and competitive pressure from VoidZero-backed `Oxc` shape retention. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke a target repo's pinned `biome` CLI or LSP optionally as an `Interop` web gate inside `srx-sandbox` whenever `.biome.json` is present.
* **Zero-lock-in land-and-expand path:** Let web teams keep their existing `.biome.json` rules while adopting Sharbh's native `srx-editor`, CoW worktrees, and unified `srx-audit.db` receipts under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Keep web-linter crates out of Sharbh's core binary, confine Biome LSP strictly to the active worktree, and never run untrusted `plugins/` outside OS sandboxes.

---

## How Sharbh Surpasses or Uses This

### What Makes Biome Effective Today

* Provides a mature `2.x` unified Rust web toolchain (`26,444` stars, dual `Apache-2.0 OR MIT`, `593` open issues) spanning JS, TS, JSX, JSON, and CSS with built-in LSP, Open VSX support, and snapshot-tested reliability.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` web gate:** Calls a repo's pinned `biome` CLI/LSP inside `srx-sandbox` when `.biome.json` is present, keeping Sharbh's core binary free of web-linter dependencies (`ADR-0008`).
* **LSP containment:** Scopes any attached Biome LSP process strictly to the active isolated CoW worktree with bounded timeouts.
* **Unified verification ledger:** Logs Biome check results alongside Rust/Shulni, `Ruff`, and `Oxc` receipts inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling core ADE builds to language-specific web linter crates.
* Executing untrusted repository `plugins/` outside OS sandbox boundaries.
* Running unpinned `npx`/npm wrappers automatically on cloned repos.

---

## Primary Sources

* [biomejs/biome Repository (Dual Apache-2.0 / MIT)](https://github.com/biomejs/biome)
* [Biome GitHub Releases](https://github.com/biomejs/biome/releases)
* [Biome GitHub Issues](https://github.com/biomejs/biome/issues)
* [Biome Repository README](https://github.com/biomejs/biome/blob/main/README.md)
* [Biome Official Documentation](https://biomejs.dev/)

---

## Cross-References

* [Oxc Dossier](../oxc/README.md)
* [Ruff Dossier](../ruff/README.md)
* [CodeQL Dossier](../codeql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
