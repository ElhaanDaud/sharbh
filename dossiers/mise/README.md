# mise

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [jdx/mise](https://github.com/jdx/mise) *(renamed/transferred from `jdx/rtx` and `jdxcode/rtx`; `mise.jdx.dev`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** CLI (`Cargo.toml`, `Cargo.lock`, `Cross.toml`, `mise.toml`, crates.io `mise`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **mise** (`jdx/mise`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jdx/mise` | SPDX `MIT` | release `v2026.12.14` | stars `37,266` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pure-Rust `mise` binary (formerly `rtx`) managing dev tools, environment variables, and task runners. |
| **TUI** | None | Rich terminal output; no full-screen interactive TUI dashboard. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Partial | Integrates across shells, editors, and CI via unified `mise.toml` configuration. |
| **Web** | None | Documentation site at `mise.jdx.dev` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Per-host HTTP credentials (`v2026.12.14`):** Latest release adds scoped per-host HTTP authentication for private artifact mirrors and PyPI indexes.
* **Single declarative manifest (`mise.toml`):** Unifies tool-version pinning (asdf replacement), project environment variables (direnv replacement), and task execution (make/just replacement).
* **Supply-chain signing & agent hygiene:** Repo configures `.signpath`, `.oss-scanner`, `Cross.toml`, `.taplo.toml`, `.shellcheckrc`, `.agents`, `.claude`, `.codex`, `.cursor`, `AGENTS.md`, and `CLAUDE.md`.
* **Low open-issue discipline:** Only `24` open issues across `37,266` stars and `1,580` forks.

---

## Core Concepts and Technical Mechanisms

* **Unified polyglot environment manager:** Replaces `asdf`, `direnv`, `make`, and `just` with one pure-Rust `mise` binary distributed via `crates.io/crates/mise`.
* **Declarative TOML manifest:** Reads `[tools]`, `[env]`, and `[tasks]` tables from `mise.toml` and legacy `.tool-versions` files across shells, editors, and CI.
* **Directory-scoped activation:** Updates `PATH` and project environment variables per directory via shell hooks (`mise activate`) or shims without unreviewed script execution.
* **Explicit repository trust gate:** Requires `mise trust` approval before `mise` activates a workspace `mise.toml` that defines tool installers, tasks, or `LD_PRELOAD` overrides.
* **Reproducible tool installation:** Downloads and pins language runtimes via `mise install` and runs commands against pinned versions with `mise exec`.
* **Dependency-ordered task runner:** Executes cached, dependency-ordered project workflows via `mise run` inside the same single-binary CLI.
* **Per-host HTTP mirror authentication:** Adds scoped per-host HTTP credentials in `v2026.12.14` for private artifact mirrors and internal PyPI indexes.
* **Cross-compiled supply-chain hygiene:** Ships reproducible builds (`Cargo.lock`, `Cross.toml`, `Dockerfile`) backed by `.signpath` artifact signatures and `.oss-scanner` checks.
* **Repository lint and agent files:** Maintains `.taplo.toml`, `.shellcheckrc`, `.mise/`, `.cargo/`, `AGENTS.md`, and `CLAUDE.md` alongside `.agents/`, `.claude/`, `.codex/`, and `.cursor/`.
* **Low backlog release discipline:** Sustains high release velocity (`v2026.12.14`) with only `24` open issues across `37,266` GitHub stars.
* **Sharbh `Interop` trust boundary:** Sharbh keeps workspace automation in `cargo xtask` (`srx-xtask`) and confines optional `mise` execution inside `srx-sandbox` under `srx-policy` and `ByoProxyInjected`.

```mermaid
flowchart LR
    Repo["Workspace mise.toml"] --> Trust["Sharbh Trust Gate (srx-policy)"]
    Trust -.->|"Approved Interop"| Mise["mise v2026.12.14 (Rust CLI)"]
    Mise --> Tools["Pinned Polyglot Runtimes"]
    Mise --> Env["Scoped Env Vars / Private Mirrors"]
    Mise --> Tasks["Task Runner inside srx-sandbox"]
```

---

## Release Notes and Feature Evolution

* **`v2026.12.14` (`2026-12-19`, pushed `2026-12-21`, `37,266` stars, `1,580` forks, `MIT`):** High-velocity daily/weekly Rust release train adding per-host HTTP credentials for private mirrors and PyPI indexes, `.signpath` signing, and `.oss-scanner` supply-chain checks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Contains `.mise/`, `.cargo/`, `.agents/`, `.claude/`, `.codex/`, `.cursor/`, `.entire/`, `Cargo.toml`, `Cargo.lock`, `Cross.toml`, `Dockerfile`, `.signpath`, `.oss-scanner`, `CHANGELOG.md`, `AGENTS.md`, and `CLAUDE.md`.
* **Manifest format:** Uses project-local `mise.toml` for dev tools, env vars, and tasks.

---

## Developer Workflow Analysis

1. **Install CLI:** Operator installs `mise` via package manager, release binary, or `crates.io`.
2. **Declare workspace:** Team commits `mise.toml` pinning tool versions, env vars, and build tasks.
3. **Explicit trust step:** Developer inspects and approves a new repository's `mise.toml` before activating tools or env vars.
4. **Execute reproducibly:** Shell, IDE, or CI invokes pinned runtimes and tasks with optional private-mirror credentials (`v2026.12.14`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (fast single Rust CLI binary).
* **GitHub traction:** `37,266` stars, `1,580` forks, and `24` open issues on `jdx/mise` (`MIT`), release `v2026.12.14`.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted `mise.toml` risk:** Cloning an untrusted repo that declares custom tool installers, task scripts, or `PATH`/env overrides (`LD_PRELOAD`, proxy vars) poses immediate code-execution risk if auto-trusted.
* **Private-mirror credential handling:** `v2026.12.14` scopes HTTP credentials per host; Sharbh still routes secret storage through the OS keyring (`ByoProxyInjected`) rather than plaintext config files.
* **CVEs and advisories:** Verify downloaded tool checksums and `mise` binary signatures (`.signpath` / checksums) before enabling inside automated CI pipelines.
* **User pain points:** Rapid release cadence (`v2026.12.14`) requires update discipline; polyglot plugin/backend ecosystems inherit supply-chain risk from upstream language tarballs.

---

## SWOT Analysis

* **Strengths:** Fast pure-Rust binary (`37,266` stars, `MIT`, `24` open issues), unified tools/env/tasks ergonomics, `.signpath` signing, and per-host private-mirror auth (`v2026.12.14`).
* **Weaknesses:** Third-party runtime downloaders widen supply-chain surface; auto-activating repo `mise.toml` configs without strict trust gates risks arbitrary execution.
* **Opportunities:** Clean `Interop` target inside Sharbh for resolving user-managed Node/Python/Go toolchains without duplicating polyglot version managers inside `srx`.
* **Threats:** Hermetic build systems (`Nix`, `Bazel`) provide stronger bit-for-bit reproducibility for large monorepos than version-manager shims.

---

## Competitive Positioning and TCO

| Dimension | mise (`v2026.12.14`) | Sharbh `srx-xtask` + `srx-sandbox` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Pure-Rust CLI (`mise`) | Pure-Rust workspace automation (`cargo xtask`) |
| Primary role | Polyglot dev tools, env vars, tasks | Full ADE + fail-closed policy/sandbox host |
| Trust boundary | Explicit config trust prompt | Never weaken security via untrusted repo config |
| Secret custody | Per-host HTTP creds / env vars | OS keyring + `ByoProxyInjected` |
| Issue backlog | `24` open issues | First-party owned Cargo workspace |

* **Operational TCO:** Letting `mise` remain an optional `Interop` toolchain resolver avoids reimplementing dozens of language installers while keeping Sharbh's core automation lean and pure Rust.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Polyglot developer:** Wants one fast Rust CLI (`mise.toml`) replacing `asdf`, `direnv`, and `make` across shell, editor, and CI.
* **Enterprise platform team:** Wants per-host HTTP mirror credentials and signed binaries (`.signpath`) across private artifact registries.
* **Security-conscious Sharbh operator:** Wants repo `mise.toml` activation gated by explicit user approval inside `srx-sandbox`.
* **Switching costs:** Low; `mise` integrates out-of-process with zero lock-in to Sharbh internals and reads standard `.tool-versions` / `mise.toml` files.

---

## STRIDE Threat Model

| Category | Risk in mise (`v2026.12.14`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Compromised tool mirror serves trojanized runtime | Require checksum/signature pin before install |
| **Tampering** | Untrusted repo `mise.toml` overrides `PATH`/env | Deny auto-activation on untrusted workspaces |
| **Repudiation** | Silent tool upgrade alters build behavior | Record resolved tool versions in `srx-audit.db` |
| **Information Disclosure** | Global mirror token leaks across unrelated hosts | Scope HTTP creds per host + OS keyring proxy |
| **Denial of Service** | Unbounded parallel downloads saturate CI runner | Bound concurrency and timeouts inside `srx-sandbox` |
| **Elevation of Privilege** | Repo task runs shell script on bare host | Execute repo tasks only inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Agent auto-trusts malicious `mise.toml` | Arbitrary command execution | Critical | Trust-state policy check | Require explicit user trust; run inside sandbox |
| Upstream tool tarball fails checksum | Supply-chain compromise | High | Hash verifier | Fail closed on missing/mismatched checksum |
| Plaintext mirror token committed in repo | Credential leak | High | Secret scanner | Keep credentials in OS keyring (`ByoProxyInjected`) |
| Missing `mise` binary on fresh host | `Interop` step unavailable | Low | PATH probe | Surface clear install hint; keep `srx` working |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot developers and platform teams who replace `asdf`, `direnv`, and `make`/`just` with one fast Rust binary across laptops and CI. |
| **Positioning & Messaging** | Unified `MIT` Rust CLI (`jdx/mise`, `v2026.12.14`, formerly `rtx`) that pins dev tools, scoped env vars, and cached tasks in `mise.toml`. |
| **Distribution & Acquisition Channels** | High-velocity GitHub (`37,266` stars, `1,580` forks, `24` open issues), `mise.jdx.dev`, `crates.io/crates/mise`, Dockerfiles, and `.signpath` signed binaries. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI (`$0`). Enterprise sponsor or commercial revenue figures remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Individual engineers adopt `mise` as a faster drop-in `.tool-versions` runner, then standardize CI and private PyPI/artifact mirrors with `mise.toml`. |
| **Ecosystem, Partnerships & Moats** | Low issue backlog (`24` issues), `.oss-scanner` + `.signpath` hygiene, per-host HTTP mirror credentials (`v2026.12.14`), and repo configs (`.agents`, `.claude`, `.codex`, `.cursor`). |
| **Retention, Expansion & Risks** | Auto-trust on untrusted repo `mise.toml` `PATH`/env hooks risks arbitrary execution. Third-party runtime tarballs inherit upstream supply-chain exposure. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support `mise` strictly as an optional out-of-process `Interop` polyglot toolchain resolver inside `srx-sandbox`, gated by explicit user trust in `srx-policy` (`ADR-0007`).
* **Zero-lock-in land-and-expand:** Respect existing `mise.toml` manifests inside sandboxed runs, and route HTTP mirror tokens through `ByoProxyInjected`. Record resolved versions in `srx-audit.db`, and keep Sharbh builds self-contained in `cargo xtask` (`srx-xtask`).
* **Boundary messaging:** Never duplicate polyglot version managers inside `srx`, and never let untrusted repository `mise.toml` hooks weaken Sharbh security defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes mise Effective Today

* Replaces fragmented shell tools (`asdf`, `direnv`, task runners) with one crisp, `MIT`-licensed pure-Rust CLI (`37,266` stars, `24` open issues, `v2026.12.14`) adding `.signpath` signing and per-host private-mirror credentials.

### How Sharbh Outperforms or Uses It

* **Fail-closed `Interop` wrapper:** Lets operators opt into `mise` inside `srx-sandbox` for polyglot toolchains while refusing to auto-trust untrusted repository `mise.toml` files or env overrides.
* **Pure-Rust Sharbh automation:** Keeps Sharbh's own builds, packaging, and checks self-contained in `cargo xtask` with zero external runtime downloads required.
* **Keyring-backed credentials:** Moves per-host HTTP mirror credentials behind `ByoProxyInjected` so tokens never sit in plaintext env files.

### Structural Weaknesses Sharbh Refuses to Inherit

* Auto-activating untrusted repository config hooks or `PATH`/env overrides outside a sandbox.
* Implicitly trusting third-party runtime downloaders without checksum/signature enforcement.
* Storing private mirror tokens in ambient shell environment variables.

---

## Primary Sources

* [jdx/mise Repository (MIT)](https://github.com/jdx/mise)
* [jdx/mise Releases](https://github.com/jdx/mise/releases)
* [jdx/mise Issues](https://github.com/jdx/mise/issues)
* [mise on crates.io](https://crates.io/crates/mise)
* [mise Official Documentation](https://mise.jdx.dev/)

---

## Cross-References

* [GitHub Agentic Workflows Dossier](../gh-aw/README.md)
* [CI Agent Actions Cluster](../ci-agent-runners/README.md)
* [Colima Dossier](../colima/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
