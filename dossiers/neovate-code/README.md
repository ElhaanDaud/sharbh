# Neovate Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [neovateai/neovate-code](https://github.com/neovateai/neovate-code) | [neovateai.dev](https://neovateai.dev/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript / Node.js** CLI (`@neovate/code`, pnpm, Biome, `api-extractor.json`, `.neovate/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Neovate Code** (`neovateai/neovate-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `neovateai/neovate-code` | SPDX `MIT` | release `0.28.5` | stars `1,559` | pushed `2026-03-24` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs globally via `npm install -g @neovate/code` for terminal coding workflows. |
| **TUI** | Full | Interactive CLI/TUI loop with `/model` selection, diff review, and tool-call approvals. |
| **Desktop GUI** | None | Terminal-first coding agent without a standalone native desktop IDE. |
| **IDE** | Partial | Repository includes `.vscode/` config only; runs primarily in the terminal. |
| **Web** | Partial | Documentation site hosted at `neovateai.dev`. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Model switcher:** Exposes `/model` inside the interactive terminal loop to choose provider and model pairs.
* **Project config directory:** Stores workspace state and overrides under `.neovate/` alongside `AGENTS.md` and `CLAUDE.md`.
* **API surface tracking:** Uses `api-extractor.json` to lock public TypeScript SDK signatures across releases.

---

## Core Concepts and Technical Mechanisms

* **Interactive diff and tool-approval loop:** Presents proposed file diffs and shell tool calls inside the `CLI` and `TUI` loop for explicit operator review before disk writes.
* **Multi-provider `/model` routing:** Connects user-configured API keys from `.env.sample` and `.env` files with interactive model selection via the `/model` command.
* **Project override directory:** Stores workspace state, model defaults, and local overrides inside `.neovate/` at the repository root.
* **Multi-standard instruction compatibility:** Loads repository guidance from both `AGENTS.md` and `CLAUDE.md` alongside `.neovate/` rules.
* **Node.js and TypeScript runtime:** Packages the agent loop under `@neovate/code` for global execution via `npm install -g @neovate/code` on `Node.js` and `TypeScript`.
* **API contract discipline:** Locks public `TypeScript` SDK exports across releases with Microsoft `api-extractor.json` verification.
* **End-to-end verification suite:** Validates interactive terminal flows and tool execution inside the `e2e/` test directory.
* **Workspace dependency management:** Enforces deterministic `pnpm` package resolution with `.pnpmfile.cjs` and `.npmrc` settings.
* **Code style and Git hooks:** Runs `Biome` format checks from `biome.json` alongside `.husky/` pre-commit hooks and `.editorconfig` rules.
* **Editor and documentation footprint:** Ships workspace hints under `.vscode/` and publishes setup guides at `neovateai.dev/en/docs/quickstart` under the `MIT` license.

```mermaid
flowchart LR
    Cli["@neovate/code CLI (Node.js / TS)"] --> Mod["/model Provider Selector"]
    Cli --> Cfg[".neovate/ + AGENTS.md + CLAUDE.md"]
    Cli --> Gate["Diff Review + Tool-Call Approvals"]
    Gate --> Fs["Workspace Files & Shell Tools"]
```

---

## Release Notes and Feature Evolution

* **`0.28.5` (`2026-02-26`, pushed `2026-03-24`, `1,559` stars, `152` forks, `MIT`):** Mature Node.js/TypeScript CLI featuring `/model` switching, explicit diff/tool approval prompts, `.neovate/` config root, `AGENTS.md`/`CLAUDE.md` support, `api-extractor.json` SDK governance, and `e2e/` test coverage.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config root:** Uses `.neovate/` for workspace settings and `.env.sample` for provider environment keys.
* **Compatibility files:** Supports both `AGENTS.md` and `CLAUDE.md` in project roots.
* **Repo tooling:** Configures `biome.json`, `api-extractor.json`, `.pnpmfile.cjs`, and `.npmrc`.
* **Quickstart docs:** Full installation and configuration guide lives at `neovateai.dev/en/docs/quickstart`.

