# Code2Prompt (`mufeedvh/code2prompt`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [mufeedvh/code2prompt](https://github.com/mufeedvh/code2prompt)
* **Access & License:** Open-source **`MIT`**
* **Language / Stack:** **Rust** CLI + library SDK + PyO3 Python bindings + built-in **MCP server** (`Handlebars`, `tiktoken`, `tree-sitter`, `git` diff/log)
* **Sharbh Verdict:** **`Supersede`**
* **Source Entry:** **`code2prompt`** (`mufeedvh/code2prompt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mufeedvh/code2prompt` | SPDX `MIT` | release `v4.2.0` | stars `7,792` | pushed `2026-12-11` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Code2Prompt (`mufeedvh/code2prompt`) is a high-speed Rust CLI, SDK, and MCP server that converts filtered repositories into structured, token-counted LLM prompts using Handlebars templates and `tree-sitter` syntax analysis.

* **Fast Rust traversal engine:** Walks large directory trees respecting `.gitignore` rules plus include and exclude glob patterns.
* **Multi-interface ecosystem (`v4.2.0`):** Ships a standalone CLI, reusable Rust library crate, `PyO3` Python SDK bindings, and a built-in **MCP server**.
* **Handlebars prompt templates:** Renders file trees, metadata, source blocks, and conditional formatting with interactive variables (`{{input:variable_name}}`).
* **Exact `tiktoken` counting:** Computes prompt token totals before sending payloads so packs fit target windows (`8k`, `128k`, `200k+`).
* **`tree-sitter` AST integration:** Parses concrete syntax trees for symbol extraction and structural code mapping beyond naive raw-text concatenation.
* **Git diff and commit packing:** Embeds `git diff`, staged changes, or branch commit logs directly into review and commit-message templates.
* **Clipboard & file export:** Outputs packed prompts straight to system clipboard, stdout, or markdown files for rapid one-shot workflows.
* **Built-in MCP server mode:** Lets MCP clients (e.g., Claude Desktop) invoke traversal and context-extraction tools dynamically instead of pasting blobs manually.
* **Custom glob filtering:** Supports fine-grained inclusion/exclusion rules (`--include`, `--exclude`) to drop lockfiles, generated assets, and build artifacts.
* **Cross-platform binary releases:** Distributes compact native Rust binaries across macOS, Linux, and Windows with minimal runtime dependencies.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Rust binary (`code2prompt`) with glob, template, diff, and token-count flags. |
| TUI | Not shipped | Command-line export and clipboard workflow; no full-screen interactive TUI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP target | Integrates via built-in MCP server with desktop/IDE agent hosts. |
| Web | Not shipped | Static docs site (`code2prompt.dev`); no hosted web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Template variables:** Custom `.hbs` Handlebars templates accept runtime prompts via `{{input:variable_name}}`.
* **Core CLI flags:** `--include`, `--exclude`, `--tokens`, `--diff`, `--git-log`, and `--template` control scope, diff injection, and token measurement.
* **SDK & MCP wrappers:** `PyO3` Python bindings and the built-in MCP server wrap the core Rust `code2prompt` crate directly.

---

## Architecture

```mermaid
flowchart LR
    Repo["Target Git Repository"] --> Walk["Rust Walker (.gitignore + Globs)"]
    Walk --> AST["tree-sitter AST & Git Diff / Log"]
    AST --> HBS["Handlebars Template Engine (.hbs)"]
    HBS --> Tok["tiktoken Token Counter"]
    Tok --> Out["Clipboard / File / PyO3 SDK / Built-in MCP"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v4.2.0` carries `7,792` GitHub stars with active commits pushed `2026-12-11`.
* **Traversal scale:** Upstream highlights processing tens of thousands of files within seconds via Rust directory walking, though standardized cross-repo RSS and latency tables remain unpublished (`unmeasured` Sharbh head-to-head median).
* **Token budgets:** Targets exact pre-send checks against `8k`, `128k`, and `200k+` context windows using `tiktoken`.

---

## Architectural Trade-offs, Security & User Pain Points

* **One-shot export paradigm:** Optimized for static manual packing or single-turn MCP dumps rather than stateful multi-turn agent context windows.
* **No progressive AST degradation:** Includes or drops matched files wholesale rather than automatically degrading low-priority files to signatures when budgets tighten.
* **No lossless CAS span recovery:** Excluded or truncated files require re-running traversal instead of fetching exact byte ranges via `read_cas_span`.
* **No KV-cache prefix stabilization:** Volatile timestamps, diffs, and headers inside `.hbs` templates can invalidate server-side prompt cache prefixes.
* **No secret redaction by default:** Bulk packing a repository risks leaking `.env`, credentials, or private tokens unless users carefully maintain exclude globs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves pure-Rust repository traversal, `.gitignore` globbing, `tree-sitter` extraction, and `tiktoken` counting stay fast and dependency-light.
* Built-in Handlebars templating and MCP exposure give clean ergonomics for repeatable review/summary prompts.

### How Sharbh Outperforms or Uses It

* **Live dynamic context assembly (`Supersede`):** Sharbh constructs agent prompts dynamically inside `srx-agent` (`MIT`) from `srx-index`, `srx-vcs` (`gix` diffs), and lossless `CAS` spans.
* **Budget-aware AST degradation:** Low-priority files compress smoothly from full source to `tree-sitter` signatures before omission, backed by on-demand `read_cas_span` recovery.
* **Prefix-cache-safe layout + secret redaction:** Pins static repository trees and rules inside the cached prefix zone, moves live diffs to the tail, and scrubs secrets automatically before egress.

### Structural Weaknesses Sharbh Refuses to Inherit

* Static copy-paste export loops disconnected from live VCS state, worktrees, and task DAGs.
* All-or-nothing file inclusion without progressive AST skeleton fallback.
* Bulk prompt packing without automatic default-on secret redaction.

---

## Primary Sources

* [mufeedvh/code2prompt GitHub repository](https://github.com/mufeedvh/code2prompt)
* [Code2Prompt official documentation](https://code2prompt.dev)
* [code2prompt crate on crates.io](https://crates.io/crates/code2prompt)

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Repomix Dossier](../repomix/README.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Design Directory Index](../README.md)
