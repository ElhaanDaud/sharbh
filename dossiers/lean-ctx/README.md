# lean-ctx

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** `https://github.com/yvgude/lean-ctx` (`lean-ctx` CLI, `MCP` server; 3,994 GitHub stars)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** **Rust** context gateway, **tree-sitter** AST engine, and **MCP** tool suite
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yvgude/lean-ctx` | SPDX `Apache-2.0` | release `v3.12.25` | stars `3,994` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Provides `lean-ctx session`, `lean-ctx gain`, `lean-ctx cockpit`, and shell hooks. |
| **TUI** | Partial | `lean-ctx cockpit` shows local token savings and context activity summaries. |
| **Desktop GUI** | None | No native desktop workspace exists. |
| **IDE** | None | Integrates through `MCP` tools (`ctx_*`) rather than a native editor. |
| **Web** | None | No standalone browser workspace exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Context gateway:** `lean-ctx` intercepts file reads, tool outputs, and web fetches before they enter an LLM context window.
* **AST signature extraction:** It uses `tree-sitter` to extract symbols and signatures across languages like Rust, TypeScript, Python, and Go.
* **Entropy compression:** Shannon entropy filters strip repetitive noise from large command logs and search outputs.
* **Session file cache:** MD5-keyed session caches avoid repeat dumps of unchanged files.
* **Evidence ledger:** Receipts record what content entered a session, what compression ran, and what token savings occurred.
* **Boundary controls:** Built-in SSRF checks and content filters guard web fetch results before model injection.
* **MCP surface:** Specialized `ctx_*` tools plug into external coding agents through standard `MCP` configs.

---

## Architectural Trade-offs and Limitations

* **MD5 cache weakness:** MD5 digests work for casual change detection, not cryptographic provenance or tamper-proof audit logs.
* **Lossy compression risk:** Aggressive AST cuts or entropy filters can drop subtle invariants, comments, or error lines that agents need.
* **Standalone sidecar:** When `lean-ctx` runs outside the ADE, context receipts drift from `ChangeId` diffs, `srx-oracle` proofs, and `Cedar` policies.
* **Agent opt-in friction:** External agents must call `ctx_*` tools instead of raw shell reads, which leaves bypass gaps.

---

## How Sharbh Surpasses or Uses This

### What Makes lean-ctx Effective Today

* Proves that a fast Rust context gateway cuts redundant tokens before model calls.
* Combines `tree-sitter` signature extraction with entropy filters and session caches.
* Introduces an explicit evidence ledger and receipts so developers audit what agents actually saw.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `srx-ctx` gateway:** Sharbh integrates context compression and evidence receipts directly inside `srxd` with zero bypass paths.
* **Cryptographic provenance:** `srx-ctx` replaces MD5 keys with BLAKE3 content hashes linked to exact `ChangeId` snapshots.
* **Policy-bound budgets:** `srx-policy` attaches lossless fallback rules so agents expand omitted lines whenever proofs or tests fail.
* **Cross-surface ledger:** Evidence receipts, token budgets, and AST slices appear across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Non-cryptographic MD5 hashes inside audit and cache records.
* Sidecar `MCP` wrappers that external agents can bypass with raw file reads.
* Unverifiable lossy truncation with no automatic proof-triggered expansion.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
