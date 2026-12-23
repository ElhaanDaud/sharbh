# Nushell

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [nushell/nushell](https://github.com/nushell/nushell) *(`www.nushell.sh`)*
* **Access & License:** Open-source, **MIT** (`LICENSE`)
* **Language / Stack:** **Rust** structured-data shell workspace (`Cargo.toml`, `crates/nu-cli`, `crates/nu-engine`, `crates/nu-command`, `crates/nu-lsp`, `crates/nu-dap`, `crates/nu-tui`, `crates/nu_plugin_polars`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nushell** (`nushell/nushell`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nushell/nushell` | SPDX `MIT` | release `0.118.0` | stars `41,379` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nu` structured shell binary (`crates/nu-cli`, `crates/nu-command`) plus `cargo-binstall` metadata. |
| **TUI** | Partial | Ships `crates/nu-explore` and `crates/nu-tui` interactive data exploration views. |
| **Desktop GUI** | None | Runs inside terminals and IDE integrated shells. |
| **IDE** | Full | Includes first-party `crates/nu-lsp` (language server) and `crates/nu-dap` (debug adapter protocol) crates. |
| **Web** | None | Documentation portal at `www.nushell.sh`. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **First-class plugin ecosystem:** Workspace ships `nu_plugin_custom_values`, `nu_plugin_example`, `nu_plugin_formats`, `nu_plugin_gstat`, `nu_plugin_inc`, `nu_plugin_polars`, `nu_plugin_query`, and `nu_plugin_stress_internals`.
* **Built-in LSP & DAP:** Few shells ship native `crates/nu-lsp` and `crates/nu-dap` alongside `crates/nu-json` and `crates/nu-derive-value`.
* **Prebuilt install metadata:** `Cargo.toml` defines `[package.metadata.binstall]` overrides for `tgz` and Windows `zip` archives (`0.118.1` on `main`, `0.118.0` release tag).
* **Experimental feature crate:** Isolates evolving language features behind `crates/nu-experimental`.

---

## Core Concepts and Technical Mechanisms

* **Typed structured pipelines:** Passes typed tables, records, lists, and binary streams between commands instead of fragile whitespace-delimited text.
* **Modular compiler/engine crates:** Splits `nu-cmd-lang`, `nu-cmd-base`, `nu-cmd-extra`, `nu-cmd-plugin`, `nu-config`, `nu-color-config`, `nu-engine`, `nu-command`, and `nu-cli`.
* **Dataframe integration (`nu_plugin_polars`):** Brings columnar Polars table analytics directly into shell pipelines via the plugin protocol.
* **Integrated Git status plugin (`nu_plugin_gstat`):** Exposes repository state as structured records for prompt and scripting workflows.
* **Interactive explorer (`nu-explore`, `nu-tui`):** Lets engineers inspect nested JSON, YAML, TOML, and SQL query outputs without leaving the terminal.
* **Why Sharbh uses it as Interop:** Sharbh keeps POSIX-compatible shell execution and pure-Rust `srx-xtask` automation as defaults, while letting operators run `nu` as an optional user shell or sandboxed `Interop` pipeline tool inside `srx-term`.

```mermaid
flowchart LR
    User["Operator Terminal (srx-term)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Nu["nu 0.118.0 (MIT Rust Shell)"]
    Nu --> Pipe["Typed Pipelines (nu-engine / nu-command)"]
    Pipe --> Ext["Plugins (polars / gstat / query) + LSP/DAP"]
```

---

## Release Notes and Feature Evolution

* **`0.118.0` (`2026-12-19`, pushed `2026-12-23`, `41,378` stars, `MIT`):** Active pre-`1.0` release cadence (`main` manifest already tracks `0.118.1`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace crates (`Cargo.toml`):** `nu-cli`, `nu-cmd-base`, `nu-cmd-extra`, `nu-cmd-lang`, `nu-cmd-plugin`, `nu-color-config`, `nu-config`, `nu-command`, `nu-dap`, `nu-derive-value`, `nu-engine`, `nu-experimental`, `nu-explore`, `nu-json`, `nu-lsp`, `nu-tui`, plus `8` `nu_plugin_*` crates.
* **Packaging metadata:** `[package.metadata.binstall]` and `[package.metadata.winresource]` (`FileVersion = "0.118.1"`).
* **License:** `MIT` (`Copyright (c) 2019 - 2025/2026 The Nushell Project Developers`).

---

## Developer Workflow Analysis

1. **Launch inside `srx-term`:** Operator selects `nu` as their interactive shell inside Sharbh's terminal emulator.
2. **Run structured queries:** Inspects JSON/YAML/Git outputs using typed filters and `nu_plugin_polars` / `nu_plugin_gstat`.
3. **Debug scripts cleanly:** Uses `crates/nu-lsp` and `crates/nu-dap` for IDE authoring of Nushell scripts.
4. **Keep repo automation portable:** Uses `cargo xtask` inside Sharbh rather than requiring contributors to install `nu` (`0.118.x`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `41,378` stars on `nushell/nushell` (`MIT`), release `0.118.0` (`main` at `0.118.1`).
* **Startup / pipeline benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Pre-`1.0` breaking script churn:** Monthly `0.x` releases (`0.118.0`) break legacy Nushell scripts more often than POSIX `sh`.
* **External plugin trust boundary:** `nu_plugin_*` executables communicate over structured IPC outside the main binary; untrusted repos must not register auto-loaded plugins.
* **Non-POSIX incompatibility:** Copy-pasted Bash/POSIX commands fail in `nu`, which confuses autonomous coding agents unless explicitly aware of shell dialect.
* **User pain points:** Steep dialect mismatch for agents expecting POSIX; large binary size when bundling `polars` and extra command crates.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`41,378` stars), pure-Rust structured pipelines, built-in `nu-lsp` + `nu-dap` + `nu-tui`, and `nu_plugin_polars` analytics.
* **Weaknesses:** Pre-`1.0` (`0.118.0`) syntax churn; non-POSIX dialect breaks standard agent shell snippets; large multi-crate build footprint.
* **Opportunities:** Great optional interactive shell inside `srx-term` and strong UX reference for structured tool outputs in Sharbh.
* **Threats:** Standard POSIX shells (`zsh`, `bash`) and `atuin` keep broad compatibility across CI and LLM training data.

---

## Competitive Positioning and TCO

| Dimension | Nushell (`0.118.0`) | Sharbh Terminal + `srx-xtask` (`MIT`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Pipeline model | Typed tables/records (`nu-engine`) | Structured `MCP` JSON + POSIX shell |
| Script stability | Pre-`1.0` (`0.118.x` monthly churn) | Compiled Rust `crates/srx-xtask` |
| IDE tooling | `nu-lsp` + `nu-dap` | Native IDE/LSP/DAP integration |
| Agent compatibility | Non-POSIX dialect | POSIX default + optional `nu` `Interop` |
| Role in Sharbh | Optional user shell `Interop` | Core terminal host & automation |

* **Operational TCO:** Supporting `nu` as an optional shell delights power users without forcing non-POSIX breakage into Sharbh's CI or default agent tool calls.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Power-user engineer:** Wants typed JSON/YAML/CSV/SQL pipelines and `nu-explore` table inspection directly inside `srx-term`.
* **Data operator:** Wants `nu_plugin_polars` and `nu_plugin_query` for quick local log and dataset exploration.
* **Automation team:** Wants predictable POSIX or typed `cargo xtask` scripts that do not break across `0.118.x` shell updates.
* **Switching costs:** Moderate for teams rewriting Bash scripts into Nushell; zero for Sharbh core because `nu` stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Nushell (`0.118.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Repo registers malicious `nu_plugin_*` binary | Never auto-load plugins from untrusted repos |
| **Tampering** | Agent emits Bash syntax misinterpreted by `nu` | Tag active shell dialect explicitly in agent prompts |
| **Repudiation** | Ad-hoc plugin pipeline hides transformed output | Log command + plugin ID in `srx-audit.db` |
| **Information Disclosure** | `nu` config/history stores secret env literals | Scrub env vars and redact history |
| **Denial of Service** | `nu_plugin_polars` loads huge file into RAM | Apply memory caps inside `srx-sandbox` |
| **Elevation of Privilege** | Plugin IPC executes arbitrary host commands | Run untrusted `nu` scripts inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent runs Bash command in `nu` session | Syntax/runtime failure | Medium | Exit code | Expose shell dialect; run POSIX for agent cmds |
| Pre-`1.0` `nu` upgrade breaks user script | Broken local helper | Low | Script exit error | Pin `nu` version or migrate to `cargo xtask` |
| Untrusted repo drops auto-loaded plugin | Arbitrary code exec | High | Plugin policy | Block repo-defined plugin registration |
| `polars` plugin OOM on giant CSV | Shell crash | Low | Process exit status | Run heavy data queries under memory limits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power-user engineers, DevOps operators, and data analysts tired of brittle `awk`/`sed`/`jq` text pipelines in terminal workflows. |
| **Positioning & Messaging** | Markets a new type of Rust shell (`www.nushell.sh`, `0.118.0`) treating files, JSON, Git status, and API responses as typed tables under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `nushell/nushell` (`41,378` stars, `0.118.0`), `cargo-binstall`, Homebrew, winget, OS packages, and `nu_plugin_*` crates. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source shell and plugin workspace (`$0`). Commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Community-driven bottom-up PLG adoption via crisp structured-data demos, cross-OS parity, and `nu-lsp` / `nu-dap` IDE polish. |
| **Ecosystem, Partnerships & Moats** | Growing `nu_plugin_*` ecosystem (`polars`, `gstat`, `query`, `formats`), built-in `nu-explore` TUI, and strong Rust community governance. |
| **Retention, Expansion & Risks** | Pre-`1.0` (`0.118.0`) breaking changes and non-POSIX incompatibility slow universal team and coding-agent adoption compared to Bash/Zsh. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support `nu` cleanly as a first-class user-selectable shell inside `srx-term` while keeping POSIX default for autonomous agent commands.
* **Zero-lock-in land-and-expand path:** Borrow Nushell's structured-data clarity inside Sharbh `MCP` responses and `srx-tui` tables while recording commands in `srx-audit.db`.
* **Boundary messaging:** Block untrusted repo-defined `nu_plugin_*` auto-registration and keep Sharbh's own automation in typed `cargo xtask` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Nushell Effective Today

* Reimagines the shell in pure `MIT` Rust (`41,378` stars, `0.118.0`) with typed structured pipelines, `nu-lsp`, `nu-dap`, `nu-explore`, and `nu_plugin_polars` analytics.

### How Sharbh Outperforms or Uses It

* **Optional `srx-term` shell `Interop`:** Lets operators use `nu` interactively while keeping agent execution predictable via explicit shell-dialect tagging and POSIX defaults.
* **Typed pure-Rust automation:** Uses `crates/srx-xtask` for repository tooling so contributors never hit `0.118.x` shell churn.
* **Plugin isolation:** Blocks untrusted repositories from registering `nu_plugin_*` executables automatically.

### Structural Weaknesses Sharbh Refuses to Inherit

* Assuming coding agents handle non-POSIX shell syntax reliably without dialect separation.
* Shipping pre-`1.0` shell scripting as the required foundation for repo CI.
* Auto-loading external shell plugins from untrusted directories.

---

## Primary Sources

* [nushell/nushell Repository (MIT)](https://github.com/nushell/nushell)
* [Nushell Official Website](https://www.nushell.sh/)
* [Nushell `Cargo.toml`](https://github.com/nushell/nushell/blob/main/Cargo.toml)

---

## Cross-References

* [Atuin Dossier](../atuin/README.md)
* [ripgrep Dossier](../ripgrep/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
