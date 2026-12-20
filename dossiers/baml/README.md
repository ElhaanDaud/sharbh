# BAML (`baml-bridge` / `baml-macros`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [BoundaryML/baml](https://github.com/BoundaryML/baml)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Statically-typed prompt/schema DSL compiling via Rust bridge crates (`baml-bridge`, `baml-macros`) + platform shared library
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **BAML (`baml-bridge` / `baml-macros`)** (`BoundaryML/baml`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BoundaryML/baml` | SPDX `Apache-2.0` | release `baml-language-0.28.1-nightly.20261218.a` | stars `9,706` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

BAML (Boundary AI Markup Language) treats LLM calls as **statically-typed function contracts** with dedicated prompt templating and schema-aligned extraction:

* **Typed contracts & macros:** Defines input/output classes, enums, doc-comments, and union types inside `.baml` files, exposing typed Rust bindings via `baml-macros` and `baml-bridge`.
* **Schema-Aligned Parsing (SAP):** Recovers valid structured objects from imperfectly formatted model outputs (partial JSON, markdown fences, minor key/type drift) deterministically with exact parse diagnostics—reducing retry loops on smaller local models.
* **Compile-time contract checks:** Catches mismatched prompt variables and output-field edits during builds rather than deep inside runtime agent turns.

### Critical Offline & Supply-Chain Hazard (`$BAML_HOME`)

> **Offline Hazard:** On first run, `baml-bridge` **attempts to download a prebuilt platform shared library into `$BAML_HOME/bridges`**.
>
> Required mitigation in Sharbh builds and CI:
> 1. Pre-warm `$BAML_HOME/bridges` via `baml_bridge::loader::ensure_library_cached()?` during trusted build/provisioning.
> 2. Export **`BAML_BRIDGE_DISABLE_DOWNLOAD=1`** at runtime and in air-gapped CI so missing artifacts fail closed instead of making unreviewed outbound HTTP requests.
> 3. Audit the prebuilt shared library under **Section 17.2 Non-Cargo SBOM checks** (`cargo-deny` inspects `Cargo.lock` only and cannot see downloaded `.dylib`/`.so` artifacts).

---

## Architectural Trade-offs & Limitations

* **Prebuilt native shared library:** Breaks pure-Cargo reproducibility and introduces an FFI/SBOM boundary inside `$BAML_HOME/bridges`.
* **Second HTTP transport hazard:** Full BAML client runtimes ship their own LLM HTTP stack, retry policies, and env-var secret lookups—which would collide with Sharbh's single `LlmTransport` inside `srx-llm` and bypass the host credential-injecting egress proxy if used directly.
* **DSL learning curve:** Maintaining `.baml` files alongside Rust `serde`/`schemars` types introduces duplication unless scoped narrowly to complex extraction prompts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Schema-aligned extraction and typed prompt contracts materially cut parse-retry loops compared to brittle ad-hoc JSON prompting.
* Apache-2.0 license fits Sharbh's `MIT` boundary once the prebuilt shared-library SBOM is audited.

### How Sharbh Outperforms or Uses It
* **Scoped strictly as schema/prompt parser inside `srx-agent` (`Foundation`):**
  * **Never used as a second HTTP transport:** `srx-agent` uses BAML solely to render prompts and parse/validate model outputs into typed Rust structs; every network request still flows exclusively through **`srx-llm`'s single `LlmTransport`** (`genai` or `opencode-ai`) and Sharbh's host credential-injecting egress proxy.
  * **Strict offline lock-down:** Sets `BAML_BRIDGE_DISABLE_DOWNLOAD=1` in all runtime/sandboxed profiles, pre-warms `$BAML_HOME/bridges` in CI, and verifies the shared library hash in Section 17.2 non-Cargo SBOM manifests.
  * **Paired with `llguidance`:** Uses `llguidance` (~50 µs dynamic token masking) inside `srx-llm` for local constrained generation, falling back to BAML SAP parsing for remote APIs lacking grammar endpoints.
  * **Zero leakage into `srxd`:** Neither `baml-bridge` nor its native shared library ever loads into the `<50 MB` idle daemon process.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never permits runtime binary downloads into `$BAML_HOME/bridges` on developer laptops or inside `Airgap-Local` sandboxes.
* Never runs BAML's built-in HTTP client alongside `srx-llm`'s `LlmTransport`.
* Never trusts `cargo-deny` alone to audit `baml-bridge`'s downloaded native library.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
