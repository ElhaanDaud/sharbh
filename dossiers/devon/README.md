# Devon

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [entropy-research/Devon](https://github.com/entropy-research/Devon)
* **Access & License:** Open-source, **AGPL-3.0** *(strong network copyleft — excluded from Sharbh code, prompt, template, and schema reuse)*
* **Language / Stack:** **Python** (`devon_agent` via `pipx` / `poetry.lock`) + `devon-tui` + **Electron** desktop UI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Devon** (`entropy-research/Devon`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `entropy-research/Devon` | SPDX `AGPL-3.0` | stars `3,449` | pushed `2025-05-26` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs `devon_agent` backend via `pipx install devon_agent`. |
| **TUI** | Full | Ships dedicated `devon-tui/` terminal interface alongside the Electron UI. |
| **Desktop GUI** | Full | Ships Electron desktop shell (`electron/`, `build_ui.sh`, npm runner). |
| **IDE** | None | Early pair-programmer desktop app rather than a full VS Code replacement. |
| **Web** | None | No hosted cloud workbench documented in the root README. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Two-part install:** Requires both `pipx install devon_agent` (Python backend) and `npm` (Electron desktop UI).
* **Repo dotfiles:** Includes `.autopr/`, `.devon.config`, `devon_swe_bench_experimental/`, `evals/`, and `MANIFESTO.md`.
* **Provider credentials:** Requires at least one API key from Anthropic or OpenAI.

---

## Core Concepts and Technical Mechanisms

* **Split Python backend and dual frontends:** Separates `devon_agent` (Python agent engine) from `devon-tui` (`devon-tui/`) and an Electron UI (`electron/`).
* **Open-source SWE-bench pair programmer:** Early 2024–2025 attempt at interactive autonomous coding (`devon_swe_bench_experimental/`, `evals/`).
* **AutoPR experiment:** Repository root includes `.autopr/` metadata for automated pull-request experiments.
* **Build packaging scripts:** Includes `build.sh`, `build_ui.sh`, `install.sh`, `poetry.lock`, and PyInstaller specs.
* **Local config file:** Reads runtime settings from `.devon.config` inside the project or user environment.
* **Design manifesto:** Documents original repository goals inside `MANIFESTO.md` at the repo root (`entropy-research/Devon`).
* **Frontend dependency separation:** Locks Electron desktop UI dependencies separately from Python dependencies in `poetry.lock`.
* **Dual-surface runtime cost:** Requires both Python (`devon_agent`) and Electron/Node toolchains on the operator workstation.
* **Clean-room status:** Classifies `entropy-research/Devon` as `Disqualified` because of its `AGPL-3.0` license.
* **Sharbh replacement architecture:** Uses pure-Rust `Tree-sitter`, `SCIP`, `LSP`, `MCP`, and `ACP v2` under `Cedar`, `Landlock`, and `Seatbelt` isolation.

```mermaid
flowchart LR
    Elec["Electron Desktop UI (npm)"] --> Back["devon_agent Backend (Python / pipx)"]
    Tui["devon-tui Terminal UI"] --> Back
    Back --> Cfg[".devon.config + Anthropic / OpenAI Key"]
    Back --> Eval["evals/ + devon_swe_bench_experimental/"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2025-05-26`, no GitHub release tag, `3,449` stars, `283` forks, `AGPL-3.0`):** Early pair-programming agent with dual TUI/Electron surfaces over a `pipx`-installed Python backend. Maintenance stalled after May 2025 with zero tagged GitHub releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Local config:** Stores preferences in `.devon.config`.
* **Dependency locks:** Tracks Python via `poetry.lock` and JS/Electron via `package-lock.json`.
* **Auth requirements:** Accepts Anthropic or OpenAI API keys configured on the host.

---

## Developer Workflow Analysis

1. **Disqualified from Sharbh adoption:** Strictly excluded due to `AGPL-3.0` copyleft and stagnant maintenance (`2025-05-26`).
2. **Legacy user flow (analysis only):** Users run `pipx install devon_agent`, install the npm Electron frontend, export Anthropic/OpenAI keys, and launch either `devon-tui` or the desktop app.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python + Electron dual runtime).
* **GitHub traction:** `3,449` stars and `283` forks on `entropy-research/Devon` (`AGPL-3.0`), last pushed `2025-05-26`.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` copyleft exclusion:** Incompatible with Sharbh's permissive `MIT` core license allowlist (`AGENTS.md`); zero code, prompt, template, or schema reuse allowed.
* **Stagnant maintenance:** No pushes since `2025-05-26`, leaving Python/npm/Electron dependencies unpatched against newer advisories and missing modern `MCP`/`ACP` standards.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Clunky dual `pipx` + `npm` installation, PyInstaller packaging friction, and heavy Electron RAM footprint.

---

## Architectural Trade-offs and Limitations

* **Strict `AGPL-3.0` + stagnant status:** Double disqualification under Sharbh's license and maintenance gates.
* **Heavy Python + Electron stack:** High cold-start latency and idle RSS relative to a pure-Rust daemon (`srxd`) and GPU GUI.
* **No modern protocols or isolation:** Lacks `MCP`, `ACP`, CoW Git worktrees, `Landlock`/`Seatbelt` defaults, and `Refinery` merge queues.

---

## SWOT Analysis

* **Strengths:** Early open-source demonstration of dual TUI + GUI frontends over one coding-agent backend (`3,449` stars).
* **Weaknesses:** **`AGPL-3.0` network copyleft (`Disqualified`)**, stagnant since `2025-05-26`, zero tagged releases, dual `pipx` + `npm` install friction, and missing `MCP`/`ACP`/sandbox support.
* **Opportunities:** Historical confirmation that splitting one headless daemon backend from TUI and GUI clients is sound UX — rebuilt cleanly in Rust (`srxd`).
* **Threats:** Unpatched Electron/Python dependencies in abandoned `AGPL-3.0` clones expose users to CVEs and copyleft compliance traps.

---

## Competitive Positioning and TCO

| Dimension | Devon (`main`, `2025-05-26`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **`AGPL-3.0` (`Disqualified`)** | Clean-room `MIT` core |
| Maintenance state | Stagnant (`2025-05-26`) | Active pure-Rust platform |
| Runtime stack | Python `pipx` + Electron | Single pure-Rust `srxd` + `srx-gui` |
| Protocol support | Pre-`MCP` / pre-`ACP` | `MCP`, `ACP v2`, `LSP`, `SCIP` |
| OS sandbox | None documented | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Code reuse status | Strictly excluded | Zero code, prompt, or schema reuse |

* **Operational TCO:** Clean `MIT` pure-Rust binaries avoid dual-runtime install failures, stale Electron CVEs, and `AGPL-3.0` obligations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Pair-programming engineer:** Wants both TUI and desktop GUI views connected to one persistent agent backend.
* **Maintenance team:** Needs active releases, `MCP`/`ACP` support, and patched dependencies rather than a `2025` snapshot.
* **Compliance officer:** Requires permissive `MIT`/`Apache-2.0` licensing with zero `AGPL-3.0` network-copyleft exposure.
* **Switching costs:** Low; users adopt Sharbh cleanly with identical TUI + GUI dual-surface benefits and zero lock-in.

---

## STRIDE Threat Model

| Category | Risk in Devon (`2025-05-26`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Zero tagged releases hinder binary verification | SSH-signed SemVer tags + checksums |
| **Tampering** | Accidental `AGPL-3.0` code/prompt bleed | Strict `Disqualified` clean-room gate |
| **Repudiation** | Un-signed local agent edits | Immutable `srx-audit.db` wave lineage |
| **Information Disclosure** | Env-var Anthropic/OpenAI keys exposed | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Stale Electron + Python bloat/crashes | Pure-Rust `srxd` + bounded caches |
| **Elevation of Privilege** | Host shell execution without OS sandbox | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` source enters Sharbh | Copyleft obligation on core | High | `cargo deny` + PR review | Quarantine as `Disqualified`; zero reuse |
| Unpatched Electron vulnerability | Local code execution risk | High | Dependency scan alert | Zero Electron runtime in Sharbh |
| `pipx` + `npm` install mismatch | Broken developer onboarding | Medium | Runtime error | Ship single static Rust installer |
| Stagnant upstream misses API updates | Model calls break | Medium | Refresh staleness check | Maintain active first-party `srx-agent` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Originally targeted individual pair-programmers and SWE-bench experimenters who wanted local Python and Electron code automation with Anthropic or OpenAI keys. |
| **Positioning & Messaging** | Marketed itself through `MANIFESTO.md` and `evals/` as an open-source `AGPL-3.0` pair programmer with both `devon-tui` and Electron GUI surfaces. |
| **Distribution & Acquisition Channels** | Distributed through GitHub (`entropy-research/Devon`, `3,449` stars, `283` forks), `pipx install devon_agent`, `npm` Electron builds, and zero tagged releases. |
| **Pricing, Packaging & Monetization** | Ships `AGPL-3.0` source code at `$0` with no hosted SaaS tier (`Undisclosed` revenue); users supply personal Anthropic or OpenAI API keys. |
| **Sales Motion & Adoption Loop** | Relied on grassroots stars and `.autopr/` curiosity, yet dual `pipx` plus `npm` setup and `2025-05-26` stagnation broke adoption loops. |
| **Ecosystem, Partnerships & Moats** | Built narrow hooks around `.devon.config`, `poetry.lock`, and `devon_swe_bench_experimental/`, with no `MCP`, `ACP`, or durable ecosystem moats. |
| **Retention, Expansion & Risks** | Faces severe retention loss from stagnant `2025-05-26` maintenance, unpatched Electron/Python packages, zero tagged releases, and `AGPL-3.0` copyleft risk. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Displace stagnant `AGPL-3.0` dual-runtime clones to remove network-copyleft exposure and unpatched May 2025 Electron and PyInstaller stacks from developer workstations.
* **Migration to `MIT` Rust crates:** Move dual TUI and desktop users onto one static `srxd` daemon and `srx-gui` client (`ADR-0001`) backed by `srx-agent`, `ByoProxyInjected` keyring custody, and `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`).
* **Auditability and governance counter-messaging:** Guarantee zero `AGPL-3.0` code, prompt, or schema reuse alongside SSH-signed SemVer tags, `srx-audit.db` wave lineage, and `MCP`/`ACP v2` support (`ADR-0005`).

