# ARTEMIS (Stanford Trinity)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Stanford-Trinity/ARTEMIS](https://github.com/Stanford-Trinity/ARTEMIS)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust (`codex-rs`) + Python (`uv`)** multi-agent security supervisor and subagent harness (`Dockerfile`, `configs/`, `supervisor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ARTEMIS** (`Stanford-Trinity/ARTEMIS`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Stanford-Trinity/ARTEMIS` | SPDX `Apache-2.0` | stars `592` | pushed `2026-04-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs supervisor scenarios with YAML config flags (for example, `--config-file configs/tests/ctf_easy.yaml`). |
| **TUI** | None | Batch supervisor/subagent harness with no interactive terminal dashboard. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Repo contains `.vscode/` dev config only. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Required env vars:** Reads `OPENROUTER_API_KEY` or `OPENAI_API_KEY` plus `SUBAGENT_MODEL` (for example, `anthropic/claude-sonnet-4`) from `.env`.
* **Dual toolchain build:** Requires compiling Rust subagents via `cargo build --release --manifest-path codex-rs/Cargo.toml` before running the Python `uv` supervisor.
* **Docker runner:** Ships `Dockerfile` and `run_docker.sh` for containerized lab runs.

---

## Core Concepts and Technical Mechanisms

* **Hybrid Python supervisor and Rust subagent split:** Uses Python (`supervisor/`, `uv.lock`) for security task orchestration and spawns compiled Rust `codex-rs` subagent binaries for tool runs.
* **YAML scenario definitions:** Drives repeatable test and CTF evaluations via config files under `configs/` (such as `configs/tests/ctf_easy.yaml`).
* **Model decoupling between tiers:** Separates supervisor model selection (`OPENROUTER_API_KEY` or `OPENAI_API_KEY`) from spawned subagent model selection (`SUBAGENT_MODEL`).
* **Containerized lab execution:** Packages the Python supervisor and compiled `codex-rs` binary inside Docker for isolated red-team tests.
* **Python environment manifest:** Declares dependencies in `pyproject.toml`, locks versions in `uv.lock`, and uses `.venv` for local runs.
* **Rust subagent build manifest:** Builds `codex-rs` from `codex-rs/Cargo.toml` with system dependency `libssl-dev`.
* **CLI scenario flag:** Passes `--config-file configs/tests/ctf_easy.yaml` to run a declarative evaluation case.
* **Environment template:** Copies `.env.example` to `.env` to hold provider credentials and `anthropic/claude-sonnet-4` defaults.
* **Docker helper script:** Ships `Dockerfile` and `run_docker.sh` to build and launch the isolated lab container.
* **Permissive attribution:** Publishes `Stanford-Trinity/ARTEMIS` under `Apache-2.0` (`LICENSE`) with third-party attributions in `NOTICE`.

```mermaid
flowchart LR
    Cfg["YAML Scenario (configs/tests/*.yaml)"] --> Sup["Python Supervisor (uv / supervisor/)"]
    Sup --> Spawn["Spawn Rust Subagents (codex-rs)"]
    Spawn --> Target["Containerized CTF / Security Lab"]
    Env[".env (OPENROUTER_API_KEY + SUBAGENT_MODEL)"] --> Sup
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-04-14`, no GitHub release tag, `592` stars, `156` forks, `Apache-2.0`):** Active research harness combining a Python `uv` supervisor with compiled `codex-rs` Rust subagents, YAML scenario configs, `.env` tier routing, and Docker runner scripts.

---

## Application Settings, Keybindings, and Configuration Schema

* **Environment file:** Copies `.env.example` to `.env` for API keys (`OPENROUTER_API_KEY` or `OPENAI_API_KEY`) and `SUBAGENT_MODEL`.
* **Scenario configs:** Stores task parameters under `configs/` (including `configs/tests/ctf_easy.yaml`).
* **Build manifests:** Combines `pyproject.toml` + `uv.lock` (Python) with `codex-rs/Cargo.toml` (Rust).
* **Attribution notice:** Includes root `NOTICE` file alongside `Apache-2.0` `LICENSE`.

---

## Developer Workflow Analysis

