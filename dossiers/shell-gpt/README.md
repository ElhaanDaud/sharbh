# ShellGPT

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [TheR1D/shell_gpt](https://github.com/TheR1D/shell_gpt)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** CLI (`sgpt`, `pyproject.toml`, `Dockerfile`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ShellGPT** (`TheR1D/shell_gpt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `TheR1D/shell_gpt` | SPDX `MIT` | release `1.5.1` | stars `12,345` | pushed `2026-07-02` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `sgpt` (`pip install shell-gpt`) with stdin pipes, redirects, and `--shell` command synthesis. |
| **TUI** | None | Line-oriented terminal prompts; no full-screen TUI. |
| **Desktop GUI** | None | Terminal-only Python CLI. |
| **IDE** | None | No built-in editor or IDE plugin documented in the root README. |
| **Web** | None | No browser workbench UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Shell mode flag:** `--shell` (alias `-s`) generates host-aware shell commands and prompts `[E]xecute, [D]escribe, [A]bort`.
* **Plaintext config path:** Prompts for an OpenAI API key and stores it directly inside `~/.config/shell_gpt/.sgptrc`.
* **Shell awareness:** Reads host OS and `$SHELL` across Bash, Zsh, PowerShell, and CMD.
* **Local Ollama guide:** Wiki documents Ollama backend setup, while the root README explicitly warns that `sgpt` is not optimized for local models.

---

## Core Concepts and Technical Mechanisms

* **Python CLI entrypoint:** Installs the `sgpt` binary via `pip install shell-gpt` from `pyproject.toml` and source modules in `sgpt/`.
* **Unix-pipe ingestion:** Reads `stdin` streams (`git diff | sgpt`, `docker logs -n 20 my_app | sgpt`) alongside inline prompt arguments.
* **Shell redirection support:** Accepts file and here-string input through standard input, `<<`, and `<<<` shell redirection operators.
* **Interactive shell synthesis:** Enables command generation with `--shell` or `-s` and prompts `[E]xecute`, `[D]escribe`, or `[A]bort`.
* **Host shell detection:** Inspects the operating system and `$SHELL` variable to tailor commands for `Bash`, `Zsh`, `PowerShell`, and `CMD`.
* **Plaintext config storage:** Writes the user `OpenAI` API key and CLI defaults to `~/.config/shell_gpt/.sgptrc`.
* **Direct host execution:** Runs approved `--shell` commands directly inside the user shell without `Landlock`, `Seatbelt`, or container confinement.
* **Container and dev support:** Ships a root `Dockerfile` and `.devcontainer/` definition alongside `scripts/` and `tests/` directories.
* **Local model caveat:** Documents `Ollama` configuration in the project wiki while noting `sgpt` lacks optimization for local models.
* **Single-turn utility focus:** Targets fast log summaries, commit messages, and shell one-liners rather than multi-file repository editing.
* **No open agent protocols:** Operates without `MCP`, `ACP`, `LSP`, or `SCIP` integration in release `1.5.1`.

```mermaid
flowchart LR
    In["Args / Stdin Pipe / Redirection"] --> Sgpt["sgpt CLI (Python)"]
    Sgpt --> Cfg["~/.config/shell_gpt/.sgptrc"]
    Sgpt --> Model["OpenAI API / Optional Ollama"]
    Model --> Shell["--shell Prompt: Execute / Describe / Abort"]
```

---

## Release Notes and Feature Evolution

* **`1.5.1` (`2026-05-06`, pushed `2026-07-02`, `12,345` stars, `974` forks, `MIT`):** Maintains a stable Python CLI targeting modern GPT-5-era models, shell redirections, cross-OS shell synthesis, and optional Ollama usage.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration file:** Saves API keys and preferences inside `~/.config/shell_gpt/.sgptrc`.
* **Package metadata:** Installs via `pip install shell-gpt`, defined by `pyproject.toml`, with an optional root `Dockerfile`.
* **Repository extras:** Ships `.devcontainer/`, `scripts/`, `sgpt/`, and `tests/`.

---

## Developer Workflow Analysis

1. **Install CLI:** Engineer runs `pip install shell-gpt`.
2. **Store API key:** Operator enters an OpenAI API key, written to `~/.config/shell_gpt/.sgptrc`.
3. **Pipe context:** Developer runs `git diff | sgpt "Generate git commit message"` or redirects logs and documents.
4. **Synthesize shell commands:** User runs `sgpt --shell "find all json files"` and picks `[E]xecute`, `[D]escribe`, or `[A]bort`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python interpreter startup exceeds static Rust binary latency).
* **GitHub traction:** `12,345` stars, `974` forks, and `124` open issues on `TheR1D/shell_gpt` (`MIT`), release `1.5.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext API key file:** Stores provider API keys in `~/.config/shell_gpt/.sgptrc` rather than an OS keyring.
* **Un-sandboxed command execution:** Selecting `[E]xecute` runs model-generated shell commands directly in the user's host shell with zero OS sandbox.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Python dependency environment overhead, weak local-model optimization, no `MCP`/`ACP` support, and zero multi-file coding workflow.

---

## Architectural Trade-offs and Limitations

* **Simple shell assistant vs full ADE:** Excels at one-line pipes and command hints, yet lacks repository indexing, `LSP`/`SCIP`, CoW worktrees, and `Refinery` merge queues.
* **Python runtime overhead:** Slower cold start than native Rust CLI peers (`aichat`, `srx`) on every pipe invocation.
* **No open protocol core:** Does not implement `MCP`, `ACP v2`, or `WASI 0.3` extensions.

---

## SWOT Analysis

* **Strengths:** High familiarity (`12,345` stars, `MIT`), clean Unix-pipe ergonomics, cross-shell awareness (Bash/Zsh/PowerShell/CMD), and interactive `[E]xecute/[D]escribe/[A]bort` flow.
* **Weaknesses:** Plaintext `.sgptrc` credentials, Python cold-start overhead, poor local-model optimization, and zero OS sandboxing or `MCP`/`ACP` support.
* **Opportunities:** Reinforces including a fast Unix-pipe `srx ask` and sandboxed shell-synthesis command inside Sharbh's single Rust binary.
* **Threats:** Static Rust CLIs and full ADEs with built-in OS sandboxing and `MCP` tool use increasingly replace Python-only shell wrappers.

---

## Competitive Positioning and TCO

| Dimension | ShellGPT (`1.5.1`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime binary | Python (`pip install`) | Static Rust `srx` / `srxd` |
| Credential storage | Plaintext `~/.config/shell_gpt/.sgptrc` | OS keyring + `ByoProxyInjected` |
| Shell execution safety | Direct host `[E]xecute` prompt | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Local model support | Marked not optimized | First-class local routing (`srx-llm`) |
| Protocol support | None | `MCP`, `ACP v2`, `LSP`, `SCIP` |

* **Operational TCO:** A single `srx` binary keeps ShellGPT's Unix-pipe speed while cutting Python startup latency and isolating shell commands and API keys.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CLI engineer:** Wants quick shell command synthesis, diff commit messages, and log summaries over stdin pipes.
* **Sysadmin operator:** Wants OS- and `$SHELL`-aware commands with a preview description before executing them.
* **Security team:** Needs OS-keyring auth and sandboxed execution before letting teams run generated shell commands.
* **Switching costs:** Low; pipe invocations and shell habits transfer directly to `srx` CLI commands with `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in ShellGPT (`1.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Prompt injection in piped logs steers suggested commands | Mark stdin logs as untrusted data frames |
| **Tampering** | Generated command deletes or edits host files | CoW preview and `Landlock`/`Seatbelt` policy |
| **Repudiation** | Executed `--shell` commands lack signed audit trails | Append-only `srx-audit.db` command receipts |
| **Information Disclosure** | API key stored in plaintext `.sgptrc` | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Huge stdin pipes exceed context limits | Budgeted truncation and token caps in `srxd` |
| **Elevation of Privilege** | Direct `[E]xecute` runs under host user privileges | Default-deny sandbox and blast-radius card |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| User accepts unsafe generated shell command | Data loss or host damage | High | Command risk classifier | Sandbox run + explicit approval card |
| Plaintext `.sgptrc` leaked in backups | Provider API key compromise | High | Secret hygiene audit | Keep credentials in OS keyring only |
| Piped log embeds prompt injection | Hijacked command suggestion | High | Taint label check | Separate untrusted stdin from system instructions |
| Local Ollama model emits invalid flags | Broken command synthesis | Low | Shell syntax check | Validate generated syntax before prompt |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and sysadmins wanting fast shell command lookup, log summaries, and commit messages via stdin pipes (`12,345` stars). |
| **Positioning & Messaging** | Lightweight Unix-pipe `LLM` CLI (`sgpt`, `v1.5.1`) generating OS- and `$SHELL`-aware commands across Bash, Zsh, PowerShell, and CMD. |
| **Distribution & Acquisition Channels** | `PyPI` (`pip install shell-gpt`), GitHub repository (`TheR1D/shell_gpt`, `974` forks), optional `Dockerfile`, and `.devcontainer/` setup. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` CLI (`$0` software cost plus user OpenAI or local Ollama compute); commercial tiers and revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction `pip install` plus one-line pipes (`git diff \| sgpt`) and `--shell` `[E]xecute, [D]escribe, [A]bort` prompts drive word-of-mouth adoption. |
| **Ecosystem, Partnerships & Moats** | Simple Unix redirection support and GPT-5-era defaults foster habit retention, though the tool lacks `MCP`, `ACP`, or editor plugins. |
| **Retention, Expansion & Risks** | Python startup latency, plaintext `~/.config/shell_gpt/.sgptrc` keys, un-sandboxed host `[E]xecute`, and weak Ollama optimization cap enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win terminal power users and security teams blocked by Python cold-start lag, plaintext `.sgptrc` API keys, and un-sandboxed host shell execution.
* **Migration and proof-of-value motion:** Move existing stdin pipe habits onto static `MIT` `srx` commands backed by `ByoProxyInjected` OS-keyring auth, `ADR-0007` sandboxed shell previews, and `srx-audit.db`.
* **Counter-messaging:** Single-binary pure-Rust `srx` keeps Unix-pipe simplicity while adding tuned local `srx-llm` routing, `MCP`, `ACP v2`, and CoW worktrees.

---

## How Sharbh Surpasses or Uses This

### What Makes ShellGPT Effective Today

* Proves durable demand (`12,345` stars) for simple stdin/redirect Unix-pipe workflows paired with OS-aware `--shell` `[E]xecute, [D]escribe, [A]bort` confirmation.

### How Sharbh Outperforms or Uses It

* **Static Rust speed:** Replaces Python startup lag with native `srx` binary execution while keeping pipes, redirections, and describe-before-run ergonomics.
* **Sandboxed execution and auth:** Moves keys from plaintext `.sgptrc` into `ByoProxyInjected` OS-keyring custody and isolates shell actions (`ADR-0007`).
* **Local-first and protocol-ready:** Pairs tuned local model routing with full `MCP`, `ACP v2`, and multi-agent CoW worktree workflows under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Plaintext API key storage in `~/.config/shell_gpt/.sgptrc`.
* Direct un-sandboxed execution of LLM-generated host shell commands.
* Python interpreter startup overhead and weak local-model optimization.

---

## Primary Sources

* [TheR1D/shell_gpt Repository (MIT)](https://github.com/TheR1D/shell_gpt)
* [TheR1D/shell_gpt README (MIT)](https://github.com/TheR1D/shell_gpt/blob/main/README.md)
* [TheR1D/shell_gpt Releases](https://github.com/TheR1D/shell_gpt/releases)
* [TheR1D/shell_gpt Issues](https://github.com/TheR1D/shell_gpt/issues)

---

## Cross-References

* [AIChat Dossier](../aichat/README.md)
* [LLM (Simon Willison) Dossier](../simonw-llm/README.md)
* [gptme Dossier](../gptme/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
