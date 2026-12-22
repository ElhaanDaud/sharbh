# Turborepo

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [vercel/turborepo](https://github.com/vercel/turborepo)
* **Access & License:** Open-source, **MIT** (Vercel Remote Cache is optional commercial SaaS; HTTP remote cache protocol is self-hostable)
* **Language / Stack:** **Rust** core CLI and task DAG runner (migrated from Go) plus JS/TS workspace and Cargo `.d` dependency-info support
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Turborepo**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/turborepo` | SPDX `MIT` | release `v2.11.17` | stars `31,494` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `turbo run`, `turbo build`, `turbo prune`, `turbo ls`, `turbo query`, and `turbo docs`. |
| **TUI** | Full | Interactive terminal task UI showing per-package logs, status spinners, and live timings. |
| **Desktop GUI** | None | No standalone desktop app. |
| **IDE** | Partial | JSON schema validation for `turbo.json` plus bundled `AGENTS.md` and Agent Skill packs. |
| **Web** | Partial | Commercial Vercel Remote Cache analytics dashboard externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cache signing key:** `TURBO_REMOTE_CACHE_SIGNATURE_KEY` enforces HMAC artifact signing when `remoteCache.signature: true` is active.
* **CI auth variables:** `TURBO_TOKEN` and `TURBO_TEAM` configure non-interactive remote cache auth without running `turbo login`.
* **Local-only mode:** `--cache=local:` or `TURBO_REMOTE_CACHE_READ_ONLY` keeps offline worktrees from pushing artifacts remotely.
* **No official MCP binary:** No standalone first-party `turbo-mcp` ships (only reference examples under `examples/with-mcp-servers`).

---

## Core Concepts & Technical Mechanisms

Turborepo (`v2.11.17`) is Vercel's `MIT`-licensed `Rust` monorepo task runner executing content-addressed task `DAGs` with local and `HTTP` remote artifact caching across `JS`/`TS` and hybrid `Cargo` workspaces.

* **Content-addressed `turbo.json` `DAG`:** Hashes declared `inputs` (`$TURBO_DEFAULT$`, `.env*`), task flags, and upstream outputs (`^build`) to replay cached artifacts across parallel worktrees.
* **Signed remote cache:** Setting `remoteCache.signature: true` signs uploads with `TURBO_REMOTE_CACHE_SIGNATURE_KEY` (`HMAC`) to prevent cache poisoning in shared `CI`.
* **`Cargo` workspace awareness:** Reads `Cargo` `.d` dependency-info files to hash inputs and outputs while skipping volatile incremental `target/` state.
* **Agent-friendly metadata:** Supports task-level `"description"` fields, `agentGuidance: true` (`AGENTS.md` -> `node_modules/turbo/docs/README.md`), and `turbo docs "<topic>"`.
* **Official Agent Skill:** Ships `npx skills add vercel/turborepo` so coding agents read exact version-matched schema docs.
* **Self-hostable `HTTP` cache protocol:** Any server implementing the open `REST` spec works offline/on-prem via `TURBO_API`, `TURBO_TOKEN`, and `TURBO_TEAM`.
* **`Rust`-rewritten core:** Multi-threaded native hashing and lockfile parsing replaced the original `Go` `CLI` for lower startup and graph latency.
* **Interactive `TUI` runner:** `turbo run`, `build`, `prune`, `ls`, and `query` stream per-package logs, spinners, and live timings.
* **Local-only offline flags:** `--cache=local:` and `TURBO_REMOTE_CACHE_READ_ONLY` stop worktrees from pushing artifacts remotely.
* **Hybrid `Rust` pairing:** Pure-Rust compilation and testing delegate to `sccache` (`CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS`) and `cargo-nextest` + `cargo test --doc`.

```mermaid
flowchart LR
  Verify["srx-verify / Refinery"] --> Turbo["External turbo CLI (Rust DAG Runner, MIT)"]
  Turbo --> Hash["Input Hashing (turbo.json + Cargo .d Files)"]
  Hash --> Local["Local Disk Cache (Offline Default)"]
  Hash --> Proxy["Host Egress Proxy (Optional Self-Hosted HTTP Cache)"]
  Verify --> Rust["sccache + cargo-nextest + cargo test --doc"]
```

---

## Release Notes and Feature Evolution

* **`Go` -> `Rust` core migration:** Replaced original `Go` `CLI` with multi-threaded `Rust` hashing and lockfile parsing.
* **`v2.11.17` (`31,491` stars, pushed `2026-12-20`):** Active `MIT` release featuring `Cargo` `.d` hashing, `remoteCache.signature: true`, `turbo docs`, `agentGuidance: true`, and official Agent Skill packs.
* **Sharbh intake status (verified `2026-12-20`):** Permanent opaque external `CLI` **`Interop`** paired with `sccache` and `cargo-nextest`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `turbo.json` | Manifest | Task `DAG`, `inputs`, `^build`, `"description"` | External `srx-verify` `Interop` |
| `remoteCache.signature: true` | Security | `HMAC` signing (`TURBO_REMOTE_CACHE_SIGNATURE_KEY`) | Mandatory on shared remote caches |
| `--cache=local:` | CLI flag | Offline local-disk cache only | Default in `AirgapLocal` |
| `TURBO_API` / `TOKEN` / `TEAM` | Env var | Self-hosted `HTTP` cache auth | Routed via host egress proxy |
| `agentGuidance: true` | Agent UX | Version-matched `AGENTS.md` pointer | Read-only local reference |

---

## Developer Workflow Analysis

1. **Run offline default:** `srx-verify` and `Refinery` invoke external `turbo` with `--cache=local:` so parallel worktrees reuse cached artifacts safely offline.
2. **Optional signed remote cache:** Orgs self-hosting the open `HTTP` cache enable `remoteCache.signature: true` and route `TURBO_API` via the host egress proxy.
3. **Pair pure-Rust lanes:** Pure-Rust builds and tests run via `sccache` (`CARGO_INCREMENTAL=0` + `SCCACHE_BASEDIRS`) and `cargo-nextest` + `cargo test --doc`.
4. **Prevent stale hits:** Review `turbo.json` `inputs` carefully—never equate manual input lists with hermetic sandboxing.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `31,491` GitHub stars, release `v2.11.17`, pushed `2026-12-20`, SPDX license `MIT` (`vercel/turborepo`).
* **Language stack:** Pure-Rust `CLI` core running natively on `macOS` and `Linux`.
* **Benchmark note:** Sharbh contains no measured cache-hit latency comparison between `turbo` `Cargo` caching and `sccache` + `CARGO_INCREMENTAL=0` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Non-hermetic manual inputs (pain point):** Unlike `Buck2` or `Bazel`, omitted files or environment variables inside `turbo.json` trigger silent stale cache hits.
* **No official `MCP` server:** Relies on `CLI` invocations and version-matched `AGENTS.md` / Agent Skill files rather than a dedicated `MCP` daemon.
* **Cloud-default remote caching (pain point):** Managed defaults lean toward `Vercel Cloud` unless redirected to self-hosted `HTTP` caches.
* **Unsigned cache-poisoning risk:** Omitting `remoteCache.signature: true` allows tampered shared-`CI` cache entries to poison downstream builds.
* **Rust parity gap:** Hybrid repos still need `sccache` and `cargo-nextest` (+ `cargo test --doc`) for full compiler-level fidelity.
* **CVEs and advisories:** No specific NVD CVE entries verified for `v2.11.17` as of `2026-12-20`; unsigned remote cache poisoning remains the primary operational risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast `MIT` `Rust` `DAG` runner (`31,491` stars, `v2.11.17`); `Cargo` `.d` awareness; `HMAC`-signed remote cache; strong `AGENTS.md`/`turbo docs` ergonomics. |
| **Weaknesses** | Non-hermetic manual `turbo.json` inputs; unsigned remote cache by default; cloud-leaning defaults; no official `MCP` binary. |
| **Opportunities** | Calling `turbo` out-of-process with `--cache=local:` alongside `sccache` + `cargo-nextest` in hybrid monorepos. |
| **Threats** | Silent stale cache hits from omitted `inputs` and build poisoning on unsigned shared remote caches. |

### Strategic Takeaways

* **SO:** Invoke `turbo` out-of-process from `srx-verify` and `Refinery` with `--cache=local:` offline default (`FF-BLD-001`).
* **WO:** Pair pure-Rust compilation/testing with `sccache` (`CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS`) and `cargo-nextest` + `cargo test --doc`.
* **ST:** Require `remoteCache.signature: true` and host egress proxy routing whenever shared remote caching is enabled (`ADR-0001`, `ADR-0006`).
* **WT:** Never embed Turborepo internals in `srxd` or treat manual `turbo.json` input lists as hermetic sandboxing.

---

## Competitive Positioning and TCO

| Dimension | `Turborepo` (`MIT` `Interop`) | `Buck2` / `Bazel` | `Sharbh` (`sccache` + `nextest`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`Vercel` SaaS optional) | Permissive OSS | `MIT` core (`$0`) | Zero SaaS lock |
| **Idle Footprint** | Fast native `Rust` `CLI` | Heavy build daemon | Zero extra daemon | Low RSS |
| **Offline / Air-Gap** | `--cache=local:` offline | Local cache supported | Full `AirgapLocal` default | Local-first |
| **Hermeticity** | Manual `turbo.json` inputs | Strong hermetic graphs | Compiler-accurate `sccache` | Safe caching |
| **Sharbh Status** | Optional `CLI` `Interop` | Separate dossiers | Built-in Rust path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Hybrid JS/Rust Eng** | Cache monorepo tasks fast. | Cloud defaults + missing `.d` care. | Zero; invoke existing `turbo.json`. | Local cache + `sccache` pairing. |
| **Security Engineer** | Stop shared-`CI` cache poisoning. | Unsigned cache accepts tampering. | Low; toggle `signature: true`. | Enforce `HMAC` + egress proxy. |
| **Coding Agent** | Read exact schema docs offline. | Stale web guesses break tasks. | Zero; bundled `turbo docs`. | Version-matched `AGENTS.md`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue cache server serves fake artifacts. | `TLS` + `TURBO_REMOTE_CACHE_SIGNATURE_KEY`. | Require `remoteCache.signature: true`. |
| **Tampering** | Poisoned shared cache alters build output. | `HMAC` artifact signing. | Verify signatures on every pull. |
| **Repudiation** | Disputed stale cache hit on release. | Task hash / log timing. | Record cache key in `VerificationEnvelope`. |
| **Information Disclosure** | Default cloud upload leaks repo artifacts. | `--cache=local:` flag. | Block cloud egress under `AirgapLocal`. |
| **Denial of Service** | Unbounded local disk cache fills laptop. | Manual cache pruning. | Disk quota / `srx gc` cleanup. |
| **Elevation of Privilege** | Compromised cached artifact runs in `CI`. | `HMAC` signing + `READ_ONLY`. | Run tasks inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unsigned remote cache poisoning** | Critical | Medium | Compromised build output | `HMAC` check fail | Enforce `remoteCache.signature: true`. |
| **Stale cache hit from omitted `inputs`** | High | High | Broken test/release green | Uncached rerun | Audit `turbo.json` + blind `srx-oracle`. |
| **Unintended cloud remote-cache upload** | High | Medium | Private artifact egress | Egress policy block | Default to `--cache=local:`. |
| **Missing Rust doc-test coverage** | Medium | Medium | Unchecked doc examples | Review / CI | Pair with `cargo test --doc`. |
| **Disk fill from unbounded local cache** | Low | High | Failed local builds | Disk alert | Prune cache periodically. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Monorepo platform engineers, TypeScript teams, and hybrid JS/Rust orgs that optimize CI and local `turbo run` task pipelines. |
| **Positioning & Messaging** | Fast `MIT`-licensed Rust monorepo task DAG runner with content-addressed caching, `HMAC`-signed remote artifacts, and agent-ready `turbo docs`. |
| **Distribution & Acquisition Channels** | GitHub (`vercel/turborepo`, `31,494` stars, `v2.11.17`), npm packages, `turborepo.dev`, `AGENTS.md` guidance, and `npx skills add vercel/turborepo`. |
| **Pricing, Packaging & Monetization** | Open-core SaaS funnel: `$0` `MIT` `turbo` CLI and open HTTP cache spec plus optional commercial Vercel Remote Cache (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Self-serve `turbo.json` adoption in local dev and CI converts teams to hosted Vercel Remote Cache or self-hosted HTTP servers via `TURBO_TOKEN`. |
| **Ecosystem, Partnerships & Moats** | Deep Vercel alignment, Cargo `.d` dependency-info support, interactive TUI logs, and `agentGuidance: true` schema accuracy for coding agents. |
| **Retention, Expansion & Risks** | Strong CI stickiness, offset by non-hermetic manual `inputs`, cloud-leaning defaults, and unsigned remote cache poisoning if `signature: true` is unset. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke user-installed `turbo` out-of-process from `srx-verify` and `Refinery` (`FF-BLD-001`). Default to `--cache=local:` inside offline `AirgapLocal` workspaces.
* **Zero-lock-in land-and-expand path:** Route optional self-hosted HTTP caches through Sharbh's egress proxy with mandatory `HMAC` signatures (`remoteCache.signature: true`) and `Cedar` policies (`ADR-0004`, `ADR-0006`). Run pure-Rust builds through `sccache`, `cargo-nextest`, and `cargo test --doc`.
* **Boundary messaging:** Keep `turbo` an optional `Interop` build runner for hybrid JS/TS monorepos without an `srxd` embed or false hermetic assumptions on `turbo.json` `inputs`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Pure-Rust, `MIT`-licensed monorepo DAG runner with signed remote caching and clean Cargo `.d` awareness.
* Strong agent ergonomics via task descriptions, version-matched `AGENTS.md`, `turbo docs`, and official Agent Skill packs.

### How Sharbh Outperforms or Uses It

* **Opaque external CLI `Interop`:** `srx-verify` and Refinery invoke `turbo` out-of-process without embedding Turborepo internals in `srxd` (`ADR-0001`, `ADR-0006`, `FF-BLD-001`).
* **Local-first and signed cache egress:** Defaults to local disk cache offline; routes optional self-hosted HTTP remote cache calls through the host egress proxy and `Cedar` policies (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Hybrid Rust pairing:** Delegates pure-Rust compilation and testing to `sccache` (`CARGO_INCREMENTAL=0` + `SCCACHE_BASEDIRS`) and `cargo-nextest` + `cargo test --doc` (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No treating manual `turbo.json` input lists as hermetic sandboxing.
* No default remote-cache egress to third-party clouds without explicit user policy.
* No redundant wrapper MCP glue where `turbo` CLI + `AGENTS.md` already work cleanly.

---

## Primary Sources

* [vercel/turborepo GitHub repository](https://github.com/vercel/turborepo)
* [Turborepo official documentation](https://turborepo.dev/docs)
* [Turborepo remote caching guide](https://turborepo.dev/docs/core-concepts/remote-caching)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
