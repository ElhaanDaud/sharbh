# Code2Prompt (`mufeedvh/code2prompt`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/mufeedvh/code2prompt`
* **Access and License:** Open-source **`MIT`**
* **Language / Stack:** Rust CLI using glob filtering, Handlebars prompt templates, Git diff inclusion, and tokenizer counting
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mufeedvh/code2prompt` | SPDX `MIT` | release `v4.2.0` | stars `7,792` | pushed `2026-12-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Code2Prompt converts a filtered codebase into a clean, templated prompt with a source tree and exact token counts.

* **Fast Rust traversal:** Walks repositories with `.gitignore` awareness and explicit include or exclude glob filters.
* **Handlebars templates:** Formats file trees, source blocks, and Git diffs into repeatable prompt layouts.
* **Token counting:** Measures total output tokens with `tiktoken`-style tokenizers before users paste or send prompts.
* **Git integration:** Packs recent diffs or commit messages into review and commit-summary prompts.

---

## Architectural Trade-offs and Limitations

* **One-shot export tool:** Targets manual copy-paste or batch prompt scripts, not live stateful multi-turn agent loops.
* **No AST skeleton mode:** Ships whole matched files instead of collapsing bodies to signatures when budgets tighten.
* **No lossless recovery:** Truncated or excluded files require manual re-invocation rather than on-demand `read_cas_span` access.
* **No cache-prefix alignment:** Templates do not stabilize volatile headers to preserve provider KV-cache prefix hits.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves pure-Rust repository traversal, glob filtering, and token counting stay fast and compact.
* Uses repeatable prompt templates that pair directory trees with targeted Git diffs.

### How Sharbh Outperforms or Uses It

* **Live context assembly:** Sharbh builds prompts dynamically from `srx-index`, `srx-vcs` (`gix` diffs), and `CAS` spans inside `srx-agent`.
* **AST + budget-aware packing:** Sharbh degrades low-priority files smoothly from full source to Tree-sitter signatures before omission.
* **Prefix-cache-safe layout:** Static repository trees and instructions stay pinned in the cached prefix zone; live diffs move to the tail.

### Structural Weaknesses Sharbh Refuses to Inherit

* Static manual-export workflows disconnected from live VCS state and task DAGs.
* All-or-nothing file inclusion lacking AST skeleton fallback.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Repomix Dossier](../repomix/README.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Design Directory Index](../INDEX.md)
