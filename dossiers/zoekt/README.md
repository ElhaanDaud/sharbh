# Zoekt

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [sourcegraph/zoekt](https://github.com/sourcegraph/zoekt)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Go** trigram inverted-index code search daemons (`zoekt-indexserver`, `zoekt-webserver`, `.idx` shards, `Universal Ctags`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zoekt**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sourcegraph/zoekt` | SPDX `Apache-2.0` | stars `2,149` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Zoekt (`sourcegraph/zoekt`, originated at Google and maintained by Sourcegraph) is a fast **trigram inverted-index** code search engine in Go built for sub-millisecond substring and regex queries across massive multi-repository mirrors.

* **Positional trigram index (`.idx` shards):** Indexes 3-byte substrings with line/offset metadata so regex queries skip untouched files and scan only matching candidates.
* **Compound shard merging:** Merges small repo shards into larger compound shards to curb memory overhead across thousands of small repositories.
* **Tombstone cleanup & vacuuming:** Marks superseded repository versions with tombstones until periodic vacuum passes reclaim disk and RAM.
* **Indexer daemon (`zoekt-indexserver`):** Clones, mirrors, and periodically re-indexes repos from GitHub, GitLab, Gerrit, or local paths using `-data_dir` and `-mirror_config`.
* **Query server (`zoekt-webserver`):** Loads `.idx` shards into memory and serves HTML UI, JSON `/api/search` (`-rpc`), and gRPC queries on `:6070`.
* **Rich query DSL:** Supports `repo:`, `branch:`, `lang:`, `file:`, regex, symbol (`sym:`), and boolean ranking filters.
* **Universal Ctags symbol extraction:** Bundles `Universal Ctags` inside official container images (`ghcr.io/sourcegraph/zoekt`) for lightweight symbol-aware ranking.
* **TLS hosting flags:** Supports direct HTTPS termination via `-ssl_cert` and `-ssl_key` flags.
* **Multi-branch indexing:** Tracks multiple branches per repository concurrently inside shared `.idx` shards without duplicating working trees.
* **Enterprise mirror focus:** Optimized for static persistent organization mirrors rather than ephemeral local agent CoW worktrees.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `zoekt-indexserver`, `zoekt-webserver`, `zoekt-git-index`, and query CLIs. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Indirect (API) | Editors query remote `zoekt-webserver` instances over HTTP/gRPC. |
| Web | Primary (search UI) | Built-in web search UI on `:6070` plus JSON `/api/search` (`-rpc`). |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Server flags:** `zoekt-webserver -index /data/index -listen :6070 -rpc -ssl_cert <pem> -ssl_key <key>`; `zoekt-indexserver -data_dir ~/.zoekt -mirror_config <json>`.
* **Shard-merging env vars:** `SRC_DISABLE_SHARD_MERGING`, `SRC_MERGE_INTERVAL` (`8h`), `SRC_MERGE_TARGET_SIZE` (`1000` MiB), `SRC_MERGE_MIN_SIZE` (`800` MiB), and `SRC_VACUUM_INTERVAL` (`24h`).
* **Official container:** `ghcr.io/sourcegraph/zoekt` bundles both binaries, `git`, and `Universal Ctags`.

---

## Architecture

```mermaid
flowchart LR
    Hosts["GitHub / GitLab / Gerrit Mirrors"] --> Idx["zoekt-indexserver (Go + Universal Ctags)"]
    Idx --> Shards[".idx Compound Shards (800-1000 MiB)"]
    Shards --> Web["zoekt-webserver (:6070 / -rpc / gRPC)"]
    Web --> Agent["Sharbh srx-index (Opt-In Remote Interop)"]
    Local["Local Repo / CoW Worktrees"] --> Native["ripgrep + SQLite FTS5 + sqlite-vec (Default)"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** Holds `2,149` GitHub stars with active commits pushed `2026-12-17`.
* **Default shard-tuning parameters:** Compound shard merge targets `800`–`1,000` MiB every `8h`, with vacuum sweeps every `24h`.
* **Measured local parity:** Upstream focuses on gigabyte-scale multi-repo mirrors; Sharbh tracks zero solo-laptop RSS advantage over in-process `ripgrep`/FTS5 (`unmeasured` single-repo overhead vs. ephemeral worktree churn).

---

## Architectural Trade-offs, Security & User Pain Points

* **External Go daemon stack:** Cannot be embedded inside pure-Rust `srx-index`; requires operating separate indexer and query servers plus `Universal Ctags`.
* **Worktree churn mismatch:** Rebuilding `.idx` shards across dozens of rapidly mutating agent CoW worktrees wastes CPU compared to direct `ignore`/`ripgrep` scans.
* **Memory-mapped shard RAM cost:** Serving large organization mirrors loads huge `.idx` shards into resident memory—unsuitable for solo laptops.
* **Mirror-staleness confusion:** Agents querying a Zoekt mirror risk reading an older indexed commit and missing unsaved local edits.
* **Unauthenticated `:6070` defaults:** Exposes full multi-repo source search unless protected behind reverse-proxy auth or TLS (`-ssl_cert`/`-ssl_key`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proven `Apache-2.0` sub-millisecond trigram regex search across multi-gigabyte, multi-repository organization mirrors with compound shard merging.

### How Sharbh Outperforms or Uses It

* **Optional remote `Interop`:** `srx-index` queries an operator-managed `zoekt-webserver` over HTTP/gRPC solely when an enterprise already hosts a large multi-repo mirror—tagging every result with branch and commit hash.
* **Zero-ops local default:** Solo laptops and single/medium repos run in-process `ignore`/`ripgrep` scans plus AST-chunked SQLite FTS5 and `sqlite-vec` hybrid RRF—zero Go daemons required.
* **Fresh worktree consistency:** Never confuses remote mirror hits with dirty local CoW worktree edits.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Go search daemon or `Universal Ctags` container on solo developer laptops.
* Returning stale remote mirror results without explicit commit provenance tags.

---

## Primary Sources

* [sourcegraph/zoekt GitHub repository](https://github.com/sourcegraph/zoekt)
* [Sourcegraph shard merging documentation](https://sourcegraph.com/docs/admin/code_search/zoekt/shard_merging)
* [Zoekt Go package reference](https://pkg.go.dev/github.com/sourcegraph/zoekt)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
