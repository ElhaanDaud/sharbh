# Aider (`Aider-AI/aider`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Aider-AI/aider](https://github.com/Aider-AI/aider) | [aider.chat](https://aider.chat)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** + `tree-sitter` + `diskcache` (SQLite) + `networkx` (Personalized PageRank) + `litellm` + `git` CLI
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Aider-AI/aider` | SPDX `Apache-2.0` | release `v0.86.0` | stars `50,539` | pushed `2026-05-22` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary terminal loop with `--model`, `--architect`, `--edit-format`, `--map-tokens`, and `--yes-always`. |
| **TUI** | Partial | Interactive prompt-toolkit REPL with colorized diffs, slash commands (`/add`, `/drop`, `/undo`), and voice mode. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Minimal | Watch mode detects special `# AI` comments inside any external editor. |
| **Web** | Partial | Experimental `--browser` Streamlit GUI wrapper. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Architect/Editor split:** `--architect --editor-model <m>` pairs a strong reasoning planner with a fast diff-emitting editor model.
* **Edit formats:** `--edit-format` switches between `diff` (`SEARCH/REPLACE` blocks), `udiff`, `whole`, and `editor-diff`.
* **Repo-map tuning:** `--map-tokens 1024` and `--map-refresh auto|always|files|manual` control Personalized PageRank packing budget.
* **Slowed cadence note:** Latest GitHub push recorded `2026-05-22` (`v0.86.0`); maintenance pace slowed significantly relative to 2024–2025 peaks.

---

## Core Concepts and Technical Mechanisms

* **Tree-sitter symbol extraction:** Parses source files across dozens of languages with `tree-sitter` query tags to extract symbol definitions (classes, functions, methods) and cross-file references rather than fragile regex scans.
* **SQLite `diskcache` invalidation:** Persists parsed tag lists keyed by file modification time (`mtime`) inside local SQLite storage so incremental repo-map refreshes skip unchanged files.
* **Personalized PageRank repo-map:** Builds a directed graph where files are nodes and symbol references are edges. Runs Personalized PageRank biased toward files currently in chat, then binary-searches the optimal top-K signature slice to fit inside `--map-tokens` (default `1,000` tokens).
* **Model-tuned edit formats:** Uses `SEARCH/REPLACE` patch blocks by default to minimize output tokens and reduce rewrite errors; falls back to `whole` rewrite for weaker models and `udiff` for unified-diff-strong models.
* **Architect / Editor dual-model loop:** Lets a high-reasoning model design the plan in natural language before a faster, cheaper model translates it into strict edit blocks.
* **Git-native auto-commits:** Commits every successful edit batch directly to the active Git branch with descriptive messages and supports instant `/undo` via `git reset`.
* **Polyglot benchmark leaderboard:** Maintains one of the industry's most cited multi-language code-editing benchmarks (`aider.chat/docs/leaderboards`), scoring models on real refactoring tasks across edit formats.

```mermaid
flowchart LR
    Repo["Local Git Repo"] --> Ts["Tree-sitter Tag Extractor"]
    Ts --> Cache["SQLite diskcache (mtime key)"]
    Cache --> Pr["Personalized PageRank Graph"]
    Pr --> Map["1,000-Token Repo Map"]
    Map --> Arch["Architect / Chat LLM"]
    Arch --> Edit["Edit Format Parser (SEARCH/REPLACE)"]
    Edit --> Git["Auto-Commit / Lint / Test Loop"]
```

---

## Release Notes and Feature Evolution

* **`v0.86.0` (pushed `2026-05-22`):** Added baseline support for newer reasoning and GPT-5 model tiers via `LiteLLM` while slowing upstream commit velocity through late 2026. Unrecognized newer model IDs fall back to `whole`-file edits unless overridden with `--edit-format`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config precedence (later overrides earlier):** `~/.aider.conf.yml` -> `<repo-root>/.aider.conf.yml` -> `<cwd>/.aider.conf.yml`, plus optional `.aider.model.settings.yml` and `.env` for API keys.
* **Key YAML keys and flags:**
  * `model`, `architect` (`--architect` / `/architect`), `editor-model` (`--editor-model`), `edit-format` (`diff`, `udiff`, `whole`, `editor-diff`).
  * `auto-commits` (default `true`), `dark-mode`, `analytics-disable`.
  * `map-tokens` (default `1024`/`1000`), `map-refresh` (`auto`, `always`, `files`, `manual`).
  * `lint-cmd` (per-language map, for example `"python: ruff check"`), `auto-lint`, `test-cmd`.
  * `read:` list for persistent read-only docs (`CONVENTIONS.md`, `ARCHITECTURE.md`).
* **Interactive commands:** `/add`, `/drop`, `/undo`, `/architect`, `/lint`, `/test`.

---

