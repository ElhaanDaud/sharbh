# Atlas Community

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ariga/atlas](https://github.com/ariga/atlas)
* **Access & License:** GitHub source and **Community Edition** builds **`Apache-2.0`**; **default prebuilt CLI binaries (`atlasgo.sh`, Homebrew, `arigaio/atlas` Docker) = proprietary Ariga EULA / MSA** *(commercial Atlas Pro / Cloud tiers gate additional linting, testing, CI/CD governance, and enterprise drivers)*
* **Language / Stack:** Go CLI (`ariga/atlas`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Atlas Community** (`ariga/atlas`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ariga/atlas` | SPDX `Apache-2.0` | release `v1.4.0` | stars `8,879` | pushed `2026-12-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Atlas provides declarative schema-as-code (`atlas schema diff`, `atlas schema apply`) and versioned migrations (`atlas migrate`) that compute deterministic diffs between desired schema state and live or ephemeral dev databases.

* **Packaging / license split:**
  * **Community Edition (`Apache-2.0`):** Built directly from `ariga/atlas` GitHub source (or explicit Community release targets). Minimal open-source build covering core SQL dialects.
  * **Default standard binaries (Ariga EULA / MSA):** The default `atlasgo.sh` installer, Homebrew formula, and `arigaio/atlas` container image ship proprietary EULA-licensed binaries that bundle Atlas Cloud hooks, commercial database drivers (such as Oracle, Snowflake, and Google Spanner), and Atlas Pro features unlocked via `atlas login`.

---

## Architectural Trade-offs & Limitations

* **Installer license footgun:** Running standard install instructions pulls an Ariga EULA binary instead of the `Apache-2.0` Community build, contaminating license compliance inside permissive `MIT OR Apache-2.0` toolchains.
* **Reduced Community feature set:** Commercial linting, governance checks, and enterprise drivers absent from the minimal `Apache-2.0` build require Atlas Pro / Cloud authentication.
* **Out-of-process Go binary & dev-DB requirement:** Declarative diffing against complex dialects still requires an ephemeral local or container dev database, adding operational weight outside pure Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Reliable deterministic SQL diffing between desired schema declarations and live target databases without writing manual ALTER boilerplate.
* Permissive `Apache-2.0` license when strictly built from the Community Edition source tree.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only (Community build strictly):** Sharbh invokes only a source-built or explicitly verified `Apache-2.0` Atlas Community Edition binary behind CLI boundaries, `AgentPolicyGate`, and `Cedar` policies — **never** `atlasgo.sh`, Homebrew, or `arigaio/atlas` EULA installers.
* **License-gate verification:** Non-Cargo SBOM checks reject any default EULA Atlas binary from release archives or recommended offline packs.
* **Rust-native default migrations:** For Sharbh's own storage and Rust workspace targets, plain versioned SQL migrations managed via `sqlx` (`MIT OR Apache-2.0`) work completely offline with zero Go binary or dev-DB container requirement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles, auto-downloads, or runs default Ariga EULA / MSA CLI installers or `atlas login` cloud hooks.
* Never depends on proprietary Atlas Pro linting rules for core schema review or `VerificationEnvelope` gates.
* Keeps solo offline workflows operational without Go or Docker when Atlas is absent.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
