# gptme

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [gptme/gptme](https://github.com/gptme/gptme) *(transferred from `ErikBjare/gptme`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** CLI + optional **WebUI** / **Tauri** surfaces (`gptme/`, `packages/`, `webui/`, `tauri/`, `gptme.toml`, `uv.lock`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **gptme** (`gptme/gptme`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gptme/gptme` | SPDX `MIT` | release `v0.39.0` | stars `4,511` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs on laptops, SSH sessions, `tmux`, headless servers, and CI pipelines with shell, Python, web, and vision tools. |
| **TUI** | Partial | Interactive terminal streaming chat and tool execution inside standard shells. |
| **Desktop GUI** | Partial | Ships a `tauri/` desktop companion directory alongside the Python CLI. |
| **IDE** | None | Relies on `ACP` integration rather than a standalone native IDE. |
| **Web** | Partial | Ships a `webui/` browser interface inside the repository. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Workspace config file:** Uses root `gptme.toml`, `AGENTS.md`, `DOMAIN.md`, and `.env.example`.
* **Academic citation record:** Ships `CITATION.cff` and Zenodo DOI `10.5281/zenodo.22816651`.
* **Multi-surface monorepo:** Bundles `packages/`, `webui/`, `tauri/`, `site/`, and `docker-compose.yml` alongside core `gptme/`.
* **Modern Python toolchain:** Uses `pyproject.toml` and `uv.lock` for deterministic Python installs from PyPI (`gptme`).

---

## Core Concepts and Technical Mechanisms

* **Local-first terminal agent:** Runs from laptops, SSH sessions, `tmux` panes, and headless CI jobs without a mandatory cloud control plane.
* **Modular Python package:** Organizes core agent loop code inside `gptme/` with shared workspace components in `packages/` and citation metadata in `CITATION.cff`.
* **Broad provider matrix:** Connects to Anthropic, OpenAI, Google, DeepSeek, OpenRouter, Requesty, `Ollama`, and OpenAI-compatible endpoints via `.env.example` credentials.
* **Built-in execution tools:** Equips the agent loop with shell execution, a Python interpreter, web tools, and vision tools by default.
* **Project configuration files:** Reads `gptme.toml`, `AGENTS.md`, and `DOMAIN.md` from the repository root to load tool defaults and workspace context.
* **Plugins, Skills, and Lessons:** Extends agent behavior through structured plugin modules, reusable task skills, and persisted lesson files across sessions.
* **Protocol interoperability:** Speaks both `MCP` for external tool servers and `ACP` for IDE and editor client integration.
* **Autonomous loop and guardrails:** Supports persistent autonomous agent loops bounded by configurable prompt and execution guardrails.
* **Optional companion shells:** Bundles a browser UI in `webui/` and a desktop wrapper in `tauri/` alongside the static docs site in `site/`.
* **Packaging and container isolation:** Uses `pyproject.toml`, `uv.lock`, `Makefile`, `Dockerfile`, and `docker-compose.yml` with `.dockerignore` for reproducible container deploys.
* **Why Sharbh supersedes it:** Pure-Rust `srx` and `srxd` replace Python startup and `tauri/` webviews with `WASI 0.3` skills, `Refinery` CoW worktrees (`ADR-0005`), and `Landlock`/`Seatbelt`/`Cedar` sandboxes (`ADR-0007`).

```mermaid
flowchart LR
    Cli["gptme CLI / WebUI / Tauri"] --> Loop["Agent Loop + Guardrails"]
    Loop --> Models["Anthropic / OpenAI / Google / DeepSeek / Ollama"]
    Loop --> Tools["Shell / Python / Web / Vision"]
    Loop --> Ext["Plugins + Skills + Lessons + MCP / ACP"]
```

---

## Release Notes and Feature Evolution

* **`v0.39.0` (`2026-12-02`, pushed `2026-12-21`, `4,511` stars, `527` forks, `MIT`):** Mature local-first terminal agent with `MCP` and `ACP` integrations, Plugins/Skills/Lessons, autonomous persistent agents, guardrails, optional `webui/` and `tauri/` shells, and Zenodo citation tracking.

---

## Application Settings, Keybindings, and Configuration Schema

* **Project configuration:** Declares agent defaults and tool configuration inside `gptme.toml`.
* **Environment template:** Documents provider credentials inside `.env.example`.
* **Packaging files:** Uses `uv.lock`, `pyproject.toml`, `Makefile`, `Dockerfile` / `docker-compose.yml`, and `.pre-commit-config.yaml`.

---

## Developer Workflow Analysis

1. **Install via `uv` or PyPI:** Engineer installs `gptme` from PyPI or downloads packaged releases from `gptme.org/downloads/`.
2. **Select provider backend:** Operator sets API keys, connects an existing subscription, or points to local Ollama or OpenAI-compatible endpoints.
3. **Run local tool loop:** Developer launches `gptme` inside a laptop shell, SSH session, `tmux`, or CI job with shell, Python, web, and vision tools.
4. **Extend and automate:** User adds Plugins, Skills, Lessons, `MCP` servers, `ACP` clients, or autonomous background agents with guardrails.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python runtime plus optional Tauri/WebUI layers exceed static Rust binary RSS).
* **GitHub traction:** `4,511` stars, `527` forks, and `245` open issues on `gptme/gptme` (`MIT`), release `v0.39.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Shell and Python execution risk:** Built-in shell and Python tools run directly with host privileges unless wrapped in Docker or explicit guardrails.
* **Repository security docs:** Ships a root `SECURITY.md` and `.dockerignore` alongside optional `docker-compose.yml` isolation.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `245` open issues; Python runtime overhead and dependency management (`uv.lock`), plus optional `webui/` and `tauri/` shells adding maintenance surface.

---

## Architectural Trade-offs and Limitations

* **Python core vs pure-Rust runtime:** Active and feature-rich, yet Python interpreter startup, GIL concurrency, and packaging lag a static Rust `srx`/`srxd` binary.
* **No native CoW worktree merge queue:** Emphasizes single-agent terminal sessions and persistent autonomous agents rather than multi-agent CoW worktrees with a `Refinery` merge queue.
* **Optional web/Tauri shells:** Relies on webview-based `tauri/` and `webui/` companions instead of Sharbh's native zero-webview architecture.

---

## SWOT Analysis

* **Strengths:** Long-running active heritage since Spring 2023 (`v0.39.0`, `4,511` stars, `MIT`), local-first design, `MCP`/`ACP` support, Plugins/Skills/Lessons, and broad provider support.
* **Weaknesses:** Python runtime and packaging weight, `245` open issues, optional webview-based Tauri shell, and host-privilege shell/Python tools unless containerized.
* **Opportunities:** Validates combining Skills, Lessons, `MCP`, `ACP`, local Ollama support, and headless CI/SSH execution inside a single pure-Rust binary.
* **Threats:** Fast pure-Rust coding harnesses with default OS sandboxing and CoW worktrees erode Python terminal agents on latency and safety.

---

## Competitive Positioning and TCO

| Dimension | gptme (`v0.39.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime core | Python (`uv.lock`) + optional Tauri | Pure-Rust `srx` / `srxd` |
| Protocols | `MCP` + `ACP` | `MCP`, `ACP v2`, `LSP`, `SCIP`, `WASI 0.3` |
| Extensibility | Plugins, Skills, Lessons | `WASI 0.3` + typed Skills + memory |
| Default sandbox | Guardrails / optional Docker | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Multi-agent VCS | Single terminal / autonomous loops | CoW worktrees + `Refinery` (`ADR-0005`) |

