# Deno

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [denoland/deno](https://github.com/denoland/deno) *(`deno.com`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE.md`)
* **Language / Stack:** **Rust** (`edition = "2024"`) + **V8** (`deno_v8 0.7.0`) JavaScript and TypeScript runtime (`deno_ast`, `deno_graph`, `denokv_sqlite`, `ext/*`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Deno** (`denoland/deno`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `denoland/deno` | SPDX `MIT` | release `v2.9.10` | stars `109,169` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `deno` single binary supporting `run`, `test`, `check`, `lint`, `fmt`, `compile`, `publish`, `pack`, and `upgrade`. |
| **TUI** | None | CLI REPL and watch outputs only. |
| **Desktop GUI** | None | Headless JS/TS runtime. |
| **IDE** | Full | Ships built-in LSP (`deno lsp`), `.devcontainer`, `.claude`, and `CLAUDE.md`. |
| **Web** | Partial | Standards-aligned Web APIs (`fetch`, `crypto`, `canvas`) and Deno Deploy cloud hosting. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Security hardening (`v2.9.9`–`v2.9.10`):** `v2.9.10` validates raw EC public keys on import (`#37211`) and makes native HTTP response handles GC-owned (`#37404`); `v2.9.9` requires read permission to resolve source maps from disk (`#37274`) and stops re-exposing stripped internal ops.
* **Runtime limits & JSR publish (`v2.9.9`–`v2.9.10`):** Adds `deploy.buildTimeout` and `deploy.runtime.memoryLimit` (`#36938`); runs the JSR CLI for `deno publish` and `deno pack` (`#37096`).
* **Permission-first sandbox:** Default-denies filesystem, network, env, and subprocess access until explicit flags (`--allow-read`, `--allow-net`, `--allow-run`) are granted.
* **Bundled Rust sub-crates:** Workspace hosts `deno_ast` (`0.53.3`), `deno_graph` (`0.111.1`), `deno_v8` (`0.7.0`, `simdutf`), `denokv_sqlite` (`0.14.0`), and `ext/*`.

---

## Core Concepts and Technical Mechanisms

* **Capability-gated JS/TS execution:** Implements explicit runtime permission prompts/flags, aligning closely with Sharbh's fail-closed security philosophy even though Deno's sandbox operates at the JS layer rather than OS microVM level.
* **V8 engine dependency (`deno_v8 0.7.0`):** Embedding V8 brings huge C++ binary/memory/compile footprint — why Sharbh keeps core plugins on lightweight **`WASI 0.3`** instead of embedding V8.
* **All-in-one TypeScript toolchain:** Bundles type checking, formatting (`dprint`), linting, testing, bundling (`deno_bundle_runtime`), and JSR publishing in one Rust/V8 binary.
* **Web-standards & Node compatibility:** Supports Web APIs natively plus `ext/node` compatibility; `v2.9.10` keeps tick/immediate/timer backing stores cleanly (`#37405`).
* **Recent Rust Edition `2024` baseline:** Huge workspace using exact `=` pins (`deno_ast =0.53.3`, `deno_graph =0.111.1`).
* **Why Sharbh uses it as Interop:** Sharbh runs first-party extensions in pure Rust + **`WASI 0.3`** (`srx-wasm`) and invokes external `deno` (`MIT`) strictly as optional `Interop` inside `srx-sandbox` for user JS/TS repositories.

```mermaid
flowchart LR
    Repo["User JS / TS Repo"] --> Sbx["srx-sandbox (No Ambient Perms)"]
    Sbx -.->|"Optional Interop (MIT)"| Deno["Deno v2.9.10 (Scoped --allow-*)"]
    Deno --> V8["Isolated V8 Runtime (External)"]
```

---

## Release Notes and Feature Evolution

* **`v2.9.10` (`2026-12-22`, pushed `2026-12-23`, `109,169` stars, `MIT`):** Runs JSR CLI for `deno publish`/`pack` (`#37096`), validates raw EC public keys on import (`#37211`), makes native HTTP response handles GC-owned (`#37404`), and preserves timer backing stores (`#37405`).
* **`v2.9.9` (`2026-12-09`):** Adds `deploy.buildTimeout` and `deploy.runtime.memoryLimit` (`#36938`), requires read permission for disk source maps (`#37274`), stops re-exposing stripped internal ops, and lists `lts` in `deno upgrade`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `edition = "2024"`, `license = "MIT"` (Copyright 2018–2026 the Deno authors).
* **Core crates:** `deno_ast =0.53.3`, `deno_graph =0.111.1`, `deno_v8 0.7.0` (`simdutf`), `denokv_sqlite 0.14.0`, `deno_bundle_runtime 0.49.0`, `deno_cache 0.195.0`.
* **Config files:** `deno.json` / `deno.jsonc` (`deploy.buildTimeout`, `deploy.runtime.memoryLimit`), `import_map.json`, `CLAUDE.md`.

---

## Developer Workflow Analysis

1. **Optional external `Interop`:** Invoke `deno` inside `srx-sandbox` for user JS/TS projects with minimal explicit `--allow-*` flags — never `--allow-all` / `-A`.
2. **Require `v2.9.10+` floor:** Alert operators running `< v2.9.9` missing source-map permission enforcement and stripped-op fixes.
3. **Never embed V8 in Sharbh core:** Keep Sharbh plugins tiny and memory-safe on `WASI 0.3` (`srx-wasm <25 MB` idle budget).
4. **Block remote URL imports on offline runs:** Use `--cached-only` / locked `deno.lock` when auditing untrusted repositories.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `109,169` stars and `6,656` forks on `denoland/deno` (`MIT`), release `v2.9.10`.
* **Startup / RSS benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Permission bypass hardening (`v2.9.9`):** Disk source-map reads previously bypassed read-permission checks (`#37274`), and stripped internal ops risked re-exposure — proving JS-layer permissions must sit inside OS sandboxes (`srx-sandbox`).
* **V8 C++ attack surface:** Embedding Google's V8 engine introduces frequent JIT/GC security updates and substantial binary/RAM overhead.
* **`-A` / `--allow-all` convenience trap:** Developer scripts often pass `-A`, completely defeating Deno's permission-first security model.
* **User pain points:** Subtle Node.js compatibility edge cases (`ext/node`); large binary download size compared to pure-Rust tools; frequent bi-weekly releases.

---

## SWOT Analysis

* **Strengths:** Massive adoption (`109,169` stars, `MIT`), Rust Edition `2024`, permission-first defaults, integrated LSP/lint/fmt/test/JSR, and rapid security patching (`v2.9.9`–`v2.9.10`).
* **Weaknesses:** Huge V8 C++ dependency/RAM footprint; JS-layer permissions cannot replace OS sandboxing (`#37274` class); `-A` bypass habit.
* **Opportunities:** Clean `MIT` external runtime `Interop` for user TypeScript projects while Sharbh stays pure Rust + `WASI 0.3`.
* **Threats:** Competes aggressively with `bun` and Node.js across the JavaScript/TypeScript runtime market.

---

## Competitive Positioning and TCO

| Dimension | Deno (`v2.9.10`) | Sharbh Extension Host (`srx-wasm` / `MIT`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Engine | Rust + C++ V8 (`deno_v8`) | Pure Rust + `WASI 0.3` (`wasmtime`) |
| Idle RSS target | Heavy V8 runtime | `<25 MB` idle (`srx-wasm`) |
| Isolation | JS flags (`--allow-*`) | OS microVM / `srx-sandbox` (`ADR-0008`) |
| Ecosystem | JS / TS / JSR / Node compat | Polyglot WASI components |
| Role in Sharbh | Optional JS/TS `Interop` | First-party plugin runtime |

* **Operational TCO:** Lets JS/TS developers use Deno inside `srx-sandbox` without forcing V8's memory/compile cost onto every Sharbh installation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **TypeScript / web engineer:** Wants a zero-config secure JS/TS runtime with built-in LSP, formatter, test runner, and JSR publishing.
* **Platform operator:** Wants explicit `deploy.buildTimeout` and `deploy.runtime.memoryLimit` controls (`v2.9.9`) plus `lts` channel upgrades.
* **Security team:** Wants OS-level sandboxing around JS code, banned `-A` defaults, and `v2.9.10+` crypto/permission fixes.
* **Switching costs:** Low; `deno` stays optional `Interop` for user repos while Sharbh extensions run natively on `WASI 0.3`.

---

## STRIDE Threat Model

| Category | Risk in Deno (`v2.9.10`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Malformed raw EC key (`< v2.9.10`) | Require `v2.9.10+` validation (`#37211`) |
| **Tampering** | Unlocked remote module URL changes | Enforce `deno.lock` + `--cached-only` |
| **Repudiation** | Ad-hoc `deno run` bypasses audit | Record invocations + flags in `srx-audit.db` |
| **Information Disclosure** | Source-map read bypass (`< v2.9.9`) | OS `srx-sandbox` + `v2.9.9+` patch floor |
| **Denial of Service** | Infinite JS loop / memory spike | Set `--v8-flags`/timeout + sandbox cgroups |
| **Elevation of Privilege** | Script invokes `--allow-all` (`-A`) | Block `-A` inside untrusted repo tasks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Repo task passes `--allow-all` (`-A`) | Full host access | Critical | Flag lint | Reject `-A`; require scoped `--allow-*` |
| Binary `< v2.9.9` leaks disk source map | File read bypass | High | Version probe | Alert and pin `v2.9.10+` |
| Uncached URL import fetches hostile code | Supply-chain risk | High | Network policy | Use `--cached-only` + `deno.lock` |
| V8 embedded in Sharbh core | Massive RSS/build | High | Arch gate | Keep core plugins on `WASI 0.3` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | JavaScript/TypeScript engineers, full-stack web teams, and edge-compute developers wanting a modern, secure alternative to Node.js. |
| **Positioning & Messaging** | Markets "a modern runtime for JavaScript and TypeScript" (`deno.com`, `v2.9.10`) featuring Web standards, built-in tooling, and permissions under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `denoland/deno` (`109,169` stars), shell/Homebrew installers, JSR registry, Docker, and Deno Deploy. |
| **Pricing, Packaging & Monetization** | Free `MIT` runtime and CLI (`$0`); Deno Company monetizes commercial Deno Deploy hosting. Pricing/ARR details are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Massive developer PLG adoption (`109,169` stars) converting serverless JS/TS workloads into Deno Deploy and JSR ecosystems. |
| **Ecosystem, Partnerships & Moats** | Brand leadership, built-in LSP/lint/fmt/test toolchain, JSR registry, Node compatibility (`ext/node`), and `MIT` licensing. |
| **Retention, Expansion & Risks** | Faces fierce competition from `bun` and evolving Node.js built-ins (native TS stripping, `node --test`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support external `deno` (`MIT`) inside `srx-sandbox` for JS/TS repos while keeping Sharbh's own extension host tiny on `WASI 0.3` (`<25 MB`).
* **Zero-lock-in land-and-expand path:** Let TypeScript teams keep `deno.json`, `deno lsp`, and JSR workflows while Sharbh adds OS-level microVM isolation on top of JS flags.
* **Boundary messaging:** Enforce `v2.9.10+`, reject `-A`/`--allow-all` in untrusted tasks, and pin `--cached-only` + `deno.lock` offline (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Deno Effective Today

* Combines `MIT` licensing (`109,169` stars, `v2.9.10`), Rust Edition `2024`, permission-first defaults, integrated LSP/toolchain, JSR publishing, and responsive security fixes (`v2.9.9`–`v2.9.10`).

### How Sharbh Outperforms or Uses It

* **Optional JS/TS `Interop`:** Runs user Deno projects inside OS-isolated `srx-sandbox` with scoped `--allow-*` permissions.
* **Lightweight `WASI 0.3` plugins:** Avoids embedding C++ V8 into Sharbh core (`srx-wasm <25 MB` idle budget).
* **Lockfile & flag hygiene:** Blocks `-A` and enforces `deno.lock`/`--cached-only` on untrusted repos.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding V8's C++ binary, compile, and RAM footprint inside Sharbh core.
* Relying solely on language-layer permission flags without OS sandboxing (`#37274` class).
* Allowing `-A` / `--allow-all` shortcuts inside automated repository tasks.

---

## Primary Sources

* [denoland/deno Repository (MIT)](https://github.com/denoland/deno)
* [Deno Official Website](https://deno.com)
* [Deno `Cargo.toml`](https://github.com/denoland/deno/blob/main/Cargo.toml)
* [Deno `v2.9.10` Release Notes](https://github.com/denoland/deno/releases/tag/v2.9.10)

---

## Cross-References

* [yq Dossier](../yq/README.md)
* [jq Dossier](../jq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