---

## Developer Workflow Analysis

1. **Install package:** Engineer runs `npm install -g @neovate/code`.
2. **Choose model:** Developer runs `/model` inside the terminal session to select a provider and model.
3. **Describe task:** Operator enters a coding prompt using natural language.
4. **Approve edits and tools:** Developer reviews proposed diffs and approves individual tool calls before execution.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Node.js/TypeScript runtime).
* **GitHub traction:** `1,559` stars and `152` forks on `neovateai/neovate-code` (`MIT`), release `0.28.5`.

---

## Security Posture, CVEs, and User Pain Points

* **Approval-only host posture:** Interactive tool-call prompts reduce accidental edits yet do not replace kernel-level `Landlock`/`Seatbelt` confinement.
* **Slowing maintenance cadence:** Last repository push occurred `2026-03-24` (`62` open issues).
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Node.js/npm dependency footprint, plaintext `.env` key pattern, and absence of CoW Git worktree or GUI workflows.

---

## Architectural Trade-offs and Limitations

* **Node.js runtime overhead:** Higher memory baseline and slower cold start than a pure-Rust daemon (`srxd`).
* **Single CLI surface:** Provides no Desktop GUI, native editor, Web portal, Mobile companion, or `Refinery` merge queue.
* **No parallel worktree DAG:** Operates one interactive session against the active checkout.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license, straightforward npm onboarding (`@neovate/code`), `/model` switcher, explicit tool/diff approval flow, `api-extractor.json` discipline, and `e2e/` tests (`1,559` stars).
* **Weaknesses:** Node.js/npm runtime weight, slowing 2026 push cadence (`2026-03-24`), no OS sandbox default, and single-surface CLI scope.
* **Opportunities:** Validates keeping explicit public-API contract checks and clean `AGENTS.md` + `/model` ergonomics inside Sharbh (`ADR-0006`).
* **Threats:** Fast-evolving pure-Rust terminal agents outpace stalled Node.js CLI harnesses on performance and security posture.

---

## Competitive Positioning and TCO

