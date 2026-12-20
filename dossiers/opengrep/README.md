# OpenGrep

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [opengrep/opengrep](https://github.com/opengrep/opengrep)
* **Access & License:** **`LGPL-2.1`** open-source engine fork of Semgrep CE `v1.100.0` (exclude **`Semgrep Rules License v1.0`** packs).
* **Language / Stack:** OCaml core analysis engine, Python CLI wrapper, YAML rule syntax, and multi-language AST/taint parsers.
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenGrep** (Community SAST Engine & CLI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `opengrep/opengrep` | SPDX `LGPL-2.1` | release `v2.2.0` | stars `3,534` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenGrep is a community-governed SAST fork created after upstream licensing and feature restrictions split Semgrep CE from commercial editions.

* **Drop-in Semgrep rule syntax:** The engine executes existing open-source YAML rules without rewrite across more than 30 programming languages.
* **Cross-file taint and pattern rules:** OpenGrep keeps taint-mode data-flow analysis and multi-file pattern rules open under `LGPL-2.1`.
* **Standard `SARIF 2.1.0` output:** The CLI emits `SARIF 2.1.0`, JSON, and plain text for CI gates and local toolchains.
* **Rule-pack boundary:** The engine carries `LGPL-2.1`, but external rule registries may carry restricted licenses such as `Semgrep Rules License v1.0`.

```mermaid
flowchart LR
  Repo["Workspace Source Tree"] --> CLI["opengrep CLI (Out-of-Process)"]
  Rules["Permissive or First-Party YAML Rules"] --> CLI
  CLI --> SARIF["SARIF 2.1.0 / JSON Output"]
  SARIF --> Verify["srx-verify VerifyLane 2 (Bucket D)"]
```

---

## Surface Audit

| Surface | Status | Observed Capabilities & Notes |
| :--- | :--- | :--- |
| `CLI` | Supported | Primary interface; executes local and CI scans with YAML rules and outputs `SARIF 2.1.0`, JSON, or text. |
| `TUI` | Unsupported | No full-screen terminal UI ships; operators read CLI output or import SARIF files into another viewer. |
| `Desktop GUI` | Unsupported | No standalone desktop client ships. |
| `IDE` | Partial | Third-party hosts and extensions wrap the CLI; OpenGrep itself does not ship a first-party multi-IDE suite. |
| `Web` | Unsupported | No hosted SaaS workbench ships; teams upload `SARIF 2.1.0` output to Git hosts or external dashboards. |
| `Mobile` | Unsupported | No mobile app ships. |
| `Tablet` | Unsupported | No tablet interface ships. |
| `TV` | Unsupported | No TV client ships. |

---

## Architectural Trade-offs & Limitations

* **Copyleft engine license:** `LGPL-2.1` bars direct static linkage into Sharbh's `MIT` pure-Rust binary crates.
* **Mixed rule-pack licensing:** Users can accidentally download `Semgrep Rules License v1.0` packs that violate Sharbh's clean-room allowlist.
* **Runtime footprint:** OCaml core plus Python wrapper overhead runs slower than in-process Rust `ast-grep-core` checks in edit loops.
* **Fork maintenance risk:** Divergent upstream AST grammars and rule extensions require ongoing community maintenance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* It preserves open-source cross-file taint and pattern matching across 30+ languages without proprietary cloud lock-in.
* Native `SARIF 2.1.0` output integrates with CI security gates and third-party review tools.
* Drop-in YAML rule compatibility protects community investments in existing open security rules.

### How Sharbh Outperforms or Uses It

* **Out-of-process `VerifyLane 2` `Interop`:** `srx doctor` detects a user-installed `opengrep` binary and enables it as an optional external scanner.
* **Subprocess isolation:** `srx-verify` executes `opengrep` out-of-process with zero link dependency, which keeps Sharbh core crates strictly `MIT`.
* **Fast inner loop stays Rust:** `VerifyLane 0` runs linked `ast-grep-core` (`MIT`) in under 200 ms; OpenGrep runs only in async `VerifyLane 2`.
* **Deterministic ingestion:** `srx-verify` parses OpenGrep `SARIF 2.1.0` output as `Bucket D` candidates scoped by rule hash and `CoverageGap` status.
* **Rule license gate:** Sharbh verifies declared rule-pack licenses before execution and blocks `Semgrep Rules License v1.0` packs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never vendor, bundle, or statically link `LGPL-2.1` OpenGrep code inside Sharbh binaries.
* Never fetch, cache, or redistribute `Semgrep Rules License v1.0` rule packs.
* Never place Python/OCaml subprocess startup on the `<200 ms` `VerifyLane 0` edit path.
* Never require OpenGrep for core Sharbh operation; core local verification stays pure Rust.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
