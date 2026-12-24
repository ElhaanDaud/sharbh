# Bun

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [oven-sh/bun](https://github.com/oven-sh/bun) *(`bun.com`)*
* **Access & License:** Mixed — **`MIT` core** (`LICENSE.md`), statically links **`LGPL-2` WebKit/JavaScriptCore** and **`LGPL-2.1` `tinycc`** *(external CLI only; GitHub API reports `NOASSERTION`)*
* **Language / Stack:** **Rust** (`Cargo.toml` workspace, `101.9 MB`) + **C++** (`12.6 MB`, JavaScriptCore bindings) + **TypeScript** (`10.9 MB`) single-binary JS/TS runtime, bundler, test runner, and package manager
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Bun** (`oven-sh/bun`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oven-sh/bun` | SPDX `NOASSERTION` | release `bun-v1.5.0` | stars `97,595` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single `bun` executable covering runtime, `bun test`, `bun build`, `bun install`, and `bunx`. |
| **TUI** | Partial | Interactive test/watch output and ANSI package-install progress bars. |
| **Desktop GUI** | None | Headless CLI and runtime toolchain. |
| **IDE** | Partial | Root repo ships `.claude/`, `.cursor/`, `.vscode/`, `.lldbinit`, `AGENTS.md`, and `CLAUDE.md`. |
| **Web** | Partial | Built-in HTTP/WebSocket server (`src/http`) and bundler; no hosted admin console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Major architectural shift to Rust:** `bun-v1.5.0` (`README.md`, `Cargo.toml`) is written in **Rust** (`101.9 MB` of repo bytes, `resolver = "2"` workspace across `src/bundler`, `src/lint`, `src/sema`, `src/aot`, `src/http`, `src/install`), replacing the legacy Zig codebase.
* **Critical `LGPL` static-link boundary (`LICENSE.md`):** Although Bun itself is `MIT`, the binary statically links `JavaScriptCore`/WebKit (`LGPL-2`) and `tinycc` (`LGPL-2.1`), requiring relinkable object files if redistributed statically.
* **Other linked libraries (`LICENSE.md`):** Lists `boringssl`, `lol-html` (`BSD-3-Clause`), `lsquic` (`MIT`/`BSD-3-Clause`), `simdutf` (`Apache-2.0`), `uSockets` (`Apache-2.0`), and `libicu` 79 data.
* **Lint and AOT crates in-tree:** Includes `src/lint/oxlint`, `src/lint/eslint`, `src/lint/typescript`, `src/lint/react_compiler`, and `src/aot` inside `Cargo.toml`.

---

## Core Concepts and Technical Mechanisms

* **All-in-one JS/TS single binary:** Combines Node-compatible runtime, bundler, package manager (`bun.lock`), test runner, and linter into one executable.
* **Rust core + JavaScriptCore engine:** Pairs Rust workspace crates (`src/bundler`, `src/resolver`, `src/http`, `src/parsers`) with patched `oven-sh/webkit` JavaScriptCore over C++ bindings.
* **Fast startup and low memory focus:** Targets lower cold-start latency and RSS than Node.js V8 stacks for CLI scripts and tooling.
* **Strict `LGPL` isolation in Sharbh:** Sharbh must **never** copy code from Bun's binary bundle or statically link Bun/JavaScriptCore/tinycc crates into Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Out-of-process project toolchain:** User JavaScript/TypeScript repositories invoking `bun` run strictly as external subprocesses inside `srx-sandbox`.
* **Why Sharbh uses it as Interop:** Sharbh executes its own plugins on `WASI 0.3` and invokes `bun` (`bun-v1.5.0`) only as an optional external CLI inside `srx-sandbox` for user JS/TS builds and tests.

```mermaid
flowchart LR
    Repo["User JS/TS Repo (bun.lock)"] --> Sbx["srx-sandbox (No Ambient Creds)"]
    Sbx -.->|"Out-of-Process CLI Only"| Bun["bun-v1.5.0 (MIT + Static LGPL)"]
    Core["Sharbh Core / Plugins (MIT)"] --> WASI["WASI 0.3 Runtime"]
```

---

## Release Notes and Feature Evolution

* **`bun-v1.5.0` (`2026-12-18`, pushed `2026-12-23`, `97,595` stars, `NOASSERTION`):** Rust-based single-binary runtime (`README.md`, `Cargo.toml`) shipping bundler, resolver, linter (`oxlint`/`eslint`/`react_compiler`), AOT modules, and JavaScriptCore (`libicu` 79) under `LICENSE.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `resolver = "2"`, members spanning `src/bundler`, `src/css`, `src/http`, `src/install`, `src/sema`, `src/lint/*`, `src/aot/*`.
* **Lockfile and config:** `bun.lock`, `bunfig.node-test.toml`, `LICENSE.md`.
* **Governance docs:** `AGENTS.md`, `CLAUDE.md`, `REVIEW.md`, `SECURITY.md`, `.aikido`.

---

## Developer Workflow Analysis

1. **Out-of-process execution only:** Run `bun install`, `bun test`, or `bun run` strictly as sandboxed subprocesses on user JS/TS repositories.
2. **Block lifecycle script risk:** Disable or human-gate untrusted `postinstall` / `bunx` scripts from unreviewed packages.
3. **Zero crate or static linkage:** Never vendor or link `oven-sh/bun`, `oven-sh/webkit`, or `tinycc` inside Sharbh's `Cargo.toml`.
4. **Keep Sharbh plugins on `WASI 0.3`:** Avoid binding ADE extensions to a JS/TS runtime or `LGPL` object-relink obligation.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `97,595` stars and `5,291` forks on `oven-sh/bun` (`NOASSERTION` on GitHub API), release `bun-v1.5.0`.
* **Codebase composition (GitHub languages API):** Rust `101,970,368` bytes, C++ `12,610,637` bytes, TypeScript `10,955,409` bytes, Python `1,656,509` bytes, C `677,556` bytes.
* **Startup and throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`LGPL-2` / `LGPL-2.1` static linking:** Redistributing a modified or bundled `bun` binary triggers object-relink compliance obligations for WebKit/JavaScriptCore and `tinycc` (`LICENSE.md`).
* **Ambient filesystem and network access:** Unlike Deno's default-deny permissions, `bun` grants scripts full host filesystem, env, and network access unless wrapped in an OS sandbox.
* **Package lifecycle supply-chain risk:** `bun install` / `bunx` execute arbitrary package scripts or downloaded code inside developer environments if unguarded.
* **User pain points:** Edge-case Node.js API compatibility gaps; binary redistribution license audits (`NOASSERTION`); fast major-rewrite churn (Zig to Rust).

---

## SWOT Analysis

* **Strengths:** Massive adoption (`97,595` stars), Rust rewrite (`bun-v1.5.0`), all-in-one single binary, fast JS/TS startup, and integrated bundler/linter/test runner.
* **Weaknesses:** Static **`LGPL-2` WebKit/JSC** and **`LGPL-2.1` `tinycc`** complicate redistribution; ambient host permissions without Deno-style flags; `NOASSERTION` SPDX metadata.
* **Opportunities:** Gives Sharbh users fast optional JS/TS build and test `Interop` inside `srx-sandbox` without adding JS runtimes to Sharbh core.
* **Threats:** Competes intensely with `deno` (`MIT`, permission-first) and Node.js across JS/TS runtime mindshare.

---

## Competitive Positioning and TCO

| Dimension | Bun (`bun-v1.5.0`) | Sharbh Plugin Host (`WASI 0.3`) |
| --- | --- | --- |
| Primary license | `MIT` + static **`LGPL-2`/`2.1`** | Clean-room `MIT` core |
| Implementation | Rust + C++ (JavaScriptCore) | Pure Rust (`Edition 2024`) |
| Permission model | Ambient host access | Capability-gated `WASI 0.3` |
| Bundling in Sharbh | Excluded (external CLI only) | Native workspace runtime |
| Upgrade / lockfile | `bun.lock` / `bun upgrade` | Cargo + reproducible `WASI` |
| Role in Sharbh | Optional JS/TS `Interop` | First-party extension runtime |

* **Operational TCO:** Lets JS/TS teams keep `bun` speed inside sandboxes while sparing Sharbh from `LGPL` relink compliance and ambient-script exposure.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend / full-stack engineer:** Wants one fast binary for installing packages, running TypeScript directly, bundling assets, and executing tests.
* **Legal / compliance team:** Wants strict verification that zero `LGPL-2` JavaScriptCore or `LGPL-2.1` `tinycc` artifacts link into Sharbh's `MIT` binary.
* **Security operator:** Wants ambient-permission JS/TS builds wrapped inside `srx-sandbox` with stripped cloud tokens.
* **Switching costs:** Low for standard TypeScript/ESM packages; medium when relying on Bun-specific APIs (`Bun.serve`, `Bun.sql`) or custom `bun.lock` scripts.

---

## STRIDE Threat Model

| Category | Risk in Bun (`bun-v1.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Typosquatted `bunx` package execution | Pin lockfiles + approve `bunx` runs |
| **Tampering** | `LGPL` deps linked into `MIT` core | External CLI only; zero Cargo link |
| **Repudiation** | Silent `bun upgrade` alters toolchain | Log exact binary hash in `srx-audit.db` |
| **Information Disclosure** | Ambient script reads `~/.ssh` or env | Strip creds + mount minimal `srx-sandbox` |
| **Denial of Service** | Unbounded bundler or install memory | Enforce timeout + memory caps |
| **Elevation of Privilege** | Malicious `postinstall` script exec | Sandbox + gate lifecycle scripts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Bun crate or JSC linked into Sharbh | `LGPL` compliance breach | Critical | CI license audit | Keep `bun` strictly out-of-process |
| Untrusted `bun` script reads secrets | Credential theft | Critical | Env scrub audit | Run inside `srx-sandbox` with no secrets |
| `bunx` runs malicious package | Arbitrary code exec | High | Action policy | Require approval before remote `bunx` |
| Non-pinned `bun upgrade` drifts CI | Build breakage | Medium | Version receipt | Pin `bun` version per repo lockfile |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | JavaScript/TypeScript developers, frontend teams, and full-stack startups seeking faster alternatives to Node.js, npm, and Jest. |
| **Positioning & Messaging** | Markets the fast all-in-one JavaScript and TypeScript toolkit (`bun.com`, `bun-v1.5.0`) as a drop-in Node.js replacement written in Rust. |
| **Distribution & Acquisition Channels** | Distributed via `oven-sh/bun` (`97,595` stars), curl/PowerShell installers, `npm install -g bun`, Docker, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free open-source binary (`$0`). Upstream commercial/acquisition terms and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral benchmark-led PLG: instant startup wins convert individual engineers, pulling `bun install` and `bun test` into team CI. |
| **Ecosystem, Partnerships & Moats** | Huge `97,595`-star brand, single-binary DX, Node.js drop-in target, and integrated Rust bundler/linter (`oxlint`/ESLint/React compiler). |
| **Retention, Expansion & Risks** | Strong DX stickiness; `LGPL` static linking limits permissive redistribution and competes directly with `MIT` permission-first `deno`. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support user JS/TS repos using `bun` strictly as an out-of-process `Interop` CLI inside `srx-sandbox`.
* **Zero-lock-in land-and-expand path:** Keep Sharbh's own extension and automation plane on clean-room `MIT` Rust and capability-gated `WASI 0.3`.
* **Boundary messaging:** Enforce zero static linkage to `LGPL-2` JavaScriptCore / `LGPL-2.1` `tinycc`, strip secrets before script runs, and gate `bunx` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Bun Effective Today

* Sets the speed and consolidation bar for JS/TS tooling (`97,595` stars, `bun-v1.5.0`), now rebuilt in Rust while uniting runtime, bundler, linter, test runner, and package manager.

### How Sharbh Outperforms or Uses It

* **Clean `MIT` + `WASI 0.3` core:** Keeps Sharbh plugins capability-gated with zero `LGPL` static-link or object-relink requirements.
* **Sandboxed ambient-script safety:** Wraps user `bun` commands inside `srx-sandbox` with stripped environment secrets.
* **Pinned provenance:** Records exact `bun` version and digest per task inside `srx-audit.db`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Statically linking `LGPL-2` WebKit/JavaScriptCore or `LGPL-2.1` `tinycc` inside a permissive `MIT` binary.
* Default ambient filesystem, env, and network access for arbitrary package scripts.
* Silent `curl | bash` or unpinned auto-upgrades inside reproducible builds.

---

## Primary Sources

* [oven-sh/bun Repository](https://github.com/oven-sh/bun)
* [Bun `LICENSE.md` (MIT + Static LGPL Notice)](https://github.com/oven-sh/bun/blob/main/LICENSE.md)
* [Bun Official Website](https://bun.com)
* [Bun `bun-v1.5.0` Release Notes](https://github.com/oven-sh/bun/releases/tag/bun-v1.5.0)

---

## Cross-References

* [Deno Dossier](../deno/README.md)
* [yq Dossier](../yq/README.md)
* [jq Dossier](../jq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