1. **Install dual toolchains:** Operator installs `uv`, `libssl-dev`, and stable Rust (`rustup`).
2. **Build Rust subagents:** Operator compiles `cargo build --release --manifest-path codex-rs/Cargo.toml`.
3. **Configure environment:** Operator activates `.venv`, copies `.env.example` to `.env`, and sets keys plus `SUBAGENT_MODEL`.
4. **Execute lab scenario:** Operator runs the supervisor in Docker (`run_docker.sh`) against a YAML target scenario (`configs/tests/ctf_easy.yaml`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python supervisor spawning native Rust `codex-rs` subagents inside Docker).
* **GitHub traction:** `592` stars and `156` forks on `Stanford-Trinity/ARTEMIS` (`Apache-2.0`), zero tagged GitHub releases.

---

## Security Posture, CVEs, and User Pain Points

* **Autonomous offensive-agent risk:** Spawning autonomous security/CTF subagents requires strict lab container isolation; never aim at un-authorized hosts.
* **Plaintext `.env` keys:** Copies multi-provider keys into a local `.env` file loaded inside supervisor and container processes.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Dual Rust + Python build friction, zero tagged releases, and slowing push cadence (last push `2026-04-14`).

---

## Architectural Trade-offs and Limitations

* **Evaluation/red-team harness, not an ADE:** Classified strictly as an external lab `Interop` target, never part of Sharbh's runtime.
* **Forked `codex-rs` maintenance tax:** Bundling a copy of `codex-rs` inside a Python research repo creates upstream drift and dual-language build overhead.
* **Missing cryptographic audit trail:** Lacks signed receipts or policy-gated capability limits inside the supervisor.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` permissive license, practical tiered supervisor/subagent model split (`SUBAGENT_MODEL`), compiled Rust `codex-rs` workers, and YAML scenario configs (`592` stars).
* **Weaknesses:** Dual Python/Rust toolchain burden, zero tagged SemVer releases, plaintext `.env` credentials, and bundled `codex-rs` fork drift.
* **Opportunities:** Useful external `Interop` lab peer validating tiered supervisor-to-worker orchestration for security testing inside `srx-kernel`.
* **Threats:** Unisolated CTF/red-team runs or leaked `.env` keys pose real operational risks outside air-gapped lab runners.

---

## Competitive Positioning and TCO

| Dimension | ARTEMIS (`main`) | Sharbh `srx` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime role | External lab harness (`Interop`) | Evaluates tiered security workflows |
| Supervisor / worker | Python `uv` + Rust `codex-rs` | Pure-Rust `srx-kernel` + `srx-agent` |
| Config schema | `.env` + YAML scenario files | OS keyring + `.srx/` TOML contracts |
| Release pinning | Zero tagged releases | Pin exact Git commit SHA in lab CI |
| Containment | `Dockerfile` / `run_docker.sh` | Dedicated lab network + `srx-sandbox` |

* **Operational TCO:** Unifying supervisor and worker in pure Rust removes Python/Rust build friction and `codex-rs` fork drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security researcher:** Wants a configurable supervisor spawning fast Rust workers across CTF and red-team scenarios.
* **Eval engineer:** Wants cheap/strong model separation (`SUBAGENT_MODEL`) across YAML-defined test suites.
* **Enterprise defense team:** Wants authorized, isolated, auditable security validation without plaintext `.env` sprawl.
* **Switching costs:** Low; YAML test scenarios invoke cleanly inside isolated lab runners.

---

## STRIDE Threat Model

| Category | Risk in ARTEMIS Lab Runs | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unpinned `main` commits alter agent behavior | Pin exact commit SHA + record in `srx-audit.db` |
| **Tampering** | Compromised subagent alters supervisor logs | Separate isolated grader + append-only audit DB |
| **Repudiation** | Missing signed approval for offensive probes | Mandatory authorized-scope signed receipt |
| **Information Disclosure** | `.env` API keys exposed inside Docker workers | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded subagent spawn consumes tokens | Hard worker and budget limits in `srxd` |
| **Elevation of Privilege** | Subagent escapes lab container to host | Air-gapped Docker/microVM + `Landlock`/`Seatbelt` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Subagent targets unauthorized host | Security/legal incident | High | Egress firewall block | Restrict lab network strictly to target subnet |
| `codex-rs` build fails on missing `libssl-dev` | Setup outage | Low | Preflight build check | Prefer pure-Rust `rustls` without OpenSSL |
| Plaintext `.env` committed to Git | API key exposure | High | Pre-commit secret scanner | Keep keys inside OS keyring vault only |
| Forked `codex-rs` lags upstream fixes | Known agent/security bugs | Medium | Upstream drift alert | Use first-party `srx-agent` runtime |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Academic security researchers, CTF automation teams, and offensive evaluation engineers who build tiered supervisor-to-subagent benchmarks. |
| **Positioning & Messaging** | Showcases decoupled security orchestration that pairs a Python `uv` supervisor with compiled Rust `codex-rs` subagents driven by declarative YAML scenario files. |
| **Distribution & Acquisition Channels** | Spreads via Stanford Trinity research publications and GitHub discovery (`Stanford-Trinity/ARTEMIS`, `Apache-2.0`, `592` stars, `156` forks, zero tagged releases). |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` research repository (`LICENSE` plus `NOTICE`); operators supply `OPENROUTER_API_KEY` or `OPENAI_API_KEY` and `SUBAGENT_MODEL` compute. |
| **Sales Motion & Adoption Loop** | Lab-first research adoption: install `uv`, `libssl-dev`, and Rust, compile `codex-rs`, populate `.env`, and run `run_docker.sh` on `configs/tests/ctf_easy.yaml`. |
| **Ecosystem, Partnerships & Moats** | Academic credibility from Stanford Trinity, tiered `SUBAGENT_MODEL` routing (`anthropic/claude-sonnet-4`), and containerized Docker CTF evaluation harnesses. |
| **Retention, Expansion & Risks** | Dual Python + Rust build tax (`libssl-dev`), zero SemVer release tags, slow pushes since `2026-04-14`, plaintext `.env` secrets, and forked `codex-rs` drift. |