* **Operational TCO:** Moving gptme's local-first, provider-agnostic workflow into static Rust cuts interpreter overhead, removes webview RAM, and enforces default-deny OS sandboxing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Terminal engineer:** Wants a local-first, SSH/CI-friendly coding agent supporting local Ollama and major cloud providers without vendor lock-in.
* **Autonomous agent operator:** Wants persistent agents, reusable Skills/Lessons, and `MCP`/`ACP` compatibility with guardrails.
* **Platform team:** Needs OS-enforced sandboxing, lower RSS, and multi-agent CoW worktrees rather than Python plus Docker wrappers.
* **Switching costs:** Low; `AGENTS.md`, `MCP` server configs, and Markdown Skills map cleanly into `.srx/`.

---

## STRIDE Threat Model

| Category | Risk in gptme (`v0.39.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | External web/lesson inputs spoof instructions | Provenance tags and untrusted-data framing |
| **Tampering** | Shell/Python tool modifies files outside task scope | CoW worktrees and scoped write allowlists |
| **Repudiation** | Autonomous runs lack cryptographically signed logs | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | `.env` keys readable by Python/shell subprocesses | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Long autonomous loops consume unbounded tokens | Hard budget and step circuit breakers in `srxd` |
| **Elevation of Privilege** | Direct host execution without OS sandbox | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Autonomous agent executes unsafe shell command | Data loss on host | High | Guardrail + sandbox check | Run tools inside `Landlock`/`Seatbelt` + CoW |
| Poisoned Lesson or Skill persists bad behavior | Repeated flawed actions | Medium | Lesson provenance review | Sign and gate persistent memory updates |
| Python dependency conflict breaks CI | Failed headless run | Medium | Lockfile verification | Ship static pure-Rust `srx` binary |
| `.env` secret leaked via Python traceback | Credential exposure | High | Secret scrubbing filter | Never expose plaintext keys to child processes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers, SSH/`tmux` power users, and autonomous agent operators wanting local-first `Ollama` and multi-provider flexibility without vendor lock-in. |
| **Positioning & Messaging** | Long-running `MIT` local-first Python CLI agent (`v0.39.0`, `4,511` stars) bundling shell, Python, web, vision, Plugins, Skills, Lessons, `MCP`, and `ACP`. |
| **Distribution & Acquisition Channels** | PyPI and `uv.lock` installs, `gptme.org/downloads/` packages, GitHub (`gptme/gptme`, `527` forks), Docker Compose, plus `webui/` and `tauri/` monorepo shells. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source project (`$0` license) with Zenodo citation (`10.5281/zenodo.22816651`); commercial revenue and idle RSS remain `Undisclosed` or `Unmeasured`. |
| **Sales Motion & Adoption Loop** | Bottom-up `uv` install or `gptme.toml` setup connects Anthropic, OpenAI, Google, DeepSeek, OpenRouter, or Ollama and extends loops via Skills and Lessons. |
| **Ecosystem, Partnerships & Moats** | Broad model and subscription matrix, early Spring 2023 heritage, open `MCP` and `ACP` support, and `AGENTS.md` / `DOMAIN.md` project conventions. |
| **Retention, Expansion & Risks** | Python startup and `uv.lock` friction, `245` open issues, webview `tauri/`/`webui/` maintenance weight, and host-privileged shell/Python execution without Docker. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target terminal operators hitting Python startup latency, `uv` environment drift, or host-privilege risk from un-sandboxed shell and Python tools.
* **Migration & proof-of-value:** Port `AGENTS.md`, `MCP` configs, and Skills into `.srx/` on static `MIT` `srx` and `srxd`. Add `WASI 0.3`, `Refinery` (`ADR-0005`), and `ByoProxyInjected` auth.
* **Counter-messaging:** Replace optional Docker guardrails and webview `tauri/`/`webui/` shells with default-deny `Landlock`/`Seatbelt`/`Cedar` sandboxes (`ADR-0007`) and append-only `srx-audit.db` wave receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes gptme Effective Today

* Combines Spring 2023 longevity (`v0.39.0`, `4,511` stars, `MIT`) with rare completeness: local-first model choice, shell/Python/web/vision tools, Plugins/Skills/Lessons, `MCP`, `ACP`, and headless SSH/CI operation.

### How Sharbh Outperforms or Uses It

* **Pure-Rust single binary:** Eliminates Python runtime startup, `uv` environment setup, and webview Tauri overhead with native `srx` and `srxd`.
* **Default-deny OS sandboxing:** Upgrades prompt-level guardrails and optional Docker into enforced `Landlock`/`Seatbelt`/`Cedar` isolation with `ByoProxyInjected` auth (`ADR-0007`).
* **Multi-agent CoW orchestration:** Pairs gptme-style Skills and Lessons with parallel CoW worktrees and the `Refinery` merge queue (`ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python interpreter runtime and dependency management overhead.
* Host-privileged shell and Python tools relying on optional Docker isolation.
* Webview-based companion shells (`webui/`, `tauri/`) rather than native rendering.

---

## Primary Sources

* [gptme/gptme Repository (MIT)](https://github.com/gptme/gptme)
* [gptme Releases](https://github.com/gptme/gptme/releases)
* [gptme Website](https://gptme.org/)

---

## Cross-References

* [ShellGPT Dossier](../shell-gpt/README.md)
* [AIChat Dossier](../aichat/README.md)
* [Clawith Dossier](../clawith/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
