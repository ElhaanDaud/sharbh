# Oxc

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [oxc-project/oxc](https://github.com/oxc-project/oxc) *(transferred from `Boshen/oxc`; `oxc.rs`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** JavaScript/TypeScript compiler toolchain (`crates/`, `oxlint`, `oxfmt`, `oxc_resolver`, `napi/`, `npm/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Oxc** (`oxc-project/oxc`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oxc-project/oxc` | SPDX `MIT` | release `oxlint_v1.99.0` | stars `23,956` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `oxlint` (`npx oxlint@latest`) and `oxfmt` (`npx oxfmt@latest`) plus Rust crates and npm/N-API packages. |
| **TUI** | None | Fast diagnostic terminal output; no full-screen TUI. |
| **Desktop GUI** | None | Headless compiler/linter toolchain. |
| **IDE** | Partial | Ships `.vscode/` and `.zed/` integration configs alongside editor diagnostics. |
| **Web** | Partial | Interactive browser playground (`oxc.rs`) and docs. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **VoidZero unified JS stack:** Oxc (the Oxidation Compiler) powers **Rolldown** (Vite's Rust bundler) for parsing, transformation, and minification.
* **Production adoption ledger:** Root README documents downstream use by `Rolldown`, `Nuxt`, `Nova`, `swc-node`, `knip` (`oxc_resolver`), plus `Preact`, `Shopify`, `ByteDance`, and `Shopee` (`oxlint`).
* **Exemplary Rust repo hygiene:** Ships `deny.toml`, `THIRD-PARTY-LICENSE`, `ARCHITECTURE.md`, `MAINTENANCE.md`, `Cross.toml`, `oxlintrc.json`, `oxfmtrc.jsonc`, `.zed/`, and `AGENTS.md`.
* **Multi-target distribution:** Releases Rust crates (`crates/`), Node N-API bindings (`napi/`), and npm CLI packages (`npm/`).

---

## Core Concepts and Technical Mechanisms

* **Modular JS/TS compiler primitives:** Splits parser, transformer (`TypeScript`/`JSX`/modern JS), minifier, and `oxc_resolver` into composable Rust crates inside `crates/`.
* **`oxlint` high-speed linter:** Delivers fast Rust-native JavaScript/TypeScript linting (`oxlint_v1.99.0`) replacing slow Node-based ESLint hot paths at `Shopify`, `Preact`, `ByteDance`, and `Shopee`.
* **`oxfmt` code formatter:** Provides matching fast Rust formatting (`oxfmtrc.jsonc`) paired with `oxlintrc.json` inside one unified repo.
* **Standardized module resolver (`oxc_resolver`):** Powers module resolution across `Rolldown`, `Nova`, `swc-node`, and `knip` via both Rust and `napi/` bindings.
* **Supply-chain discipline:** Enforces dependency checks via `deny.toml`, `THIRD-PARTY-LICENSE`, `Cross.toml`, and `ARCHITECTURE.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core editor and runtime pure Rust/Shulni without JS toolchain bloat, while invoking `oxlint`/`oxfmt` optionally inside `srx-sandbox` as fast `Interop` gates when agents modify JS/TS repositories.

```mermaid
flowchart LR
    WebRepo["Target JS/TS Repo (oxlintrc / oxfmtrc)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Oxc["Oxc (oxlint_v1.99.0 / oxfmt)"]
    Oxc --> Pipe["Parser / Resolver / Transformer / Minifier"]
    Pipe --> Out["Fast Diagnostics and Formatted Diffs"]
```

---

## Release Notes and Feature Evolution

* **`oxlint_v1.99.0` (`2026-12-21`, pushed `2026-12-21`, `23,956` stars, `1,561` forks, `MIT`):** Active VoidZero release train powering `Rolldown` (Vite), `Nuxt`, `Shopify`, and `ByteDance` with `oxlint`, `oxfmt`, parser, transformer, minifier, and `oxc_resolver`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `crates/`, `apps/`, `napi/`, `npm/`, `Cargo.toml`, `Cargo.lock`, `Cross.toml`, `deny.toml`, `THIRD-PARTY-LICENSE`, `ARCHITECTURE.md`, `MAINTENANCE.md`, `justfile`, `oxlintrc.json`, `oxfmtrc.jsonc`, `.zed/`, `.vscode/`, and `AGENTS.md`.

---

## Developer Workflow Analysis

1. **Run linter/formatter:** Engineer or CI runs `npx oxlint@latest` / `npx oxfmt@latest` or pre-installed native binaries.
2. **Configure rules:** Project stores lint and format rules in `oxlintrc.json` and `oxfmtrc.jsonc`.
3. **Embed compiler crates:** Tooling authors consume parser, transformer, minifier, or `oxc_resolver` directly from `crates/` or `napi/`.
4. **Verify agent edits:** Sharbh invokes `oxlint`/`oxfmt` inside `srx-sandbox` before presenting JS/TS patches.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (README links external benchmarks at `oxc.rs/docs/guide/benchmarks`).
* **GitHub traction:** `23,956` stars, `1,561` forks, and `1,325` open issues on `oxc-project/oxc` (`MIT`), release `oxlint_v1.99.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted `npx ...@latest` supply-chain risk:** Invoking unpinned `npx oxlint@latest` downloads mutable registry code inside a project environment; CI and Sharbh should prefer pinned local binaries.
* **Custom plugin / JS config exposure:** Avoid running arbitrary JS config hooks outside `srx-sandbox` on untrusted repositories.
* **CVEs and advisories:** Track RustSec advisories and `deny.toml` compliance when consuming Oxc binaries or crates.
* **User pain points:** `1,325` open issues; rapid `v1.99.0` cadence across multiple sub-packages (`oxlint`, `oxfmt`, parser, transformer); overlapping scope with `Biome`.

---

## SWOT Analysis

* **Strengths:** Pure-Rust JS/TS compiler foundation (`23,956` stars, `MIT`, `oxlint_v1.99.0`), VoidZero/`Rolldown` ecosystem momentum, strong corporate adoption (`Shopify`, `ByteDance`, `Nuxt`), and `deny.toml` hygiene.
* **Weaknesses:** `1,325` open issues, fast-moving multi-crate API churn, and JS/TS-only domain scope.
* **Opportunities:** Fast, reliable `Interop` gate for JS/TS web repos edited by Sharbh agents without spinning up slow Node/ESLint graphs.
* **Threats:** `Biome` offers a single integrated CLI/LSP for JS/TS/JSON/CSS directly competing on developer mindshare.

---

## Competitive Positioning and TCO

| Dimension | Oxc (`oxlint_v1.99.0`) | Sharbh `srx-verify` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Pure-Rust crates + `napi/` + `npm/` | Pure-Rust verification host |
| Domain scope | JS/TS parser, lint, fmt, transform, minify | Rust/Shulni native + polyglot `Interop` |
| Config format | `oxlintrc.json`, `oxfmtrc.jsonc` | Declarative `.srx/` + repo configs |
| Supply chain | `deny.toml` + `THIRD-PARTY-LICENSE` | Cargo allowlist + `cargo-deny` |
| Execution model | Standalone CLI / library crates | Optional `Interop` gate inside `srx-sandbox` |

* **Operational TCO:** Calling pinned `oxlint`/`oxfmt` binaries optionally inside `srx-sandbox` accelerates web-repo verification loops while keeping Sharbh's core binary independent of JS AST churn.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend / JS engineer:** Wants near-instant Rust linting (`oxlint`) and formatting (`oxfmt`) replacing slow ESLint runs in large TypeScript monorepos.
* **Build-tool author:** Wants modular `MIT` Rust parser, transformer, minifier, and `oxc_resolver` crates (`Rolldown`/`knip` class).
* **Sharbh coding agent:** Wants sub-second JS/TS syntax and lint checks inside `srx-sandbox` before submitting web patches.
* **Switching costs:** Low; `oxlint` and `oxfmt` adopt standard JS/TS configs with zero lock-in to Sharbh internals.

---

## STRIDE Threat Model

| Category | Risk in Oxc (`oxlint_v1.99.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unpinned `npx oxlint@latest` serves compromised pkg | Prefer pinned lockfile or verified binary |
| **Tampering** | Repo config weakens lint security checks | Surface config changes in PR/diff summary |
| **Repudiation** | Skipped lint step hides regression source | Record version and exit code in `srx-audit.db` |
| **Information Disclosure** | Resolver traverses outside workspace root | Confine execution to CoW worktree in `srx-sandbox` |
| **Denial of Service** | Pathological TS AST exhausts memory/CPU | Run with explicit timeout and RAM limits |
| **Elevation of Privilege** | Unsafe JS config or wrapper runs on host | Isolate `oxlint`/`oxfmt` inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unpinned `npx @latest` pulls broken release | Flaky CI gate | Medium | Version pin | Use repo-pinned binary/lockfile |
| `oxlint` config conflicts with `Biome`/ESLint | Confusing diagnostics | Low | Repo config detection | Respect target repo's configured linter |
| Malformed TS triggers parser error | Gate fails | Low | Exit code | Fail closed and surface exact span diagnostic |
| Missing binary in offline workspace | `Interop` skipped | Low | PATH probe | Emit clear hint without blocking core `srx` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, JS/TS monorepo teams, and build-tool authors replacing slow Node-based ESLint and Prettier pipelines. |
| **Positioning & Messaging** | Markets the modular pure-Rust JS/TS compiler stack (`oxlint`, `oxfmt`, parser, transformer, minifier, `oxc_resolver`) powering VoidZero and `Rolldown`. |
| **Distribution & Acquisition Channels** | Distributed via `oxc-project/oxc` (`23,956` stars, `1,561` forks, `oxlint_v1.99.0`), Cargo crates, `napi/` bindings, npm CLI packages, and `oxc.rs`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source crates and CLI packages (`$0`). Commercial enterprise plans, VoidZero revenue, and support tiers are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | High-velocity bottom-up PLG adoption via `npx oxlint@latest` drop-in runs and proof points at `Shopify`, `ByteDance`, `Preact`, `Shopee`, and `Nuxt`. |
| **Ecosystem, Partnerships & Moats** | Deep strategic tie to Vite/`Rolldown` (VoidZero), `.vscode`/`.zed` configs, and strict `deny.toml` / `THIRD-PARTY-LICENSE` supply-chain hygiene. |
| **Retention, Expansion & Risks** | Fast `v1.99.0` multi-crate churn, `1,325` open issues, unpinned `npx @latest` risks, and direct overlap with `Biome` compete for mindshare. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run repo-pinned `oxlint` and `oxfmt` optionally as fast `Interop` JS/TS verification gates inside `srx-sandbox` when `oxlintrc.json` or `oxfmtrc.jsonc` is present.
* **Zero-lock-in land-and-expand path:** Let JS/TS teams keep fast Oxc checks while adopting Sharbh's CoW worktrees, `srx-verify` orchestration, and unified `srx-audit.db` receipts under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Mirror Oxc's `deny.toml` discipline, refuse unpinned `npx ...@latest` execution on untrusted repos, and keep JS AST crate churn out of Sharbh's core binary.

---

## How Sharbh Surpasses or Uses This

### What Makes Oxc Effective Today

* Delivers a modular, `MIT`-licensed pure-Rust JS/TS compiler and lint stack (`23,956` stars, `oxlint_v1.99.0`) powering `Rolldown`, `Nuxt`, `Shopify`, `Preact`, and `ByteDance` with `deny.toml` hygiene.

### How Sharbh Outperforms or Uses It

* **Optional `Interop` JS/TS gate:** Invokes pinned `oxlint`/`oxfmt` inside `srx-sandbox` on target web repos for instant feedback without pulling fast-churning JS AST crates into Sharbh's core.
* **Mirrors Rust supply-chain hygiene:** Matches Oxc's `deny.toml` and `THIRD-PARTY-LICENSE` practices across Sharbh's workspace.
* **Unified polyglot receipts:** Records Oxc exit codes and version pins alongside Rust/Python checks inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Running unpinned `npx ...@latest` downloads against untrusted repositories.
* Coupling Sharbh's minimal core binary to fast-moving JS/TS compiler crate churn.
* Executing JS config wrappers outside OS sandbox boundaries.

---

## Primary Sources

* [oxc-project/oxc Repository (MIT)](https://github.com/oxc-project/oxc)
* [Oxc Official Documentation](https://oxc.rs/)

---

## Cross-References

* [Biome Dossier](../biome/README.md)
* [Ruff Dossier](../ruff/README.md)
* [CodeQL Dossier](../codeql/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
