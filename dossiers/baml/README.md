# BAML (`baml-bridge` / `baml-macros`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [BoundaryML/baml](https://github.com/BoundaryML/baml)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Statically-typed prompt/schema DSL compiled via Rust bridge crates (`baml-bridge`, `baml-macros`, `bex_engine`) plus platform-specific shared library loaded from `$BAML_HOME/bridges`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **BAML (`baml-bridge` / `baml-macros`)** (`BoundaryML/baml`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BoundaryML/baml` | SPDX `Apache-2.0` | release `baml-language-0.28.1-nightly.20261220.a` | stars `9,710` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`baml-language-0.28.1-nightly.20261218.a` (verified `2026-12-20`, `9,706` stars):** Continues active `Apache-2.0` compiler and bridge iteration inside `BoundaryML/baml`.
* **Schema-Aligned Parsing (SAP):** Deterministically recovers typed objects from fenced or slightly malformed LLM JSON without extra LLM repair turns.
* **Rust bridge split (`baml-bridge`, `baml-macros`):** Separates compile-time `.baml` Rust bindings from the prebuilt platform shared library under `$BAML_HOME/bridges`.
* **Offline risk visibility:** Requires explicit `BAML_BRIDGE_DISABLE_DOWNLOAD=1` locking to prevent hidden first-run HTTP fetches.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `BAML_BRIDGE_DISABLE_DOWNLOAD=1` | Environment | Blocks runtime download of native shared library | Mandatory in all `srx-agent` and CI profiles |
| `$BAML_HOME/bridges` | Cache path | Stores prebuilt `.so`/`.dylib` bridge binary | Pre-warmed in CI; hash-checked via SBOM |
| `.baml` schema files | Build input | Declares typed classes, enums, and prompt templates | Scoped to complex extraction contracts only |
| `baml-macros` / `baml-bridge` | Cargo crate | Generates Rust types and runs SAP parser | Never loads into idle `<50 MB` `srxd` |
| Built-in HTTP client | Disabled | Upstream runtime ships its own LLM network stack | Bypassed; all traffic uses `srx-llm` `LlmTransport` |

---

## Developer Workflow Analysis

1. **Trusted CI provisioning:** CI pre-warms `$BAML_HOME/bridges`, records its SHA-256 hash in the non-Cargo SBOM, and exports `BAML_BRIDGE_DISABLE_DOWNLOAD=1`.
2. **Contract compilation:** Developers declare typed extraction schemas in `.baml`; `baml-macros` catches missing variables at compile time.
3. **Single-hop LLM execution:** `srx-agent` renders prompts and sends requests through `srx-llm`'s single `LlmTransport` and credential-injecting proxy.
4. **Deterministic output recovery:** Remote API replies pass through SAP parsing into typed Rust structs, while local models use `llguidance` masking.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Compile-time typed `.baml` contracts (`9,706` stars, `Apache-2.0`); deterministic SAP output recovery reduces retry loops; works cleanly for remote APIs lacking grammar endpoints. |
| **Weaknesses** | First-run `$BAML_HOME/bridges` download breaks offline builds; prebuilt native shared library escapes `cargo-deny`; duplicates `serde`/`schemars` if overused; nightly release churn. |
| **Opportunities** | Complements `llguidance` (`~50 µs` local masking) as a remote-API fallback parser inside `srx-agent`. |
| **Threats** | Accidental use of BAML's built-in HTTP client bypassing `srx-llm`'s egress proxy; supply-chain risk from unverified `.dylib`/`.so` downloads; grammar-constrained cloud APIs reducing SAP advantage. |

### Strategic Takeaways

* **SO:** Use BAML SAP solely as a typed prompt/output parser paired with `llguidance` for local models.
* **WO:** Lock `BAML_BRIDGE_DISABLE_DOWNLOAD=1` everywhere and pre-warm `$BAML_HOME/bridges` strictly in audited CI.
* **ST:** Route every network call exclusively through `srx-llm`'s single `LlmTransport` (`ADR-0002`) so credentials never leak to BAML's runtime.
* **WT:** Restrict `.baml` usage to complex extraction prompts instead of duplicating every `serde`/`schemars` struct.

---

## Competitive Positioning and TCO

