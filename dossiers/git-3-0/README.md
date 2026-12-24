# Git 3.0 CLI & Spec (`BreakingChanges.adoc`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [Git Documentation](https://git-scm.com/docs) | [Git BreakingChanges.adoc](https://git-scm.com/docs/BreakingChanges) | [git/git](https://github.com/git/git)
* **Access & License:** Public open specification; `git` CLI **`GPL-2.0`** (invoked strictly out-of-process as `Interop`, never linked into `MIT` Sharbh)
* **Language / Stack:** **C + Rust** build components (`BreakingChanges.adoc`: `SHA-256` default object format, `reftable` ref backend, `main` default branch)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Git 3.0 CLI & Spec** (`BreakingChanges.adoc`)
<!-- srx:research:start -->
* **Verified Snapshot:** spec `Git 3.0 BreakingChanges.adoc` (`SHA-256` + `reftable` + `main` default) | CLI `GPL-2.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standard `git` binary invoked out-of-process across Linux, macOS, and Windows. |
| **TUI** | Partial | Bundled `git add -p`, `gitk` (Tcl/Tk), and ecosystem TUIs (`lazygit`, `jj`). |
| **Desktop GUI** | Partial | Embedded behind external desktop GUIs and ADEs. |
| **IDE** | Partial | Universal backend across every modern IDE and forge. |
| **Web** | Partial | Wire protocols (`packfile`, `upload-pack`) serve GitHub, GitLab, Forgejo, and Radicle. |
| **Mobile** | Partial | Accessed through mobile Git forge apps or pure-Rust/`libgit2` clients. |
| **Tablet** | Partial | Same remote/library model. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Breaking change 1 — `SHA-256` default object format:** New Git 3.0 repositories default to `64`-char hex `SHA-256` object IDs (`32` raw bytes) instead of `40`-char `SHA-1` (`20` raw bytes); existing `SHA-1` repos continue working separately (not transparently cross-compatible).
* **Breaking change 2 — `reftable` default ref backend:** Replaces loose/packed `.git/refs/*` files with binary indexed `reftable` storage for scalable branch/tag operations in large monorepos.
* **Breaking change 3 — `main` default branch:** Standardizes `git init` default branch naming globally on `main` instead of legacy `master`.
* **Hookless & sandbox-safe env vars:** Sharbh sets `GIT_CONFIG_NOSYSTEM=1`, empty `core.hooksPath`, and stripped credential helpers when invoking `git` inside sandboxes.

---

## Core Concepts & Technical Mechanisms

Git `3.0` (`BreakingChanges.adoc`) marks Git's first major breaking cycle since `2.0` (2014), shifting repository defaults to `SHA-256` object IDs, binary `reftable` refs, and `main` default branches while introducing `Rust` build components alongside `C`.

* **Collision-resistant object hashing (`SHA-256`):** Eliminates structural `SHA-1` collision exposure using `32`-byte (`64`-hex-char) digests across commit graphs, trees, and signed tags.
* **Indexed `reftable` storage:** Compacts millions of refs with binary search and atomic multi-ref transactions, removing `.git/refs/*` directory-scan bottlenecks.
* **`main` default branch:** Standardizes `git init` globally on `main` instead of legacy `master`.
* **Incremental `2.x`-to-`3.0` rollout:** Core flags (`--object-format=sha256`, `--ref-format=reftable`) ship experimentally in late `Git 2.x` ahead of the full `Git 3.0` transition.
* **Tagged OID storage requirement:** Provenance databases must store `(oid_algo: u8, oid_bytes: BLOB)` rather than hardcoded `[u8; 20]` `SHA-1` keys.
* **`packfile` & `upload-pack` wire protocols:** Serve `GitHub`, `GitLab`, `Forgejo`, and `Radicle` remotes consistently across object formats.
* **Safe sandbox env controls:** Setting `GIT_CONFIG_NOSYSTEM=1`, empty `core.hooksPath`, and stripped credential helpers neutralizes hostile repo configs.
* **Out-of-process `GPL-2.0` boundary:** Calling the user's `git` binary over pipes preserves Sharbh's clean `MIT` license boundary cleanly.
* **Pure-Rust `gix` primary layer:** `srx-vcs` pairs permissive `gix` (`gitoxide`) for local reads/writes with optional `git` CLI fallback (`Interop`).
* **Mixed `C` + `Rust` upstream build:** Adds `Rust` components inside `git/git` while keeping the CLI package licensed `GPL-2.0`.

```mermaid
flowchart LR
    Srx["srx-vcs (MIT Pure Rust)"] --> Tag["Tagged OID: (oid_algo: u8, oid_bytes: BLOB)"]
    Tag --> Sha1["Git 2.x Repo (SHA-1, 20 bytes, files)"]
    Tag --> Sha2["Git 3.0 Repo (SHA-256, 32 bytes, reftable)"]
    Srx -- "Out-of-process Interop (GPL-2.0)" --> Cli["git CLI (GIT_CONFIG_NOSYSTEM=1, empty hooks)"]
```

---

## Release Notes and Feature Evolution

* **`Git 2.x` preview flags:** Introduced opt-in `--object-format=sha256` and `--ref-format=reftable` ahead of `Git 3.0`.
* **`Git 3.0 BreakingChanges.adoc` (verified `2026-12-20`):** Declares `SHA-256` object format, `reftable` backend, and `main` default branch alongside `Rust` build components.
* **Sharbh intake status:** Permanent optional out-of-process **`Interop`** target—never linked into `MIT` Sharbh crates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--object-format=sha256` | `git init` | `32`-byte (`64`-hex) `SHA-256` OID | `(oid_algo: u8, oid_bytes: BLOB)` |
| `--ref-format=reftable` | `git init` | Binary indexed ref backend | Plumbing / `gix` (no `.git/refs/` scrape) |
| `GIT_CONFIG_NOSYSTEM=1` | Sandbox env | Ignores ambient system config | Mandatory in `srx-sandbox` |
| `core.hooksPath=""` | Config | Disables untrusted repo hooks | Hookless safe `git` invocation |
| `core.fsmonitor` / `sshCommand` | Config | Arbitrary exec if untrusted | Stripped inside `srx-vcs` calls |

---

## Developer Workflow Analysis

1. **Read/write locally:** `srx-vcs` handles routine object/diff/tree work via pure-Rust `gix` (`Foundation`) using tagged `(oid_algo, oid_bytes)` schemas.
2. **Invoke fallback CLI:** When unsupported `reftable`/remote edge cases arise, Sharbh invokes the user's `git` binary out-of-process with `GIT_CONFIG_NOSYSTEM=1` and empty `core.hooksPath`.
3. **Preserve provenance:** `srx-audit.db` links immutable `ChangeId` records to either `SHA-1` or `SHA-256` commits cleanly.
4. **Prevent untrusted exec:** Untrusted repo hooks and `core.fsmonitor` commands remain disabled unless explicitly authorized.

---

## Empirical Metrics and Benchmarks

* **Object ID size shift:** `20` raw bytes (`40` hex chars) in `SHA-1` vs. `32` raw bytes (`64` hex chars) in `SHA-256`.
* **`reftable` monorepo scaling:** Eliminates loose-ref filesystem churn and speeds atomic ref updates sharply (`Unmeasured` exact delta inside Sharbh CI).
* **Legacy tooling break rate:** Tools hardcoding `[u8; 20]`, 40-char regexes, or direct `.git/refs/` reads fail silently on `Git 3.0` repos.

---

## Security Posture, CVEs, and User Pain Points

* **`GPL-2.0` linkage boundary:** Never vendor or link `git` C source code inside Sharbh's `MIT` workspace; invoke out-of-process only.
* **Untrusted `.git/config` and hooks (pain point):** Cloning or opening untrusted repos runs arbitrary `core.hooksPath`, `core.fsmonitor`, or `core.sshCommand` binaries unless disabled cleanly.
* **Hardcoded `SHA-1` database schemas (pain point):** Provenance stores keyed on fixed `40`-char strings break silently or collide when users adopt `SHA-256` repos.
* **Direct `.git/refs/` scraping:** Bypassing Git plumbing fails completely against binary `reftable` backends.
* **CVEs and advisories:** Host-installed `git` carries OS patch responsibility; Sharbh neutralizes config/hook exec vectors via `GIT_CONFIG_NOSYSTEM=1` and `srx-sandbox`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Universal VCS standard; `SHA-256` collision resistance; scalable binary `reftable` backend; standardized `main` default branch. |
| **Weaknesses** | `GPL-2.0` prevents linking inside `MIT` core; `SHA-1`/`SHA-256` dual-format ecosystem lag; untrusted hook/config exec vectors; no native `ChangeId` prompt links. |
| **Opportunities** | Supporting tagged `(oid_algo, oid_bytes)` schemas and `reftable`-safe `gix` + hookless `git` `Interop` on day one inside `srx-vcs`. |
| **Threats** | Silent breakage of tools assuming `[u8; 20]` OIDs or `.git/refs/` layouts, plus RCE from untrusted `.git/config` hooks. |

### Strategic Takeaways

* **SO:** Store `(oid_algo: u8, oid_bytes: BLOB)` alongside immutable `ChangeId` in `srx-vcs` + `srx-audit.db` from day one (`FF-VCS-001`).
* **WO:** Pair pure-Rust `gix` (`Foundation`) with hookless out-of-process `git` plumbing (`Interop`) cleanly across `reftable` repos.
* **ST:** Keep `GPL-2.0` `git` strictly outside Sharbh's `MIT` Cargo graph and invoke with `GIT_CONFIG_NOSYSTEM=1` + empty `core.hooksPath` (`ADR-0001`, `ADR-0006`).
* **WT:** Never hardcode `40`-char `SHA-1` regexes or scrape `.git/refs/` directly.

---

## Competitive Positioning and TCO

| Dimension | `git` CLI (`GPL-2.0` `Interop`) | `gix` (`MIT` `Foundation`) | `Sharbh` (`srx-vcs` Hybrid) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `GPL-2.0` (out-of-process) | Permissive pure Rust | `MIT` core (`$0`) | Clean boundary |
| **Idle Footprint** | Short-lived subprocess | Zero daemon / in-process | Inside `<50 MB` `srxd` | Fast native |
| **Offline / Air-Gap** | Fully local | Fully local | Full `AirgapLocal` default | Local-first |
| **Git 3.0 Ready** | Native (`SHA-256`/`reftable`) | Progressive support | Tagged OID day one | Zero migration |
| **Sharbh Status** | Optional `Interop` | Primary `Foundation` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Monorepo Engineer** | Manage millions of refs reliably. | Loose `.git/refs/` churn slows ops. | Low; `reftable` plumbing-safe. | `gix` + `reftable` `Interop`. |
| **Security Engineer** | Block untrusted `.git/config` RCE. | Ambient hooks/`fsmonitor` run code. | Zero; hookless default env. | `GIT_CONFIG_NOSYSTEM=1` + sandbox. |
| **ADE Maintainer** | Avoid `SHA-1` -> `SHA-256` breaks. | Fixed `40`-char schemas fail `3.0`. | Zero; tagged OID day one. | `(oid_algo, oid_bytes)` + `ChangeId`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | `SHA-1` collision forges legacy commit ID. | `Git 3.0` `SHA-256` default. | Prefer `SHA-256` + SSH-signed commits. |
| **Tampering** | Malicious repo sets `core.fsmonitor` / hooks. | Empty `core.hooksPath` flag. | Strip dangerous keys in `srx-sandbox`. |
| **Repudiation** | Disputed agent edit vs human commit. | Signed commits/tags. | Immutable `ChangeId` in `srx-audit.db`. |
| **Information Disclosure** | Ambient credential helper leaks token. | Strip helpers in sandbox. | Host credential-injecting egress proxy. |
| **Denial of Service** | Loose-ref churn stalls monorepo status. | `reftable` binary storage. | `gix` + `reftable` + CoW worktrees. |
| **Elevation of Privilege** | Repo `core.sshCommand` runs arbitrary bin. | `GIT_CONFIG_NOSYSTEM=1` + allowlist. | Fail-closed `srx-sandbox` jail. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted `.git/config` hook RCE** | Critical | Medium | Host compromise on clone | Config sanitizer | Force hookless `srx-sandbox` invocation. |
| **`SHA-1` schema fails on `SHA-256` repo** | High | High | Broken provenance DB | OID length mismatch | Tagged `(oid_algo, oid_bytes)` day one. |
| **Direct `.git/refs/` read breaks `reftable`** | High | High | Empty branch/tag list | Missing ref error | Plumbing + `gix` only. |
| **`GPL-2.0` source linked into `MIT` core** | Critical | Low | License compliance breach | `cargo-deny` / audit | Out-of-process `Interop` pipes only. |
| **Mixed `SHA-1`/`SHA-256` remote push error** | Medium | Medium | Rejected push | Remote error | Detect format per repo explicitly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Every software organization, monorepo platform team, and Git forge maintainer that prepares repositories and CI tooling for `SHA-256`, `reftable`, and `main` defaults. |
| **Positioning & Messaging** | Establishes `Git 3.0` (`BreakingChanges.adoc`) as the canonical next-generation VCS baseline that fixes `SHA-1` collision limits and `.git/refs/` scale bottlenecks. |
| **Distribution & Acquisition Channels** | Distributes globally via upstream `git/git` source releases, OS package managers, IDE bundles, and hosted Git forges (`GitHub`, `GitLab`, `Forgejo`, `Radicle`). |
| **Pricing, Packaging & Monetization** | Ships as `$0` `GPL-2.0` open-source infrastructure (`git/git`); commercial monetization occurs indirectly through hosted forges and enterprise developer platforms. |
| **Sales Motion & Adoption Loop** | Standards-driven transition: preview `--object-format=sha256` and `--ref-format=reftable` in `Git 2.x` before OS distributions and forges shift `git init` defaults in `Git 3.0`. |
| **Ecosystem, Partnerships & Moats** | Universal ecosystem ubiquity across `packfile`/`upload-pack` wire protocols, hardware/SSH signing, and every modern forge forms a near-absolute VCS moat. |
| **Retention, Expansion & Risks** | `GPL-2.0` forbids links into `MIT` workspaces, tools that hardcode `[u8; 20]` `SHA-1` or `.git/refs/` reads break silently, and untrusted `.git/config` hooks enable RCE. |

### Sharbh Counter-GTM Playbook

* **License-clean `Interop` compatibility:** Position the `GPL-2.0` `git` binary strictly as an out-of-process `Interop` fallback invoked over pipes, and keep Sharbh's `MIT` Cargo graph zero-copyleft (`ADR-0001`, `ADR-0006`).
* **Zero-migration `Git 3.0` native path:** Execute local VCS operations via pure-Rust `gix` (`Foundation`) inside `srx-vcs`, and store tagged `(oid_algo: u8, oid_bytes: BLOB)` alongside `ChangeId` in `srx-audit.db` from day one (`FF-VCS-001`). Isolate external `git` calls in `srx-sandbox` with `GIT_CONFIG_NOSYSTEM=1` and empty `core.hooksPath` (`ADR-0007`).
* **Optional CLI boundary messaging:** Keep external `git` optional for `reftable` or remote edge cases while users stay safe from `[u8; 20]` assumptions and hostile `.git/config` `core.fsmonitor` or `core.sshCommand` vectors.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Universal distributed version-control standard with modern `SHA-256` security, `reftable` scalability, and `main` defaults.

### How Sharbh Outperforms or Uses It

* **Tagged OID schema day one (`srx-vcs` + `srx-audit.db`):** Stores `(oid_algo: u8, oid_bytes: BLOB)` alongside immutable `ChangeId` so `SHA-1` and `SHA-256` repos work without schema migrations (`ADR-0001`, `ADR-0003`, `FF-VCS-001`).
* **Zero direct `.git/refs/` assumptions:** Uses pure-Rust `gix` (`Foundation`) and out-of-process `git` plumbing (`Interop`) cleanly with `reftable` support (`ADR-0002`, `ADR-0006`).
* **Hookless sandbox-safe invocation (`srx-sandbox`):** Runs external `git` strictly with `GIT_CONFIG_NOSYSTEM=1`, empty hooks path, refspec allowlists, and host-injected credentials (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link or bundle `GPL-2.0` `git` source inside Sharbh's `Apache-2.0` core.
* Never hardcode `[u8; 20]` / 40-char `SHA-1` assumptions or scrape `.git/refs/` files directly.
* Never run untrusted repository hooks or `core.fsmonitor` commands automatically.

---

## Primary Sources

* [Git BreakingChanges.adoc (Git 3.0 Spec)](https://git-scm.com/docs/BreakingChanges)
* [Git Official Documentation](https://git-scm.com/docs)
* [git/git Repository (`GPL-2.0`)](https://github.com/git/git)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Graphite Dossier](../graphite/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
