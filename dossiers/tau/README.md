# Tau (Hugging Face)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [huggingface/tau](https://github.com/huggingface/tau) | [twotimespi.dev](http://twotimespi.dev/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python 3.12+** (`tau` PyPI package, `uv.lock`, `pyproject.toml`, Textual/Rich TUI)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Tau** (`huggingface/tau`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/tau` | SPDX `MIT` | release `v0.5.0` | stars `3,119` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs as the `tau` command from PyPI (`v0.5.0`, formerly `tau-ai`). |
| **TUI** | Full | Terminal UI built with Textual and Rich over the decoupled `tau_coding` layer. |
| **Desktop GUI** | None | Reference terminal coding agent; core allows alternate frontends. |
| **IDE** | None | No built-in editor or IDE extension. |
| **Web** | None | Static landing site (`landing.html`, `website/`) only. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **PyPI package rename:** Starting with `v0.5.0`, the distribution renamed from `tau-ai` to `tau` (requires uninstalling `tau-ai` first via `uv tool uninstall`, `pipx uninstall`, or `pip uninstall` because both ship the `tau` binary).
* **Project dotfiles:** Uses `.tau/` state directory alongside `AGENTS.md`, `dev-notes/`, and `plans/`.
* **Pi lineage:** Explicitly modeled as a clean, readable Python port of Pi's minimalist coding agent.

---

## Core Concepts and Technical Mechanisms

* **Three-package layout (`pyproject.toml`):** Splits source code across `src/tau_ai`, `src/tau_agent`, and `src/tau_coding` under the `hatchling` build backend.
* **Provider stream layer (`tau_ai`):** Normalizes heterogeneous LLM provider outputs into one uniform event stream for upstream callers.
* **UI-agnostic core (`tau_agent`):** Implements the `AgentHarness` loop, message history, tool dispatch, and `AgentSession` state without UI imports.
* **Application shell (`tau_coding`):** Wraps `AgentHarness` inside `CodingSession` with file tools, shell tools, provider configs, and session storage.
* **CLI entrypoint (`tau_coding.cli:app`):** Launches the `tau` command through `Typer` on `Python 3.12+` environments.
* **Terminal UI stack:** Builds interactive terminal views with `Textual` and `Rich` widgets that consume typed events from `AgentHarness`.
* **Async and HTTP runtime:** Uses `anyio` concurrency, `httpx` SOCKS-capable requests, and `Pydantic` models for structured message schemas.
* **Workspace state and instructions:** Reads `AGENTS.md` and skill files and stores local config and session logs inside `.tau/`.
* **PyPI rename transition:** Replaces the legacy `tau-ai` package with `tau` (`v0.5.0`) and requires `uv tool uninstall` or `pipx uninstall` first.
* **Reproducible dependency lock:** Pins runtime dependencies in `uv.lock` for deterministic `uv`, `pipx`, or `pip` installs.
* **Educational reference scope:** Documents design decisions in `dev-notes/` and `plans/` so engineers study agent internals without framework bloat.

```mermaid
flowchart LR
    Tui["TUI (Textual / Rich) or Other Frontend"] --> Coding["tau_coding (CodingSession: CLI, Tools, Skills, Disk)"]
    Coding --> Agent["tau_agent (AgentHarness: Messages, Tools, Events, Loop)"]
    Agent --> Ai["tau_ai (Provider-Neutral Event Stream)"]
```

---

## Release Notes and Feature Evolution

* **`v0.5.0` (`2026-12-17`, pushed `2026-12-20`, `3,119` stars, `413` forks, `MIT`):** Completed the PyPI package rename from `tau-ai` to `tau`, requiring Python `3.12+`. Formalized the three-layer split (`tau_coding` to `tau_agent` to `tau_ai`) with decoupled `AgentHarness` and `CodingSession` boundaries.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manager support:** Recommends `uv`, `pipx`, or `pip` on Python `3.12+` with pinned `uv.lock`.
* **Local config path:** Isolates frontend/config paths inside `tau_coding` (`.tau/`), keeping core `tau_agent` pure.
* **Project instructions:** Reads `AGENTS.md` and loads reusable skills and on-disk session logs.
* **Docs layout:** Tracks engineering decisions under `dev-notes/`, `plans/`, `docs/`, and `examples/`.

