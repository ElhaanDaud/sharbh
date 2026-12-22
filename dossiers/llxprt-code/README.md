# LLxprt Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [vybestack/llxprt-code](https://github.com/vybestack/llxprt-code) (`vybestack.dev/llxprt-code.html`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript / Bun / Node 24+** CLI (`bun.lock`, `bunfig.toml`, Homebrew tap `vybestack/homebrew-tap`, npm `@vybestack/llxprt-code`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LLxprt Code** (`vybestack/llxprt-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vybestack/llxprt-code` | SPDX `Apache-2.0` | release `v0.12.0-nightly.261221.3e5bdab` | stars `703` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `llxprt` via Homebrew tap, npm (`@vybestack/llxprt-code`), or `npx` running on Bun under the hood. |
| **TUI** | Full | Interactive terminal REPL with multiple themes, slash commands (`/auth`, `/provider`, `/model`), and subagents. |
| **Desktop GUI** | None | Terminal-first CLI; integrates with Zed editor instead of shipping a custom GUI. |
| **IDE** | Partial | Native Zed editor integration documented in root README. |
| **Web** | None | No browser workbench UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Slash commands:** `/auth gemini enable`, `/auth anthropic enable`, `/auth codex enable`, `/provider <name>`, `/model <name>`, and `/key <key>`.
* **CLI flags:** Accepts `--provider`, `--model`, and `--keyfile` (example: `--keyfile ~/.synthetic_key`).
* **Runtime stack:** Uses Bun under the hood (Node.js `24+` required for npm installs; not required for Homebrew).
* **Repo hygiene configs:** Ships `.allstar/`, `.coderabbit.yaml`, `.llxprt/`, `.lycheeignore`, `.yamllint`, `Dockerfile`, and `ROADMAP.md`.

---

## Core Concepts and Technical Mechanisms

* **Multi-provider terminal coding CLI:** Connects Anthropic, Gemini, OpenAI/Codex, Kimi, Synthetic, Chutes, GLM 5.2, MiniMax M3, Qwen 3 Coder Next, and local LM Studio or `llama.cpp`.
* **Multi-account OAuth failover:** Configures multiple OAuth accounts (`/auth gemini|anthropic|codex enable`) that fail over when rate limits hit.
* **Load balancer profiles:** Distributes requests across providers or accounts with automatic failover and `/provider <name>` or `/model <name>` commands.
* **Per-subagent model overrides:** Spawns subagents configured with distinct `--model`, `--provider`, or key settings.
* **Zero telemetry by default:** Ships local-first privacy posture with offline local model support and Zed integration (`vybestack.dev/llxprt-code.html`).
* **Key file and CLI flags:** Accepts `--keyfile` (for example, `--keyfile ~/.synthetic_key`) and interactive `/key <key>` commands inside `llxprt`.
* **Install channels:** Installs via `brew install llxprt-code` (`vybestack/homebrew-tap`), `npm install -g @vybestack/llxprt-code`, or `npx`.
* **Repository layout and configs:** Ships `Makefile`, `Dockerfile`, `ROADMAP.md`, `bun.lock`, `bunfig.toml`, and `.llxprt/` in `vybestack/llxprt-code`.
* **Quality and CI configs:** Includes `.allstar/`, `.coderabbit.yaml`, `.lycheeignore`, and `.yamllint` through `v0.12.0-nightly` (`Apache-2.0`).
* **Sharbh parity boundary:** Targets `.srx/config.toml`, `srx-router`, `srxd`, and `srx-audit.db` under `Cedar`, `Landlock`, `Seatbelt`, and `ACP` (`ADR-0007`).

```mermaid
flowchart LR
    Cli["llxprt REPL (Bun / TS / Node 24+)"] --> Lb["Load Balancer Profiles + Multi-Account Failover"]
    Lb --> Auth["OAuth (Gemini / Claude / Codex) + Keys (--keyfile)"]
    Lb --> Models["Cloud Providers + Local LM Studio / llama.cpp"]
    Cli --> Sub["Per-Subagent Model Overrides + Zed Integration"]
```

---

## Release Notes and Feature Evolution

* **`v0.12.0-nightly.261221.3e5bdab` (`2026-12-21`, pushed `2026-12-21`, `703` stars, `99` forks, `Apache-2.0`):** Daily-shipping multi-provider CLI adding multi-account OAuth failover, load balancer profiles, per-subagent provider overrides, zero default telemetry, and native Zed integration.

---

