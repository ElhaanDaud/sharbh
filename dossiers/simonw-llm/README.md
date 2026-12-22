# LLM (Simon Willison)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [simonw/llm](https://github.com/simonw/llm) | [llm.datasette.io](https://llm.datasette.io)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** CLI and library (`pyproject.toml`, SQLite prompt/response logging, plugin ecosystem)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LLM** (`simonw/llm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `simonw/llm` | SPDX `Apache-2.0` | release `0.38` | stars `12,980` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships Unix-composable `llm` CLI for prompts, piped files, tools, and SQLite logs. |
| **TUI** | Partial | Terminal chat mode without full pane management or diff review UI. |
| **Desktop GUI** | None | CLI and Python library; pairs externally with Datasette web UI for logs. |
| **IDE** | None | No built-in code editor or IDE extension. |
| **Web** | Partial | Documentation site at `llm.datasette.io`; logs queryable via Datasette. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install options:** Ships via `pip install llm`, `brew install llm`, `pipx install llm`, and `uv tool install llm`.
* **Built-in key store:** Saves provider credentials through `llm keys set openai` and `llm keys set gemini`.
* **Plugin extensions:** Installs vendor backends dynamically via `llm install llm-gemini` or `llm install llm-anthropic`.

---

## Core Concepts and Technical Mechanisms

* **Automatic SQLite audit logging:** Records every prompt and response into a local SQLite database queryable with SQL or Datasette.
* **Composable Unix CLI pipes:** Applies system prompts directly against piped stdin, files, and multimodal attachments (such as image text extraction).
* **Modular plugin ecosystem:** Keeps core lean and adds providers via `llm install llm-gemini`, `llm install llm-anthropic`, or `llm install <plugin-name>`.
* **Tool execution support:** Grants models callable tools directly inside the `llm` CLI and Python library (`docs/tools.html`).
* **Named key vault helper:** Isolates API keys away from command lines via `llm keys set <provider>` (for example, `llm keys set gemini`).
* **Cross-platform install paths:** Supports `brew install llm`, `pip`, `pipx`, and `uv` tool installs from `docs/index.md` and `README.md`.
* **Task and doc automation:** Uses `Justfile` for local tasks and targets `<50 ms` warm CLI expectations inside Sharbh parity notes (`50 ms`).
* **Permissive license baseline:** Ships under `Apache-2.0` and keeps local diagnostics aligned with Sharbh `doctor` commands.
* **Local indexing contrast:** Pairs with Sharbh `SCIP`, `Tree-sitter`, and `WASI 0.3` capabilities in `ADR-0003`, `ADR-0006`, and `ADR-0007`.
* **Isolation gap:** Lacks OS-level `Landlock`, `Seatbelt`, and `Cedar` policy gates around tool execution or secret redaction.

```mermaid
flowchart LR
    Pipe["Stdin / Files / Images"] --> Cli["llm CLI (Python / Apache-2.0)"]
    Cli --> Keys["llm keys set (Key Store)"]
    Cli --> Plug["Provider Plugins (llm-gemini / llm-anthropic)"]
    Cli --> Tools["Tool Execution Engine"]
    Cli --> Sql["SQLite Prompt / Response Log (Datasette)"]
```

---

## Release Notes and Feature Evolution

* **`0.38` (`2026-11-17`, pushed `2026-12-14`, `12,980` stars, `1,198` forks, `Apache-2.0`):** Active Unix-style LLM CLI featuring SQLite prompt/response logging, tool execution, multimodal attachments, `llm keys set` key management, `uv tool` packaging, and default `gpt-6-luna` quickstart support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package metadata:** Configures Python tooling via `pyproject.toml`, `mypy.ini`, `ruff.toml`, `pytest.ini`, and `Justfile`.
* **Key storage:** Stores named API keys through `llm keys set <name>`.
* **Plugin commands:** Extends model coverage via `llm install <plugin-name>`.
* **Docs build:** Generates `README.md` from `docs/index.md` using Sphinx (`sphinx_markdown_builder`).

---

## Developer Workflow Analysis