---

## Developer Workflow Analysis

1. **Migrate or install:** Engineer removes legacy `tau-ai` if present and installs `tau` (`0.5.0+`) via `uv` or `pipx`.
2. **Launch session:** Developer starts `tau` inside a repository containing `AGENTS.md`.
3. **Run coding loop:** `CodingSession` binds file/shell tools and skills to `AgentHarness` over the `tau_ai` provider stream.
4. **Embed alternate UI:** Builder swaps Textual/Rich for a custom frontend against `tau_agent` directly.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python `3.12+` plus Textual/Rich TUI).
* **GitHub traction:** `3,119` stars and `413` forks on `huggingface/tau` (`MIT`), release `v0.5.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Binary collision on package rename:** Moving from `tau-ai` to `tau` forces manual uninstall steps because both packages install the same `tau` binary name.
* **Reference-agent scope:** Minimal educational design omits mandatory OS sandboxing (`Landlock`/`Seatbelt`), `Cedar` policies, and keyring secret proxies.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `158` open issues; Python runtime footprint; lacks CoW worktrees, merge queues, and multi-surface GUI parity.

---

## Architectural Trade-offs and Limitations

* **Teaching clarity vs production hardening:** Intentionally omits daemon persistence, CoW worktrees, `Refinery` merge queues, and blind oracle verification.
* **Python interpreter overhead:** Slower startup and higher memory than a native Rust harness (`srxd`).
* **Single terminal frontend:** Ships only Textual/Rich TUI rather than Desktop, Web, IDE, and Mobile clients.

---

## SWOT Analysis

* **Strengths:** Exemplar 3-layer separation (`tau_coding`, `tau_agent`, `tau_ai`), clean `MIT` license, Hugging Face backing (`3,119` stars), readable codebase, and zero UI coupling inside `AgentHarness`.
* **Weaknesses:** Python `3.12+` overhead, manual `tau-ai` to `tau` migration hazard, no default OS sandbox or keyring vault, and terminal-only UX.
* **Opportunities:** Directly reinforces Sharbh's strict Rust crate boundary (`srx-llm` to `srx-agent` to `srx-tui`/`srx-gui`) (`ADR-0001`, `ADR-0006`).
* **Threats:** Developers using a minimal teaching harness directly on untrusted repos lack defense-in-depth containment.

---

## Competitive Positioning and TCO

| Dimension | Tau (`v0.5.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Layering | `tau_coding` -> `tau_agent` -> `tau_ai` | `srx-ui`/`srx-tui` -> `srx-agent` -> `srx-llm` |
| Runtime stack | Python `3.12+` (Textual/Rich) | Pure Rust (`srxd` target `<15 MB` RSS) |
| OS sandbox | Minimal reference scope | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Secret custody | Standard env/config files | OS keyring + `ByoProxyInjected` |
| Multi-agent VCS | Single `CodingSession` | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Keeping the same clean 3-layer separation in pure Rust gives both readability and production latency/memory efficiency.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agent engineer:** Wants a crystal-clear 3-layer reference showing how provider streams, agent loops, and UI shells separate.
* **Minimalist operator:** Wants a small, hackable coding agent with zero bloated frameworks.
* **Enterprise team:** Needs the same clean layering backed by OS sandboxing, signed releases, and parallel worktrees.
* **Switching costs:** Low; `AGENTS.md` and clean provider-stream concepts align directly with Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Tau (`v0.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale `tau-ai` binary shadows new `tau` | Single canonical `srx` binary name |
| **Tampering** | Untrusted shell tool writes outside repo | CoW worktrees + `Landlock`/`Seatbelt` |
| **Repudiation** | On-disk sessions lack cryptographic signing | Append-only `srx-audit.db` receipts |
| **Information Disclosure** | Config/env credentials visible to tool calls | Host-side `ByoProxyInjected` vault |
| **Denial of Service** | Unbounded tool loop burns API credits | Hard step/token budgets inside `srxd` |
| **Elevation of Privilege** | Direct host execution in minimal harness | Fail-closed `Cedar` policy checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Old `tau-ai` remains installed | Wrong `tau` binary runs | Low | Version mismatch check | Keep package and binary names aligned |
| Core couples to TUI widgets | Frontend reuse breaks | Medium | Dependency graph gate | Enforce trait boundary in Cargo workspace |
| Untrusted tool mutates host files | Local data loss | High | Missing sandbox gate | Default-deny OS sandbox around every tool |
| Python env upgrade breaks Textual | TUI startup crash | Low | Import error | Ship static pure-Rust binaries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets agent-harness builders, minimalist terminal developers, and researchers studying a clean, Pi-inspired `Python` reference coding agent. |
| **Positioning & Messaging** | Positions as an `MIT`-licensed, educational 3-layer coding agent (`v0.5.0`, `3,119` stars) from `Hugging Face` separating `tau_ai`, `tau_agent`, and `tau_coding`. |
| **Distribution & Acquisition Channels** | Distributes via `huggingface/tau` on `GitHub`, `PyPI` (`tau`, formerly `tau-ai`) through `uv` or `pipx`, and `twotimespi.dev`. |
| **Pricing, Packaging & Monetization** | Ships free under `MIT` as an open reference project (`Undisclosed` commercial plans; users bring their own LLM API keys). |
| **Sales Motion & Adoption Loop** | Engineers install `tau` via `uv`, read `dev-notes/` and `AGENTS.md`, run the Textual/Rich `TUI`, or swap `CodingSession` for custom frontends. |
| **Ecosystem, Partnerships & Moats** | Backed by `Hugging Face` (`413` forks) and clean `AgentHarness` decoupling that lets builders reuse `tau_agent` without Textual coupling. |
| **Retention, Expansion & Risks** | Expands among custom agent experimenters; risks include `Python 3.12+` runtime weight, `tau-ai` binary shadowing on upgrade, and missing default OS sandboxes. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win over `tau` adopters who outgrow `Python 3.12+` startup overhead, `tau-ai` binary collisions, and un-sandboxed teaching-harness tool execution (`158` open issues).
* **Migration & proof-of-value:** Keep `AGENTS.md` and identical 3-layer separation across `srx-llm`, `srx-agent`, and `srx-tui`/`srx-gui` (`ADR-0001`, `ADR-0006`) while adding `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`), `ByoProxyInjected`, and `Refinery` CoW worktrees (`ADR-0005`).
* **Counter-messaging:** Deliver the same architectural clarity in a static `<15 MB` pure-Rust `MIT` daemon with `srx-audit.db` receipts and full Desktop, Web, IDE, and Mobile parity.

---

## How Sharbh Surpasses or Uses This

### What Makes Tau Effective Today

* Sets the gold standard for readable coding-agent architecture: `tau_ai` (provider stream), `tau_agent` (`AgentHarness`), and `tau_coding` (`CodingSession`).
* Keeps core loop logic free of Textual, Rich, slash-command, and local config-path coupling (`MIT`, `3,119` stars).

### How Sharbh Outperforms or Uses It

* **Production pure-Rust 3-layer stack:** Preserves the exact provider/harness/frontend decoupling across `srx-llm`, `srx-agent`, and `srx-tui`/`srx-gui` at a fraction of Python's RSS (`ADR-0001`).
* **Hardened defaults out of the box:** Adds `Landlock`/`Seatbelt`/`Cedar` sandboxing, OS-keyring `ByoProxyInjected` auth, and `srx-audit.db` receipts (`ADR-0007`).
* **Full ADE workflow:** Scales beyond single-session teaching into CoW worktrees, `Refinery` merge queues, and cross-device Mobile/Web parity (`ADR-0005`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python `3.12+` / Textual runtime overhead in daily coding loops.
* Package-rename binary shadowing (`tau-ai` vs `tau`).
* Omitting default OS sandboxing and secret isolation in runnable tool loops.

---

## Primary Sources

* [huggingface/tau Repository (MIT)](https://github.com/huggingface/tau)
* [Tau Project Site](http://twotimespi.dev/)
* [huggingface/tau Releases](https://github.com/huggingface/tau/releases)

---

## Cross-References

* [Pi Dossier](../pi/README.md)
* [VT Code Dossier](../vtcode/README.md)
* [Freehand Dossier](../freehand/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