## Application Settings, Keybindings, and Configuration Schema

* **Local config directory:** Uses `.llxprt/` and `bunfig.toml` / `bun.lock` alongside `Makefile` and `Dockerfile`.
* **Key file option:** README demonstrates passing plaintext key files (`--keyfile ~/.synthetic_key`) and interactive `/key` input.

---

## Developer Workflow Analysis

1. **Install CLI:** Engineer installs via `brew install llxprt-code` (`vybestack/homebrew-tap`) or `npm install -g @vybestack/llxprt-code`.
2. **Authenticate providers:** Operator enables OAuth accounts (`/auth gemini|anthropic|codex enable`), sets keys (`/key` or `--keyfile`), or points to LM Studio/`llama.cpp`.
3. **Configure failover profiles:** Developer defines load balancer profiles across accounts/providers to absorb rate limits.
4. **Run interactive REPL or subagents:** User codes in the themed terminal REPL (or Zed) with per-subagent model overrides and zero default telemetry.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript running on Bun/Node 24+ runtime).
* **GitHub traction:** `703` stars, `99` forks, and `467` open issues on `vybestack/llxprt-code` (`Apache-2.0`), nightly release `v0.12.0-nightly.261221.3e5bdab`.

---

## Security Posture, CVEs, and User Pain Points

* **Multi-account OAuth ToS risk:** Pooling multiple consumer OAuth subscriptions for automatic rate-limit failover can violate upstream provider terms of service and trigger account bans.
* **Plaintext `--keyfile` habit:** Passing `~/.synthetic_key` files exposes API keys on disk compared to OS-keyring custody (`ByoProxyInjected`).
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** High open-issue ratio (`467` open issues vs `703` stars); nightly release churn; Bun/Node `24+` runtime weight.

---

## Architectural Trade-offs and Limitations

* **Bun/TS runtime vs pure-Rust single binary:** Heavier idle RSS and startup footprint than static Rust `srx` / `srxd`.
* **Nightly-heavy stability:** High open-issue count (`467`) reflects rapid churn relative to mature signed SemVer releases.
* **Missing CoW worktree merge plane:** Supports subagents and Zed, yet lacks OS CoW worktrees, `Refinery` merge queues, and default-deny `Landlock`/`Seatbelt` sandboxing.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license, zero telemetry by default, load balancer profiles, per-subagent model overrides, local LM Studio/`llama.cpp` support, and Zed integration.
* **Weaknesses:** High open-issue count (`467` vs `703` stars), Bun/Node `24+` runtime weight, plaintext `--keyfile` ergonomics, and ToS-risky consumer OAuth failover.
* **Opportunities:** Validates offering explicit, ToS-compliant provider load-balancer profiles, per-subagent model routing, and zero default telemetry inside pure-Rust `srx-router`.
* **Threats:** Upstream providers actively ban automated multi-account consumer OAuth pooling, pushing teams toward official API keys and BYO-proxy governance.

---

## Competitive Positioning and TCO