## Developer Workflow Analysis

1. **Git-repo launch:** Developer runs `aider` inside a repo; `.aider.conf.yml` loads model choice, read-only docs, and `lint-cmd`.
2. **Repo-map grounding:** `tree-sitter` + Personalized PageRank packs central signatures into `~1,000` tokens automatically.
3. **Architect-to-Editor edit:** Developer invokes `/architect` so a reasoning model designs changes and a fast editor model emits `SEARCH/REPLACE` blocks.
4. **Watch-files loop:** With watch mode enabled, developer leaves `# AI` comments inside any external editor and Aider edits those files in place.
5. **Auto-lint, commit, and undo:** Aider runs `lint-cmd` (feeding errors back for self-correction), commits each turn cleanly, and rolls back mistakes via `/undo`.

---

## Empirical Metrics and Benchmarks

* **Default repo-map budget:** Packs structurally central signatures into `~1,000` tokens by default (`--map-tokens`).
* **Adoption:** `50,539` GitHub stars (`Aider-AI/aider`, `v0.86.0`, pushed `2026-05-22`).
* **Benchmark asset:** Public Polyglot leaderboard tracks pass rates, cost per run, and edit-format conformance across frontier and local models.
* **Idle RSS and parse latency:** Exact cold-start and repo-map build timings vs. Rust `srx-index` remain `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Executes with ambient host user privileges; relies on interactive confirmation before running shell commands or auto-test commands. No OS sandbox (`Landlock`, `bwrap`, `Seatbelt`), `Cedar` policy engine, or credential-injecting proxy.
* **CVEs and advisories:** No critical core RCE CVEs disclosed in NVD search as of `2026-12-20`; supply-chain risk tracks Python transitive packages (`litellm`, HTTP clients, parsers) requiring `pip-audit` pinning.
* **Slowed maintenance (pain point):** Zero pushes since `2026-05-22` (`v0.86.0`) leave newer 2026 protocols (`MCP 2026-07-28`, `ACP v2`, `OSC 7501`) unsupported natively.
* **Python + `litellm` bloat (pain point):** Heavy Python environment and dependency churn slow startup and complicate offline distribution.
* **Auto-commit pollution (pain point):** Direct commits on the user's active branch can tangle work-in-progress state unless users isolate branches manually.

---

## Architectural Trade-offs and Limitations

* **Python runtime and stalled release velocity:** Cannot ship as a single `<50 MB` static binary and lags modern MCP/ACP/sandbox standards.
* **No MCP, ACP, or LSP runtime:** Relies on `tree-sitter` syntax tags alone without type-aware `SCIP`/LSP symbol resolution or MCP extensibility.
* **No worktree isolation or sandboxing:** Modifies the active checkout directly with host privileges and no blind verification gate.
* **Fragile `SEARCH/REPLACE` matching:** Whitespace drift or repeated lines still cause patch-application retries without hash-anchored line identifiers.

---

## How Sharbh Surpasses or Uses This

### What Makes Aider Effective Today

* Pioneered the `tree-sitter` + Personalized PageRank `1,000`-token repo-map and disciplined `SEARCH/REPLACE` edit formats.
* Showed measurable value from Architect/Editor dual-model routing and public Polyglot editing leaderboards.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-index` + `srx-editor`:** Clean-room reimplements Personalized PageRank repo-maps in Rust over SQLite (`srx-index.db` FTS5 + vector + `SCIP` + Merkle SHA-256 invalidation) — faster, type-aware, and zero Python/SQLite-`diskcache` dependency (`ADR-0002`, `FF-014`).
* **Hash-anchored edits & dual-model routing:** Replaces fuzzy `SEARCH/REPLACE` text matching with hash-anchored line edits (`srx-editor`) and supports Architect/Editor tiering natively in `srx-llm`.
* **CoW worktrees, `Cedar` sandbox & `ACP v2`:** Isolates every edit task in `srx-vcs` `ChangeId` stacks with `srx-sandbox` confinement and `srx-oracle` blind holdouts instead of mutating the user's active branch. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python/`litellm` runtime weight and stalled maintenance cadence (`2026-05-22`).
* Direct commits onto the user's active branch without worktree or sandbox isolation.
* Absence of LSP/`SCIP` semantic precision, `MCP`, `ACP v2`, and `Cedar` enforcement.

---

## Primary Sources

* [Aider GitHub Repository](https://github.com/Aider-AI/aider)
* [Aider Official Documentation — Repo Map](https://aider.chat/docs/repomap.html)
* [Aider Polyglot Leaderboards](https://aider.chat/docs/leaderboards/)
* [Aider Releases](https://github.com/Aider-AI/aider/releases)

---

## Cross-References

* [Codex CLI Dossier](../codex-cli/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [SCIP Dossier](../scip/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
