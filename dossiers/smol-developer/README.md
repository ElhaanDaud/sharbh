# smol developer

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [smol-ai/developer](https://github.com/smol-ai/developer)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** library & CLI (`smol_dev/`, `main.py`, `prompt.md`, `v0/`, `pyproject.toml`, `poetry.lock`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **smol developer** (`smol-ai/developer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `smol-ai/developer` | SPDX `MIT` | stars `12,165` | pushed `2024-04-07` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `python main.py --prompt prompt.md --debug True` for spec-driven whole-program synthesis. |
| **TUI** | None | Standard stdout execution only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No native editor or IDE plugin. |
| **Web** | None | No standalone web UI (README references optional E2B / Modal deployment badges). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI flags:** Accepts a positional prompt string, `--model=...` (example: `--model=gpt-3.5-turbo-0613`), `--prompt prompt.md`, and `--debug True`.
* **Environment template:** Ships `.example.env` for model provider keys.
* **Two-phase repo layout:** Keeps the original prototype inside `v0/` alongside the rewritten importable library in `smol_dev/`.
* **Remote runner integrations:** Root README badges link to E2B (`app.e2b.dev/agent/smol-developer`), Modal (`modal-labs/devlooper`), and Morph.

---

## Core Concepts and Technical Mechanisms

* **Whole-program synthesis from specs:** Coined *"Human-centric & Coherent Whole Program Synthesis"* from `prompt.md` instead of rigid starters like `create-react-app`.
* **Embeddable developer agent library:** Rewrote `smol dev` so host applications import `smol_dev` directly as a Python library.
* **Tight human-in-the-loop debug cycle:** Engineer writes `prompt.md`, runs `main.py`, inspects output, edits `prompt.md`, or runs `debugger.py`.
* **Clean exit handoff:** Lets engineers stop the agent and take over the generated codebase once scaffolding completes.
* **Explicit CLI flags:** Invokes `main.py` with `--prompt prompt.md`, `--debug True`, and `--model=gpt-3.5-turbo-0613` (`--model=...`).
* **Legacy model defaults:** Targets `gpt-3.5-turbo-0613` and `gpt-4-0613` snapshots with credentials loaded from `.example.env` (copied to `.env`).
* **Environment and task layout:** Ships `Makefile`, `.devcontainer/`, `examples/`, and hosted sandbox link `app.e2b.dev/agent/smol-developer`.
* **Peer ecosystem context:** Appears alongside `modal-labs/devlooper` as an early spec-to-code prototype.
* **Static-analysis gap:** Generates code without `LSP`, `SCIP`, or `Tree-sitter` verification gates before writing files.
* **Sharbh parity boundary:** Replaces ad-hoc synthesis with `ACP v2`, `MCP`, `WASI 0.3`, `Cedar`, `Landlock`, and `Seatbelt` controls under `.srx/`.

```mermaid
flowchart LR
    Spec["prompt.md Product Spec"] --> Cli["main.py / smol_dev Library"]
    Cli --> Code["Generated Multi-File App"]
    Code --> Test["Human Run + Error Inspection"]
    Test --> Debug["debugger.py / Update prompt.md"]
    Debug --> Cli
```

---

## Release Notes and Feature Evolution

* **Rolling main branch (`pushed 2024-04-07`, `12,165` stars, `1,063` forks, `MIT`, no tagged releases):** Historical 2023 pioneer that moved from a one-shot script (`v0/`) to an embeddable Python library (`smol_dev/`), with no upstream code pushes since April 2024.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration files:** Uses `.example.env`, `pyproject.toml`, `poetry.lock`, and `Makefile`.
* **Prompt artifact:** Stores long product specifications inside `prompt.md`.
* **Workspace examples:** Includes `.devcontainer/` and `examples/` for reproducible trials.

---

## Developer Workflow Analysis

1. **Install dependencies:** Engineer clones `smol-ai/developer` and runs `poetry install`.
2. **Author specification:** Developer writes the target application spec inside `prompt.md`.
3. **Synthesize codebase:** User runs `python main.py --prompt prompt.md --debug True` to generate coherent multi-file output.
4. **Iterate or take over:** Engineer pastes runtime errors into `prompt.md` or invokes `debugger.py`, then assumes full manual ownership of the codebase.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python/Poetry library; upstream inactive since `2024-04-07`).
* **GitHub traction:** `12,165` stars, `1,063` forks, and `90` open issues on `smol-ai/developer` (`MIT`).