| Dimension | LLxprt Code (`v0.12.0-nightly`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | TypeScript / Bun / Node `24+` | Static pure-Rust `srx` / `srxd` |
| Failover routing | Multi-account OAuth + profiles | ToS-compliant API `srx-router` + cache math |
| Credential custody | OAuth store / `--keyfile` | OS keyring + `ByoProxyInjected` |
| Telemetry default | Zero telemetry | Zero default hidden egress |
| Isolation / VCS | Terminal REPL + Zed | `Landlock`/`Seatbelt`/`Cedar` + CoW `Refinery` |

* **Operational TCO:** Moving provider failover and per-subagent routing into pure-Rust `srx-router` eliminates Bun/Node overhead, plaintext keyfiles, and consumer OAuth ban risk.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-provider engineer:** Wants instant terminal switching across frontier cloud models, open-weight APIs, and local `llama.cpp` with zero telemetry.
* **Team operator:** Wants load-balancer failover profiles and per-subagent model selection without editing code.
* **Compliance team:** Needs ToS-safe official API routing, OS-keyring credentials, and default OS sandboxing rather than consumer OAuth pooling or plaintext keyfiles.
* **Switching costs:** Low; provider endpoints and slash-command habits translate cleanly into `.srx/config.toml`.

---

## STRIDE Threat Model

| Category | Risk in LLxprt Code (`v0.12.0-nightly`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Multi-account OAuth rotation triggers anti-abuse bans | Use official API keys or approved `ACP` only |
| **Tampering** | Nightly npm update alters CLI behavior | Signed SemVer static Rust binaries |
| **Repudiation** | Account failover obscures which key ran a request | Log exact route and key slot in `srx-audit.db` |
| **Information Disclosure** | Plaintext `--keyfile` leaked in backups or logs | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Failover loops bypass rate-limit cost awareness | Hard budget circuit breakers in `srxd` |
| **Elevation of Privilege** | Coding CLI executes edits without OS sandbox | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Provider bans pooled consumer OAuth account | Sudden developer outage | High | ToS policy check | Restrict failover to approved API keys |
| Plaintext `--keyfile` exposed on shared disk | API key compromise | High | Secret scanner | Keep keys exclusively in OS keyring |
| Nightly release introduces regression | Broken terminal workflow | Medium | Release channel pin | Default to signed stable SemVer releases |
| Silent failover breaks prompt KV cache | Latency and token cost spike | Medium | Cache-break math | Surface failover warnings in `srx-router` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-provider terminal developers and small engineering teams that switch frequently across Anthropic, Gemini, Codex, OpenAI, and local `llama.cpp` or LM Studio models. |
| **Positioning & Messaging** | Vybestack positions LLxprt Code (`v0.12.0-nightly`) as a privacy-first CLI coding agent with zero default telemetry, load-balancer failover profiles, and per-subagent model overrides. |
| **Distribution & Acquisition Channels** | Acquires users via `vybestack/llxprt-code` (`703` stars, `99` forks), `vybestack/homebrew-tap`, npm (`@vybestack/llxprt-code`), `npx`, and documented Zed editor integration. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` with BYO API keys, OAuth subscriptions, or local endpoints; paid team tiers or commercial revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer runs `brew install llxprt-code`, configures `/auth gemini|anthropic|codex enable` or `--keyfile`, defines failover profiles, and launches subagents inside the TUI. |
| **Ecosystem, Partnerships & Moats** | Broad provider catalog (including GLM 5.2, MiniMax M3, Qwen 3 Coder Next, Kimi, Synthetic, Chutes) and Zed compatibility drive multi-vendor appeal. |
| **Retention, Expansion & Risks** | High open-issue backlog (`467` issues vs `703` stars), nightly churn, Bun/Node `24+` runtime weight, plaintext `--keyfile` habits, and consumer OAuth ToS bans threaten retention (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Displace LLxprt Code when pooled consumer OAuth accounts suffer provider bans, `--keyfile` plaintext leaks fail security audits, or `v0.12.0-nightly` regressions break developer flows.
* Import `.llxprt/` provider and subagent profiles straight into `.srx/config.toml` backed by `srx-router`, `ByoProxyInjected` OS-keyring custody, `Landlock`/`Seatbelt`/`Cedar` sandboxing (`ADR-0007`), and `Refinery` CoW worktrees.
* Lead with ToS-safe, low-RSS `MIT` Rust execution: signed SemVer `srx` and `srxd` binaries preserve zero default telemetry and failover agility with cache-break cost math.

---

## How Sharbh Surpasses or Uses This

### What Makes LLxprt Code Effective Today

* Offers practical multi-provider terminal agility (`Apache-2.0`, `703` stars) with zero default telemetry, load balancer profiles, per-subagent model selection, local `llama.cpp`/LM Studio support, and Zed integration.

### How Sharbh Outperforms or Uses It

* **Pure-Rust static binary:** Replaces Bun/Node `24+` overhead and `467`-issue nightly churn with low-RSS signed `srx` and `srxd` releases.
* **ToS-safe `srx-router`:** Keeps load-balancer failover and per-subagent model overrides strictly over official APIs with cache-break cost math and zero consumer OAuth scraping.
* **Hardened secrets and sandboxing:** Replaces `--keyfile` habits with `ByoProxyInjected` OS-keyring custody and `Landlock`/`Seatbelt`/`Cedar` isolation (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-account consumer OAuth pooling risking provider Terms of Service bans.
* Plaintext `--keyfile` credential patterns on disk.
* Bun/Node `24+` runtime weight and nightly-only stability pressure (`467` open issues).

---

## Primary Sources

* [vybestack/llxprt-code Repository (Apache-2.0)](https://github.com/vybestack/llxprt-code)
* [LLxprt Code Documentation](https://vybestack.dev/llxprt-code.html)

---

## Cross-References

* [AIChat Dossier](../aichat/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [Ops & Model Routers Dossier](../ops-routers/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