---

## How Sharbh Surpasses or Uses This

### What Makes Devon Effective Today

* Historically validated pairing both a terminal UI (`devon-tui`) and a desktop GUI against one shared coding-agent backend (`3,449` stars).

### How Sharbh Outperforms or Uses It

* **Active pure-Rust daemon (`srxd`):** Delivers CLI, TUI, Desktop, IDE, Web, and Mobile over one `MIT` Rust backend with zero `pipx`, PyInstaller, or Electron overhead (`ADR-0001`).
* **Modern open protocols and sandboxing:** Ships `MCP`, `ACP v2`, `Tree-sitter`/`SCIP`, CoW worktrees, and `Landlock`/`Seatbelt`/`Cedar` (`ADR-0005`, `ADR-0007`).
* **Strict clean-room boundary:** Zero `AGPL-3.0` code, prompts, templates, or schemas enter Sharbh.

### Structural Weaknesses Sharbh Refuses to Inherit

* **`AGPL-3.0` network copyleft** licensing.
* Stagnant pre-`MCP` maintenance (`2025-05-26`) with zero tagged releases.
* Dual `pipx` Python + Electron installation complexity.

---

## Primary Sources

* [entropy-research/Devon Repository (AGPL-3.0)](https://github.com/entropy-research/Devon)

---

## Cross-References

* [Copyleft ADEs Cluster](../copyleft-ades/README.md)
* [Claurst Dossier](../claurst/README.md)
* [OpenBitFun Dossier](../openbitfun/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
