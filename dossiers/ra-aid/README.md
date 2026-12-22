# RA.Aid (`ai-christianson/RA.Aid`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [ai-christianson/RA.Aid](https://github.com/ai-christianson/RA.Aid)
* **Access & License:** Open-source, **Apache-2.0** *(low-maintenance cadence; last push `2026-01-30`)*
* **Language / Stack:** Python (`3.12`), `LangGraph`, `LangChain`, `LiteLLM`, `Rich`, `GitPython`, optional `Aider` backend (`--use-aider`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **RA.Aid** (`ai-christianson/RA.Aid`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ai-christianson/RA.Aid` | SPDX `Apache-2.0` | release `v0.30.2` | stars `2,223` | pushed `2026-01-30` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `ra-aid` Python CLI (`-m`, `--chat`, `--cowboy-mode`, `--use-aider`). |
| **TUI** | Partial | Styled `Rich` terminal logs and confirmation prompts; no full-screen multiplexer TUI. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | Runs in external terminals; no native IDE extension or `ACP` server. |
| **Web** | Partial | Basic optional local Web UI and REST API added alongside CLI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Execution flags:** `--cowboy-mode` disables shell command approval prompts; `--chat` opens interactive steering; `--use-aider` switches file edits back to `Aider`.
* **Provider env vars:** Reads standard `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPENROUTER_API_KEY`, `DEEPSEEK_API_KEY`, and `GEMINI_API_KEY` environment variables.
* **Python environment:** Installs via `pip`/`uv` into Python `3.12` virtual environments pulling transitive `LangChain`, `LangGraph`, `LiteLLM`, and `GitPython` wheels.
* **Maintenance status:** Release `v0.30.2` and last commit (`2026-01-30`) reflect stagnant maintenance through 2026 compared to fast-moving pure-Rust and `ACP` harnesses.

---

## Core Concepts & Technical Mechanisms

RA.Aid (`v0.30.2`) is an open-source `Python` terminal coding agent built on `LangGraph` that splits software engineering tasks into three sequential autonomous stages: Research, Planning, and Implementation.

* **Three-stage `LangGraph` loop:** Executes explicit Research (codebase search and web queries), Planning (ordered task decomposition), and Implementation (multi-file edits and shell verification) phases backed by graph thread state.
* **Native file editing:** Originally delegated edits to `Aider`, then shifted to built-in direct editing tools while retaining `--use-aider` optionally.
* **Expert reasoning delegation:** Optionally calls a separate stronger reasoning model (such as `OpenAI` o-series) for hard architectural or debugging sub-problems.
* **Interactive chat mode (`--chat`):** Lets users converse with, redirect, or interrupt the agent mid-run (`Ctrl+C`) rather than launching strictly fire-and-forget jobs.
* **Shell and search tooling:** Runs shell commands, fuzzy search, and `ripgrep` queries directly against the local repository.
* **Safety confirmation and `--cowboy-mode`:** Prompts before executing shell commands by default; `--cowboy-mode` skips approvals for unattended local runs.
* **Multi-provider `BYOK` keys:** Supports `Anthropic`, `OpenAI`, `DeepSeek`, `OpenRouter`, and `Gemini` API keys through `LangChain`/`LiteLLM` adapters.
* **`MCP` client integration:** Added an `MCP` client in `v0.18.4` (March 2025) to connect external tool servers.
* **Basic Web UI and `REST` API:** Ships optional local web/API scaffolding alongside the primary `Python` `CLI`.
* **Supply-chain exposure (`LiteLLM`):** Pulls heavy `Python` frameworks (`LangChain`, `LangGraph`, `LiteLLM`, `GitPython`) flagged in Sharbh Section 17.2 and Section 18.2.

```mermaid
flowchart LR
  User["Developer CLI / --chat"] --> LG["LangGraph State Machine (Python 3.12)"]
  LG --> R["Stage 1: Research (ripgrep / Web)"]
  R --> P["Stage 2: Planning (Task Breakdown)"]
  P --> I["Stage 3: Implementation (Direct Edit or --use-aider)"]
  I --> Tools["Shell + MCP Client + Expert Model"]
  Tools --> LLM["LangChain / LiteLLM Provider Layer"]
```

---

## Release Notes and Feature Evolution

* **`v0.18.4` (March 2025):** Added `MCP` client integration alongside native direct file editing and `--use-aider` fallback.
* **`v0.30.2` (`2,223` stars, pushed `2026-01-30`):** Final active release snapshot; nearly a year stagnant as of `2026-12-20`.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` due to stagnant maintenance, `LiteLLM` supply-chain exposure, and lack of `ACP`/sandboxing/compaction.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--cowboy-mode` | CLI flag | Bypasses shell approval prompts | Fail-closed `Cedar` + `srx-sandbox` |
| `--chat` / `Ctrl+C` | Interactive | Mid-run steering & interrupt | Live `srx-tui` / `srx-ui` steering |
| `--use-aider` | Backend | Delegates edits back to `Aider` | Native `srx-editor` + `srx-agent` |
| `ANTHROPIC_API_KEY` etc. | Provider env | `LangChain` / `LiteLLM` auth | OS keychain in `srx-llm` |
| `pip` / `uv` venv | Install | `Python 3.12` + `LiteLLM` wheels | Single static `MIT` Rust binary |

---

## Developer Workflow Analysis

1. **Install venv:** Developer installs `ra-aid` via `pip`/`uv` into `Python 3.12`, pulling `LangChain`, `LangGraph`, `LiteLLM`, and `GitPython`.
2. **Run stages:** Agent steps linearly through Research (`ripgrep`/web), Planning, and Implementation (direct edit or `--use-aider`).
3. **Approve shells:** User confirms commands interactively or passes `--cowboy-mode` for unattended execution.
4. **Sharbh approach:** Encodes *Research -> Plan -> Implement -> Verify -> Refinery* natively in `srx-kernel` Task DAG IR paired with `srx-agent` (`<40 MB` idle RSS), cache-safe compaction, `srx-sandbox`, and blind `srx-oracle` checks.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,223` GitHub stars, release `v0.30.2`, pushed `2026-01-30`, license `Apache-2.0`.
* **Idle footprint:** `Python 3.12` plus `LangChain`, `LangGraph`, and `LiteLLM` carries materially higher startup latency and idle RSS than Sharbh's `<40 MB` pure-Rust `srx-agent`.
* **Benchmark note:** Sharbh contains no local SWE-bench or Terminal-Bench run comparing RA.Aid `v0.30.2` against `srx-agent` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Stagnant maintenance cadence (pain point):** Nearly a year without active commits after `2026-01-30` leaves dependency pins and provider adapters drifting behind current models and protocols.
* **`LiteLLM` supply-chain surface:** Transitive PyPI dependency on `LiteLLM` introduces severe supply-chain risk flagged in Sharbh Section 18.2 (2026 `LiteLLM` package compromises).
* **No OS kernel sandboxing (pain point):** Relying solely on interactive confirmation prompts (bypassed via `--cowboy-mode`) provides zero `Landlock`, `seccomp`, `Seatbelt`, or microVM containment.
* **Missing `ACP` and compaction:** Lacks `ACP v2` server mode for IDE integration, prompt-cache layout stability, and automatic context compaction for long sessions.
* **Single-thread linear loop:** Cannot fan out isolated parallel subtasks across CoW `Git` worktrees.
* **CVEs and advisories:** Transitive `LiteLLM` dependency inherits critical 2026 supply-chain exposure (`v1.82.7`/`v1.82.8`, `v1.107.0`) documented in [LiteLLM dossier](../litellm/README.md).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clear 3-stage `Research`/`Planning`/`Implementation` design (`Apache-2.0`, `2,223` stars); `BYOK` keys; expert reasoning escalation; `--chat` interrupt UX. |
| **Weaknesses** | Stagnant since `2026-01-30` (`v0.30.2`); transitive `LiteLLM` supply-chain risk; prompt-only safety (`--cowboy-mode`); zero `ACP`, compaction, or CoW worktrees. |
| **Opportunities** | Encoding *Research -> Plan -> Implement -> Verify -> Refinery* inside `srx-kernel` DAG IR with `<40 MB` `srx-agent` and zero `Python`/`LiteLLM` risk. |
| **Threats** | Supply-chain compromise via unpinned transitive `LiteLLM` wheels and destructive host shell calls under `--cowboy-mode`. |

### Strategic Takeaways

* **SO:** Encode multi-stage execution natively inside `srx-kernel` Task DAG IR with `srx-agent` (`<40 MB` idle RSS) and `srx-oracle` (`FF-AGT-004`).
* **WO:** Add automatic cache-safe context compaction and `ACP v2` server framing directly in pure Rust.
* **ST:** Exclude `ra-aid` and all transitive `LiteLLM`/`LangChain`/`LangGraph` deps strictly (`ADR-0001`, `ADR-0006`).
* **WT:** Replace bypassable `--cowboy-mode` prompts with fail-closed `Cedar` + `srx-sandbox` kernel isolation.

---

## Competitive Positioning and TCO

| Dimension | `RA.Aid` (`v0.30.2`) | `Aider` (Direct) | `Sharbh` (`srx-agent`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (stagnant) | Permissive OSS | `MIT` core (`$0`) | Pure Rust |
| **Idle Footprint** | `Python` + `LangGraph` + `LiteLLM` | `Python` CLI | `<40 MB` `srx-agent` | Minimal RSS |
| **Offline / Air-Gap** | Manual local keys | Local endpoint option | Full `AirgapLocal` default | Local-first |
| **Supply-Chain Risk** | High (`LiteLLM` transitive) | Moderate (`Python`) | Pinned pure-Rust Cargo | Zero `LiteLLM` |
| **Sharbh Status** | **Disqualified** | Separate dossier | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Coding Dev** | Run phased plan-then-edit loops. | Stagnant repo + no compaction. | Low; keep standard `BYOK` keys. | `srx-kernel` DAG + `srx-agent`. |
| **Security Engineer** | Eliminate `LiteLLM` wheel risk. | Transitive `LiteLLM` PyPI exposure. | Zero; excluded from build graph. | Pinned pure-Rust `srx-llm`. |
| **IDE / Orchestrator User** | Attach agent over `ACP v2`. | Missing `ACP` server framing. | Low; native daemon protocol. | Built-in `ACP v2` in `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised `LiteLLM` wheel hijacks runtime. | Standard `pip`/`uv` install. | Zero `LiteLLM`; pinned Cargo + `sigstore`. |
| **Tampering** | `--cowboy-mode` mutates unintended repo files. | User avoids flag manually. | CoW worktrees + `srx-sandbox` jail. |
| **Repudiation** | Disputed shell run during linear task loop. | `Rich` console stdout. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | Trojanized wheel harvests `BYOK` env keys. | Env vars in shell. | OS keychain + sealed egress proxy. |
| **Denial of Service** | Uncompacted long session blows context limit. | Manual `Ctrl+C` stop. | Cache-safe compaction + circuit breakers. |
| **Elevation of Privilege** | Bypassed prompt runs arbitrary host shell. | Interactive confirmation. | Fail-closed `Cedar` + `Landlock`/`Seatbelt`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Transitive `LiteLLM` supply-chain breach** | Critical | High | Host/key theft | Advisory alert | Drop `Python`/`LiteLLM`; pure-Rust `srx-llm`. |
| **Stagnant provider SDK breaks new models** | High | High | Failed API calls | HTTP `400` error | Active `srx-llm` maintenance. |
| **Unsafe `--cowboy-mode` shell execution** | Critical | Medium | Host data loss | Post-run diff | Mandatory `srx-sandbox` defaults. |
| **Long run exceeds context window** | Medium | High | Aborted task | Token error | Automatic cache-safe compaction. |
| **Single-thread loop blocks parallel work** | Low | High | Slow multi-file tasks | Wall-clock lag | Parallel CoW worktree DAGs. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python developers and early autonomous-agent adopters who prefer structured three-stage (`Research`, `Planning`, `Implementation`) terminal coding runs with `BYOK` keys. |
| **Positioning & Messaging** | Open-source `Apache-2.0` `LangGraph` coding agent (`v0.30.2`) offering interactive `--chat` steering, `--use-aider` fallback, and optional expert reasoning escalation. |
| **Distribution & Acquisition Channels** | `ai-christianson/RA.Aid` (`2,223` stars), PyPI `pip`/`uv` installs (`Python 3.12`), and word-of-mouth among `LangChain` and `Aider` practitioners. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` community Python package (`BYOK` to `Anthropic`, `OpenAI`, `DeepSeek`, `OpenRouter`, `Gemini`) with zero commercial SaaS tier or revenue disclosed. |
| **Sales Motion & Adoption Loop** | Single `pip install` plus API key env vars starts autonomous three-stage runs quickly; `--cowboy-mode` lowers interactive prompt friction for local experiments. |
| **Ecosystem, Partnerships & Moats** | Built atop `LangChain`, `LangGraph`, `LiteLLM`, `GitPython`, `Rich`, and `MCP` client hooks (`v0.18.4`), yet lacks IDE/`ACP` protocols or a persistent user moat. |
| **Retention, Expansion & Risks** | Stagnant maintenance since `2026-01-30`, transitive `LiteLLM` 2026 supply-chain exposure (`v1.82.7`/`v1.82.8`, `v1.107.0`), and prompt-only safety block serious adoption. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Disqualify `ra-aid` permanently from Sharbh's runtime and attract stalled users who need active model support without transitive `LiteLLM`, `LangChain`, or `LangGraph` PyPI exposure.
* **Migration to `MIT` Rust crates:** Rebuild *Research -> Plan -> Implement -> Verify -> Refinery* inside `MIT` `srx-kernel` DAG IR, `<40 MB` `srx-agent`, and `srx-llm` (`ADR-0001`–`ADR-0008`, `FF-AGT-004`).
* **Auditability & governance counter-messaging:** Replace bypassable `--cowboy-mode` prompts and unmaintained `Python 3.12` venvs with fail-closed `Cedar` + `srx-sandbox` isolation, `ACP v2`, and `cargo-deny` provenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Early `Apache-2.0` example of splitting autonomous coding work into clear *Research, Planning, Implementation* phases backed by stateful graphs.
* Supports multi-provider `BYOK` keys, optional expert reasoning calls, and basic `MCP` client tools.
* Simple interactive `--chat` steering with `Ctrl+C` interruption.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded because its stagnant Python/`LangChain`/`LangGraph`/`LiteLLM` stack lacks `ACP`, OS sandboxing, and compaction, offering no runtime advantage over active pure-Rust designs (`ADR-0001`, `ADR-0006`).
* **Zero bundling or linkage:** Never enters Sharbh's Cargo graph, release archives, or default workflows (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Clean-room pure-Rust replacement:** Encodes *Research -> Plan -> Implement -> Verify -> Refinery* phases natively inside `srx-kernel`'s Task DAG IR paired with `srx-agent` (`<40 MB` idle RSS), cache-safe compaction, `srx-sandbox` confinement, and `srx-oracle` blind holdout verification (`ADR-0002`, `ADR-0004`, `FF-AGT-004`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No Python/`LangChain`/`LangGraph` dependency stack or `LiteLLM` supply-chain exposure.
* No prompt-only shell safety bypassed by `--cowboy-mode` instead of kernel sandboxing.
* No single-threaded linear agent loop lacking `ACP` and context compaction.

---

## Primary Sources

* [ai-christianson/RA.Aid GitHub repository](https://github.com/ai-christianson/RA.Aid)
* [ai-christianson/RA.Aid releases (v0.30.2)](https://github.com/ai-christianson/RA.Aid/releases)
* [Apache License 2.0 specification](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