| Dimension | Neovate Code (`0.28.5`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | TypeScript / Node.js | Pure Rust (`srxd` target `<15 MB` RSS) |
| Model switching | `/model` interactive command | `srx-router` + verified route windows |
| Safety boundary | Interactive approval prompts | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Secret storage | `.env` / shell env vars | OS keyring + `ByoProxyInjected` |
| Multi-agent VCS | Single checkout loop | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Static pure-Rust binaries eliminate npm runtime upkeep and add fail-closed kernel sandboxing with zero extra setup.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **JavaScript/TS engineer:** Wants a familiar `MIT` CLI with `/model` switching and clear diff approval prompts.
* **SDK maintainer team:** Values `api-extractor`-style public interface locking across releases.
* **Security operator:** Needs OS-level sandbox enforcement and keyring secrets beyond interactive prompts.
* **Switching costs:** Low; `AGENTS.md` instructions and provider API keys transfer straight into `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in Neovate Code (`0.28.5`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | npm registry dependency confusion | Signed official static Rust binaries |
| **Tampering** | Approved shell command mutates outside repo | CoW worktrees + `Landlock`/`Seatbelt` |
| **Repudiation** | Local approval logs lack signing | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | `.env` keys exposed to child tool processes | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Slowing maintenance delays dependency fixes | Pure-Rust zero-npm runtime + `cargo deny` |
| **Elevation of Privilege** | Approval fatigue leads to risky clicks | `Cedar` blast-radius caps + OS sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Operator approves risky tool call | Unintended host file mutation | High | Missing sandbox gate | Enforce kernel path/network confinement |
| `.env` file committed to Git | Multi-provider key exposure | High | Pre-commit secret scanner | Store keys in OS keyring proxy only |
| Stale npm package has vulnerable dep | Supply-chain exposure | Medium | Dependency audit gate | Ship lean pure-Rust binaries |
| Upstream maintenance stalls | Unresolved bugs accumulate | Low | Refresh staleness check | Rely on first-party `srx-agent` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | JavaScript and TypeScript engineers plus SDK maintainers who want an `MIT` terminal agent with `/model` switching and clear diff prompts. |
| **Positioning & Messaging** | Markets a lightweight `Node.js` CLI (`0.28.5`, `1,559` stars, `152` forks) offering interactive diff/tool approvals, `AGENTS.md`/`CLAUDE.md` support, and `api-extractor.json` discipline. |
| **Distribution & Acquisition Channels** | Distributes through `npm install -g @neovate/code`, `neovateai/neovate-code` on GitHub, and quickstart documentation at `neovateai.dev`. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source CLI software at zero cost with BYO `.env` provider keys; commercial plans or revenue stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses npm self-serve onboarding: install globally, run `/model` to select a provider, submit natural-language tasks, and approve proposed file diffs. |
| **Ecosystem, Partnerships & Moats** | Relies on `AGENTS.md` and `CLAUDE.md` compatibility, `.neovate/` workspace overrides, and `pnpm`/`Biome`/`api-extractor.json` TypeScript tooling. |
| **Retention, Expansion & Risks** | Slowing push cadence (`2026-03-24`, `62` open issues), Node.js RSS weight, plaintext `.env` secrets, and absent OS sandboxes drive churn toward Rust ADEs. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams exposed to slowing upstream maintenance (`2026-03-24`), prompt-only approval fatigue, and plaintext `.env` provider keys.
* **Migration & proof-of-value motion:** Move `AGENTS.md` rules and provider profiles into `.srx/config.toml` atop `<15 MB` `srxd`, `srx-router`, and `srx-agent` (`ADR-0001`). Replace prompt-only checks with `Landlock`/`Seatbelt`/`Cedar`, `ByoProxyInjected`, CoW worktrees, and `Refinery` (`ADR-0005`, `ADR-0007`).
* **Counter-messaging:** Single-checkout Node.js CLIs rely on manual diff clicks and `.env` files; Sharbh adds kernel confinement, blind oracle gates, and 6-surface parity under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Neovate Code Effective Today

* Ships an approachable `MIT` CLI (`@neovate/code`) with `/model` switching, explicit diff/tool approval prompts, and dual `AGENTS.md` + `CLAUDE.md` support (`1,559` stars).
* Enforces disciplined public API tracking (`api-extractor.json`) and end-to-end tests (`e2e/`).

### How Sharbh Outperforms or Uses It

* **Pure-Rust daemon with kernel sandboxing:** Replaces Node.js runtime overhead and prompt-only guards with `srxd`, `Landlock`/`Seatbelt`/`Cedar`, and OS-keyring auth (`ADR-0001`, `ADR-0007`).
* **CoW worktrees and `Refinery`:** Upgrades single-checkout diff prompts into parallel worktrees, deterministic CI gates, and sealed `Blind Oracle` checks (`ADR-0005`).
* **Six-surface parity under `MIT`:** Extends terminal ergonomics across Desktop, IDE, Web, and Mobile with zero npm dependencies.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js/npm runtime coupling for core developer agent loops.
* Prompt-only approval UX without kernel-enforced OS sandboxing.
* Plaintext `.env` secret configuration patterns.

---

## Primary Sources

* [neovateai/neovate-code Repository (MIT)](https://github.com/neovateai/neovate-code)
* [Neovate Code Documentation](https://neovateai.dev/)
* [neovateai/neovate-code Releases](https://github.com/neovateai/neovate-code/releases)

---

## Cross-References

* [Nanocoder Dossier](../nanocoder/README.md)
* [Kode CLI Dossier](../kode-cli/README.md)
* [MiMo Code Dossier](../mimo-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
