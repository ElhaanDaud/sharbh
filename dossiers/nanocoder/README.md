# Nanocoder

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Nano-Collective/nanocoder](https://github.com/Nano-Collective/nanocoder) | [docs.nanocollective.org/nanocoder](https://docs.nanocollective.org/nanocoder)
* **Access & License:** Open-source, **MIT** *(verified in root `LICENSE.md`; GitHub API reports `NOASSERTION` because the file starts with a Markdown heading)*
* **Language / Stack:** **TypeScript / Node.js** CLI and TUI (`@nanocollective/nanocoder`, Homebrew `Formula/`, Nix Flakes)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Nanocoder** (`Nano-Collective/nanocoder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Nano-Collective/nanocoder` | SPDX `NOASSERTION` | release `v1.32.0` | stars `2,615` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Supports non-interactive `run`, `--provider`, `--model`, and branch/PR review flags. |
| **TUI** | Full | Offers fullscreen TUI or inline native terminal scrollback screen mode. |
| **Desktop GUI** | None | Terminal-first community coding agent. |
| **IDE** | None | No standalone editor or IDE extension documented in the root README. |
| **Web** | None | Hosts documentation at `docs.nanocollective.org/nanocoder`. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Order-independent CLI flags:** Accepts `--provider` and `--model` either before or after the `run` subcommand.
* **Five direct boot modes:** Launches straight into `normal`, `auto-accept`, `yolo`, `plan`, or `architect` mode.
* **Distribution breadth:** Publishes npm (`@nanocollective/nanocoder`), Homebrew (`Formula/`), and Nix Flakes installers.

---

## Core Concepts and Technical Mechanisms

* **Dual screen rendering modes:** Lets users pick between fullscreen alternate-screen TUI and inline native terminal scrollback mode.
* **Worktree-isolated PR sessions:** Opens pull requests inside isolated Git worktrees via `.nanocoder/` config for interactive coding and review sessions.
* **Built-in branch/PR review:** Audits branches and PRs directly for bugs, security issues, and style violations from the CLI (`nanocoder run`).
* **Community-collective governance:** Positions itself explicitly as a vendor-neutral open-source agent with `Ollama` (`--provider ollama`) and `OpenRouter` (`--provider openrouter`) parity.
* **Extensible recipe library:** Ships tested `examples/` covering skill bundles, `.mcp.example.json`, custom tools, hooks, plugins, CI, and `.semgrepignore` rules.
* **Five direct boot modes:** Launches straight into `normal`, `auto-accept`, `yolo`, `plan`, or `architect` mode with order-independent `--provider` and `--model` flags.

```mermaid
flowchart LR
    Cli["nanocoder (npm / Brew / Nix)"] --> Modes["Boot Modes: normal / auto-accept / yolo / plan / architect"]
    Cli --> Screen["Fullscreen TUI OR Inline Scrollback"]
    Cli --> Pr["PR Review + Isolated Worktree Session"]
    Cli --> Ext[".nanocoder/ + MCP + Skills + Hooks + Plugins"]
    Cli --> Prov["Ollama / OpenRouter / Local Providers"]
```

---

## Release Notes and Feature Evolution

* **`v1.32.0` (`2026-11-04`, pushed `2026-12-21`, `2,615` stars, `520` forks, `MIT` / GitHub SPDX `NOASSERTION`):** Mature release cadence with order-independent CLI flags, five boot modes (`normal`, `auto-accept`, `yolo`, `plan`, `architect`), fullscreen vs inline scrollback rendering, isolated worktree PR sessions, built-in PR review, Nix Flakes, and Homebrew packaging.

---

## Application Settings, Keybindings, and Configuration Schema

* **Project config root:** Stores preferences, providers, logging, and timeouts inside `.nanocoder/` alongside `.mcp.example.json`.
* **Instruction compatibility:** Includes `AGENTS.md`, `CLAUDE.md`, `.semgrepignore`, and `.devcontainer/` inside the repo.
* **Keyboard reference:** Documents shortcuts under `docs/features/keyboard-shortcuts.md`.
* **Extension hooks:** Supports skill bundles, custom tools, hooks, and plugins demonstrated under `examples/`.

---

## Developer Workflow Analysis

1. **Install CLI:** Operator installs via `npm install -g @nanocollective/nanocoder`, Homebrew, or Nix Flakes.
2. **Start session:** Developer launches `nanocoder --provider ollama --model llama3.1` or non-interactive `run "<prompt>"`.
3. **Choose mode and screen:** Developer boots into `plan`, `architect`, or `normal` mode with fullscreen or inline terminal scrollback.
4. **Review or fix PR:** Developer runs built-in PR review or opens a PR in an isolated Git worktree for interactive fixes.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Node.js/TypeScript runtime).
* **GitHub traction:** `2,615` stars and `520` forks on `Nano-Collective/nanocoder` (`MIT`), release `v1.32.0`.

---

## Security Posture, CVEs, and User Pain Points

* **`yolo` / `auto-accept` boot flags:** Booting directly into un-gated approval modes risks destructive host edits if OS sandboxing is absent.
* **GitHub SPDX detection gap:** Root `LICENSE.md` starts with `# License`, causing automated API scanners to report `NOASSERTION` instead of `MIT`.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `265` open issues, Node.js runtime footprint, and no native GUI editor or multi-agent merge queue.

---

## Architectural Trade-offs and Limitations

* **Node.js runtime overhead:** Heavier cold start and RSS than a single pure-Rust daemon (`srxd`).
* **Single-agent worktree flow:** Opens individual PR worktrees without orchestrating multi-agent DAG fleets or `Refinery` merge validation.
* **Terminal-only UX:** Offers no Desktop GUI, Web workbench, or Mobile approval surface.

---

## SWOT Analysis

* **Strengths:** Vendor-neutral `MIT` community governance, dual fullscreen/inline TUI modes, five direct boot modes, isolated worktree PR sessions, built-in PR review, and Brew/Nix/npm packaging (`2,615` stars).
* **Weaknesses:** Node.js/TS runtime overhead, `NOASSERTION` GitHub SPDX header quirk, dangerous `yolo` boot option without uniform OS sandbox, and `265` open issues.
* **Opportunities:** Validates inline-scrollback vs fullscreen TUI choice, isolated PR worktree review, and Nix/Homebrew parity in `srx` (`ADR-0001`, `ADR-0006`).
* **Threats:** Fast-moving pure-Rust terminal agents undercut Node.js agents on startup time and memory footprint.

---

## Competitive Positioning and TCO

| Dimension | Nanocoder (`v1.32.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` (`LICENSE.md` quirk -> `NOASSERTION`) | Clean-room `MIT` (`LICENSE` SPDX-clean) |
| Runtime stack | TypeScript / Node.js | Pure Rust (`srxd` target `<15 MB` RSS) |
| TUI modes | Fullscreen or inline scrollback | Fullscreen `srx-tui` + inline CLI stream |
| PR worktrees | Single interactive PR worktree | Parallel CoW worktrees + `Refinery` |
| Autonomy gates | `normal` / `auto-accept` / `yolo` | Fail-closed `Cedar` + OS sandbox |
| Packaging | npm, Homebrew, Nix Flakes | Static Rust binary, Homebrew, Nix |

* **Operational TCO:** Static Rust binaries and clean SPDX root `LICENSE` files simplify enterprise procurement and CI container builds.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants inline native scrollback so terminal history and copy/paste work naturally.
* **Open-source team maintainer:** Wants PR review and isolated worktree fix sessions inside one vendor-neutral tool.
* **Local-model operator:** Wants zero-friction `Ollama` and `OpenRouter` setup without vendor subscriptions.
* **Switching costs:** Low; `AGENTS.md`, `.mcp.json`, and Git worktree workflows map cleanly onto Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Nanocoder (`v1.32.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Automated scanners see `NOASSERTION` license | Standard root `LICENSE` SPDX file |
| **Tampering** | Untrusted PR triggers edits in `yolo` mode | Default fail-closed `Cedar` + OS sandbox |
| **Repudiation** | Local review notes lack cryptographic signatures | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Env-var provider keys exposed to hooks | Host-side `ByoProxyInjected` keyring vault |
| **Denial of Service** | Unbounded plugin/hook execution loops | Hard timeouts and budgets inside `srxd` |
| **Elevation of Privilege** | Custom tools/hooks run with user host rights | Capability-scoped `WASI 0.3` + `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Operator invokes `yolo` on untrusted PR | Destructive host modification | High | Missing sandbox gate | Require container/microVM proof for auto-all |
| Fullscreen TUI breaks terminal scrollback | Poor copy/paste ergonomics | Low | User mode toggle | Offer inline scrollback mode by default |
| Node.js version drift breaks npm install | Broken CLI startup | Medium | Engine version error | Distribute static pure-Rust binaries |
| Malicious hook inside repo `.nanocoder/` | Arbitrary command run | High | Trust-tier scan | Disable untrusted repo hooks until approved |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, open-source maintainers, and local-model (`Ollama`/`OpenRouter`) operators who want vendor-neutral CLI coding and PR review. |
| **Positioning & Messaging** | Markets a community-collective `MIT` TypeScript agent (`v1.32.0`, `2,615` stars) offering fullscreen vs inline scrollback TUI, five boot modes, and PR worktrees. |
| **Distribution & Acquisition Channels** | Distributes via `Nano-Collective/nanocoder` (`520` forks), `docs.nanocollective.org/nanocoder`, npm (`@nanocollective/nanocoder`), Homebrew `Formula/`, and Nix Flakes. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source packages at zero fee with BYO `Ollama` or `OpenRouter` spend; commercial tiers stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses instant CLI onboarding: install via npm, Brew, or Nix, pick `plan` or `architect` boot mode, and run built-in branch/PR audits. |
| **Ecosystem, Partnerships & Moats** | Builds community pull via `examples/` recipes (`MCP`, skills, hooks, plugins), `AGENTS.md`/`CLAUDE.md` support, and vendor-neutral local model parity. |
| **Retention, Expansion & Risks** | Retains terminal users via inline scrollback; Node.js RSS overhead, `NOASSERTION` `LICENSE.md` header friction, `yolo` host risk, and `265` open issues limit adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams slowed by Node.js cold starts, `NOASSERTION` SPDX procurement flags, and un-sandboxed `yolo` / `auto-accept` host risks.
* **Migration & proof-of-value motion:** Import `AGENTS.md`, `.mcp.json`, and PR worktree flows onto `<15 MB` `srxd` and `srx-tui` (`ADR-0001`, `ADR-0006`). Pair inline scrollback with `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`) and `Refinery` (`ADR-0005`).
* **Counter-messaging:** Community Node.js agents trade static binary speed and kernel sandboxing for npm friction; Sharbh delivers SPDX-clean `MIT` Rust binaries across Brew, Nix, and all 6 surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Nanocoder Effective Today

* Offers thoughtful terminal UX choices: inline native scrollback vs fullscreen TUI, order-independent CLI flags, five direct boot modes, and isolated worktree PR sessions (`v1.32.0`).
* Maintains clean vendor-neutral `MIT` collective governance with npm, Homebrew, and Nix Flakes packaging.

### How Sharbh Outperforms or Uses It

* **Pure-Rust speed with dual TUI/inline ergonomics:** Matches inline-scrollback and worktree PR review ergonomics on a single pure-Rust `srxd` daemon with far lower RSS (`ADR-0001`).
* **Fail-closed safety instead of bare `yolo`:** Gates `auto-accept` workflows behind `Landlock`/`Seatbelt`/`Cedar` policies and explicit blast-radius isolation (`ADR-0007`).
* **SPDX-clean `MIT` core and `Refinery`:** Ships unambiguous root `LICENSE` metadata and upgrades single PR reviews into deterministic merge validation across all six surfaces (`ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Exposing bare `yolo` execution modes on the developer host without OS confinement.
* Node.js/npm runtime overhead for core terminal coding workflows.
* Markdown-wrapped `LICENSE.md` headings that obscure automated SPDX detection.

---

## Primary Sources

* [Nano-Collective/nanocoder Repository (MIT)](https://github.com/Nano-Collective/nanocoder)
* [Nanocoder Documentation](https://docs.nanocollective.org/nanocoder)
* [Nano-Collective/nanocoder Releases](https://github.com/Nano-Collective/nanocoder/releases)

---

## Cross-References

* [VT Code Dossier](../vtcode/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [Worktrunk Dossier](../worktrunk/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
