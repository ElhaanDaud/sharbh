# jq

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [jqlang/jq](https://github.com/jqlang/jq) *(`jqlang.org`)*
* **Access & License:** Open-source, **MIT** code (`COPYING`; `docs/` licensed `CC-BY-3.0`; GitHub SPDX returns `NOASSERTION` due to mixed doc notice)
* **Language / Stack:** **C** (`configure.ac` / `Makefile.am`) command-line JSON processor and `libjq` library
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **jq** (`jqlang/jq`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jqlang/jq` | SPDX `NOASSERTION` | release `jq-1.8.2` | stars `36,664` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `jq` C binary (`src/`) across Linux, macOS, and Windows (incl. `windows/arm64` and Docker `arm/v7` in `jq-1.8.2`). |
| **TUI** | None | Pipe-oriented filter CLI only. |
| **Desktop GUI** | None | Headless CLI and `libjq` C library. |
| **IDE** | Partial | Widely invoked from shell scripts, CI pipelines, and terminal agent loops. |
| **Web** | None | No built-in web UI (community playgrounds exist). |
| **Mobile** | None | Repo contains `compile-ios.sh` build helper only. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `stedolan/jq` redirects cleanly to `jqlang/jq` on GitHub.
* **Mixed code/docs license (`COPYING`):** Source code is `MIT` (Copyright 2012 Stephen Dolan), while `docs/` is `CC-BY-3.0` — explaining GitHub's `NOASSERTION` SPDX result.
* **Major `2026` CVE batch (`jq-1.8.2`):** Fixes `CVE-2026-32316` (heap buffer overflow in `jvp_string_append`/`jvp_string_copy_replace_bad`), `CVE-2026-33947` (path-depth stack overflow in `jv_setpath`/`jv_getpath`/`jv_delpaths`), `CVE-2026-33948` (NUL truncation in JSON parser), `CVE-2026-39956` (`_strindices` missing type checks), and `CVE-2026-39979`.
* **Prior heap UAF fix (`jq-1.8.1`):** Fixes `CVE-2025-49014` (heap use-after-free in `f_strftime` / `f_strflocaltime`).

---

## Core Concepts and Technical Mechanisms

* **Streaming functional JSON filter DSL:** Evaluates composable generators, pipes, array/object constructors, and conditionals over JSON streams via a custom bytecode VM (`libjq`).
* **C memory-managed `jv` value runtime:** Implements reference-counted JSON values in C — the exact root cause of repeated heap overflow, stack overflow, and UAF CVEs (`jq-1.8.1` to `jq-1.8.2`).
* **Path-depth and mutation primitives:** Implements `jv_setpath`, `jv_getpath`, and `jv_delpaths` for nested document traversal and updates (`CVE-2026-33947` added path-depth caps).
* **String repair and parser bounds:** Fixes NUL byte truncation (`CVE-2026-33948`) and heap buffer overflows inside `jvp_string_append` and `jvp_string_copy_replace_bad` (`CVE-2026-32316`).
* **Builtin type validation:** Guards `_strindices` against missing type checks (`CVE-2026-39956`) and patches `f_strftime` / `f_strflocaltime` heap UAF paths (`CVE-2025-49014`).
* **Embedded `libjq` ABI:** Exposes `libjq.pc.in` for C/C++ and foreign-function bindings, pulling C build and security maintenance into host applications.
* **Autotools and vendored build:** Uses `configure.ac`, `Makefile.am`, `vendor/`, and `.gitmodules`, adding supply-chain review overhead across releases.
* **Cross-platform release matrix:** Ships `src/` C binaries across Linux, macOS, and Windows (including `windows/arm64` and Docker `arm/v7` in `jq-1.8.2`) plus `compile-ios.sh`.
* **Mixed licensing layout (`COPYING`):** Licenses code under `MIT` and `docs/` under `CC-BY-3.0`, causing GitHub SPDX detection to emit `NOASSERTION`.
* **Why Sharbh supersedes `jq`:** Sharbh parses, validates, and transforms JSON, YAML, and TOML natively in memory-safe pure Rust (`serde_json`, `srx-xtask`, bounded recursion depth) with zero C `libjq` exposure and zero subprocess spawning.

```mermaid
flowchart LR
    Payload["Untrusted JSON / YAML / TOML"] --> Safe["Pure-Rust Bounded Parser (MIT)"]
    Safe --> Query["Typed Filter / Schema Guard"]
    Query --> Out["Bounded Output (Zero libjq C)"]
```

---

## Release Notes and Feature Evolution

* **`jq-1.8.2` (`2026-06-20`, pushed `2026-12-22`, `36,663` stars, `MIT` code / `CC-BY-3.0` docs):** Patches `CVE-2026-32316`, `CVE-2026-33947`, `CVE-2026-33948`, `CVE-2026-39956`, and `CVE-2026-39979`; adds Windows `arm64` and Docker `arm/v7` builds.
* **`jq-1.8.1` (`2025-07-01`):** Patches `CVE-2025-49014` (heap use-after-free in `f_strftime` and `f_strflocaltime`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Build manifest (`configure.ac`):** `AC_INIT([jq],[jq_version],[https://github.com/jqlang/jq/issues],[jq],[https://jqlang.org])`.
* **License (`COPYING`):** `MIT` for code; `CC-BY-3.0` for `docs/`.
* **Artifacts:** Ships `libjq.pc.in`, `jq.1.prebuilt`, `jq.spec`, `KEYS`, `sig/`, and `SECURITY.md`.

---

## Developer Workflow Analysis

1. **Query natively in pure Rust:** Replace `jq` shell-outs inside Sharbh tools and automation with bounded pure-Rust JSON/YAML/TOML parsing.
2. **Enforce depth & size bounds:** Cap JSON nesting depth, byte size, and string expansion (preventing `CVE-2026-33947`/`CVE-2026-32316` classes).
3. **Alert on `< jq-1.8.2`:** Flag outdated external `jq` binaries inside CI environments or user scripts running on untrusted payloads.
4. **Never link `libjq` C code:** Keep Sharbh free of C JSON runtimes and autotools sub-builds.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `36,663` stars and `2,043` forks on `jqlang/jq` (`MIT` code), release `jq-1.8.2`.
* **Transform benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Recurring C memory-safety CVEs (`jq-1.8.1`–`jq-1.8.2`):** Six CVEs across two consecutive releases — heap buffer overflow, heap UAF, stack overflow, NUL truncation, and missing runtime type checks — prove the risk of running untrusted JSON/filters through C `libjq`.
* **DoS via crafted filter expressions:** Unbounded recursive filters or massive cartesian expansions can exhaust RAM/CPU even on valid small inputs.
* **Shell-quoting friction:** Passing complex `jq` filters and `--arg` parameters across shell wrappers creates frequent quoting and injection bugs.
* **User pain points:** JSON-only (requires separate `yq` for YAML/TOML); obtuse error messages; legacy autotools build toolchain.

---

## SWOT Analysis

* **Strengths:** Universal CLI muscle memory (`36,663` stars, `MIT` code), concise filter DSL, zero runtime deps once compiled, and active `jqlang` security maintenance (`jq-1.8.2`).
* **Weaknesses:** Written in manual-memory C (`6` CVEs across `jq-1.8.1`–`jq-1.8.2`); JSON-only; shell-quoting fragility; autotools build stack.
* **Opportunities:** Sharbh replaces subprocess `jq` calls with safe, bounded pure-Rust JSON/YAML/TOML queries directly inside `srx` and `srx-xtask`.
* **Threats:** Pure-Rust JSON/YAML tools (`jaq`, `serde_json`, `nushell`) progressively replace C `jq` in modern pipelines.

---

## Competitive Positioning and TCO

| Dimension | jq (`jq-1.8.2`) | Sharbh Query (`srx` / Pure Rust) |
| --- | --- | --- |
| Primary license | `MIT` code / `CC-BY-3.0` docs | Clean-room `MIT` core |
| Implementation | C (`libjq` / autotools) | Safe pure Rust (`Edition 2024`) |
| Memory safety | `6` CVEs (`1.8.1`–`1.8.2`) | Memory-safe + bounded depth |
| Formats | JSON only | JSON, YAML, TOML |
| Invocation | External CLI subprocess | In-process library call |
| NUL / depth safety | Patched in `jq-1.8.2` | Enforced structurally by default |

* **Operational TCO:** Eliminates patching C `jq` binaries, debugging cross-shell quoting bugs, and chaining separate JSON/YAML/TOML CLIs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants fast, reliable extraction and formatting of structured JSON/YAML/TOML payloads without shell-quoting pain.
* **CI operator:** Wants bounded, memory-safe parsing inside `cargo xtask` with zero external binary drift.
* **Security team:** Wants zero `libjq` heap-overflow/UAF exposure (`CVE-2026-32316`/`CVE-2025-49014`) on untrusted webhook or API payloads.
* **Switching costs:** Low; `jq` remains available for ad-hoc shell pipes while Sharbh internal tools run pure Rust.

---

## STRIDE Threat Model

| Category | Risk in jq (`jq-1.8.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | NUL truncation alters key (`CVE-2026-33948`) | Safe UTF-8 Rust parser rejecting bad NUL |
| **Tampering** | Untrusted filter mutates unexpected path | Typed schema + explicit output caps |
| **Repudiation** | Silent coercion hides dropped fields | Strict deserialization errors by default |
| **Information Disclosure** | Heap read/leak (`CVE-2026-32316` class) | Safe pure Rust + zero `libjq` linkage |
| **Denial of Service** | Path-depth stack overflow (`CVE-2026-33947`) | Explicit nesting, byte, and CPU caps |
| **Elevation of Privilege** | Memory corruption on crafted input | Zero C `libjq` inside Sharbh core |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| External binary `< jq-1.8.2` on untrusted JSON | Heap/stack CVEs | Critical | Version probe | Replace with pure Rust; warn on old `jq` |
| Deeply nested JSON hits stack | Crash / DoS | High | Depth limit | Hard-cap nesting depth during parse |
| Duplicate JSON key alters policy check | Auth/logic bypass | High | Strict parser | Reject duplicate object keys in configs |
| Shell-escaped filter breaks on Windows | Failed CI step | Low | Cross-OS test | Run pure-Rust `srx-xtask` transforms |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Developers, SRE operators, and CI engineers manipulating JSON API responses and configs from shells and scripts. |
| **Positioning & Messaging** | Markets the lightweight, flexible command-line JSON processor (`jqlang.org`, `jq-1.8.2`) under `MIT` code licensing. |
| **Distribution & Acquisition Channels** | Distributed via `jqlang/jq` (`36,663` stars), OS packages, Docker, Homebrew, Scoop/Winget, and Windows `arm64` releases. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI and `libjq` (`$0`); no commercial tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ubiquitous bottom-up PLG adoption across cloud CLIs, shell guides, and CI recipes over more than a decade. |
| **Ecosystem, Partnerships & Moats** | De facto JSON filter syntax, tiny binary footprint, and community stewardship transition (`stedolan/jq -> jqlang/jq`). |
| **Retention, Expansion & Risks** | Massive syntax inertia; C memory-safety CVE cadence (`jq-1.8.1`–`jq-1.8.2`) and YAML/TOML workflows push teams toward safer Rust tools. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Execute all structured JSON, YAML, and TOML transforms natively in memory-safe pure Rust inside `srx` and `srx-xtask` — zero C `libjq` or subprocess spawns.
* **Migration path to pure-Rust MIT Sharbh:** Eliminate cross-shell quoting bugs and format drift by keeping structured config transforms in typed Rust code.
* **Auditability & governance counter-messaging:** Highlight zero `libjq` heap-overflow/UAF exposure (`CVE-2026-32316`/`CVE-2025-49014`), explicit depth limits, and strict duplicate-key rejection (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes jq Effective Today

* Sets the universal standard for expressive CLI JSON querying (`36,663` stars, `MIT` code, `jq-1.8.2`) with active `jqlang` security maintenance across Linux, macOS, and Windows `arm64`.

### How Sharbh Outperforms or Uses It

* **Memory-safe pure Rust:** Parses JSON, YAML, and TOML natively inside Sharbh with zero C `libjq` heap/stack CVE exposure.
* **Bounded by default:** Enforces nesting depth, byte size, duplicate-key rejection, and NUL hygiene structurally.
* **Zero subprocess friction:** Avoids cross-shell quoting bugs across macOS, Linux, and Windows CI.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking manual-memory C `libjq` into security-critical ADE pipelines.
* Accepting unbounded JSON nesting depth or NUL-truncated object keys.
* Spawning external shell-quoted `jq` pipelines for internal automation.

---

## Primary Sources

* [jqlang/jq Repository (MIT code / CC-BY-3.0 docs)](https://github.com/jqlang/jq)
* [jq Official Website](https://jqlang.org)
* [jq `jq-1.8.2` Release Notes](https://github.com/jqlang/jq/releases/tag/jq-1.8.2)
* [jq `jq-1.8.1` Release Notes](https://github.com/jqlang/jq/releases/tag/jq-1.8.1)

---

## Cross-References

* [Nushell Dossier](../nushell/README.md)
* [Hyperfine Dossier](../hyperfine/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
