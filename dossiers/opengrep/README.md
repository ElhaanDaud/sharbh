# OpenGrep

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [opengrep/opengrep](https://github.com/opengrep/opengrep)
* **Access & License:** **`LGPL-2.1`** open-source engine fork of Semgrep CE `v1.100.0` (exclude **`Semgrep Rules License v1.0`** packs).
* **Language / Stack:** Pure **OCaml 5** analysis engine and CLI (Python CLI removed in `v2.0.0`), YAML rule syntax, and multi-language AST/taint parsers.
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenGrep** (Community SAST Engine & CLI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `opengrep/opengrep` | SPDX `LGPL-2.1` | release `v2.2.0` | stars `3,536` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Primary interface (`opengrep scan`); pure OCaml 5 binary in `v2.x` emitting `SARIF 2.1.0`, JSON, or tree text output. |
| **TUI** | None | No full-screen interactive terminal UI; terminal output renders progress bars and dataflow trees (`--skin legacy` fallback). |
| **Desktop GUI** | None | No standalone desktop application ships upstream. |
| **IDE** | Partial | Third-party editor integrations and LSP wrappers invoke the CLI; no official multi-IDE suite ships. |
| **Web** | None | No hosted SaaS dashboard ships; teams upload `SARIF 2.1.0` reports to Git hosts or external consoles. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV runtime surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Interfile taint mode (`--enable-interfile` / `interfile: true`):** Activates cross-file taint propagation across supported languages (`Python`, `PHP`, `Solidity`, `Dart`, `Bash`) inside `v2.x`.
* **Output skin selector (`--skin legacy`):** Switches `v2.x` tree-formatted dataflow traces back to legacy Semgrep-style terminal output for scripts.
* **Drop-in CI format flags (`--sarif`, `--json`):** Preserves schema compatibility with Semgrep CE YAML rules, JSON findings, and `SARIF 2.1.0` uploads.
* **Rule-pack license boundary:** External community registries (`opengrep/opengrep-rules`) stay distinct from restricted `Semgrep Rules License v1.0` packs, which Sharbh blocks.

---

## Core Concepts & Technical Mechanisms

OpenGrep is a multi-vendor consortium SAST fork of Semgrep CE `v1.100.0`, founded in early 2025 (with Endor Labs, Aikido Security, Orca Security, and peers) and rebuilt in `v2.0.0` as a pure OCaml 5 engine.

* **Pure OCaml 5 CLI (`v2.x`):** Eliminated the legacy Python wrapper from core execution, reducing runtime dependencies and using OCaml 5 multicore parallelism.
* **Drop-in Semgrep YAML rules:** Executes existing open-source `.yaml` / `.yml` pattern and taint rules across `30+` programming languages without rule rewrites.
* **Interfile taint analysis:** Tracks untrusted sources to sensitive sinks across file boundaries (`--enable-interfile` / `interfile: true`) under `LGPL-2.1`.
* **Modern language syntax coverage:** Updated parsers cover Python (`PEP 695`, `PEP 758`), Scala 3, TypeScript (`.mts`, `.cts`, Flow), `.NET` (`.ashx`, `.asmx`), PHP 8.5, Ruby, and Rust.
* **Memory & output optimization:** Improved dead-temporary reclamation and faster JSON/SARIF serialization on repositories with large finding counts.
* **Structured `SARIF 2.1.0` emission:** Emits standard `SARIF 2.1.0` locations, rule IDs, and dataflow traces consumed by `srx-verify` and CI code-scanning tabs.
* **Consortium governance:** Multi-vendor stewardship prevents single-vendor source-available license pivots on core taint analysis features.
* **Copyleft link boundary (`LGPL-2.1`):** Permits out-of-process CLI invocation while prohibiting static linking or source copying inside `MIT` Sharbh crates.
* **Rule-registry hygiene:** Separates `LGPL-2.1` engine execution from external rule packs, blocking `Semgrep Rules License v1.0` terms.
* **Lane separation:** Runs asynchronously in `VerifyLane 2` (`Bucket D`) while linked pure-Rust `ast-grep-core` handles `<200 ms` `VerifyLane 0` edits.

```mermaid
flowchart LR
    Repo["Workspace Source Tree"] --> Fast["VerifyLane 0: ast-grep-core (MIT, <200 ms)"]
    Repo --> Gate["Rule License Gate (Block Semgrep Rules v1.0)"]
    Gate --> CLI["opengrep v2.x CLI (Out-of-Process LGPL-2.1)"]
    CLI --> SARIF["SARIF 2.1.0 / JSON Output"]
    SARIF --> Verify["srx-verify VerifyLane 2 (Bucket D)"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.0` (verified `2026-12-20`, `3,534` stars):** Continues active `v2.x` iteration refining OCaml 5 interfile taint accuracy, parser coverage, and terminal traces.
* **`v2.0.0` (November 2026):** Landmark milestone that removed Python completely from the core CLI, ported orchestration to OCaml 5, added `--enable-interfile`, and introduced tree-style dataflow output.
* **Origin fork (early 2025):** Split from Semgrep CE `v1.100.0` under `LGPL-2.1` after commercial restrictions moved taint/interfile capabilities and rule packs out of permissive open access.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--enable-interfile` | CLI flag | Enables cross-file taint propagation | Opt-in in `VerifyLane 2` async scans |
| `--sarif` | CLI flag | Emits `SARIF 2.1.0` findings | Parsed as `Bucket D` candidates in `srx-verify` |
| `--skin legacy` | CLI flag | Restores legacy text output format | Not used; Sharbh consumes structured SARIF |
| `interfile: true` | YAML rule key | Opts rule into cross-file taint graph | Scoped by rule hash and license check |
| Rule registry path | CLI / config | Selects local or community YAML rules | Allowlisted; blocks `Semgrep Rules License v1.0` |
| `--config` offline dir | CLI flag | Uses pinned local rule directory | Enforced under `AirgapLocal` mode |

---

## Developer Workflow Analysis

1. **Fast inner loop:** Developer edits code; `srx-verify` runs in-process pure-Rust `ast-grep-core` (`VerifyLane 0`) in `<200 ms` with zero subprocess cost.
2. **External binary probe:** `srx doctor` locates a user-installed `opengrep` binary without bundling `LGPL-2.1` code.
3. **Rule license verification:** Before spawning `opengrep`, Sharbh checks declared rule-pack SPDX headers and rejects `Semgrep Rules License v1.0` packs.
4. **Sandboxed async scan & ingest:** `srx-verify` runs `opengrep` out-of-process inside `srx-sandbox` (`VerifyLane 2`), parses `SARIF 2.1.0`, and tags findings with rule hash and `CoverageGap` status.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,534` GitHub stars on `opengrep/opengrep`, release `v2.2.0`, pushed `2026-12-18`, SPDX `LGPL-2.1`.
* **Language breadth:** Supports `30+` languages with interfile taint expanding across `Python`, `PHP`, `Solidity`, `Dart`, and `Bash`.
* **Scan speed & RSS:** Upstream `v2.0.0` notes faster OCaml 5 multicore scans and lower output overhead versus legacy Python CLI; exact milliseconds and RSS inside Sharbh `VerifyLane 2` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Copyleft & rule-pack risk:** Engine is `LGPL-2.1` (out-of-process only); mixing restricted `Semgrep Rules License v1.0` packs creates compliance violations.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `opengrep/opengrep` as of `2026-12-20`; track OCaml parser DoS bugs and untrusted rule-fetching exposure.
* **Fork divergence (pain point):** Diverging AST grammars and rule extensions relative to upstream Semgrep require ongoing multi-vendor synchronization.
* **Subprocess latency (pain point):** Even after removing Python in `v2.0.0`, full interfile taint runs are too slow for synchronous `<200 ms` edit-loop feedback.
* **Network rule auto-fetch (pain point):** Passing remote registry identifiers conflicts with `AirgapLocal` unless pinned to offline rule directories.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Multi-vendor consortium `LGPL-2.1` engine; Python removed in `v2.0.0` (pure OCaml 5); free interfile taint analysis; drop-in Semgrep YAML + `SARIF 2.1.0` compatibility across `30+` languages. |
| **Weaknesses** | `LGPL-2.1` prevents static linking into `MIT` Sharbh binaries; external rule-pack license traps (`Semgrep Rules License v1.0`); interfile language coverage still expanding; slower than linked Rust `ast-grep-core`. |
| **Opportunities** | Clean out-of-process `VerifyLane 2` `Interop` lets security-focused teams get deep taint analysis without bloating Sharbh's core `MIT` bundle. |
| **Threats** | Rule-pack ecosystem fragmentation or vendor consortium drift; AST grammar skew between OpenGrep and commercial Semgrep rules. |

### Strategic Takeaways

* **SO:** Offer zero-friction `srx doctor` detection for user-installed `opengrep` v2 binaries feeding `VerifyLane 2` via `SARIF 2.1.0`.
* **WO:** Keep `<200 ms` inner-loop checks pure Rust (`ast-grep-core`) while reserving OpenGrep strictly for async cross-file taint scans.
* **ST:** Gate every external rule pack behind an SPDX license verifier that blocks `Semgrep Rules License v1.0`.
* **WT:** Never vendor, bundle, or statically link `LGPL-2.1` OpenGrep code inside Sharbh releases.

---

## Competitive Positioning and TCO

| Dimension | `OpenGrep` (`v2.2.0`) | Commercial `Semgrep` | `ast-grep-core` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `LGPL-2.1` (`$0`) | Source-available / SaaS | `MIT` (`$0`) | `MIT` core + optional `Interop` |
| **Idle Footprint** | On-demand OCaml 5 CLI | Python/OCaml + cloud | In-process Rust library | `<200 ms` Rust + async Lane 2 |
| **Offline / Air-Gap** | Full offline with local rules | Cloud registry default | Fully offline | `AirgapLocal` + pinned local rules |
| **Extensibility** | Semgrep YAML + interfile taint | Proprietary Pro rules | Tree-sitter YAML/Rust | Unified `SARIF 2.1.0` `Bucket D` |
| **Governance / Lock-In** | Multi-vendor consortium | Single commercial vendor | Permissive OSS | Zero copyleft lock-in |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AppSec Engineer** | Run cross-file taint scans without single-vendor SaaS lock-in. | Commercial Semgrep rule/feature licensing splits. | Low; drop-in YAML and `SARIF 2.1.0` compatibility. | Automated `srx-verify` `VerifyLane 2` integration + license guard. |
| **Developer** | Catch structural bugs instantaneously while typing. | Subprocess SAST scanners stall edit loops. | Zero; `ast-grep-core` runs natively in Rust. | Dual-lane model (`ast-grep-core` fast + OpenGrep deep). |
| **Compliance Lead** | Prove no restricted rule packs enter CI or builds. | Accidental pulls of `Semgrep Rules License v1.0`. | Moderate; auditing rule directories manually. | Automated pre-run rule license allowlist gate. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo ships fake rule registry URL. | Local pinned rule directories required offline. | Default CLI allows remote config flags if unguarded. |
| **Tampering** | Untrusted PR disables rules via `nosemgrep` comments. | Inline suppressions appear in diffs. | Needs `TrustRank::RepoUnverified` audit visibility. |
| **Repudiation** | Scan skipped or downgraded with no signed record. | `SARIF 2.1.0` captures tool version and rules. | Needs `srx-audit.db` receipt linking rule hash. |
| **Information Disclosure** | Remote config fetch leaks repo context or rules. | Pure OCaml binary runs locally without SaaS login. | Block egress inside `srx-sandbox` under `AirgapLocal`. |
| **Denial of Service** | Pathological regex or interfile graph stalls CI. | `v2.x` improved dead-temporary memory handling. | Needs wall-clock timeout and memory cap per Lane 2 run. |
| **Elevation of Privilege** | Parser vulnerability executes code in untrusted repo. | Memory-safe OCaml 5 engine reduces C memory bugs. | Run out-of-process inside `srx-sandbox` with no secrets. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Accidental `Semgrep Rules v1.0` load** | High | Medium | License policy breach | Pre-run SPDX rule gate | Block pack; require permissive/first-party rules. |
| **Interfile taint timeout on monorepo** | Medium | Medium | Delayed `VerifyLane 2` report | Worker watchdog timeout | Cancel cleanly; record `CoverageGap` receipt. |
| **Untrusted `nosemgrep` suppression** | High | Medium | Hidden vulnerability in PR | `srx-verify` diff audit | Flag suppression as `RepoUnverified` warning. |
| **Missing `opengrep` binary on host** | Low | High | Skips optional Lane 2 engine | `srx doctor` check | Continue cleanly with native `ast-grep-core`. |
| **Rule syntax drift from Semgrep** | Low | Medium | Parse warning on edge rule | CLI exit code / SARIF log | Pin rule pack revision alongside OpenGrep version. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec engineers, compliance leads, and DevSecOps teams migrating off commercial Semgrep for open cross-file taint scanning. |
| **Positioning & Messaging** | Multi-vendor `LGPL-2.1` pure OCaml 5 SAST fork (`v2.2.0`, `3,536` stars) preserving Semgrep YAML rules and interfile taint without Python. |
| **Distribution & Acquisition Channels** | GitHub (`opengrep/opengrep`), `opengrep.dev`, `opengrep/opengrep-rules`, consortium promotion by Endor Labs, Aikido, and Orca Security, and CI SARIF uploads. |
| **Pricing, Packaging & Monetization** | `$0` `LGPL-2.1` CLI engine; vendor members monetize separate commercial AppSec platforms whose revenues remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Drop-in `opengrep scan --sarif --enable-interfile` replaces Semgrep CE CI steps with zero rule rewrites across `30+` languages. |
| **Ecosystem, Partnerships & Moats** | Consortium governance prevents single-vendor source-available pivots while `SARIF 2.1.0` and `opengrep-rules` preserve existing AppSec rule investments. |
| **Retention, Expansion & Risks** | `LGPL-2.1` blocks static linking in `MIT` tools, `Semgrep Rules License v1.0` traps risk compliance, and subprocess scan speed (`Unmeasured`) stalls edit loops. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Detect user-installed `opengrep` via `srx doctor` as an optional out-of-process `VerifyLane 2` (`Bucket D`) scanner inside `srx-sandbox`, keeping Sharbh core strictly `MIT`.
* **Zero-lock-in expansion path:** Pair `<200 ms` pure-Rust `ast-grep-core` (`VerifyLane 0`) on every edit with async `SARIF 2.1.0` OpenGrep ingestion tagged by rule hash and `CoverageGap`, blocking `Semgrep Rules License v1.0` packs before launch.
* **Boundary messaging:** AppSec teams keep existing community YAML rules and interfile taint scans without forcing `LGPL-2.1` dependencies or slow subprocesses onto inner coding loops.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenGrep Effective Today

* Preserves open-source cross-file taint and pattern matching across `30+` languages under `LGPL-2.1`, with Python removed completely in `v2.0.0`.
* Drop-in Semgrep YAML rule compatibility and standard `SARIF 2.1.0` output protect existing AppSec investments.

### How Sharbh Outperforms or Uses It

* **Out-of-process `VerifyLane 2` `Interop`:** `srx doctor` detects a user-installed `opengrep` binary and executes it out-of-process inside `srx-sandbox` with zero link dependency, keeping Sharbh core strictly `MIT`.
* **Pure-Rust fast path (`VerifyLane 0`):** Keeps linked `ast-grep-core` (`MIT`) on the `<200 ms` inner edit loop while OpenGrep handles deeper async taint scans.
* **Deterministic ingestion & rule license gate:** Parses `SARIF 2.1.0` as `Bucket D` candidates scoped by rule hash and `CoverageGap` status, and blocks `Semgrep Rules License v1.0` packs before execution.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never vendor, bundle, or statically link `LGPL-2.1` OpenGrep code inside Sharbh binaries.
* Never fetch, cache, or redistribute `Semgrep Rules License v1.0` rule packs.
* Never place external subprocess startup on the `<200 ms` `VerifyLane 0` edit path.

---

## Primary Sources

* [opengrep/opengrep GitHub repository](https://github.com/opengrep/opengrep)
* [OpenGrep Official Website](https://opengrep.dev/)
* [opengrep/opengrep-rules Community Rules Repository](https://github.com/opengrep/opengrep-rules)
* [OpenGrep Releases (`v2.2.0`)](https://github.com/opengrep/opengrep/releases)

---

## Cross-References

* [ast-grep-core Dossier](../ast-grep-core/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