1. **Install CLI:** Engineer runs `brew install llm`, `pipx install llm`, or `uv tool install llm`.
2. **Store API keys:** Operator runs `llm keys set openai` (or installs `llm-gemini` / `llm-anthropic` and saves keys).
3. **Pipe content:** Developer pipes files, images, or shell output through `llm` with system prompts or tools.
4. **Audit history:** Team queries saved prompts and responses directly in SQLite or Datasette.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python interpreter startup).
* **GitHub traction:** `12,980` stars and `1,198` forks on `simonw/llm` (`Apache-2.0`), release `0.38`.

---

## Security Posture, CVEs, and User Pain Points

* **Local plaintext JSON key file:** Storing keys in a user-local file via `llm keys set` improves over shell history yet lacks hardware-backed OS keyring + egress proxy isolation (`ByoProxyInjected`).
* **Third-party plugin supply chain:** Installing arbitrary Python plugins via `llm install` runs unsandboxed PyPI code inside the user's host environment.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `941` open issues; Python cold-start latency; no native coding-agent worktree, diff review, or GUI/TUI ADE features.

---

## Architectural Trade-offs and Limitations

* **Unix prompt tool vs full ADE:** Excels at composable single-shot queries and logging, not multi-agent CoW worktrees, `Tree-sitter`/`SCIP` indexing, or `Refinery` merge queues.
* **Python plugin execution model:** Un-sandboxed `pip`/PyPI plugins widen supply-chain attack surface relative to `WASI 0.3` components.
* **No default OS sandbox on tools:** Model-executed tools run in host context unless wrapped externally.

---

## SWOT Analysis

* **Strengths:** Iconic `Apache-2.0` Unix LLM CLI (`12,980` stars), gold-standard automatic SQLite logging, multimodal pipe ergonomics, `llm keys set`, and thriving plugin ecosystem (`0.38`).
* **Weaknesses:** Python cold-start overhead, `941` open issues, un-sandboxed PyPI plugins, local non-proxy key storage, and no worktree/editor/ADE surface.
* **Opportunities:** Validates Sharbh's automatic SQLite logging (`srx-audit.db`), Unix-pipe `srx ask` command, and simple `srx auth set` ergonomics (`ADR-0003`, `ADR-0006`).
* **Threats:** Arbitrary Python plugins and un-sandboxed tool execution expose operators to supply-chain and prompt-injection risks.

---

## Competitive Positioning and TCO

