# FreeHand

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [microsoft/FreeHand](https://github.com/microsoft/FreeHand) (PyPI `freehand-ai`, [arXiv:2612.02442](https://arxiv.org/abs/2612.02442))
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python 3.10+** CLI harness, single **Bash** tool, ~`200`-word prompt, self-managed context file
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`freehand`** (`microsoft/FreeHand`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/FreeHand` | SPDX `MIT` | release `v0.1.6` | stars `13,961` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Minimal Python CLI (`freehand-ai`) installed via `pip` or `uv`. |
| **TUI** | None | No rich full-screen terminal multiplexer UI exists. |
| **Desktop GUI** | None | No native graphical desktop client exists. |
| **IDE** | None | No code editor, LSP panel, or visual diff workbench exists. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install channels:** Distributed on PyPI as `freehand-ai` for Python 3.10+ via `pip` or `uv`.
* **Single Bash tool:** Exposes one general Unix shell interface instead of dozens of specialized file/search/diff tools.
* **Per-turn resource meter:** Appends context size, cached tokens, dollar cost, and elapsed time to every turn.
* **Self-managed context file:** Lets capable models read, prune, and rewrite their own history file directly.

---

## Core Concepts & Technical Mechanisms

FreeHand (`microsoft/FreeHand`, `13,742` stars) is an `MIT` minimalist Python research harness (`v0.1.6`, [arXiv:2612.02442](https://arxiv.org/abs/2612.02442)) applying the Bitter Lesson thesis: one Bash tool, a ~`200`-word prompt, self-managed context files, and live per-turn cost meters.

* **Bitter Lesson thesis:** [arXiv:2612.02442](https://arxiv.org/abs/2612.02442) argues heavy harness presets help weak models yet hinder frontier reasoning models.
* **Single Bash tool:** Replaces dozens of preset file, search, and diff tools with one general Unix shell interface.
* **~`200`-word system prompt:** Describes runtime facts briefly and strips prescriptive step-by-step workflow rules.
* **Self-managed context:** Models read, prune, and edit their own conversation history file rather than relying on fixed compaction thresholds.
* **Per-turn resource meter:** Feeds exact context size, cached tokens, dollar cost, and elapsed time back every turn for self-budget control.
* **Reported benchmark gains:** Beat first-party harnesses in `11` settings across `5` domains and `3` frontier model families with ~`45–49%` reported cost reduction.
* **Weak-model regression:** Smaller local models score lower without structured tool schemas and explicit guidance.
* **Unconfined shell risk:** One raw Bash tool grants broad host execution power unless sealed inside strict OS sandboxes and `Cedar` policies.
* **Python 3.10+ overhead:** Requires external Python runtime setup rather than a fast static pure-Rust binary.
* **Zero receipts, diffs, or UI:** Omits typed edit receipts, `ChangeId` stacked diffs, CoW worktrees, blind `srx-oracle` checks, and multi-surface UIs.

```mermaid
flowchart LR
    Model["Frontier Model"] --> Prompt["~200-Word System Prompt + Per-Turn Cost/Time Meter"]
    Prompt --> Bash["Single Bash Tool (Unconfined Risk)"]
    Bash --> Ctx["Self-Managed Context File (Read / Prune / Edit)"]
    Ctx --> Model
    Sharbh["Sharbh srx-agent (Adaptive Minimal/Structured + srx-sandbox + Receipts)"] -.supersedes.-> Bash
```

---

## Release Notes and Feature Evolution

* **`v0.1.6` (verified `2026-12-20`, `13,742` stars):** Fast-rising `MIT` release pushed `2026-12-20` accompanying [arXiv:2612.02442](https://arxiv.org/abs/2612.02442).
* **Research impact:** Prompted industry reassessment of bloated multi-tool prompts and rigid compaction thresholds.
* **Scope:** Remains intentionally minimal CLI research software (`freehand-ai`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `freehand-ai` (`pip`/`uv`) | Install | Python 3.10+ CLI package | Single static pure-Rust `srx` |
| Single Bash tool | Tools | General Unix command interface | Sandboxed minimal mode in `srx-agent` |
| ~`200`-word prompt | System | Minimal runtime facts only | Adaptive Zone 0 `<1,000`-token prompt |
| Self-managed context | Memory | Model edits history file directly | `CAS` spans + reversible compaction |
| Per-turn resource meter | Telemetry | Context, cache, cost, elapsed time | Live `srx-llm` HUD + 5 breakers |
| Weak-model fallback | Missing | Regresses on small local models | Auto-enable structured tools for small models |

---

## Developer Workflow Analysis

1. **Install minimal CLI:** Developer installs `freehand-ai` via `pip` or `uv` on Python 3.10+.
2. **Run minimal loop:** Frontier model reads the ~`200`-word prompt, uses one Bash tool, prunes its own context file, and tracks live turn cost/time.
3. **Inspect outcome:** Operator checks raw shell output and repo state manually without typed receipts or diff UI.
4. **Sharbh upgrade:** Adaptive dual-mode `srx-agent` gives frontier models a sandboxed minimal one-shell mode with live meters and self-managed context, auto-enables structured tools for smaller local models, and backs every command with `blake3` receipts, `Cedar`, CoW worktrees, and blind `srx-oracle` across six surfaces (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `13,742` GitHub stars on `microsoft/FreeHand`, release `v0.1.6`, pushed `2026-12-20`, SPDX `MIT`.
* **Paper claims ([arXiv:2612.02442](https://arxiv.org/abs/2612.02442)):** Reported beating first-party harnesses in `11` settings across `5` domains and `3` frontier families, cutting cost by ~`45–49%`.
* **Local small-model delta:** Independent Sharbh benchmarks on quantized local models remain `Unmeasured`.
* **Idle CLI RSS:** Exact Python runtime overhead remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **High unconfined shell risk (pain point):** One raw Bash tool gives unrestricted host execution unless confined by OS sandboxes and `Cedar` policies.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `microsoft/FreeHand` `v0.1.6` as of `2026-12-20`.
* **Weak-model regression (pain point):** Dropping structured schemas hurts smaller on-device local models noticeably.
* **Missing edit receipts (pain point):** Free-form Bash edits lack immutable provenance, `ChangeId` diffs, or undo points.
* **CLI-only research scope (pain point):** Omits TUI, Desktop, IDE, Web, Mobile, Tablet, TV, CoW worktrees, and blind oracle checks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong empirical thesis ([arXiv:2612.02442](https://arxiv.org/abs/2612.02442), `13,742` stars, `v0.1.6`, `MIT`); ~`200`-word prompt + one Bash tool cuts cost ~`45–49%` reported; self-managed context; live per-turn resource meters. |
| **Weaknesses** | Unconfined raw Bash risk; regresses on smaller local models; Python 3.10+ requirement; zero receipts, `ChangeId` diffs, approvals, GUI, CoW worktrees, or `srx-oracle`. |
| **Opportunities** | Shipping an adaptive dual-mode `srx-agent` (Bitter-Lesson minimal mode for frontier models, structured tools for small local models) sealed inside `srx-sandbox`. |
| **Threats** | Copycat minimal harnesses running unsandboxed raw Bash directly on developer laptops with ambient credentials. |

### Strategic Takeaways

* **SO:** Offer a Bitter-Lesson minimal mode inside `srx-agent` (short prompt, live token/cost/time meter, self-managed `CAS` context) for frontier models.
* **WO:** Enable structured tool schemas automatically when routing turns to smaller local `mistral.rs` models.
* **ST:** Seal minimal one-shell mode inside `Seatbelt`/`Landlock`/`seccompiler`/`WASI 0.3` + `Cedar` policies (`ADR-0007`).
* **WT:** Never ship a raw unsandboxed Bash agent loop without immutable `blake3` receipts and cost breakers.

---

## Competitive Positioning and TCO

| Dimension | `FreeHand` (`v0.1.6`) | `Pi` / `mini-swe-agent` | `Sharbh` (`srx-agent`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Python 3.10+ CLI | Python / TS CLI | Static pure-Rust `<15 MB` | Instant cold boot |
| **Offline / Air-Gap** | Weak on small local models | Variable | Adaptive dual-mode | Frontier + local strong |
| **Shell Containment** | Unconfined raw Bash | Often minimal | `Seatbelt`/`Landlock`/`Cedar` | Fail-closed sandbox |
| **Surfaces** | CLI only | CLI / minimal TUI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontier Cost Optimizer** | Cut ~`45–49%` harness overhead cleanly. | Raw Bash risks host files & no receipts. | Low; minimal prompt design. | Sandboxed minimal mode + meters. |
| **Local-LLM Engineer** | Run small quantized models reliably. | Minimal-only loops regress accuracy. | Low; unified model routing. | Auto structured-tool mode. |
| **Security Auditor** | Audit every command inside one-shell mode. | Zero signed receipts or `Cedar` rules. | Zero; native `srx-audit.db`. | `blake3` receipts + `srx-sandbox`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Prompt injection fakes resource-meter feedback. | Harness appends meter text. | Deliver typed out-of-band meter metadata. |
| **Tampering** | Model deletes or rewrites history file to hide errors. | Self-managed context file. | Keep immutable `CAS` log separate from working view. |
| **Repudiation** | Disputed destructive Bash command. | Raw terminal scrollback only. | Immutable `blake3` receipts in `srx-audit.db`. |
| **Information Disclosure** | Raw Bash reads `~/.ssh`, `~/.aws`, or `.env`. | None built in. | `srx-sandbox` FS deny + `srx-proxy --broker`. |
| **Denial of Service** | Model loops Bash commands ignoring cost meter. | Advisory per-turn meter text. | Hard `srx-llm` 5-breaker budget cap. |
| **Elevation of Privilege** | Unconfined shell modifies host system config. | OS user permissions only. | Kernel sandbox + `Cedar` default-deny. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raw Bash runs destructive command** | Critical | Medium | Host data or secret loss | Post-hoc error | `srx-sandbox` + CoW worktree + `Cedar`. |
| **Model corrupts self-managed context** | Medium | Medium | Degraded reasoning mid-task | History parse fail | Immutable `CAS` backing store + rollback. |
| **Small local model stalls in minimal mode** | Medium | High | Failed task + wasted tokens | Error loop | Auto-switch to structured tool schemas. |
| **Python 3.10+ env conflict** | Low | Medium | CLI fails to launch | Import error | Single static pure-Rust `srx` binary. |
| **Cost meter ignored on hard bug** | Medium | Medium | Runaway API billing | Token alert | Hard `srx-llm` spend breaker halts run. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontier-model power users, AI efficiency researchers, and token-cost optimizers who test minimalist single-shell agent harnesses ([arXiv:2612.02442](https://arxiv.org/abs/2612.02442)). |
| **Positioning & Messaging** | Frames `FreeHand` (`microsoft/FreeHand`, `MIT`, `v0.1.6`, `13,961` stars) around the Bitter Lesson thesis: one Bash tool and `~200`-word prompt cut cost `~45–49%` reported. |
| **Distribution & Acquisition Channels** | Acquires developers through [arXiv:2612.02442](https://arxiv.org/abs/2612.02442) viral research citations, GitHub (`13,961` stars, pushed `2026-12-21`), and PyPI (`pip`/`uv` `freehand-ai`). |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` open-source Python CLI software paired with user-paid frontier LLM API usage; commercial support or hosted tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Rapid academic-to-developer adoption: install `freehand-ai` on Python 3.10+, run frontier models with per-turn cost/time meters, and let models prune self-managed context. |
| **Ecosystem, Partnerships & Moats** | Backed by Microsoft research credibility across `11` benchmark settings and `3` frontier families, yet Python CLI-only scope and zero tool ecosystem leave shallow lock-in. |
| **Retention, Expansion & Risks** | Unconfined raw Bash endangers host credentials, small local models regress sharply without structured schemas, and zero receipts, diffs, or GUI limit production rollout. |

### Sharbh Counter-GTM Playbook

* **Containment and local-model displacement wedge:** Target teams attracted to `FreeHand` token savings (`~45–49%` reported) who cannot risk unconfined raw Bash on laptops or weak quantized local models.
* **Adaptive dual-mode `srx-agent` migration:** Ship Bitter-Lesson minimalism (short `<1,000`-token Zone 0 prompt, live token/cost/time meter, self-managed `CAS` context) for frontier calls. Auto-activate structured schemas for `mistral.rs` models inside `srx-sandbox` (`Seatbelt`/`Landlock`/`seccompiler`/`WASI 0.3`) plus `Cedar` (`ADR-0001`, `ADR-0007`).
* **Production-ADE counter-messaging:** Match `FreeHand` cost efficiency with `blake3` `srx-audit.db` receipts and `5` hard spend breakers in `srx-llm`. Add CoW worktrees, `ChangeId` stacked diffs, blind `srx-oracle`, and six-surface parity in static pure-Rust `srx`.

---

## How Sharbh Surpasses or Uses This

### What Makes FreeHand Effective Today

* Shows empirically ([arXiv:2612.02442](https://arxiv.org/abs/2612.02442)) that ~`200`-word prompts and one shell cut cost (~`45–49%` reported) and latency for frontier models (`13,742` stars).
* Feeds explicit per-turn context, cache, dollar cost, and elapsed-time meters directly back to the model.
* Removes brittle tool-routing layers that fight capable reasoning models.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Adaptive dual-mode `srx-agent`:** Ships a Bitter-Lesson minimal mode (short prompt, sandboxed shell, live meter, self-managed `CAS` view) for frontier models and enables structured tools automatically for small local models (`ADR-0001`).
* **Hardened shell boundary:** Confines even minimal one-shell mode inside `Seatbelt`, `Landlock`, `seccompiler`, or `WASI 0.3` under `Cedar` policies (`ADR-0007`).
* **Zero-Python runtime and full ADE:** Boots instantly in pure Rust with `blake3` receipts, CoW worktrees, `ChangeId` stacked diffs, blind `srx-oracle` checks, and six-surface parity.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsandboxed single-shell host access lacking default kernel containment or `Cedar` limits.
* One-size-fits-all harness minimalism degrading smaller on-device local models.
* Raw CLI-only research scope omitting receipts, diff review, or multi-surface clients.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from FreeHand.

---

## Primary Sources

* [microsoft/FreeHand GitHub repository](https://github.com/microsoft/FreeHand)
* [FreeHand Paper on arXiv (`2612.02442`)](https://arxiv.org/abs/2612.02442)
* [FreeHand Releases (`v0.1.6`)](https://github.com/microsoft/FreeHand/releases)

---

## Cross-References

* [Pi Dossier](../pi/README.md)
* [mini-swe-agent Dossier](../mini-swe-agent/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [Gemini CLI Dossier](../gemini-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