| Dimension | BAML (`baml-bridge`) | Alternatives (`serde` + `schemars`, `llguidance`, `Outlines`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0`); cuts failed retry tokens | `serde` zero cost; `llguidance` `~50 µs` local | Token savings on non-grammar APIs |
| **Idle Footprint** | `0 MB` in `srxd`; native lib in `srx-agent` only | `serde` zero overhead | Never loaded into `<50 MB` `srxd` |
| **Offline / Air-Gap** | Needs `BAML_BRIDGE_DISABLE_DOWNLOAD=1` + pre-warm | `serde` and `llguidance` fully offline | Fail-closed offline guard |
| **Extensibility** | Typed unions, enums, doc comments, SAP | `llguidance` enforces CFG/JSON during decode | Dual path: `llguidance` + SAP |
| **Governance / License** | `Apache-2.0`; native bridge needs SBOM | Pure Cargo `MIT`/`Apache-2.0` | `MIT` core + Section 17.2 SBOM |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Prompt Engineer** | Parse structured outputs reliably from smaller models | Ad-hoc JSON retries waste tokens and latency | Low; confined to extraction prompts | SAP recovery without extra LLM turns |
| **Security & Egress Architect** | Keep all API keys inside one proxy | Secondary HTTP stacks bypass credential injection | Low when HTTP stack stays disabled | Single `srx-llm` `LlmTransport` |
| **Supply-Chain Auditor** | Verify every shipped native binary offline | `cargo-deny` misses `$BAML_HOME/bridges` | Low with SBOM hash manifest | `BAML_BRIDGE_DISABLE_DOWNLOAD=1` |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Swapped `.so`/`.dylib` inside `$BAML_HOME/bridges` | SHA-256 hash check in non-Cargo SBOM | Local cache directory tampering |
| **Tampering** | First-run HTTP download fetches rogue bridge | `BAML_BRIDGE_DISABLE_DOWNLOAD=1` fail-closed | Disabled guard in dev shells |
| **Repudiation** | Hidden retries or raw prompt mutations unlogged | Log calls and parses through `srx-llm` / `srx-audit.db` | Unlogged upstream SAP quirks |
| **Information Disclosure** | Built-in BAML client reads host API keys | Built-in HTTP client disabled; use `srx-llm` | Misconfigured standalone binary |
| **Denial of Service** | Malformed huge LLM output stalls SAP parser | Output byte cap + parse timeout in `srx-agent` | Worst-case CPU spike on recovery |
| **Elevation of Privilege** | Native memory flaw inside bridge shared library | Confined inside `srx-agent` worker (never `srxd`) | Worker compromise inside sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Missing bridge in air-gapped CI** | High | Medium | Extraction task boot fails | `BAML_BRIDGE_DISABLE_DOWNLOAD=1` error | Pre-warm `$BAML_HOME/bridges` artifact |
| **Accidental use of BAML HTTP client** | Critical | Low | Egress/secret proxy bypass | CI lint / `srx-llm` boundary test | Reject import; route via `LlmTransport` |
| **Nightly `0.28.x` DSL break** | Medium | High | `.baml` compile failure | Pinned version + CI build | Keep usage scoped behind parser trait |
| **SAP coerces wrong enum variant** | Medium | Low | Semantic bug in tool args | Strict `serde` + policy validation | Reject unapproved values in `AgentPolicyGate` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI application and agent engineers using Rust, Python, or TypeScript who need statically-typed prompt contracts and reliable structured extraction from remote LLMs. |
| **Positioning & Messaging** | Markets `.baml` as an `Apache-2.0` LLM-native DSL with compile-time prompt checks and deterministic Schema-Aligned Parsing (`SAP`) that cuts retry loops. |
| **Distribution & Acquisition Channels** | Spreads via `BoundaryML/baml` (`9,710` stars, `baml-language-0.28.1-nightly.20261220.a`), `baml-cli`, official VS Code extension, and `Prompt Fiddle` web playground. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source compiler, Rust bridge crates (`baml-bridge`, `baml-macros`), and `bex_engine`; commercial BoundaryML offerings remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption: engineers test `.baml` schemas in `Prompt Fiddle` or VS Code, generate typed bindings, and let `baml-bridge` download native bridges on first run. |
| **Ecosystem, Partnerships & Moats** | Cross-language `bex_engine` parity (Rust, Python, TypeScript), live IDE AST preview, and `SAP` recovery on remote APIs that lack native grammar-constrained decoding. |
| **Retention, Expansion & Risks** | Silent first-run downloads into `$BAML_HOME/bridges` break air-gapped CI; prebuilt `.dylib`/`.so` libs evade `cargo-deny`; built-in HTTP stack risks bypassing egress proxies; nightly churn. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Credit `BoundaryML/baml` (`Apache-2.0`) as a `Foundation` parser inside `srx-agent` for `.baml` templates and remote `SAP` recovery. Pair it with `llguidance` (`~50 µs` local masking).
* **Permissive fork hedge & supply-chain governance:** Export `BAML_BRIDGE_DISABLE_DOWNLOAD=1` everywhere, pre-warm `$BAML_HOME/bridges` in audited CI with SHA-256 non-Cargo SBOM checks, pin nightly `0.28.x` versions behind a parser trait, and enforce `AgentPolicyGate`.
* **Boundary messaging:** Wrap BAML's parser without its HTTP client. Route traffic through `srx-llm`'s single `LlmTransport` (`ADR-0002`), log to `srx-audit.db`, and exclude `baml-bridge` from `<50 MB` `srxd`.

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
