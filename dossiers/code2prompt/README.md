# Code2Prompt (`mufeedvh/code2prompt`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [mufeedvh/code2prompt](https://github.com/mufeedvh/code2prompt)
* **Access & License:** Open-source **`MIT`**
* **Language / Stack:** **Rust** CLI + library SDK + PyO3 Python bindings + built-in **MCP server** (`Handlebars`, `tiktoken`, `tree-sitter`, `git` diff/log)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`code2prompt`** (`mufeedvh/code2prompt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mufeedvh/code2prompt` | SPDX `MIT` | release `v4.2.0` | stars `7,799` | pushed `2026-12-11` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v4.2.0` (`pushed 2026-12-11`, `7,792` stars, `MIT`):** Ships Rust CLI, library crate, `PyO3` Python SDK bindings, and built-in MCP server combining `.gitignore` globbing, `tree-sitter` extraction, `tiktoken` counting (`8k`/`128k`/`200k+`), Handlebars `.hbs` templates, and Git diff/log packing.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Template / Binding | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Scope filters** | `--include`, `--exclude` | Honors `.gitignore` plus custom globs | `.srx/` scoped index filters |
| **Token check** | `--tokens` (`tiktoken`) | Counts against `8k`, `128k`, `200k+` windows | `models.dev` live budgeter |
| **Git context** | `--diff`, `--git-log` | Embeds staged diffs or branch logs | Live `gix` tail-zone deltas |
| **Templates** | `--template <file.hbs>`, `{{input:variable_name}}` | Interactive Handlebars prompt templates | Prefix-cache-safe prompt zones |
| **SDK & MCP** | Rust crate, `PyO3` bindings, built-in MCP | Exposes extraction to external hosts | Native `srx-index` + `CAS` spans |

---

## Developer Workflow Analysis

1. **Filter repo tree:** Developer sets `--include` and `--exclude` globs alongside `.gitignore` to drop lockfiles and build artifacts.
2. **Render template:** CLI injects source, `tree-sitter` symbols, and `--diff` or `--git-log` into a `.hbs` Handlebars template.
3. **Verify token budget:** `tiktoken` counts exact tokens for `8k`, `128k`, or `200k+` target windows before output.
4. **Export or serve:** Output routes to clipboard, file, `PyO3`, or built-in MCP for one-shot review tasks.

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

## SWOT Analysis

* **Strengths**
  * Fast `MIT` pure-Rust walker (`v4.2.0`, `7,792` stars) with `tree-sitter`, `tiktoken`, and `.hbs` templates.
  * Multi-interface reach: CLI, Rust crate, `PyO3` Python SDK, and built-in MCP server.
  * Embeds `--diff` and `--git-log` cleanly for repeatable review and commit-message prompts.
* **Weaknesses**
  * One-shot static export model drifts stale immediately after the next file save.
  * All-or-nothing file inclusion lacks progressive AST skeleton degradation under tight budgets.
  * No default-on secret redaction; relies on manual exclude globs to avoid leaking `.env` files.
* **Opportunities**
  * Sharbh assembles dynamic prompts in `srx-agent` with progressive `tree-sitter` degradation.
  * Pins static repo rules inside cached prefixes and scrubs secrets automatically before egress.
* **Threats**
  * Volatile timestamps or diffs placed at the top of `.hbs` templates bust KV-cache prefixes.
  * Missing `CAS` span recovery forces full re-traversal whenever a file is truncated.

---

## STRIDE Threat Model

| Category | Threat in `Code2Prompt` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo supplies hostile `.hbs` template | Alters prompt framing or injects text | `TrustRank` tags + immutable host prompt frame |
| **Tampering** | Crafted glob or `.gitignore` override exposes hidden file | Sensitive file enters packed prompt | Host-enforced deny list inside `srx-sandbox` (`ADR-0007`) |
| **Repudiation** | Clipboard dump drops commit hash or tool provenance | Unclear snapshot state during review | `ChangeId` + `CAS` digest in `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | Bulk pack omits secret scan and exports `.env` keys | API tokens leak into cloud chat UI | Default-on secret redaction + host proxy (`ADR-0007`) |
| **Denial of Service** | Broad glob packs huge generated assets into memory | Slow run or context window overflow | Progressive AST degradation + `srx-index` (`ADR-0003`) |
| **Elevation of Privilege** | Built-in MCP server reads outside target workspace | Unauthorized local file disclosure | `Cedar`-scoped workspace reads (`ADR-0007`) |

---

## Competitive Positioning and TCO

| Dimension | `Code2Prompt` (`v4.2.0`) | Sharbh (`srx-agent` + `srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` (Rust + `PyO3` + MCP) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free CLI; full-pack token repack cost | Free native; cache-safe delta prompts | Lower token spend |
| **Idle RSS / Footprint** | One-shot Rust binary (`Unmeasured`) | Shared persistent `srx-index` daemon | Single AST cache |
| **Offline / Air-Gap** | 100% offline local traversal | 100% offline live index + `CAS` | `AirgapLocal` default |
| **Secret Redaction** | None by default (manual globs only) | Default-on pre-egress secret scrubbing | Zero secret leaks |
| **Budget Degradation** | Include or drop whole file | Full source to AST signature to `CAS` | Smooth degradation |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **One-shot review engineer:** Packs diffs and logs into repeatable prompts; switching to `srx-agent` keeps speed with zero manual copy-paste friction.
* **Security engineer:** Prevents accidental `.env` or key export; moving to default-on redaction eliminates exclude-glob drift friction.
* **Multi-turn agent team:** Avoids busting provider KV caches; prefix-stable prompt zones cut repeated token cost lock-in.
* **Tight-context operator:** Fits large repos into small local windows; AST degradation and `read_cas_span` cut truncation rework friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Secret `.env` leaked** | Missing exclude glob during bulk pack | Live keys pasted into external LLM | Critical | Default-on pre-egress secret scrubbing (`ADR-0007`) |
| **KV-cache prefix bust** | Diff/timestamp inserted near top of `.hbs` | Repeated full-input billing spike | Medium | Static prefix zone + tail-zone live diffs |
| **All-or-nothing drop** | Large file exceeds `--tokens` budget | Agent misses required type signatures | Medium | Progressive `tree-sitter` skeleton degradation |
| **Stale snapshot edit** | One-shot file lags live working tree | Patches fail against edited code | Medium | Live `srx-index` + `gix` diffs (`ADR-0003`) |
| **No byte-range recovery** | Truncated file requires full re-pack | Extra latency and manual reruns | Low | On-demand `read_cas_span` over `CAS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual engineers and Python/Rust builders who pack repository trees, diffs, and symbols into LLM prompts via CLI or MCP. |
| **Positioning & Messaging** | High-speed `MIT` Rust CLI, `PyO3` SDK, and MCP server convert Git repos into `tiktoken`-counted `Handlebars` prompts with `tree-sitter`. |
| **Distribution & Acquisition Channels** | Open-source `MIT` GitHub repository (`7,799` stars, `v4.2.0`), `crates.io`, PyPI bindings, and `code2prompt.dev` documentation. |
| **Pricing, Packaging & Monetization** | Free `MIT` CLI, Rust library crate, and `PyO3` SDK (`$0`; `Undisclosed` commercial service or support tiers). |
| **Sales Motion & Adoption Loop** | Developers install via Cargo for clipboard packing, tailor `.hbs` templates, and connect the built-in MCP server to desktop clients. |
| **Ecosystem, Partnerships & Moats** | Rust/`PyO3`/MCP surface reach, `.gitignore` traversal speed, and `{{input:variable_name}}` templates anchor lightweight prompt workflows. |
| **Retention, Expansion & Risks** | Saved `.hbs` templates retain one-shot users; stale exports, KV-cache prefix busts, and missing default secret redaction limit multi-turn teams. |

### Sharbh Counter-GTM Playbook

* Displace `code2prompt` where multi-turn teams hit stale exports, KV-cache prefix busts from top-loaded diffs, and `.env` leaks from manual exclude globs.
* Replace static `.hbs` packs with live `MIT` `srx-agent` context assembly via `srx-index` (`ADR-0003`), `gix` tail diffs, and lossless `read_cas_span` byte recovery.
* Deliver progressive `tree-sitter` signature degradation, prefix-cache-safe prompt zones, and default-on secret redaction (`ADR-0007`) without full re-traversal.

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

* [ADR-0003: Search and Indexing Architecture](../../adr/0003-search.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Repomix Dossier](../repomix/README.md)
* [VCS and Refinery Feature Spec](../../features/vcs.md)
* [Design Directory Index](../README.md)
