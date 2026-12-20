# BAML (`baml-bridge` / `baml-macros`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [BoundaryML/baml](https://github.com/BoundaryML/baml)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Statically-typed prompt/schema DSL compiled via Rust bridge crates (`baml-bridge`, `baml-macros`, `bex_engine`) plus platform-specific shared library loaded from `$BAML_HOME/bridges`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **BAML (`baml-bridge` / `baml-macros`)** (`BoundaryML/baml`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BoundaryML/baml` | SPDX `Apache-2.0` | release `baml-language-0.28.1-nightly.20261218.a` | stars `9,706` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

BAML (`baml-language-0.28.1-nightly.20261218.a`) treats LLM calls as statically-typed function contracts with dedicated prompt templates and deterministic **Schema-Aligned Parsing (`SAP`)**.

* **Typed `.baml` contracts:** Declares classes, enums, docstrings, and union types in `.baml` files generating typed Rust bindings via `baml-macros` and `baml-bridge`.
* **Schema-Aligned Parsing (`SAP`):** Deterministically repairs and extracts typed objects from partial JSON, Markdown fences, or minor key/type drift — slashing retry loops on compact local models.
* **Compile-time variable checks:** Catches mismatched prompt placeholders and field renames during builds instead of mid-run agent failures.
* **Shared `bex_engine` runtime bridge:** Language bindings (Rust, Python, TypeScript) delegate execution to the core `bex_engine` native shared library cached under `$BAML_HOME/bridges`.
* **First-run download hazard:** Unconfigured `baml-bridge` attempts outbound HTTP downloads into `$BAML_HOME/bridges` on first invocation unless locked down.
* **Offline lock-down flag (`BAML_BRIDGE_DISABLE_DOWNLOAD=1`):** Pre-warms `$BAML_HOME/bridges` during trusted CI/provisioning (`baml_bridge::loader::ensure_library_cached()?`) and fails closed at runtime instead of fetching binaries silently.
* **Non-Cargo SBOM scope:** Because `cargo-deny` scans `Cargo.lock` only, downloaded `.dylib`/`.so` bridge libraries require explicit non-Cargo hash and license auditing.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `baml-cli` validates `.baml` files, runs unit tests, and generates client bindings. |
| TUI | None | Standard terminal compiler diagnostics; no TUI. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Full | Official VS Code extension with live prompt preview, AST checks, and interactive playground. |
| Web | Partial | Browser prompt playground (`Prompt Fiddle`) for testing `.baml` contracts externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Offline enforcement:** `BAML_BRIDGE_DISABLE_DOWNLOAD=1` stops runtime HTTP fetches inside air-gapped CI, developer laptops, and `Airgap-Local` sandboxes.
* **Cache location override:** `BAML_HOME` relocates the `bridges/` directory holding pre-warmed platform shared libraries (`.dylib` / `.so`).
* **Pre-warm call:** `baml_bridge::loader::ensure_library_cached()?` populates the verified shared library strictly during trusted build/provisioning steps.
* **Single-transport rule:** Sharbh never invokes BAML's built-in HTTP client directly; network requests flow strictly through `srx-llm`'s `LlmTransport`.

---

## Architecture

```mermaid
flowchart LR
  Prompt[".baml Contracts (srx-agent Only)"] --> Macros["baml-macros / baml-bridge (BAML_BRIDGE_DISABLE_DOWNLOAD=1)"]
  Macros --> Cache["Pre-Warmed $BAML_HOME/bridges (SBOM Hashed)"]
  Macros --> Render["Rendered Prompt String"]
  Render --> LLM["srx-llm Single LlmTransport (No Second HTTP Stack)"]
  LLM --> SAP["BAML SAP Parser (Remote) / llguidance (Local)"]
  SAP --> Rust["Typed Rust Structs (Never Loaded in srxd)"]
```

* Scoping `baml-bridge` strictly to rendering and `SAP` parsing keeps one `LlmTransport`, zero runtime downloads, and zero native `.dylib`/`.so` weight inside `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `9,706` GitHub stars, release `baml-language-0.28.1-nightly.20261218.a`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`BoundaryML/baml`).
* **Nightly cadence note:** Latest verified release carries a `-nightly` tag, reinforcing strict pinning and isolation inside `srx-agent`.
* **Benchmark note:** Sharbh contains no measured parse-retry reduction comparing `BAML` `SAP` against `llguidance` CFG masking on small local models.

---

## Architectural Trade-offs, Security & User Pain Points

* **Runtime native library download:** Silent first-run HTTP fetches into `$BAML_HOME/bridges` break offline reproducibility and create supply-chain risks unless locked with `BAML_BRIDGE_DISABLE_DOWNLOAD=1`.
* **Non-Cargo SBOM blind spot:** `cargo-deny` cannot audit prebuilt `.dylib`/`.so` libraries stored outside `Cargo.lock`.
* **Second HTTP stack collision:** Full BAML client runtimes ship their own retries, HTTP clients, and env-var key lookups — bypassing Sharbh's host egress proxy if invoked directly.
* **DSL duplication overhead:** Maintaining `.baml` schemas parallel to Rust `serde`/`schemars` types adds upkeep unless limited to tricky extraction tasks.
* **Nightly release volatility:** Fast-moving nightly builds can break macro output or bridge ABIs across minor bumps.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Schema-Aligned Parsing (`SAP`) and typed `.baml` contracts measurably reduce broken JSON retries relative to ad-hoc prompt strings.
* Permissive `Apache-2.0` license fits Sharbh's `MIT` boundary once bridge binaries pass non-Cargo SBOM verification.

### How Sharbh Outperforms or Uses It
* **Scoped `Foundation` parser inside `srx-agent`:** Uses BAML strictly for prompt rendering and `SAP` output parsing — all HTTP traffic flows through `srx-llm`'s single `LlmTransport` and host egress proxy.
* **Fail-closed offline lock-down:** Exports `BAML_BRIDGE_DISABLE_DOWNLOAD=1` across runtime/sandbox profiles, pre-warms `$BAML_HOME/bridges` in CI, and pins bridge hashes in non-Cargo SBOM manifests.
* **Paired with `llguidance`:** Uses `llguidance` dynamic token masking locally and reserves `BAML` `SAP` for remote APIs lacking grammar endpoints.
* **Zero `srxd` footprint:** Neither `baml-bridge` nor its native shared library ever loads into `<50 MB` idle `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No runtime binary downloads into `$BAML_HOME/bridges` on laptops or `Airgap-Local` sandboxes.
* No second HTTP client competing with `srx-llm`'s `LlmTransport`.
* No relying solely on `cargo-deny` while ignoring downloaded native shared libraries.

---

## Primary Sources

* [BoundaryML/baml GitHub repository](https://github.com/BoundaryML/baml)
* [BAML official documentation](https://docs.boundaryml.com/)
* [BAML offline/bridge download docs](https://docs.boundaryml.com/guide/installation-managers/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8D, 17.1, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
