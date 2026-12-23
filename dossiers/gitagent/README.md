# gitagent

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [open-gitagent/gitagent](https://github.com/open-gitagent/gitagent) *(renamed from `open-gitagent/gitclaw`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** static binary (`Cargo.toml`, `crates/`, `rust-toolchain.toml`) with Git-native agent files (`agent.yaml`, `SOUL.md`, `memory/`, `tools/`, `schedules/`, `workflows/`, `agents/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **gitagent** (`open-gitagent/gitagent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-gitagent/gitagent` | SPDX `MIT` | release `v3.0.0` | stars `767` | pushed `2026-11-08` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships static `gitagent` binary with `-p`, `--dir`, and `--model` flags. |
| **TUI** | Partial | Terminal execution prints summaries and drives local Git-backed agents. |
| **Desktop GUI** | None | CLI-first static binary rather than a native GUI workspace. |
| **IDE** | None | No built-in editor buffer or IDE extension documented in the root README. |
| **Web** | None | Repo ships `clients/` helpers without a full browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Distribution channels:** Installs via `scripts/install.sh`, `npm install -g @open-gitagent/gitagent`, `cargo build --release`, or static release script `scripts/build-release.sh`.
* **One-shot task syntax:** `gitagent -p "fix the failing test" --dir ./project --model anthropic:claude-opus-5-5` runs a task and prints a summary.
* **Environment auth:** Uses exported provider keys such as `ANTHROPIC_API_KEY`.

---

## Core Concepts and Technical Mechanisms

* **Git-repository-as-agent:** Commits identity (`SOUL.md`), runtime config (`agent.yaml`), and auxiliary folders directly inside one versioned Git repository.
* **Static Rust compilation:** Builds the `gitagent` executable from `crates/` and `Cargo.toml` with zero Python or Node.js runtime dependencies.
* **Pinned Rust toolchain:** Locks compiler settings in `rust-toolchain.toml` and documents repository structure inside `BLUEPRINT.md`.
* **Declarative YAML tools:** Defines local script bindings under `tools/` in YAML so operators inspect tool contracts alongside source code.
* **Git-versioned memory tree:** Persists mutable state inside `memory/` so teams audit and roll back agent changes via `git diff memory/`.
* **Schedules, workflows, and sub-agents:** Tracks cron-style `schedules/`, multi-step `workflows/`, `profiles/`, `prompts/`, and sub-agent specs under `agents/`.
* **One-shot CLI invocation:** Runs repository tasks with `gitagent -p`, `--dir`, and `--model` flags from any local checkout.
* **Environment credential lookup:** Reads exported provider keys such as `ANTHROPIC_API_KEY` from the host shell environment.
* **Distribution and client helpers:** Ships `scripts/install.sh`, `scripts/build-release.sh`, `npm install -g @open-gitagent/gitagent`, `cargo build --release`, and `clients/`.
* **Evaluation harnesses:** Includes `bench/` and `gitagent_harbor/` suites inside the `open-gitagent/gitagent` (`v3.0.0`, renamed from `gitclaw`) workspace.
* **Sharbh divergence:** Keeps declarative specs in `.srx/` while `srx-store` stores mutable memory in SQLite FTS5 + `CAS` and confines tools under `WASI 0.3`, `Cedar`, and `Landlock`/`Seatbelt`.

```mermaid
flowchart LR
    Repo["Git Repo (agent.yaml + SOUL.md + memory/)"] --> Bin["gitagent Static Binary (Rust)"]
    Repo --> Decl["tools/ + schedules/ + workflows/ + agents/"]
    Decl --> Bin
    Bin --> Run["Task Run (-p / --dir / --model)"]
    Run --> Git["Committed Memory & Audit History"]
```

---

## Release Notes and Feature Evolution

* **`v3.0.0` (`2026-11-08`, pushed `2026-11-08`, `767` stars, `148` forks, `MIT`):** Renamed from `open-gitagent/gitclaw` to `open-gitagent/gitagent`. Delivered static Rust `v3.0.0` binary unifying `agent.yaml`, `SOUL.md`, Git-tracked `memory/`, YAML script `tools/`, `schedules/`, `workflows/`, `agents/`, and `profiles/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Primary manifest:** `agent.yaml` configures model selection, enabled tools, runtime settings, and compliance knobs.
* **Identity file:** `SOUL.md` defines agent persona, boundaries, and operating posture.
* **Auxiliary directories:** Organizes `memory/`, `tools/`, `schedules/`, `workflows/`, `agents/`, `profiles/`, and `prompts/` directly in Git.
* **Toolchain pin:** Pins Rust version in `rust-toolchain.toml` and tracks workspace layout in `BLUEPRINT.md`.

---

## Developer Workflow Analysis

1. **Install binary:** Engineer runs `scripts/install.sh`, `npm install -g @open-gitagent/gitagent`, or `cargo build --release`.
2. **Define agent repo:** Team commits `agent.yaml`, `SOUL.md`, `tools/`, and `workflows/` into a Git repository.
3. **Export credentials:** Operator sets `ANTHROPIC_API_KEY` in the shell environment.
4. **Run agent task:** Engineer executes `gitagent -p "<task>" --dir ./project --model <provider:model>`.
5. **Audit memory changes:** Team inspects `git diff memory/` to review and roll back persistent agent state.

---

## Empirical Metrics and Benchmarks

* **Benchmark harness:** Repository includes `bench/` and `gitagent_harbor/` for evaluation tracking.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (static Rust binary avoids JS/Python baseline footprint).
* **GitHub traction:** `767` stars and `148` forks on `open-gitagent/gitagent` (`MIT`), release `v3.0.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Script-backed YAML tools:** Running arbitrary local scripts referenced by `tools/` YAML files introduces command-execution risk unless confined by OS sandboxing and capability policies.
* **Plaintext env-var credentials:** Standard quickstart reads `ANTHROPIC_API_KEY` directly from shell environment variables.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Git commits for every memory write cause repository churn and merge conflicts under concurrent multi-agent runs.

---

## Architectural Trade-offs and Limitations

* **Memory-in-Git contention:** Storing live mutable memory inside the same Git tree creates noisy history and conflict hazards compared to SQLite FTS5 + `CAS` storage (`srx-store`).
* **Single CLI surface:** Lacks native GPU code editor, CoW worktree merge queues (`Refinery`), Web portal, and Mobile approvals.
* **Untrusted repo risk:** Loading `tools/`, `schedules/`, and `workflows/` straight from a cloned repo requires strict trust-tier gating.

---

## SWOT Analysis

* **Strengths:** Pure-Rust `MIT` static binary (`v3.0.0`), crystal-clear Git-native artifact layout (`agent.yaml`, `SOUL.md`, `memory/`, `workflows/`), easy diffability, and zero runtime dependencies (`767` stars).
* **Weaknesses:** Mutable memory in Git creates commit noise, script-backed tools lack uniform OS sandbox defaults, and single-CLI scope misses editor and `Refinery` workflows.
* **Opportunities:** Validates declarative agent specs (`SOUL.md`, `agent.yaml`, `workflows/`) as versioned project artifacts inside Sharbh's `.srx/` config layer (`ADR-0006`).
* **Threats:** Cloning untrusted agent repos with auto-run `schedules/` or script `tools/` risks immediate code execution if trust boundaries are missing.

---

## Competitive Positioning and TCO

| Dimension | gitagent (`v3.0.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime binary | Static Rust binary | Static Rust `srx` / `srxd` |
| Agent state storage | Mutable files in Git (`memory/`) | SQLite FTS5 + `CAS` + Git-synced specs |
| Tool isolation | YAML-declared local scripts | `WASI 0.3` + `Cedar` + `Landlock`/`Seatbelt` |
| Credential storage | Env-var API keys | OS keyring + `ByoProxyInjected` |
| Multi-agent VCS | Single `--dir` run | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Keeping declarative specs in Git while moving high-churn runtime memory into SQLite avoids merge conflicts and keeps repo history clean.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants version-controlled agent specs (`SOUL.md`, `agent.yaml`) that pass normal PR review and rollback.
* **Compliance operator:** Wants human-readable audit diffs of tools, schedules, and workflows before deployment.
* **Multi-agent team:** Needs parallel execution without concurrent commits colliding inside `memory/`.
* **Switching costs:** Low; Markdown identity files and YAML tool specs map cleanly into Sharbh `.srx/` templates.

---

## STRIDE Threat Model

| Category | Risk in gitagent (`v3.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Cloned repo impersonates trusted agent spec | Cryptographic signing + repo trust tiers |
| **Tampering** | Untrusted PR alters `tools/` script bindings | Fail-closed review gate on tool specs |
| **Repudiation** | Auto-committed memory blurs human vs agent edits | Signed `srx-audit.db` wave lineage |
| **Information Disclosure** | Secret leaks committed inside `memory/` | Redaction filter + SQLite vault boundary |
| **Denial of Service** | Unbounded `schedules/` trigger runaway spend | Hard token/CPU budgets in `srxd` |
| **Elevation of Privilege** | Script-backed YAML tool runs unsandboxed | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Concurrent runs write `memory/` | Git merge conflicts and lost state | Medium | Dirty tree warning | Store live memory in SQLite WAL database |
| Agent commits secret to `memory/` | Credential leak in Git history | High | Pre-commit secret scanner | Redact before persist; block secret commits |
| Untrusted repo executes `tools/` script | Host compromise | High | Trust-tier policy check | Disable repo scripts until explicitly allowed |
| Missing `ANTHROPIC_API_KEY` | Run fails immediately | Low | Preflight check | Prompt keyring auth or local model fallback |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and DevOps-minded teams who want agent identities (`SOUL.md`), schedules, and workflows versioned in Git inside one static `MIT` Rust binary. |
| **Positioning & Messaging** | Markets `gitagent` (`open-gitagent/gitagent`, `MIT`, `v3.0.0`, `767` stars) as Git-repository-as-agent packaging (`agent.yaml`, `memory/`, `tools/`, `workflows/`) with zero Node/Python runtime. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`v3.0.0`, pushed `2026-11-08`, renamed from `gitclaw`), `scripts/install.sh`, `npm install -g @open-gitagent/gitagent`, and `cargo build --release`. |
| **Pricing, Packaging & Monetization** | Ships as `$0` `MIT` open-source static binary software paired with user-supplied provider API keys (`ANTHROPIC_API_KEY`); managed cloud tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Repo-first developer loop: commit `agent.yaml` and `SOUL.md`, export provider keys, run `gitagent -p "<task>" --dir`, and inspect state with `git diff memory/`. |
| **Ecosystem, Partnerships & Moats** | Clean `Cargo.toml` static Rust packaging, PR-reviewable agent specs, and `bench/` / `gitagent_harbor/` eval hooks appeal to GitOps teams without multi-surface breadth. |
| **Retention, Expansion & Risks** | Live `memory/` commits to Git cause noisy history and merge conflicts under parallel runs, script-backed `tools/` YAML lacks sandbox defaults, and plaintext env keys leak risk. |

### Sharbh Counter-GTM Playbook

* **Repo-churn and sandbox displacement wedge:** Target GitOps teams who hit noisy Git conflicts inside `memory/`, unsandboxed script execution in `tools/` YAML files, plaintext `ANTHROPIC_API_KEY` env exposure, and single-CLI limits.
* **Hybrid Git-spec and SQLite-memory migration:** Keep declarative `SOUL.md`, `agent.yaml`, and workflow specs reviewable in Git under `.srx/` (`ADR-0006`) and move mutable memory into `srx-store` SQLite FTS5 + `CAS` (`ADR-0003`). Confine tools with `WASI 0.3` + `Cedar` + `Landlock`/`Seatbelt` (`ADR-0007`) and inject keys via `ByoProxyInjected`.
* **Multi-agent ADE counter-messaging:** Upgrade single-directory `-p` runs to parallel CoW worktrees, `Refinery` merge queues (`ADR-0005`), `srx-audit.db` wave lineage, and six-surface GUI/Mobile control under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes gitagent Effective Today

* Packages a complete Git-native agent framework (`agent.yaml`, `SOUL.md`, `memory/`, `tools/`, `schedules/`, `workflows/`, `agents/`) into one static `MIT` Rust binary (`v3.0.0`).
* Makes agent identity and workflow definitions reviewable through ordinary Git pull requests and diffs.

### How Sharbh Outperforms or Uses It

* **Versioned specs, SQLite runtime memory:** Keeps declarative agent specs reviewable in Git (`.srx/`) while storing noisy mutable memory inside SQLite FTS5 + `CAS` to prevent merge conflicts (`ADR-0003`, `ADR-0006`).
* **Capability-gated tool execution:** Replaces arbitrary unsandboxed YAML scripts with `WASI 0.3`, `Cedar` policies, and `Landlock`/`Seatbelt` confinement (`ADR-0007`).
* **Full six-surface ADE:** Extends static single-directory execution into CoW worktrees, `Refinery` merge queues, and cross-OS GUI/Mobile control under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Committing high-churn mutable agent memory directly into repository Git history.
* Running arbitrary script-backed YAML tools without OS sandbox defaults.
* Plaintext shell environment variables for provider API keys.

---

## Primary Sources

* [open-gitagent/gitagent Repository (MIT)](https://github.com/open-gitagent/gitagent)
* [open-gitagent/gitagent Releases](https://github.com/open-gitagent/gitagent/releases)
* [open-gitagent/gitagent Root README](https://github.com/open-gitagent/gitagent/blob/main/README.md)
* [open-gitagent/gitagent Issues](https://github.com/open-gitagent/gitagent/issues)

---

## Cross-References

* [Moltis Dossier](../moltis/README.md)
* [OpenBitFun Dossier](../openbitfun/README.md)
* [CodeMachine CLI Dossier](../codemachine/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