---

## Security Posture, CVEs, and User Pain Points

* **Stale dependency stack:** Last push occurred on `2024-04-07`; default examples still cite legacy `gpt-4-0613` and `gpt-3.5-turbo-0613` model IDs.
* **Plaintext `.env` key pattern:** Relies on local `.env` files copied from `.example.env` with no OS-keyring proxy.
* **No local sandbox default:** Runs generated files directly on host unless operators deploy through external E2B or Modal runners.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Unmaintained since April 2024, no tagged releases, no `MCP`/`ACP` integration, and no multi-agent worktree or verification harness.

---

## Architectural Trade-offs and Limitations

* **Greenfield scaffolding vs brownfield ADE:** Optimizes for generating small new apps from `prompt.md`, not evolving large existing repositories with `SCIP`/`Tree-sitter` graphs.
* **Manual error paste loop:** Lacks automated build/test verification loops, `Refinery` merge queues, and CoW worktrees.
* **Dormant Python prototype:** Lacks Rust performance, active provider routing, and modern protocol support (`MCP`, `ACP v2`, `WASI 0.3`).

---

## SWOT Analysis

* **Strengths:** Iconic spec-first synthesis pattern (`12,165` stars, `MIT`), minimal importable library design (`smol_dev`), and explicit human-takeover philosophy.
* **Weaknesses:** Dormant since `2024-04-07`, legacy model IDs (`gpt-4-0613`), no tagged releases, `.env` secrets, and zero local OS sandboxing.
* **Opportunities:** Validates keeping Sharbh's spec-driven generation clean, embeddable via Rust crates (`srx-agent`), and easy for humans to inspect and take over.
* **Threats:** Modern active coding harnesses with tool loops, `MCP`, OS sandboxes, and CoW worktrees fully supersede 2023 prompt-to-file scripts.

---

## Competitive Positioning and TCO

