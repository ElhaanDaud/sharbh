# Zoekt

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [sourcegraph/zoekt](https://github.com/sourcegraph/zoekt)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Go daemon (`sourcegraph/zoekt`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zoekt**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sourcegraph/zoekt` | SPDX `Apache-2.0` | stars `2,149` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Zoekt (`sourcegraph/zoekt`) is a trigram-based inverted-index code search engine written in Go for fast regex, literal, and exact-string search across large multi-repository mirrors.

* **Trigram inverted index:** Indexes 3-byte substrings plus positional/line metadata, letting regex queries skip scanning entire file trees and evaluate only matching candidate files.
* **Multi-repo & branch ranking:** Supports repository, branch, language, and path filters along with symbol/relevance ranking tuned for monorepo and organization-wide mirrors.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** External **Go** daemon/sidecar binary; cannot be embedded in-process inside Rust `srx-index`.
* **Licensing & supply-chain posture:** **Apache-2.0**; kept strictly out-of-process and never bundled into solo desktop archives.
* **Worktree churn mismatch:** Operational overhead to synchronize trigram shards against rapid local agent edits across dozens of ephemeral CoW worktrees exceeds the cost of in-process `ripgrep`/`ignore` scans or SQLite FTS5 for single-repo workspaces.
* **Verdict rationale:** Optional external daemon for very large multi-repo enterprise mirrors.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers sub-second regex and substring search across gigabytes of multi-repository codebases when hosted on a persistent mirror server.
* Filters cleanly by repo, branch, file glob, and language under `Apache-2.0`.

### How Sharbh Outperforms or Uses It
* **Optional remote/external `Interop`:** Connects over HTTP/CLI inside `srx-index` only when an organization already runs a Zoekt mirror for massive multi-repo search.
* **Faster zero-ops local default:** Solo laptops and single/medium repositories use Sharbh's in-process local scan + AST-chunked SQLite FTS5 + `sqlite-vec` hybrid RRF pipeline — zero Go daemon to install, sync, or keep consistent across ephemeral agent worktrees.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No mandatory Go search daemon on laptops:** Keeps default solo memory and startup overhead minimal.
* **No stale-mirror confusion:** Clearly marks Zoekt results as mirror-indexed (branch/commit tagged) so agents never confuse an older mirror commit with unsaved local worktree edits.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
