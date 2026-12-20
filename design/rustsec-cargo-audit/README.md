# RustSec / cargo-audit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [rustsec/rustsec](https://github.com/rustsec/rustsec)
* **Access & License:** **RustSec** (`rustsec`, `cargo-audit`): **`Apache-2.0 OR MIT`**; **`advisory-db`**: mixed **`CC0-1.0`** and GitHub-imported **`CC-BY-4.0`** (attribute in `NOTICE`)
* **Language / Stack:** **Rust** library crate (`rustsec`) and CLI binary (`cargo-audit`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rustsec` / `cargo-audit`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rustsec/rustsec` | SPDX `NOASSERTION` | release `platforms/v4.4.1` | stars `2,018` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

RustSec maintains an open advisory database and pure-Rust audit tools for Rust dependency lockfiles. `cargo-audit` wraps the `rustsec` crate and compares `Cargo.lock` entries against known advisories.

* **Lockfile checks:** The engine parses `Cargo.lock` dependency graphs and matches crate names and SemVer versions against advisory ranges.
* **Advisory classes:** Advisories report security vulnerabilities (`RUSTSEC-YYYY-NNNN`), yanked crates, unsound APIs, and unmaintained packages.
* **Pure-Rust `gix` migration:** Recent `rustsec` releases migrate Git fetch logic from C `libgit2` (`git2`) to pure-Rust `gix` (Gitoxide). This change removes C linker complexity for database sync tasks.
* **Offline snapshot format:** Sharbh compiles verified advisory records into a local `srx-advisory.db` snapshot. The verifier records `advisory_db_sha256` with each scan envelope to track database staleness.
* **Mixed database license:** Original RustSec entries use `CC0-1.0`. Entries imported from GitHub Security Advisories use `CC-BY-4.0`. Release builds must retain upstream attribution in `NOTICE`.

```mermaid
flowchart LR
    Lock["Cargo.lock"] --> Parser["srx-verify AdvisoryCheck trait"]
    Db["srx-advisory.db snapshot"] --> Parser
    Sha["advisory_db_sha256"] --> Env["VerificationEnvelope"]
    Parser --> Env
    Parser --> RustSec["rustsec crate (default-features = false)"]
```

### Critical Feature Trap (`git2`, `openssl-sys`, `native-tls`)

Set `default-features = false` on the `rustsec` dependency in `Cargo.toml`. Default or legacy feature sets can pull `git2`, `openssl-sys`, `native-tls`, and unproxied HTTPS clients into the build graph.

1. Disable default features with `default-features = false`.
2. Omit online Git fetch and unproxied HTTPS features inside core Sharbh crates.
3. Read advisories from the local `srx-advisory.db` snapshot inside `srx-verify`.
4. Reject network egress inside `AirgapLocal` workspaces.
5. Verify `Cargo.lock` in CI so `git2`, `openssl-sys`, and `native-tls` never enter `srx-verify`.

---

## Surface Audit

| Surface | Upstream Status | Sharbh Replacement or Notes |
| --- | --- | --- |
| `CLI` | `cargo-audit` binary with `--json`, `--db`, `--no-fetch`, and `--stale` flags. | `srx audit` reads `srx-advisory.db` offline and emits JSON and `SARIF 2.1.0`. |
| `TUI` | None. Upstream outputs plain or ANSI terminal text only. | Sharbh displays advisory findings and `advisory_db_sha256` age in the verification pane. |
| `Desktop GUI` | None. | Sharbh renders dependency trees and remediation targets inside its desktop verification view. |
| `IDE` | None upstream. Third-party VS Code wrappers call `cargo-audit` as a subprocess. | Sharbh shows inline diagnostics on `Cargo.toml` and `Cargo.lock` through `srx-editor`. |
| `Web` | `rustsec.org` hosts a static advisory index and search site. | Sharbh serves read-only scan envelopes in its local web workspace view. |
| `Mobile` | None. | Sharbh exposes summary counts and staleness alerts on mobile companion views. |
| `Tablet` | None. | Sharbh displays advisory tables and patch diffs in the tablet layout. |
| `TV` | None. | Sharbh shows workspace status indicators for stale or vulnerable snapshots on TV dashboards. |

---

## Architectural Trade-offs & Limitations

* **Rust-only scope:** `rustsec` checks `Cargo.lock` crates only. Multi-language projects need OSV 1.x packs or external scanners.
* **Staleness risk:** Offline snapshots drift behind newly published CVEs. `srx-verify` records `advisory_db_sha256` and warns when snapshot age passes policy thresholds.
* **Binary crate bloat:** Upstream `fix` or online `git` features add transitive crates that Sharbh does not need.
* **Pre-1.0 crate churn:** `rustsec` uses `0.x` SemVer releases. Sharbh wraps it behind a first-party trait to isolate API changes.
* **Attribution obligation:** `CC-BY-4.0` advisories imported from GitHub require `NOTICE` attribution when shipped or mirrored in snapshot packs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* The `rustsec` advisory database gives curated, machine-readable coverage for Rust vulnerabilities, yanked crates, and unmaintained packages.
* The migration from `git2` to pure-Rust `gix` eliminates mandatory `libgit2` and `openssl-sys` dependencies for repository sync tasks.
* Dual `Apache-2.0 OR MIT` library licenses fit Sharbh core license policy.

### How Sharbh Outperforms or Uses It

* Sharbh uses `rustsec` as a **`Foundation`** crate behind a first-party Sharbh trait inside `srx-verify`.
* Sharbh compiles `rustsec` with `default-features = false` so `git2`, `openssl-sys`, `native-tls`, and unproxied HTTPS stay out of core builds.
* Sharbh replaces ad-hoc network clones with signed offline `srx-advisory.db` snapshots and records `advisory_db_sha256` in every verification envelope.
* Sharbh includes `CC-BY-4.0` advisory-db attribution inside `NOTICE` via the `cargo-about` compliance pipeline.
* Sharbh surfaces advisory findings across all workspace surfaces without shell wrappers around `cargo-audit`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Sharbh refuses default runtime fetches that leak crate lists or fail inside `AirgapLocal` workspaces.
* Sharbh refuses C TLS or `libgit2` build dependencies inside `srx-verify`.
* Sharbh refuses silent scans against an untracked or unversioned advisory database.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