| Dimension | smol developer (`MIT`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python (`smol_dev` / Poetry) | Pure-Rust `srx` / `srxd` crates |
| Upstream status | Dormant (`2024-04-07`) | Active signed SemVer releases |
| Verification loop | Manual paste into `prompt.md` | Automated CoW test + `Refinery` queue |
| Secret storage | `.env` file | OS keyring + `ByoProxyInjected` |
| Protocol support | None | `MCP`, `ACP v2`, `LSP`, `SCIP` |

* **Operational TCO:** Sharbh preserves the clean spec-driven synthesis idea while removing stale 2023 dependencies and adding automated verification and sandboxing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Prototype engineer:** Wants to scaffold a coherent multi-file app quickly from one Markdown specification file.
* **SDK operator:** Wants an embeddable, minimal synthesis library with clean human-takeover boundaries rather than opaque magic.
* **Platform team:** Needs active model routing, OS sandboxing, and automated build/test loops beyond a dormant 2023 script.
* **Switching costs:** Low; Markdown spec files (`prompt.md`) move directly into Sharbh spec workflows under `.srx/`.

---

## STRIDE Threat Model

| Category | Risk in smol developer | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Outdated `gpt-4-0613` model endpoints fail or redirect | Live verified model catalog inside `srx-llm` |
| **Tampering** | Generated scripts run without file isolation | CoW worktrees and explicit diff review |
| **Repudiation** | Rolling `main` without tags obscures synthesis origin | Signed commits and `srx-audit.db` receipts |
| **Information Disclosure** | API keys live inside local `.env` files | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded generation loops waste API credits | Hard step and token caps inside `srxd` |
| **Elevation of Privilege** | Host execution of generated code lacks sandbox | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Deprecated model ID (`gpt-4-0613`) | Immediate API call failure | Medium | Model catalog check | Maintain dynamic `srx-router` provider table |
| Unmaintained dependencies (since 2024) | Unpatched security bugs | High | Lockfile audit | Use actively maintained Rust workspace |
| Generated code lacks tests | Broken scaffold requires manual repair | Medium | Automated build gate | Run `cargo`/test verification inside CoW worktree |
| `.env` committed accidentally | Provider key exposure | High | Pre-commit secret check | Store secrets exclusively in OS keyring |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual prototype engineers, indie builders, and SDK evaluators who test whole-program generation from a single `prompt.md` specification. |
| **Positioning & Messaging** | Coined "Human-centric and Coherent Whole Program Synthesis" as a lightweight alternative to rigid framework starters like `create-react-app`. |
| **Distribution & Acquisition Channels** | Organic GitHub viral growth on `smol-ai/developer` (`12,165` stars, `1,063` forks), `v0/` prototype demos, and README badges for E2B and Modal. |
| **Pricing, Packaging & Monetization** | Free `MIT` Python library (`smol_dev/`) and CLI (`main.py`) with zero commercial tier; users pay underlying LLM API costs directly. |
| **Sales Motion & Adoption Loop** | Zero-friction clone, `poetry install`, `.example.env` setup, and rapid `prompt.md` edit cycles with clean human code takeover. |
| **Ecosystem, Partnerships & Moats** | Early community mindshare (`12,165` stars) plus cloud sandbox badges (`app.e2b.dev/agent/smol-developer`, `modal-labs/devlooper`, Morph), though upstream stopped pushes on `2024-04-07`. |
| **Retention, Expansion & Risks** | Dormant codebase with zero tagged releases, stale `gpt-4-0613` defaults, plaintext `.env` keys, and zero OS sandboxing or test gates block production retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Capture developers outgrowing dormant 2023 prompt-to-file scripts (`pushed 2024-04-07`) when greenfield scaffolds break on real brownfield repositories.
* **Concrete migration and proof-of-value:** Import `prompt.md` specifications into `.srx/` workflows on `srx-agent` and route live models via `srx-router` and `srx-llm`. Seal keys with `ByoProxyInjected` and verify builds inside CoW worktrees plus `Refinery` merge queues (`ADR-0007`).
* **Counter-messaging:** Keep clean spec-first human takeover from `smol developer`, but enforce `Landlock`, `Seatbelt`, `Cedar`, and `srx-audit.db` receipts automatically.

---

## How Sharbh Surpasses or Uses This

### What Makes smol developer Effective Today

* Established the spec-driven whole-program synthesis model (`12,165` stars), proving that a readable Markdown spec plus an embeddable library enables fast prototyping with clean human takeover.

### How Sharbh Outperforms or Uses It

* **Active pure-Rust library core:** Embeds spec-driven synthesis directly inside `srx-agent` with live model routing and signed SemVer releases.
* **Automated verification loop:** Replaces manual error pasting into `prompt.md` with CoW worktrees, automated build/test checks, and `Refinery` merge queues.
* **Zero-trust defaults:** Moves secrets out of `.env` into `ByoProxyInjected` and sandboxes generated code under `Landlock`/`Seatbelt` (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Unmaintained 2023 Python dependency tree and deprecated default model IDs.
* Manual copy-paste debugging loops with no automated build or test gate.
* Plaintext `.env` credentials and un-sandboxed host execution of generated apps.

---

## Primary Sources

* [smol-ai/developer Repository (MIT)](https://github.com/smol-ai/developer)

---

## Cross-References

* [GPT Pilot Dossier](../gpt-pilot/README.md)
* [any-agent Dossier](../any-agent/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