### Sharbh Counter-GTM Playbook

* Integrate `ARTEMIS` strictly as an isolated off-host security lab `Interop` peer to benchmark tiered defensive workflows, and keep Python and forked `codex-rs` out of Sharbh.
* Offer teams a clean transition from YAML lab scenarios and `.env` keys into pure-Rust `srx-kernel`, `srx-agent`, `rustls`, `ByoProxyInjected`, and `srx-audit.db` (`ADR-0001`, `ADR-0007`).
* Maintain strict boundary discipline that keeps offensive CTF harnesses isolated behind dedicated lab networks, `Cedar` scope approvals, and `srx-sandbox` confinement.

---

## How Sharbh Surpasses or Uses This

### What Makes ARTEMIS Effective Today

* Combines declarative YAML security scenarios with decoupled supervisor/subagent model routing (`SUBAGENT_MODEL`) and compiled Rust `codex-rs` workers under `Apache-2.0`.
* Demonstrates how multi-tier security harnesses separate planning from high-speed tool execution (`592` stars).

### How Sharbh Outperforms or Uses It

* **External lab `Interop` target:** Runs only inside isolated off-host security labs to benchmark multi-agent defensive testing patterns.
* **Single-language pure-Rust tiers:** Replaces Python `uv` + forked `codex-rs` + `libssl-dev` overhead with pure-Rust `srx-kernel` + `rustls` + `srx-agent` (`ADR-0001`).
* **Auditable fail-closed boundaries:** Replaces `.env` keys and shell runners with `ByoProxyInjected`, `Cedar` scope approvals, and `srx-audit.db` receipts (`ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mixing Python supervisors with forked Rust `codex-rs` copies requiring system `libssl-dev`.
* Storing multi-provider secrets in local `.env` files.
* Running un-pinned `main` commits for security testing without signed receipts.

---

## Primary Sources

* [Stanford-Trinity/ARTEMIS Repository (Apache-2.0)](https://github.com/Stanford-Trinity/ARTEMIS)

---

## Cross-References

* [CyberGym Dossier](../cybergym/README.md)
* [Security Benchmarks Cluster](../security-benchmarks/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
