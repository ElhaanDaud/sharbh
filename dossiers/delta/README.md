# delta

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [dandavison/delta](https://github.com/dandavison/delta) *(`dandavison.github.io/delta`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2018"`) syntax-highlighting Git/diff/blame/grep pager and experimental local review TUI (`git-delta` `0.25.0`, `[[bin]] name = "delta"`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **delta** (`dandavison/delta`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dandavison/delta` | SPDX `MIT` | release `0.25.0` | stars `33,141` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `delta` pager for `git diff`, `blame`, `grep`/`rg`, `delta cat <file>`, and `delta --agent-instructions`. |
| **TUI** | Full | Optional `gitu` feature (`delta-tui 0.1.41`); since `0.25.0`, `delta` alone opens the TUI status screen inside a Git repo. |
| **Desktop GUI** | None | Terminal pager and TUI only. |
| **IDE** | None | Invoked from shells or Git pager hooks rather than embedded as an IDE extension. |
| **Web** | None | Local terminal tool. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent walkthrough bridge (`0.24.0`):** `delta --agent-instructions` prints instructions telling external AI agents to listen for comment threads and emit multi-file walkthroughs.
* **Default TUI launch (`0.25.0`):** Running `delta` with zero arguments inside a Git repo starts the TUI status screen; `delta cat <file>` renders files (incl. Markdown via `delta-mdcat`).
* **Config precedence & themes:** Uses `[delta]`, `[delta "dark"]`, `[delta "light"]` in `.gitconfig`, `themes.gitconfig`, `DELTA_FEATURES`, and `--features`.
* **Line-ending visibility (`0.25.0`):** Shows `␊` and `␍␊` markers on LF/CRLF transitions while `--raw` preserves byte-exact output.

---

## Core Concepts and Technical Mechanisms

* **Embedded `bat` + `syntect` highlighting:** `Cargo.toml` links `bat = 0.27.0` (`minimal-application`, `paging`, `regex-onig`) and `syntect = 5.0.0`, inheriting TextMate regex highlighting and C Oniguruma FFI.
* **Optional `gitu` TUI & Markdown feature:** Gates `delta-tui` (`0.1.41`), `delta-mdcat` (`0.1.2`, `regex-onig`), and `pulldown-cmark` behind the `gitu` feature flag for local document review.
* **Decoupled agent review threads (`0.24.0`):** Stores local or GitHub-PR-synced comment threads on diffs and files, though `delta` cannot launch or supervise agent processes itself.
* **Inline `libgit2` linkage:** Depends on `git2` (`0.20.0`, `default-features = false`) for repository inspection alongside CLI diff piping.
* **Diff navigation & styling:** Supports `--color-moved`, `--hyperlinks`, `--navigate`, side-by-side output, merge-conflict display (`0.23.0`), and difftastic side-by-side compatibility.
* **Why Sharbh supersedes `delta`:** Sharbh unifies AST-aware `tree-sitter` side-by-side diffs, blame, conflict resolution, and live **first-party** agent comment threads inside `srx-diff`/`srx-git`, removing `git2` C linkage, `regex-onig`, and disconnected prompt-skill polling.

```mermaid
flowchart LR
    Diff["CoW Worktree Diff (gix)"] --> AST["tree-sitter AST Side-by-Side Diff"]
    AST --> Thread["Native Agent Review Threads (srxd)"]
    Thread --> Audit["srx-audit.db Provenance Receipt"]
```

---

## Release Notes and Feature Evolution

* **`0.25.0` (`2026-12-18`, pushed `2026-12-23`, `33,141` stars, `MIT`):** Starts TUI when `delta` runs alone in a Git repo; renders LF/CRLF change markers; restores `[delta]` override precedence over `DELTA_FEATURES`; fixes non-ASCII combined-hunk crash.
* **`0.24.0` (`2026-12-17`):** Evolves TUI into local document review with comment threads synced to GitHub PRs or local files, agent walkthroughs, `delta --agent-instructions`, `delta cat <file>`, and `[delta "dark"]`/`[delta "light"]`.
* **`0.23.0` (`2026-11-28`):** Displays merge conflicts in TUI, publishes to PyPI, and fixes side-by-side rendering under `difftastic`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "git-delta"`, `version = "0.25.0"`, `license = "MIT"`, `edition = "2018"`, `[[bin]] name = "delta"`.
* **Core dependencies:** `bat 0.27.0` (`regex-onig`), `syntect 5.0.0`, `git2 0.20.0`, `clap 4.3.14`, `serde_json 1.0.96`, optional `delta-tui 0.1.41` and `delta-mdcat 0.1.2`.
* **Git config schema:** Configured via `.gitconfig` `[delta]`, `[delta "dark"]`, `[delta "light"]`, `themes.gitconfig`, and `DELTA_FEATURES`.

---

## Developer Workflow Analysis

1. **Native diff and review:** Sharbh embeds side-by-side diffs, LF/CRLF markers, and inline comment threads directly inside the ADE workspace.
2. **Closed-loop agent threads:** Comments attach directly to `srxd` tasks inside the active CoW worktree rather than asking an external agent to poll text output.
3. **Pure-Rust VCS stack:** Replace `git2` (`libgit2`) and `regex-onig` with pure-Rust `gix` and `tree-sitter` inside `srx-git`/`srx-diff`.
4. **Markdown image hygiene:** Gate terminal image rendering inside review panes behind explicit trust checks.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `33,141` stars and `703` forks on `dandavison/delta` (`MIT`), release `0.25.0`.
* **Diff latency benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **C library surface (`git2` + `regex-onig`):** Pulls both `libgit2` (via `git2 0.20.0`) and Oniguruma C code (via `bat` and `delta-mdcat` `regex-onig`).
* **Experimental review boundary:** Upstream explicitly marks `delta` TUI (`0.24.0`) experimental and warns that it knows nothing about agent supervision or permissions.
* **Hyperlink & image spoofing:** `--hyperlinks` (OSC 8) and Markdown image rendering require strict scheme filtering on untrusted repos.
* **User pain points:** Config precedence bugs between `[delta]` and `DELTA_FEATURES` (fixed again in `0.25.0`); Rust `edition = "2018"` and older `clap 4.3`/`lazy_static 1.4` pins; external agents must manually follow `--agent-instructions` to participate.

---

## SWOT Analysis

* **Strengths:** Loved diff readability (`33,141` stars, `MIT`), rapid innovation into AI walkthroughs and local review threads (`0.24.0`), LF/CRLF indicators (`0.25.0`), and GitHub PR sync.
* **Weaknesses:** Inherits `bat`/`regex-onig` and `git2` C dependencies; cannot launch or manage agents; experimental TUI API churn; `edition = "2018"` crate baseline.
* **Opportunities:** Sharbh adopts the walkthrough and local comment-thread UX directly inside `srx-diff`, connected natively to `srxd` agents and `srx-audit.db`.
* **Threats:** Unified ADE review panes (Sharbh, Zed, VS Code) collapse the gap between pager and agent session.

---

## Competitive Positioning and TCO

| Dimension | delta (`0.25.0`) | Sharbh Review (`srx-diff` / `srx-git`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Rust edition | `2018` | `2024` |
| Diff highlighting | `bat` / `syntect` (`regex-onig`) | `tree-sitter` incremental AST |
| VCS backend | `git2` (`libgit2` C) + `git` | Pure-Rust `gix` trait |
| Agent review threads | Passive `--agent-instructions` | Native `srxd` bidirectional threads |
| Surface coverage | CLI + experimental TUI | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Eliminates bridging external pagers, `libgit2`/`onig` C builds, and brittle agent-polling prompts with one native review surface.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Code reviewer engineer:** Wants crisp side-by-side diffs, LF/CRLF markers, merge-conflict views, and narrative multi-file walkthroughs.
* **Agent operator:** Wants to annotate diff lines and route feedback directly into the active coding agent without manual copy-paste.
* **Security team:** Wants pure-Rust parsing, OSC 8 hyperlink allowlists, and auditable sign-off receipts tied to exact commit SHAs.
* **Switching costs:** Low; `.gitconfig` themes translate cleanly to Sharbh tokens, and `delta` can still be run externally if preferred.

---

## STRIDE Threat Model

| Category | Risk in delta (`0.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Misleading `--hyperlinks` OSC 8 target | Allowlist `http`/`https`/`file` + show target |
| **Tampering** | Untrusted `.gitconfig` `[delta]` overrides | Ignore repo-local pager/hook overrides |
| **Repudiation** | Local comment thread lacks commit binding | Bind comments to tree hash in `srx-audit.db` |
| **Information Disclosure** | External Markdown image fetch leaks IP | Block remote images in local review panes |
| **Denial of Service** | `regex-onig` backtrack or non-ASCII crash | Pure-Rust `tree-sitter` + fuzz-tested hunks |
| **Elevation of Privilege** | Repo-controlled Git pager command exec | Never execute repo-specified pagers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Non-ASCII line after combined hunk | Crash (fixed `0.25.0`) | Medium | Fuzz corpus | Byte-safe slice indexing in `srx-diff` |
| `[delta]` overridden by `DELTA_FEATURES` | Wrong diff view (fixed `0.25.0`) | Low | Config test | Explicit deterministic precedence layers |
| Agent ignores `--agent-instructions` | Dead comment thread | Medium | Delivery receipt | Route threads via typed `srxd` RPC |
| Hostile remote image in reviewed MD | Tracking pixel leak | Medium | URI policy | Block external fetches in offline review |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineers, Git power users, and AI-assisted code reviewers needing readable diffs, blame, and lightweight local review threads. |
| **Positioning & Messaging** | Markets "an interface for git, diff, blame, grep/ripgrep, and local code review" (`0.25.0`) with AI walkthrough threads under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via `dandavison/delta` (`33,141` stars), crates.io (`git-delta`), PyPI (`0.23.0`), Homebrew, and distro packages. |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` CLI/TUI (`$0`); no commercial SaaS tier. Sponsor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up viral PLG adoption via `.gitconfig` pager snippets, evolving in `0.24.0` into an AI-agent companion via `--agent-instructions`. |
| **Ecosystem, Partnerships & Moats** | Strong Git ecosystem mindshare, `bat`/`themes.gitconfig` familiarity, `difftastic` interop, and first-mover terminal walkthrough UX. |
| **Retention, Expansion & Risks** | Passive agent-integration model risks losing review loops to integrated ADEs that own both the agent runtime and the diff surface. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Build `delta`-grade diffs, LF/CRLF markers, and narrative AI walkthroughs natively in `srx-diff`, wired directly into `srxd` agent threads.
* **Migration path to pure-Rust MIT Sharbh:** Preserve side-by-side readability, dark/light auto-themes, and GitHub PR thread sync without `git2` or `regex-onig` C linkage.
* **Auditability & governance counter-messaging:** Bind every review thread and sign-off to immutable commit/tree hashes in `srx-audit.db` and block remote Markdown fetches (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes delta Effective Today

* Pairs `MIT`-licensed diff clarity (`33,141` stars, `0.25.0`) with `0.24.0`'s local document review threads, narrative agent walkthroughs, PR comment sync, and `0.25.0`'s LF/CRLF markers.

### How Sharbh Outperforms or Uses It

* **First-party closed-loop review:** Connects line comments and walkthroughs directly to live `srxd` agent sessions instead of passive `--agent-instructions` text.
* **Pure-Rust AST stack:** Uses `gix` and `tree-sitter` inside `srx-diff`/`srx-git` with zero `libgit2` or Oniguruma C FFI.
* **Unified multi-surface UI:** Ships identical review threads across CLI, TUI, Desktop GUI, and Web panes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `libgit2` (`git2`) and Oniguruma (`regex-onig`) C libraries inside diff rendering.
* Decoupling comment threads from the agent orchestrator via manual prompt skills.
* Fetching remote Markdown assets silently during local security reviews.

---

## Primary Sources

* [dandavison/delta Repository (MIT)](https://github.com/dandavison/delta)
* [delta `Cargo.toml`](https://github.com/dandavison/delta/blob/main/Cargo.toml)
* [delta `0.25.0` Release Notes](https://github.com/dandavison/delta/releases/tag/0.25.0)
* [delta `0.24.0` Release Notes](https://github.com/dandavison/delta/releases/tag/0.24.0)

---

## Cross-References

* [bat Dossier](../bat/README.md)
* [lazygit Dossier](../lazygit/README.md)
* [fd Dossier](../fd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
