# Aider (`Aider-AI/aider`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Aider-AI/aider](https://github.com/Aider-AI/aider) | [aider.chat](https://aider.chat)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** + `tree-sitter` + `diskcache` (SQLite) + `networkx` (Personalized PageRank) + `litellm` + `git` CLI
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Aider-AI/aider` | SPDX `Apache-2.0` | release `v0.86.0` | stars `50,561` | pushed `2026-05-22` | verified `2026-12-21` (`github-api`)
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
* **Config hierarchy and YAML schema:** Resolves `~/.aider.conf.yml` -> `<repo-root>/.aider.conf.yml` -> `<cwd>/.aider.conf.yml` plus `.aider.model.settings.yml` and `.env`, supporting `auto-commits`, `analytics-disable`, `lint-cmd`, `auto-lint`, `test-cmd`, and persistent `read:` docs.
* **Interactive REPL commands:** Exposes `/add`, `/drop`, `/undo`, `/architect`, `/lint`, `/test`, plus `--yes-always`, `--browser`, and `--edit-format` (`diff`, `udiff`, `whole`, `editor-diff`).
* **External editor watch mode:** Monitors source files for `# AI` comments inside any IDE so users keep existing editor keybindings.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Pioneered `tree-sitter` + Personalized PageRank `1,000`-token repo-maps with SQLite `diskcache` (`mtime` keys); disciplined `SEARCH/REPLACE`, `udiff`, and `whole` edit formats; `Architect`/`Editor` dual-model split; `Apache-2.0` license (`50,539` stars); canonical public Polyglot editing leaderboard. |
| **Weaknesses** | Stalled release velocity (no GitHub pushes since `2026-05-22`, `v0.86.0`); heavy Python + `litellm` runtime dependency; zero `MCP`, `ACP v2`, `LSP`, or `SCIP` support; zero OS sandboxing or `Cedar` policy; direct auto-commits mutate the user's active branch; fragile whitespace matching in `SEARCH/REPLACE`. |
| **Opportunities** | Clean-room Rust port of Personalized PageRank repo-maps inside `srx-index` enhanced with `SCIP`, FTS5, vectors, and Merkle SHA-256 invalidation; reusing the Polyglot benchmark pattern for `srx-llm` evaluation. |
| **Threats** | Active Rust/TS coding agents (`Codex CLI`, `OpenCode`, `Claude Code`) capturing terminal-agent share with `MCP`/`ACP`/sandbox support; Python `litellm` supply-chain CVEs impacting unpinned installs; model drift breaking fallback `whole`-file edit formats. |

### Strategic Takeaways

* **SO:** Bring Aider's `1,000`-token PageRank repo-map and `Architect`/`Editor` routing into pure-Rust `srx-index` and `srx-llm`.
* **WO:** Add `SCIP`/LSP type precision, hash-anchored line edits, `MCP`, and `ACP v2` to surpass syntax-only tags.
* **ST:** Isolate every edit task in CoW worktrees (`srx-vcs`) with `srx-sandbox` confinement and eliminate Python/`litellm` supply-chain exposure.
* **WT:** Keep Sharbh independent of stalled single-maintainer Python CLIs while preserving `aider`-compatible read-only conventions docs.

---

## Competitive Positioning and TCO

