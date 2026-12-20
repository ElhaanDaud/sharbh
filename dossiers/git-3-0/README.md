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
| **Desktop GUI** | Indirect | Embedded behind external desktop GUIs and ADEs. |
| **IDE** | Indirect | Universal backend across every modern IDE and forge. |
| **Web** | Indirect | Wire protocols (`packfile`, `upload-pack`) serve GitHub, GitLab, Forgejo, and Radicle. |
| **Mobile** | Indirect | Accessed through mobile Git forge apps or pure-Rust/libgit2 clients. |
| **Tablet** | Indirect | Same remote/library model. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Breaking change 1 — `SHA-256` default object format:** New Git 3.0 repositories default to `64`-char hex `SHA-256` object IDs (`32` raw bytes) instead of `40`-char `SHA-1` (`20` raw bytes); existing `SHA-1` repos continue working separately (not transparently cross-compatible).
* **Breaking change 2 — `reftable` default ref backend:** Replaces loose/packed `.git/refs/*` files with binary indexed `reftable` storage for scalable branch/tag operations in large monorepos.
* **Breaking change 3 — `main` default branch:** Standardizes `git init` default branch naming globally on `main` instead of legacy `master`.
* **Hookless & sandbox-safe env vars:** Sharbh sets `GIT_CONFIG_NOSYSTEM=1`, empty `core.hooksPath`, and stripped credential helpers when invoking `git` inside sandboxes.

---

## Core Concepts and Technical Mechanisms

* **Collision-resistant object hashing (`SHA-256`):** Eliminates structural `SHA-1` collision exposure across commit graphs, trees, and signed release tags.
* **Indexed `reftable` storage:** Compacts millions of refs with binary search and atomic multi-ref transactions, removing filesystem directory-scan bottlenecks.
* **Incremental 2.x-to-3.0 rollout:** Core features (`--object-format=sha256`, `--ref-format=reftable`) ship experimentally in late `Git 2.x` ahead of the full `Git 3.0` transition window (first major breaking cycle since Git 2.0 in 2014).
* **`GPL-2.0` process boundary:** Calling the user's `git` binary out-of-process over pipes preserves Sharbh's clean `MIT` license boundary cleanly.

```mermaid
flowchart LR
    Srx["srx-vcs (MIT Pure Rust)"] --> Tag["Tagged OID: (oid_algo: u8, oid_bytes: BLOB)"]
    Tag --> Sha1["Git 2.x Repo (SHA-1, 20 bytes, files)"]
    Tag --> Sha2["Git 3.0 Repo (SHA-256, 32 bytes, reftable)"]
    Srx -- "Out-of-process Interop (GPL-2.0)" --> Cli["git CLI (GIT_CONFIG_NOSYSTEM=1, empty hooks)"]
```

---

## Empirical Metrics and Benchmarks

* **Object ID size shift:** `20` raw bytes (`40` hex chars) in `SHA-1` vs. `32` raw bytes (`64` hex chars) in `SHA-256`.
* **`reftable` monorepo scaling:** Eliminates loose-ref filesystem churn and speeds atomic ref updates sharply (`Unmeasured` exact delta inside Sharbh CI).
* **Legacy tooling break rate:** Tools hardcoding `[u8; 20]`, 40-char regexes, or direct `.git/refs/` reads fail silently on `Git 3.0` repos.

---

## Security Posture, CVEs, and User Pain Points

* **`GPL-2.0` linkage boundary:** Never vendor or link `git` C source code inside Sharbh's `MIT` workspace; invoke out-of-process only.
* **Untrusted `.git/config` and hooks:** Cloning or opening untrusted repos runs arbitrary `core.hooksPath`, `core.fsmonitor`, or `core.sshCommand` binaries unless disabled cleanly.
* **Hardcoded SHA-1 database schemas:** Provenance stores keyed on fixed 40-char strings break silently or collide when users adopt `SHA-256` repos.
* **Direct `.git/refs/` scraping:** Bypassing Git plumbing fails completely against binary `reftable` backends.

---

## Architectural Trade-offs and Limitations

* **External `GPL-2.0` dependency:** Requires host-installed `git` for fallback operations outside pure-Rust `gix` (`gitoxide`).
* **Dual-format interoperability lag:** Mixed `SHA-1` / `SHA-256` forge ecosystems require explicit algorithm-tagged schemas during transition years.
* **No native edit-to-prompt provenance:** Git commits snapshot states rather than sub-commit agent conversations or `ChangeId` links (paired with `jj`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Universal distributed version-control standard with modern `SHA-256` security, `reftable` scalability, and `main` defaults.

### How Sharbh Outperforms or Uses It

* **Tagged OID schema day one (`srx-vcs` + `srx-audit.db`):** Stores `(oid_algo: u8, oid_bytes: BLOB)` alongside immutable `ChangeId` so `SHA-1` and `SHA-256` repos work seamlessly without schema migrations (`ADR-0001`, `ADR-0003`, `FF-VCS-001`).
* **Zero direct `.git/refs/` assumptions:** Uses pure-Rust `gix` (`Foundation`) and out-of-process `git` plumbing (`Interop`) cleanly with `reftable` support (`ADR-0002`, `ADR-0006`).
* **Hookless sandbox-safe invocation (`srx-sandbox`):** Runs external `git` strictly with `GIT_CONFIG_NOSYSTEM=1`, empty hooks path, refspec allowlists, and host-injected credentials (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link or bundle `GPL-2.0` `git` source inside Sharbh's `MIT` core.
* Never hardcode `[u8; 20]` / 40-char SHA-1 assumptions or scrape `.git/refs/` files directly.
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
