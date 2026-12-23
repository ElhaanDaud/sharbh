# Claurst

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Kuberwastaken/claurst](https://github.com/Kuberwastaken/claurst) | [claurst.kuber.studio](https://claurst.kuber.studio/)
* **Access & License:** Open-source, **GPL-3.0** *(copyleft — excluded from Sharbh code, prompt, template, and schema reuse)*
* **Language / Stack:** **Rust** (`src-rust/` Cargo workspace, npm/bun wrapper packages, optional voice/mic via `libasound2-dev`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Claurst** (`Kuberwastaken/claurst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kuberwastaken/claurst` | SPDX `GPL-3.0` | release `v0.2.1` | stars `10,378` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive binary plus headless `-p` mode with `stream-json` and `--json-schema` output. |
| **TUI** | Full | Terminal pair-programming UI with companion UX, chat forking, and memory consolidation. |
| **Desktop GUI** | None | Ships `editors/` integration files rather than a native desktop IDE. |
| **IDE** | Partial | Repository contains `editors/` helper assets for external editors. |
| **Web** | None | Static site (`index.html`, `public/`) serves docs rather than a web workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless structured flags:** `claurst -p --output-format stream-json` streams JSON events; `--output-format json --json-schema schema.json` validates final output shape.
* **No-voice feature flag:** `cargo build --release --package claurst --no-default-features` skips `libasound2-dev` audio dependencies.
* **Version pinning:** Installer scripts (`install.sh`, `install.ps1`) and `claurst upgrade` support `--version <ver>`.

---

## Core Concepts and Technical Mechanisms

* **Spec-driven Rust workspace:** Reconstructs terminal agent behavior inside `src-rust/` from a clean-room behavioral `spec/` directory rather than wrapping Node.js.
* **Multi-provider authentication:** Routes requests through `ANTHROPIC_API_KEY`, ChatGPT subscription `Codex` login, and interactive `/connect` setup inside `claurst`.
* **Streaming headless contract:** Executes non-interactive prompts via `claurst -p` with `--output-format stream-json` for line-delimited JSON event streams.
* **Schema-validated CI output:** Enforces deterministic final response structure using `--output-format json` paired with `--json-schema schema.json` validation.
* **Interactive TUI and chat forking:** Runs a terminal pair-programming interface with plugin support, conversation branch forking, and session history compaction.
* **Memory consolidation loop:** Summarizes long interactive threads into persistent retained context records across multi-turn terminal coding sessions.
* **Opt-out voice feature gate:** Compiles microphone capture via `libasound2-dev` by default and supports `--no-default-features` via `cargo build --release --package claurst`.
* **Containerized build toolchain:** Provisions `.devcontainer` environments with `gnupg2`, `libasound2-dev`, `libxdo-dev`, and `pkg-config` alongside persistent `Cargo` volumes.
* **Cross-channel distribution:** Delivers binaries through `install.sh`, `install.ps1`, `npm/`, `bun` global wrappers, and in-place `claurst upgrade --version`.
* **Editor and static web assets:** Bundles external editor glue in `editors/` and documentation assets inside `index.html` and `public/`.
* **Zero-telemetry copyleft boundary:** Disables outbound usage tracking by default, yet `Kuberwastaken/claurst` (`v0.2.1`) remains excluded under `GPL-3.0` copyleft.

```mermaid
flowchart LR
    Cli["claurst Binary (Rust / GPL-3.0)"] --> Spec["Behavior Spec (spec/)"]
    Cli --> Headless["-p stream-json / --json-schema"]
    Cli --> Prov["/connect / ANTHROPIC_API_KEY / Codex"]
    Cli --> Ux["TUI + Chat Fork + Memory Consolidation"]
    Cli --> Voice["Optional Voice (libasound2-dev)"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.1` (`2026-10-26`, pushed `2026-12-14`, `10,378` stars, `7,607` forks, `GPL-3.0`):** Entered beta status with stabilized multi-provider routing, plugin system, chat forking, memory consolidation, optional voice compilation (`--no-default-features`), and structured JSON/schema headless output.

---

## Application Settings, Keybindings, and Configuration Schema

* **Provider setup:** Uses `ANTHROPIC_API_KEY`, ChatGPT login, or interactive `/connect` inside the terminal UI.
* **Containerized dev setup:** Ships `.devcontainer` preinstalling `gnupg2`, `libasound2-dev`, `libxdo-dev`, and `pkg-config` with persistent Cargo volumes.
* **Packaging wrappers:** Publishes `npm/` and `bun` global installers alongside direct GitHub release downloads and Cargo source builds.
* **Zero-telemetry default:** Disables outbound usage analytics by default.

---

## Developer Workflow Analysis

1. **Install binary:** Operator installs via `install.sh`, `install.ps1`, `npm`/`bun`, or `cargo build --release --package claurst`.
2. **Authenticate provider:** Operator exports `ANTHROPIC_API_KEY` or configures a provider with `/connect`.
3. **Run interactive loop:** Developer pairs inside the TUI using plugins, chat forking, and memory consolidation.
4. **Automate headless checks:** CI runs `claurst -p --output-format json --json-schema schema.json` for deterministic output parsing.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (native Rust binary avoids Bun/Node.js runtime).
* **GitHub traction:** `10,378` stars and `7,607` forks on `Kuberwastaken/claurst` (`GPL-3.0`), release `v0.2.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft license risk (`GPL-3.0`):** Incompatible with Sharbh's `MIT` license allowlist; no code, prompt, template, or schema may enter Sharbh.
* **Plaintext env-var credentials:** Example flows rely on shell-exported `ANTHROPIC_API_KEY` values visible to child processes.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Default build requires Linux audio/input libs (`libasound2-dev`, `libxdo-dev`); experimental features remain rough in beta.

---

## Architectural Trade-offs and Limitations

* **Strict `GPL-3.0` boundary:** Strong copyleft blocks embedding or linking inside permissive `MIT`/`Apache-2.0` developer tools.
* **No ADE control plane:** Lacks CoW Git worktrees, deterministic `Refinery` merge queues, native GPU editor, and blind oracle verification.
* **High fork-to-star ratio (`7,607` forks):** Signals heavy community modification churn and fragmented security maintenance across clones.

---

## SWOT Analysis

* **Strengths:** Fast pure-Rust TUI, clean `stream-json` and `--json-schema` headless flags, optional `--no-default-features` audio stripping, zero telemetry, and `10,378` stars.
* **Weaknesses:** **`GPL-3.0` copyleft**, beta-stage rough edges, native audio build dependencies on default builds, and no CoW worktree or merge-queue runtime.
* **Opportunities:** Confirms user demand for pure-Rust coding agents with structured JSON schema output and zero telemetry inside Sharbh (`MIT`).
* **Threats:** Accidental clean-room contamination if contributors copy `spec/`, prompts, or Rust modules from a `GPL-3.0` repository.

---

## Competitive Positioning and TCO

| Dimension | Claurst (`v0.2.1`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **`GPL-3.0` (`Disqualified`)** | Clean-room `MIT` core |
| Headless contract | `stream-json` + `--json-schema` | `srx run --json` + `llguidance` grammar |
| Telemetry default | Zero telemetry | Zero telemetry, local `srx-audit.db` |
| Audio dependencies | Default-on (`libasound2-dev`) | Opt-in feature flag (`srx-voice`) |
| Credential storage | Env-var API keys | OS keyring + `ByoProxyInjected` |
| Code reuse status | Excluded strictly | First-party pure-Rust implementation |

* **Operational TCO:** Clean `MIT` licensing and opt-in voice dependencies eliminate legal compliance friction and headless CI build failures.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Privacy-first developer:** Wants a fast Rust terminal coding agent with zero outbound telemetry.
* **CI automation engineer:** Wants `-p --output-format json --json-schema` output for machine-checked branch gates.
* **Commercial / OSS maintainer:** Needs permissive `MIT` or `Apache-2.0` licensing without `GPL-3.0` obligations.
* **Switching costs:** Low for CLI concepts; Sharbh provides equivalent headless JSON output with strict `MIT` licensing.

---

## STRIDE Threat Model

| Category | Risk in Claurst (`v0.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | High fork count increases lookalike installer risk | Signed official binaries + checksums |
| **Tampering** | Accidental `GPL-3.0` code/prompt bleed | Clean-room boundary + license CI gate |
| **Repudiation** | Local chat fork history lacks signed receipts | `srx-audit.db` cryptographic wave trail |
| **Information Disclosure** | Env-var API keys leaked to subprocesses | Host-side `ByoProxyInjected` vault |
| **Denial of Service** | Unbounded plugin or voice-thread loops | Budget limits + opt-in voice crate |
| **Elevation of Privilege** | Third-party plugins run in agent host | Capability-scoped `WASI 0.3` + `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Copyleft code copied into Sharbh | License violation across core | High | `cargo deny` + PR review | Enforce `Disqualified` boundary; no reuse |
| Headless build fails without ALSA | Broken Linux CI builds | Medium | CI minimal-container test | Keep voice deps opt-in off by default |
| Free-text CI response breaks parser | Pipeline outage | Medium | Schema validation error | Constrain decoding via `llguidance` + schema |
| Env-var key printed in logs | Credential exposure | High | Redaction filter + scanner | Keep keys in OS keyring proxy only |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused Rust and terminal engineers plus CI builders who want zero-telemetry coding agents with schema-checked output. |
| **Positioning & Messaging** | Spec-driven Rust rewrite delivers interactive TUI chat forking, `/connect` multi-provider login, and `-p --json-schema` headless CI flags. |
| **Distribution & Acquisition Channels** | Viral `GPL-3.0` GitHub repository (`10,378` stars, `7,607` forks, `v0.2.1`), `claurst.kuber.studio`, `npm`/`bun` wrappers, and Cargo builds. |
| **Pricing, Packaging & Monetization** | Free `GPL-3.0` open-source project (`$0`); users supply `ANTHROPIC_API_KEY` or ChatGPT accounts (`Undisclosed` commercial backing). |
| **Sales Motion & Adoption Loop** | Developers install via `install.sh` or Cargo, test zero-telemetry TUI loops, and embed `stream-json` checks inside CI scripts. |
| **Ecosystem, Partnerships & Moats** | Public `spec/` behavior docs, `7,607` community forks, and multi-provider routing generate fast organic developer spread. |
| **Retention, Expansion & Risks** | `--json-schema` flags anchor CI use; `GPL-3.0` copyleft, default `libasound2-dev` Linux build failures, and fork drift block enterprises. |

### Sharbh Counter-GTM Playbook

* Eliminate `GPL-3.0` license exposure, fragmented `7,607`-fork drift, and default-on Linux `libasound2-dev` headless build failures from toolchains.
* Migrate `-p --json-schema` workflows into `MIT` `srx run --json` with `llguidance` grammar checks, opt-in `srx-voice`, and `ByoProxyInjected` keyring secrets (`ADR-0007`).
* Prove clean-room governance through `cargo deny` gates, zero telemetry, `srx-audit.db` wave receipts, and `Refinery` merge queues (`ADR-0005`).

---

## How Sharbh Surpasses or Uses This

### What Makes Claurst Effective Today

* Shows strong demand for a pure-Rust, zero-telemetry coding agent with `stream-json` and `--json-schema` headless CI modes.
* Offers ergonomic chat forking and optional voice stripping via Cargo features.

### How Sharbh Outperforms or Uses It

* **Permissive `MIT` clean-room core:** Delivers comparable native Rust performance, zero telemetry, and schema-constrained JSON output without `GPL-3.0` copyleft encumbrance (`AGENTS.md`).
* **Headless-safe default features:** Keeps audio and microphone dependencies opt-in rather than default-on so Linux servers and CI containers build cleanly.
* **Uniform `srx-sandbox` and `Refinery`:** Adds `Landlock`/`Seatbelt`/`Cedar` confinement, OS-keyring secrets, CoW worktrees, and deterministic merge queues (`ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* **`GPL-3.0` licensing** and any code, prompt, template, or `spec/` reuse from copyleft repositories.
* Default-on native audio libraries (`libasound2-dev`) in core CLI builds.
* Plaintext environment-variable API key workflows inside child processes.

---

## Primary Sources

* [Kuberwastaken/claurst Repository (GPL-3.0)](https://github.com/Kuberwastaken/claurst)
* [Claurst Project Site](https://claurst.kuber.studio/)
* [Kuberwastaken/claurst Releases](https://github.com/Kuberwastaken/claurst/releases)

---

## Cross-References

* [Claw Code Dossier](../claw-code/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [Copyleft ADEs Cluster](../copyleft-ades/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