| Dimension | LLM (`0.38`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python (`pip`/`uv`/`brew`) | Pure Rust (`srx` / `srxd`) |
| Audit logging | SQLite prompt/response log | Tamper-evident `srx-audit.db` + FTS5 |
| Extension model | Un-sandboxed Python plugins | Signed `WASI 0.3` + `Cedar` |
| Credential storage | Local file via `llm keys set` | OS keyring + `ByoProxyInjected` |
| ADE workflows | Single-shot CLI pipes | CoW worktrees, `Refinery`, 6 surfaces |

* **Operational TCO:** Static Rust binaries cut Python cold-start overhead while keeping full SQL-queryable audit logs and composable Unix pipes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Unix-minded engineer:** Wants fast stdin/file piping and SQL-queryable prompt logs without heavy IDEs.
* **Data/audit operator:** Wants every LLM prompt and response logged automatically in local SQLite for review.
* **Security team:** Needs OS-keyring auth, sandboxed tools, and `WASI 0.3` plugins instead of un-confined PyPI packages.
* **Switching costs:** Low; SQLite history exports and CLI pipe scripts port cleanly onto `srx ask` and `srx-audit.db`.

---

## STRIDE Threat Model

| Category | Risk in LLM (`0.38`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Lookalike PyPI plugin name installed | Signed `WASI 0.3` CAS digests |
| **Tampering** | Malicious plugin alters prompts/logs | `wasmtime` sandbox + append-only `srx-audit.db` |
| **Repudiation** | Mutable SQLite log allows silent edits | Hash-chained audit receipts |
| **Information Disclosure** | Secrets leaked into SQLite prompt logs | Built-in redactor before SQLite write |
| **Denial of Service** | Tool loop drains provider credits | Hard token and step budgets in `srxd` |
| **Elevation of Privilege** | Un-sandboxed Python plugin/tool runs host code | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Secret piped into `llm` logged verbatim | Credential stored in SQLite | High | Secret scanner alert | Run redaction filter before DB insert |
| Malicious third-party PyPI plugin | Workstation compromise | High | Unsigned plugin warning | Restrict extensions to `WASI 0.3` + `Cedar` |
| SQLite log grows unbounded on disk | Storage exhaustion | Low | DB size check in `doctor` | Add retention policy + FTS compaction |
| Python venv drift breaks `llm` | CLI startup failure | Low | Import error | Ship static pure-Rust `srx` binary |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Unix-minded developers, data journalists, and CLI operators seeking composable shell prompts with automatic SQLite logging (`12,980` stars). |
| **Positioning & Messaging** | Composable `Apache-2.0` Python CLI and library (`0.38`) unifying stdin pipes, multimodal inputs, `llm keys set`, tool calls, and Datasette-queryable SQLite logs. |
| **Distribution & Acquisition Channels** | Official docs (`llm.datasette.io`), GitHub (`simonw/llm`, `1,198` forks), `brew install llm`, `pip`, `pipx`, `uv tool install`, and plugin packages. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` CLI and plugin architecture (`$0` plus user provider API bills); commercial sponsorships and revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Frictionless `brew` or `uv tool` install plus `llm install llm-gemini` / `llm-anthropic` pulls users into persistent SQLite prompt archives. |
| **Ecosystem, Partnerships & Moats** | Deep `Datasette` synergy and a thriving third-party Python plugin ecosystem create strong workflow stickiness around SQL-queryable history. |
| **Retention, Expansion & Risks** | Python cold-start latency, `941` open issues, un-sandboxed PyPI plugin execution, un-redacted SQLite secret logging, and zero ADE surfaces limit scale. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win Unix-pipe practitioners tired of Python interpreter latency, `941` open issues, un-redacted SQLite prompt logs, and un-sandboxed PyPI plugins.
* **Migration and proof-of-value motion:** Export SQLite logs into secret-redacted, hash-chained `srx-audit.db` (FTS5) and move `llm keys set` to `ByoProxyInjected` via `srx auth set`. Replace PyPI plugins with `WASI 0.3` and `Cedar` (`ADR-0003`, `ADR-0006`, `ADR-0007`).
* **Counter-messaging:** Pure-Rust `MIT` `srx ask` keeps Unix-pipe ergonomics and SQL auditability at sub-`50 ms` startup while scaling into CoW worktrees and `Refinery` merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes LLM (Simon Willison) Effective Today

* Pioneered the gold standard for Unix-pipe LLM CLIs with automatic SQLite prompt/response logging, multimodal attachments, `llm keys set`, and clean plugin extensibility (`Apache-2.0`, `12,980` stars).

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx ask` + redacted `srx-audit.db`:** Preserves Unix-pipe composability and SQL-queryable logging with built-in secret redaction, hash-chained receipts, and sub-`50 ms` startup (`ADR-0003`, `ADR-0006`).
* **OS keyring + `WASI 0.3` extensions:** Replaces un-sandboxed PyPI plugins and local key files with `ByoProxyInjected` auth and `wasmtime` + `Cedar` capability policies (`ADR-0007`).
* **Full six-surface ADE:** Scales single-shot queries seamlessly into CoW worktrees, `Refinery` merge queues, and cross-OS GUI/Web/Mobile surfaces under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Installing un-sandboxed third-party Python plugins into host runtime space.
* Logging raw un-redacted stdin/secrets into plain local SQLite databases.
* Python interpreter startup latency on every shell pipeline call.

---

## Primary Sources

* [simonw/llm Repository (Apache-2.0)](https://github.com/simonw/llm)
* [LLM Official Documentation](https://llm.datasette.io)
* [simonw/llm Releases](https://github.com/simonw/llm/releases)

---

## Cross-References

* [AIChat Dossier](../aichat/README.md)
* [deja-vu Dossier](../deja-vu/README.md)
* [Maki Dossier](../maki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
