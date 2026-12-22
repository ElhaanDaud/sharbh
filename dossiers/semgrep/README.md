# Semgrep CE / Pro

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [semgrep/semgrep](https://github.com/semgrep/semgrep)
* **Access & License:** **Split / Excluded Rules** — CE engine **`LGPL-2.1`**; Pro engine & Multimodal AI **Proprietary**; maintained rules **`Semgrep Rules License v1.0`** (blocks competing vendor packaging)
* **Language / Stack:** **OCaml** analysis engine + **Python** CLI wrapper + optional proprietary cloud (**`SARIF 2.1.0`** output)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Semgrep CE / Pro**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `semgrep/semgrep` | SPDX `LGPL-2.1` | release `v1.190.0` | stars `18,401` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `semgrep scan`, `semgrep ci`, `--sarif`, `--config` (`Python` + `OCaml`). |
| **TUI** | None | Terminal text, table, and `SARIF` outputs only. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | Official VS Code, JetBrains, and Vim/Neovim `LSP` plugins. |
| **Web** | Partial | Proprietary `Semgrep Cloud` dashboard for triage, Pro findings, and alerts. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI flags:** `semgrep scan --config <path> --sarif --output <file>` (avoids commercial login flags); `SEMGREP_APP_TOKEN` enables cloud mode.
* **Telemetry control:** `SEMGREP_SEND_METRICS=off` turns off outbound usage telemetry during offline scans.
* **Open fork:** `Opengrep` keeps unrestricted CLI reporting flags and open community rules after the `v1.100` split.
* **License quarantine:** Zero `LGPL-2.1` binaries and zero `Semgrep Rules License v1.0` packs may ship in Sharbh `MIT` releases.

---

## Core Concepts and Technical Mechanisms

`Semgrep` (`v1.190.0`, CE engine `LGPL-2.1`, rules `Semgrep Rules License v1.0`) combines `OCaml`/`Python` `AST` pattern checks with optional proprietary cross-file taint (`Pro`) and `SARIF 2.1.0` reports.

* **`OCaml` + `Python` core:** Parses code via `tree-sitter`-backed frontends into generic `AST`s inside an `OCaml` engine wrapped by `Python`.
* **Declarative `YAML` rules:** Matches structural anti-patterns with metavariables, ellipses, and constant propagation across languages.
* **Taint and dataflow tracking:** Traces untrusted sources to dangerous sinks (cross-file interprocedural mode requires proprietary `Pro`).
* **Standard `SARIF 2.1.0` output:** Writes machine-readable findings via `--sarif` for CI annotations and `srx-verify`.
* **Late-2024 license split:** Moved maintained rules to `Semgrep Rules License v1.0`, blocking competing devtool vendors from packaging them.
* **`Opengrep` community fork:** Consortium (`Orca Security`, `Endor Labs`, others) forked around `v1.100` to keep open rule/CLI terms.
* **Commercial-login gating:** Newer releases gated select experimental flags and enriched `JSON`/`SARIF` fields behind logins.
* **Curated registry packs:** Covers web, cloud, `IaC`, and agentic security classes for licensed users.
* **Diff-aware `semgrep ci`:** Scans PR diffs quickly when linked to `Semgrep Cloud`.
* **Out-of-process CLI wall:** Runs user-installed binary externally without linking `OCaml` libraries or bundling restricted rules.

```mermaid
flowchart LR
    User["User-Installed semgrep Binary (LGPL-2.1)"] --> Gate["srx-sandbox Out-of-Process Execution"]
    Rules["User-Provided Rules (No Bundled v1.0 Pack)"] --> Gate
    Gate --> Engine["OCaml AST / Taint Engine (v1.190.0)"]
    Engine --> SARIF["SARIF 2.1.0 Output"]
    SARIF --> Verify["srx-verify Ingestion"]
    Native["Sharbh Built-in: MIT ast-grep-core"] --> Verify
```

---

## Release Notes and Feature Evolution

* **Late-2024 license split + `Opengrep` fork:** Maintained rules moved to `Semgrep Rules License v1.0`; community consortium launched `Opengrep` (`v1.100` lineage).
* **`v1.190.0` (`18,390` stars, pushed `2026-12-18`):** Active `LGPL-2.1` CE release with `SARIF 2.1.0` output and `SEMGREP_SEND_METRICS=off`.
* **Sharbh intake status (verified `2026-12-20`):** Strict out-of-process **`Interop`** only; built-in Tier-0 scanning uses `MIT` `ast-grep-core`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `SEMGREP_SEND_METRICS=off` | Env var | Disables outbound telemetry | Always set in `srx-verify` |
| `semgrep scan --sarif` | CLI cmd | Emits `SARIF 2.1.0` report | Parsed as `UntrustedExternal` |
| `SEMGREP_APP_TOKEN` | Secret | Enables `Semgrep Cloud` CI | Never mandatory in Sharbh |
| `Semgrep Rules v1.0` | License | Excludes vendor packaging | Zero packs bundled in `srx` |
| `ast-grep-core` (`MIT`) | Built-in | Pure-Rust local `AST` rules | Zero login, offline default |

---

## Developer Workflow Analysis

1. **Run built-in `MIT` Tier-0:** `srx-verify` executes `ast-grep-core` locally with zero `OCaml`/`Python` or login gates.
2. **Detect optional binary:** `srx doctor` notes if a user installed `semgrep` externally.
3. **Run sandboxed offline:** `srx-verify` invokes `semgrep` with `SEMGREP_SEND_METRICS=off` inside `srx-sandbox`.
4. **Ingest `SARIF` safely:** Findings enter triage tagged `UntrustedExternal` with zero bundled `v1.0` rules.
5. **Respect license boundary:** Release archives stay free of `LGPL-2.1` engines and `Semgrep Rules License v1.0` packs.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v1.190.0` carries `18,390` GitHub stars with active commits pushed `2026-12-18`.
* **Measured runtime benchmarks:** Upstream publishes rule timings without Sharbh head-to-head comparisons against pure-Rust `ast-grep-core` (`Unmeasured` Rust scan p95).
* **License risk count:** `2` excluded license surfaces (`LGPL-2.1` engine + `Semgrep Rules License v1.0` rules) prohibit bundling in `MIT` releases.

---

## Security Posture, CVEs, and User Pain Points

* **Dual license trap:** Bundling the `LGPL-2.1` engine or `Semgrep Rules License v1.0` packs breaks Sharbh's `MIT` allowlist.
* **Commercial-platform creep:** Gating cross-file taint and `JSON`/`SARIF` fields behind logins sparked `Opengrep`.
* **Heavy `OCaml` + `Python` packaging:** Multi-runtime installs are brittle compared to one pure-Rust binary.
* **Telemetry default:** Must pass `SEMGREP_SEND_METRICS=off` explicitly for offline privacy.
* **Pro-only cross-file taint:** CE stays intraprocedural, missing cross-file flows sold in `Semgrep Pro`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.190.0` as of `2026-12-20`; dual-license contamination and login gating dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Large ecosystem (`18,390` stars, `v1.190.0`); expressive `YAML` `AST` rules; standard `SARIF 2.1.0` output; broad language support. |
| **Weaknesses** | Excluded `LGPL-2.1` + `Rules v1.0` licenses; commercial login gating; brittle `OCaml`/`Python` stack; Pro-only taint. |
| **Opportunities** | Let existing `Semgrep` users feed external `SARIF 2.1.0` into `srx-verify` alongside `MIT` `ast-grep-core` (`FF-VRF-002`). |
| **Threats** | Accidental bundling of `LGPL-2.1` or `Semgrep Rules License v1.0` rules violating Sharbh's `MIT` boundary. |

### Strategic Takeaways

* **SO:** Run user-installed `semgrep` sandboxed with `SEMGREP_SEND_METRICS=off` and ingest `SARIF 2.1.0` (`FF-VRF-002`).
* **WO:** Ship native pure-Rust `AST` security scanning built on `MIT` `ast-grep-core` with zero login gates (`ADR-0001`, `ADR-0002`).
* **ST:** Enforce strict license CI checks so zero `LGPL-2.1` binaries or `v1.0` rule packs enter releases (`ADR-0006`, `ADR-0007`).
* **WT:** Never gate local CLI, `JSON`, or `SARIF` output fields behind cloud logins (`ADR-0004`, `ADR-0005`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Semgrep CE` (`LGPL-2.1` `Interop`) | `Opengrep` (`LGPL-2.1` Fork) | `Sharbh ast-grep-core` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `LGPL-2.1` + `Rules v1.0` / Pro paid | Open community rules fork | `MIT` core (`$0`) | Clean `MIT` core |
| **Idle Footprint** | Heavy `OCaml` + `Python` CLI | Same `OCaml` + `Python` | Pure-Rust in-process | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs `SEMGREP_SEND_METRICS=off` | Offline friendly | Zero-telemetry default | Local-first |
| **CLI / `SARIF` Gating** | Select fields login-gated | Unrestricted flags | Full open `JSON`/`SARIF` | Zero login wall |
| **Sharbh Status** | Out-of-process `Interop` | External alternative | Built-in Tier-0 lane | Zero `v1.0` rules |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AppSec Engineer** | Run existing `YAML` rule packs. | Login gates + telemetry defaults. | Zero; run external `semgrep`. | Sandboxed `SARIF` ingest. |
| **OSS Maintainer** | Avoid copyleft/rule taint. | `Rules v1.0` blocks bundling. | Zero; use `MIT` `ast-grep-core`. | Clean `MIT` scanner. |
| **Rust Developer** | Get fast local `AST` lints. | `OCaml`/`Python` installs lag. | Zero; built-in Tier-0 lane. | Sub-second offline scan. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue rule pack slips into scan. | Explicit `--config` user path. | Reject bundled `Rules v1.0` packs. |
| **Tampering** | Crafted `SARIF` message tricks agent. | `UntrustedExternal` tag. | Verify fixes with deterministic tests. |
| **Repudiation** | Disputed scan skip or baseline. | Exit status / `SARIF` digest. | Record rule pack hash in receipt. |
| **Information Disclosure** | Usage telemetry leaves offline host. | `SEMGREP_SEND_METRICS=off`. | Also enforce `AirgapLocal` egress. |
| **Denial of Service** | Slow regex/rule stalls CI lane. | CLI rule timeout flags. | Enforce outer `srx-verify` timeout. |
| **Elevation of Privilege** | Vulnerable `Python` dep exploited. | Out-of-process `srx-sandbox`. | Keep zero `Python`/`OCaml` in `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Rules v1.0` pack bundled in `MIT`** | Critical | Low | License breach / legal risk | CI license scanner | Remove pack; keep external only. |
| **Telemetry sent in offline mode** | High | Medium | Metadata egress | Egress policy block | Always pass `SEMGREP_SEND_METRICS=off`. |
| **Missed cross-file taint in CE** | Medium | High | Uncaught multi-file vuln | Threat review | Pair with `srx-oracle` / SCA lanes. |
| **Login gate breaks CI `SARIF` field** | Medium | Medium | Broken parser schema | CI schema check | Prefer open `JSON`/`SARIF` formats. |
| **`OCaml`/`Python` install breakage** | Low | Medium | External scan fails | `srx doctor` probe | Keep `ast-grep-core` Tier-0 active. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec engineers, platform CI teams, and enterprise security leaders deploying multi-language `YAML` `AST` rules and `SARIF` gates (`18,401` stars). |
| **Positioning & Messaging** | Fast declarative code scanning (`v1.190.0`) bridging developer-friendly `YAML` rules locally with `Semgrep Pro` cross-file taint and `Semgrep Cloud`. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`semgrep/semgrep`), Python CLI (`semgrep scan` and `semgrep ci`), `Semgrep Cloud` web UI, plus VS Code, JetBrains, and Neovim `LSP` plugins. |
| **Pricing, Packaging & Monetization** | Open-core split: `LGPL-2.1` CE engine, `Semgrep Rules License v1.0` (blocks vendor packaging), and proprietary `Semgrep Pro`; commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Free CE local CLI adoption lands in developer CI pipelines, while cross-file taint, `SEMGREP_APP_TOKEN`, and login-gated `JSON`/`SARIF` fields drive Pro upsell. |
| **Ecosystem, Partnerships & Moats** | Rich `tree-sitter` rule registry across web, cloud, and `IaC` languages; late-2024 license changes triggered the competing `Opengrep` (`v1.100`) fork. |
| **Retention, Expansion & Risks** | Excluded `LGPL-2.1` and `Rules v1.0` licensing, `OCaml` plus `Python` weight, default telemetry (`SEMGREP_SEND_METRICS=off`), and login walls erode OSS trust. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Let `srx doctor` detect user-installed `semgrep`, execute it inside `srx-sandbox` with `SEMGREP_SEND_METRICS=off`, and ingest `SARIF 2.1.0` as `UntrustedExternal` (`FF-VRF-002`).
* **Zero-lock-in land-and-expand path:** Deliver zero-login, offline `Tier 0` structural scans in pure-Rust `MIT` `ast-grep-core` (`ADR-0001`, `ADR-0002`) with open `JSON` and `SARIF` outputs (`ADR-0004`, `ADR-0005`).
* **Boundary messaging:** Enforce strict CI license checks (`ADR-0006`, `ADR-0007`) so zero `LGPL-2.1` engines or `Semgrep Rules License v1.0` packs enter `MIT` Sharbh binaries.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature multi-language rule ecosystem and standard `SARIF 2.1.0` reports across web, cloud, and `IaC` codebases.

### How Sharbh Outperforms or Uses It

* **Strict out-of-process `Interop` only:** `srx doctor` detects a user-installed `semgrep` binary; `srx-verify` runs it sandboxed with `SEMGREP_SEND_METRICS=off` and ingests `SARIF 2.1.0`. Zero `LGPL-2.1` binaries and zero `Semgrep Rules License v1.0` packs are ever bundled (`ADR-0001`, `ADR-0006`, `FF-VRF-002`).
* **Native `MIT` Tier-0 scanner:** Ships first-party pure-Rust structural security rules built on `ast-grep-core` (`MIT`) with zero `OCaml`/`Python` dependency (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Zero login gates:** All Sharbh local checks run offline forever with unencumbered `JSON` and `SARIF 2.1.0` output (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling `LGPL-2.1` engines or `Semgrep Rules License v1.0` packs inside `MIT` release archives.
* Gating full CLI/`SARIF` diagnostic fields behind commercial cloud logins.
* Requiring `OCaml` and `Python` toolchains for fast local `AST` pattern checks.

---

## Primary Sources

* [semgrep/semgrep GitHub repository](https://github.com/semgrep/semgrep)
* [Semgrep Rules License v1.0 announcement](https://semgrep.dev/blog/2024/12/semgrep-community-edition-updates/)
* [Opengrep fork announcement (InfoQ)](https://www.infoq.com/news/2025/01/opengrep-semgrep-fork/)
* [Semgrep CLI documentation](https://semgrep.dev/docs/cli-reference)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.2)
* [CodeQL Dossier](../codeql/README.md)
* [SonarQube Dossier](../sonarqube/README.md)
* [Design Directory Index](../README.md)