| Dimension | Aider (`Aider-AI/aider`) | Direct Category Rivals (`Codex CLI`, `OpenCode`, `Claude Code`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `Apache-2.0` CLI; BYOK API via `litellm` | Codex/OpenCode OSS + BYOK; Claude proprietary (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Python + `tree-sitter` + `networkx` + `litellm`) | Codex pure Rust (`Unmeasured`); OpenCode TS/Bun (`Unmeasured`) | `<50 MB` `srxd` + `<30 MB` `srx-index` target |
| **Offline / Air-Gap** | Supports local OpenAI-compatible endpoints | OpenCode supports local; Claude requires cloud API | `AirgapLocal` default + local weights |
| **Extensibility** | `.aider.conf.yml`, `read:` docs, `lint-cmd`, `# AI` watch mode | `MCP`, `ACP`, `SKILL.md`, hooks | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `Apache-2.0` (slowed maintenance since `2026-05-22`) | Codex `Apache-2.0`; OpenCode `MIT`; Claude proprietary | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Git-Native CLI Developer** | Apply targeted diffs quickly with automatic lint/test and `/undo`. | Auto-commits clutter active branch; no `MCP`/`ACP` or OS sandbox. | `.aider.conf.yml`, `read:` doc lists, and slash-command habits. | Isolated CoW worktrees + `ChangeId` stacks + four-layer undo. |
| **Cost-Conscious Builder** | Pair a strong `Architect` planner with a cheap `Editor` model. | `v0.86.0` stalls leave new models falling back to expensive `whole` edits. | Custom `.aider.model.settings.yml` tuning. | Native `srx-llm` multi-tier routing + hash-anchored edits + KV-cache reuse. |
| **External-IDE Tinkerer** | Trigger edits from `# AI` comments while staying inside Vim/Emacs/IDE. | Python env setup and `litellm` dependency churn. | Light config lock-in (open YAML + Git commits). | Single static Rust `srx` binary with `srx-tui` and `ACP` support. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised `litellm` / Python transitive dependency intercepts API keys. | Manual `pip-audit` pinning recommended by operators. | Unpinned Python installs inherit active supply-chain risk (`litellm` 2026). |
| **Tampering** | Malicious repo `.aider.conf.yml` configures arbitrary `lint-cmd` or `test-cmd`. | Interactive confirmation prompts before running shell/test commands. | No `--trust` config boundary or kernel RO mount. |
| **Repudiation** | Unattended `--yes-always` auto-commits rewrite active branch. | Standard Git commit messages record edits (`auto-commits: true`). | Commits share user Git identity without separate agent receipt/hash chain. |
| **Information Disclosure** | `.env` API keys exposed to child shell commands or `litellm` telemetry. | `analytics-disable` flag suppresses Aider analytics. | Ambient host env vars readable by any executed command. |
| **Denial of Service** | Repeated `SEARCH/REPLACE` patch mismatches burn API token budgets. | Falls back to `whole`-file edit format on weak/unknown models. | Higher output token cost and no local `5`-breaker SQLite ledger. |
| **Elevation of Privilege** | Approved shell/test command runs arbitrary host code. | Interactive user confirmation prompt only. | Zero OS sandbox (`Landlock`/`bwrap`/`Seatbelt`/microVM) or `Cedar` policy. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Transitive `litellm`/PyPI compromise** | Critical | Medium | API key theft or host RCE | `pip-audit` / advisory | Rotate keys, pin clean dependency version, rebuild venv. |
| **`SEARCH/REPLACE` mismatch loop** | Low | High | Wasted tokens and edit retries | Parser mismatch error | Retry or switch `--edit-format` to `whole`/`udiff`. |
| **Auto-commit tangles WIP branch** | Medium | High | Dirty local Git history | `git log` review | Run `/undo` (`git reset`) immediately. |
| **Stale `mtime` cache entry** | Low | Low | Outdated repo-map signatures | Manual `--map-refresh always` | Clear SQLite `diskcache` and rebuild map. |
| **Unsupported 2026 protocol need** | Medium | High | Missing `MCP`/`ACP v2`/`OSC 7501` | Feature absence | Migrate to actively maintained agent runtime. |
| **Runaway `--yes-always` command** | High | Low | Host workspace or files | Test/command output | Manual Git reset/checkout (no OS sandbox). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Git-native terminal developers, cost-conscious solo builders, and external-IDE tinkerers who want model-agnostic diffs and automatic lint/test loops inside Python workflows. |
| **Positioning & Messaging** | Pioneer of `tree-sitter` Personalized PageRank `1,000`-token repo-maps, `Architect`/`Editor` dual-model splits, and Git-native auto-commits with `/undo`. Backed by the public Polyglot leaderboard. |
| **Distribution & Acquisition Channels** | GitHub repo (`Aider-AI/aider`, `50,561` stars, `v0.86.0`), `aider.chat` documentation, Polyglot benchmark leaderboards, and Python/PyPI package installs with `litellm`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI. Users pay external LLM API providers directly through `litellm` BYOK keys (`Undisclosed` revenue, sponsorship, or commercial tiers). |
| **Sales Motion & Adoption Loop** | Zero-contract CLI launch in any Git repo with `.aider.conf.yml`. Teams keep habits through `/add`, `/architect`, `# AI` watch mode, and public leaderboard comparisons. |
| **Ecosystem, Partnerships & Moats** | Cited Polyglot editing benchmark, broad model access via `litellm`, and simple open YAML configs (`read:` docs and `lint-cmd`). |
| **Retention, Expansion & Risks** | Low lock-in beyond YAML habits. Critical risks include zero pushes since `2026-05-22`, Python/`litellm` supply-chain churn, missing MCP/ACP/LSP support, and active-branch auto-commit clutter. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Aider users frustrated by stalled `v0.86.0` updates (`2026-05-22`), `whole`-file fallbacks, `litellm` PyPI risk, or dirty WIP branches from auto-commits.
* **Migration and proof-of-value motion:** Preserve existing `read:` conventions docs while moving repo-maps to pure-Rust `srx-index` (`srx-index.db`, FTS5, `SCIP`, Merkle SHA-256) under `ADR-0002` and `FF-014`. Run Architect/Editor tiers in `srx-llm` with hash-anchored `srx-editor` edits.
* **Counter-messaging:** Ship one static `MIT` Rust binary with `srx-vcs` `ChangeId` stacks, `srx-sandbox`, `srx-oracle`, `MCP`, and `ACP v2`. Replace Python dependency churn and `SEARCH/REPLACE` fragility.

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
